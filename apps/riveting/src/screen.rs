//! Where the screen of a Rivet's computer comes from, for the viewer ([crate::screen_view]):
//! frames in, and the person's clicks and keys out after Take Over. A [Source] is one of two.
//! [Local] is a computer on this desktop: it runs the view's program in the container through
//! `rivet-computer`, the same program Burrow Bubble runs, and holds the take-over mark the Rivet's
//! tool server reads. [OnServer] is a server Rivet's computer: Burrow Bubble runs the program and
//! this follows its event stream and posts to it.
//!
//! Nothing here runs on the window's thread. A [Screen] gives its source a thread, which takes
//! what the viewer asks one after another, and the source reads frames on another; both tell
//! the viewer through a channel and ask the window to draw.
//!
//! Watching never wakes a computer: one that's asleep is shown as asleep until the person
//! asks to wake it. A take-over is a lease, kept by signs that the viewer is still drawn
//! ([Ask::Still]) and handed back when they stop for [LEASE] or the viewer closes.

use std::collections::VecDeque;
use std::io::{BufReader, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use burrow_bubble_client::{Follow, Heard, Server};
use eframe::egui;
use rivet_computer::Computer;
use rivet_computer::provider::{ASLEEP, Piped, Stop};
use serde_json::{Value, json};

/// How long a take-over of a computer here lasts after the last sign of its viewer, as on
/// Burrow Bubble.
pub(crate) const LEASE: Duration = Duration::from_secs(20);
/// How often a viewer that has the screen says it's still there, and how often a computer here
/// hears that it's watched.
pub(crate) const PING: Duration = Duration::from_secs(5);

/// Who has the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Holder {
    /// The Rivet: the person is watching.
    Rivet,
    /// The person, in this window.
    Here,
    /// The person, on another of their computers, by its name.
    Elsewhere(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Starting,
    Watching,
    /// The computer isn't running. Wake Computer starts it.
    Asleep,
    /// The view ended or couldn't open. Watch Again opens it.
    Ended,
    /// This computer has no screen to watch, whatever is tried.
    Never,
}

/// What the viewer shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shown {
    pub phase: Phase,
    /// What to say in place of the screen, when it isn't shown.
    pub sentence: String,
    pub size: (u32, u32),
    pub holder: Holder,
}

impl Shown {
    pub(crate) fn starting() -> Shown {
        Shown { phase: Phase::Starting, sentence: String::new(), size: (1280, 800), holder: Holder::Rivet }
    }

    fn instead(phase: Phase, sentence: impl Into<String>) -> Shown {
        Shown { phase, sentence: sentence.into(), ..Shown::starting() }
    }

    fn watching(size: (u32, u32), holder: Holder) -> Shown {
        Shown { phase: Phase::Watching, sentence: String::new(), size, holder }
    }
}

/// What a source tells the viewer.
pub(crate) enum Said {
    Shown(Shown),
    /// A part of the screen that changed, and where its top left corner goes.
    Frame {
        x: u32,
        y: u32,
        image: egui::ColorImage,
    },
    /// A sentence to show for a moment: an input that failed, or the screen changing hands.
    Note(String),
}

/// What the viewer asks of a source.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Ask {
    /// Open the view again, after it ended.
    Open,
    Wake,
    TakeOver,
    HandBack,
    /// The viewer that has the screen is still drawn.
    Still,
    /// A click, a key or typing, as the view's program takes it.
    Input(Value),
}

/// Tells the viewer, and asks the window to draw.
#[derive(Clone)]
pub(crate) struct Tell {
    tx: Sender<Said>,
    ctx: egui::Context,
}

impl Tell {
    /// False once the viewer is gone.
    fn say(&self, said: Said) -> bool {
        let ok = self.tx.send(said).is_ok();
        self.ctx.request_repaint();
        ok
    }

    fn show(&self, shown: Shown) {
        self.say(Said::Shown(shown));
    }

    fn note(&self, sentence: impl Into<String>) {
        self.say(Said::Note(sentence.into()));
    }
}

/// A computer's screen, wherever the computer runs. Every call is made on the source's own
/// thread, so it may wait on a container or a server. Dropping it closes the view and hands
/// the screen back.
pub(crate) trait Source: Send {
    fn ask(&mut self, ask: Ask, tell: &Tell);

    /// Called a few times a second between asks, for what a source keeps up by itself.
    fn tick(&mut self, _tell: &Tell) {}
}

/// A screen being watched: the viewer's end of a source.
pub(crate) struct Screen {
    asks: Sender<Ask>,
    pub said: Receiver<Said>,
}

impl Screen {
    /// Opens the view of `source` on a thread of its own, which ends when this is dropped.
    pub(crate) fn open(mut source: Box<dyn Source>, ctx: &egui::Context) -> Screen {
        let (asks, asked) = channel::<Ask>();
        let (tx, said) = channel();
        let tell = Tell { tx, ctx: ctx.clone() };
        let run = move || {
            source.ask(Ask::Open, &tell);
            let mut waiting: VecDeque<Ask> = VecDeque::new();
            loop {
                match asked.recv_timeout(Duration::from_millis(200)) {
                    Ok(ask) => waiting.push_back(ask),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
                waiting.extend(asked.try_iter());
                for ask in latest_moves(std::mem::take(&mut waiting)) {
                    source.ask(ask, &tell);
                }
                source.tick(&tell);
            }
        };
        std::thread::Builder::new().name("riveting-screen".into()).spawn(run).expect("a thread");
        Screen { asks, said }
    }

    /// A screen that only says what it's given, for screenshots.
    pub(crate) fn fixed(said: Vec<Said>) -> Screen {
        let (asks, _) = channel();
        let (tx, rx) = channel();
        for s in said {
            let _ = tx.send(s);
        }
        Screen { asks, said: rx }
    }

    pub(crate) fn ask(&self, ask: Ask) {
        let _ = self.asks.send(ask);
    }
}

/// The asks with only the last of each run of pointer moves, so a source slower than the
/// pointer follows it instead of falling behind it.
fn latest_moves(asks: VecDeque<Ask>) -> Vec<Ask> {
    let is_move = |a: &Ask| matches!(a, Ask::Input(e) if e["do"] == "move");
    let mut out: Vec<Ask> = Vec::with_capacity(asks.len());
    for ask in asks {
        if is_move(&ask) && out.last().is_some_and(is_move) {
            out.pop();
        }
        out.push(ask);
    }
    out
}

fn asleep(name: &str) -> Shown {
    Shown::instead(Phase::Asleep, format!("{name}'s computer is asleep. Wake it to watch its screen."))
}

/// The view's program running in a computer here.
struct Running {
    input: Box<dyn Write + Send>,
    /// Ends the program when dropped.
    _stop: Stop,
    /// Set by this side before it closes the program, so its end isn't told as a failure, and
    /// by the reader when the program ended by itself.
    over: Arc<AtomicBool>,
    size: Arc<Mutex<(u32, u32)>>,
}

/// The screen of a computer on this desktop.
pub(crate) struct Local {
    computer: Computer,
    /// The Rivet's name, for sentences.
    name: String,
    running: Option<Running>,
    /// When the viewer that has the screen last showed it was there. None: the Rivet has it.
    held: Option<Instant>,
    kept: Instant,
}

impl Local {
    pub(crate) fn new(computer: Computer, name: &str) -> Local {
        Local { computer, name: name.to_string(), running: None, held: None, kept: Instant::now() }
    }

    fn open(&mut self, tell: &Tell) {
        self.close();
        tell.show(Shown::starting());
        if !self.computer.has_screen() {
            return tell.show(Shown::instead(Phase::Never, format!("{}'s computer has no screen: it was made without the Rivet apps.", self.name)));
        }
        let Piped { input, output, stop } = match self.computer.pipe(&rivet_computer::view::PROGRAM, &[]) {
            Ok(p) => p,
            Err(e) if e == ASLEEP => return tell.show(asleep(&self.name)),
            Err(e) => return tell.show(Shown::instead(Phase::Ended, format!("The screen couldn't be opened. {e}"))),
        };
        let _ = self.computer.watching(true);
        self.kept = Instant::now();
        let running = Running { input, _stop: stop, over: Arc::default(), size: Arc::new(Mutex::new((1280, 800))) };
        let (over, size, tell) = (running.over.clone(), running.size.clone(), tell.clone());
        self.running = Some(running);
        std::thread::Builder::new()
            .name("riveting-screen-frames".into())
            .spawn(move || {
                let mut from = BufReader::new(output);
                let mut framed = false;
                while let Some((head, bytes)) = rivet_computer::view::read(&mut from) {
                    if over.load(Ordering::Relaxed) {
                        return;
                    }
                    if let Some(s) = head["size"].as_array() {
                        let at = (s.first().and_then(Value::as_u64).unwrap_or(1280) as u32, s.get(1).and_then(Value::as_u64).unwrap_or(800) as u32);
                        *size.lock().unwrap_or_else(|e| e.into_inner()) = at;
                        tell.show(Shown::watching(at, Holder::Rivet));
                    } else if head.get("frame").is_some() {
                        framed = true;
                        if let Some(image) = rivet_kit::png_image(&bytes) {
                            tell.say(Said::Frame { x: head["x"].as_u64().unwrap_or(0) as u32, y: head["y"].as_u64().unwrap_or(0) as u32, image });
                        }
                    } else if let Some(why) = head["error"].as_str() {
                        tell.note(why);
                    }
                }
                if !over.swap(true, Ordering::Relaxed) {
                    tell.show(Shown::instead(Phase::Ended, if framed { "The screen stopped. Watch again to start it." } else { "The screen couldn't start. Try again in a minute." }));
                }
            })
            .expect("a thread");
    }

    /// Stops the program, hands the screen back and stops keeping the computer awake.
    fn close(&mut self) {
        if let Some(r) = self.running.take() {
            r.over.store(true, Ordering::Relaxed);
            let _ = self.computer.watching(false);
        }
        if self.held.take().is_some() {
            let _ = self.computer.take_over(false);
        }
    }

    fn size(&self) -> (u32, u32) {
        self.running.as_ref().map_or((1280, 800), |r| *r.size.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// Sends a line to the program. False when it's gone.
    fn send(&mut self, line: &Value) -> bool {
        self.running.as_mut().is_some_and(|r| !r.over.load(Ordering::Relaxed) && writeln!(r.input, "{line}").and_then(|_| r.input.flush()).is_ok())
    }

    fn hand_back(&mut self, tell: &Tell) {
        if self.held.take().is_some() {
            let _ = self.computer.take_over(false);
            tell.show(Shown::watching(self.size(), Holder::Rivet));
        }
    }
}

impl Source for Local {
    fn ask(&mut self, ask: Ask, tell: &Tell) {
        match ask {
            Ask::Open => self.open(tell),
            Ask::Wake => {
                tell.show(Shown::starting());
                match self.computer.wake() {
                    Ok(()) => self.open(tell),
                    Err(e) => tell.show(Shown::instead(Phase::Asleep, e)),
                }
            }
            Ask::TakeOver if self.running.is_some() => match self.computer.take_over(true) {
                Ok(()) => {
                    self.held = Some(Instant::now());
                    tell.show(Shown::watching(self.size(), Holder::Here));
                }
                Err(e) => tell.note(format!("The screen couldn't be taken over. {e}")),
            },
            Ask::TakeOver => {}
            Ask::HandBack => self.hand_back(tell),
            Ask::Still => {
                if let Some(sign) = self.held.as_mut() {
                    *sign = Instant::now();
                }
            }
            Ask::Input(e) => {
                if let Some(sign) = self.held.as_mut() {
                    *sign = Instant::now();
                    self.send(&e);
                }
            }
        }
    }

    fn tick(&mut self, tell: &Tell) {
        if self.running.as_ref().is_some_and(|r| r.over.load(Ordering::Relaxed)) {
            return self.close();
        }
        if self.held.is_some_and(|sign| sign.elapsed() > LEASE) {
            self.hand_back(tell);
            tell.note(format!("{} has the screen again.", self.name));
        }
        if self.running.is_some() && self.kept.elapsed() >= PING {
            self.kept = Instant::now();
            self.send(&json!({ "do": "ping" }));
            let _ = self.computer.watching(true);
            if self.held.is_some() {
                let _ = self.computer.take_over(true);
            }
        }
    }
}

impl Drop for Local {
    fn drop(&mut self) {
        self.close();
    }
}

/// The screen of a server Rivet's computer, through Burrow Bubble.
pub(crate) struct OnServer {
    server: Server,
    path: String,
    /// The Rivet's name, for sentences.
    name: String,
    /// The stream being followed: set to stop following it.
    closed: Arc<AtomicBool>,
    /// Whether this computer has the screen, as the server last said.
    mine: Arc<AtomicBool>,
}

impl OnServer {
    pub(crate) fn new(server: Server, rivet: &str, name: &str) -> OnServer {
        OnServer { server, path: format!("/api/v1/riveting/rivets/{rivet}/screen"), name: name.to_string(), closed: Arc::default(), mine: Arc::default() }
    }

    fn open(&mut self, tell: &Tell) {
        self.closed.store(true, Ordering::Relaxed);
        self.closed = Arc::default();
        self.mine.store(false, Ordering::Relaxed);
        tell.show(Shown::starting());
        let follow = self.server.follow_once(&self.path, None);
        let (closed, mine, tell, device, name) = (self.closed.clone(), self.mine.clone(), tell.clone(), self.server.device.clone(), self.name.clone());
        std::thread::Builder::new().name("riveting-screen-frames".into()).spawn(move || relay(follow, &closed, &mine, &tell, &device, &name)).expect("a thread");
    }

    fn post(&self, what: &str, body: Option<Value>) -> Result<(), String> {
        self.server.call("POST", &format!("{}/{what}", self.path), body).map(drop)
    }
}

/// What the server's `state` event shows, for the computer whose device id is `device`.
fn shown(e: &Value, device: &str) -> Shown {
    let sentence = e["sentence"].as_str().unwrap_or_default();
    let phase = match e["state"].as_str().unwrap_or_default() {
        "starting" => Phase::Starting,
        "watching" => Phase::Watching,
        "asleep" => Phase::Asleep,
        "no-screen" | "unavailable" => Phase::Never,
        _ => Phase::Ended,
    };
    let size = (e["size"][0].as_u64().unwrap_or(1280) as u32, e["size"][1].as_u64().unwrap_or(800) as u32);
    let holder = match (e["holder"]["device"].as_str(), e["holder"]["name"].as_str()) {
        (Some(d), _) if d == device => Holder::Here,
        (Some(_), name) => Holder::Elsewhere(name.unwrap_or("another computer").to_string()),
        _ => Holder::Rivet,
    };
    Shown { phase, sentence: sentence.to_string(), size, holder }
}

/// Follows the server's stream of the screen until it ends or `closed` is set, telling the
/// viewer each state and frame.
fn relay(follow: Follow, closed: &AtomicBool, mine: &AtomicBool, tell: &Tell, device: &str, name: &str) {
    let mut heard = false;
    loop {
        let got = match follow.rx.recv_timeout(Duration::from_millis(200)) {
            Ok(got) => got,
            Err(RecvTimeoutError::Timeout) if !closed.load(Ordering::Relaxed) => continue,
            Err(_) => return,
        };
        if closed.load(Ordering::Relaxed) {
            return;
        }
        match got {
            Heard::Up => {}
            Heard::Event(e) => {
                heard = true;
                match e["type"].as_str() {
                    Some("frame") => {
                        if let Some(image) = e["png"].as_str().and_then(crate::remote::unbase64).and_then(|b| rivet_kit::png_image(&b)) {
                            tell.say(Said::Frame { x: e["x"].as_u64().unwrap_or(0) as u32, y: e["y"].as_u64().unwrap_or(0) as u32, image });
                        }
                    }
                    Some("error") => tell.note(e["sentence"].as_str().unwrap_or_default()),
                    Some("state") => {
                        let now = shown(&e, device);
                        let over = !matches!(now.phase, Phase::Starting | Phase::Watching);
                        let had = mine.swap(now.holder == Holder::Here && !over, Ordering::Relaxed);
                        if had && now.holder != Holder::Here && !over {
                            tell.note(match &now.holder {
                                Holder::Elsewhere(other) => format!("You have the screen on {other}."),
                                _ => format!("{name} has the screen again."),
                            });
                        }
                        tell.show(now);
                        if over {
                            return;
                        }
                    }
                    _ => {}
                }
            }
            Heard::Down(why) => {
                mine.store(false, Ordering::Relaxed);
                tell.show(Shown::instead(Phase::Ended, if heard { "The connection to the screen was lost. Watch again to start it.".to_string() } else { why }));
                return;
            }
        }
    }
}

impl Source for OnServer {
    fn ask(&mut self, ask: Ask, tell: &Tell) {
        let mine = self.mine.load(Ordering::Relaxed);
        match ask {
            Ask::Open => self.open(tell),
            Ask::Wake => {
                tell.show(Shown::starting());
                match self.post("wake", None) {
                    Ok(()) => self.open(tell),
                    Err(e) => tell.show(Shown::instead(Phase::Asleep, e)),
                }
            }
            Ask::TakeOver => {
                if let Err(e) = self.post("take-over", None) {
                    tell.note(e);
                }
            }
            Ask::HandBack => {
                if let Err(e) = self.post("hand-back", None) {
                    tell.note(e);
                }
            }
            Ask::Still if mine => {
                let _ = self.post("still", None);
            }
            Ask::Input(e) if mine => {
                if let Err(e) = self.post("input", Some(e)) {
                    tell.note(e);
                }
            }
            Ask::Still | Ask::Input(_) => {}
        }
    }
}

impl Drop for OnServer {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::Relaxed);
        if self.mine.load(Ordering::Relaxed) {
            let _ = self.post("hand-back", None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_computer::fake::Fake;
    use rivet_computer::{Settings, State};

    fn told(rx: &Receiver<Said>) -> Vec<Shown> {
        rx.try_iter().filter_map(|s| if let Said::Shown(s) = s { Some(s) } else { None }).collect()
    }

    fn tell() -> (Tell, Receiver<Said>) {
        let (tx, rx) = channel();
        (Tell { tx, ctx: egui::Context::default() }, rx)
    }

    #[test]
    fn only_the_last_of_a_run_of_moves_is_sent() {
        let mv = |x: u64| Ask::Input(json!({ "do": "move", "x": x, "y": 0 }));
        let down = Ask::Input(json!({ "do": "down", "x": 3, "y": 0, "button": "left" }));
        let asks = VecDeque::from([mv(1), mv(2), mv(3), down.clone(), mv(4), Ask::Still, mv(5), mv(6)]);
        assert_eq!(latest_moves(asks), [mv(3), down, mv(4), Ask::Still, mv(6)], "a click still lands where the pointer was");
    }

    #[test]
    fn the_servers_states_are_what_the_viewer_shows() {
        let watching = json!({ "type": "state", "state": "watching", "rivet": "Ada", "size": [1024, 768], "holder": null });
        assert_eq!(shown(&watching, "d1"), Shown::watching((1024, 768), Holder::Rivet));
        let mut held = watching.clone();
        held["holder"] = json!({ "device": "d1", "name": "Laptop" });
        assert_eq!(shown(&held, "d1").holder, Holder::Here);
        assert_eq!(shown(&held, "d2").holder, Holder::Elsewhere("Laptop".into()));
        let asleep = json!({ "type": "state", "state": "asleep", "rivet": "Ada", "sentence": "Ada's computer is asleep. Wake it to watch its screen." });
        assert_eq!(shown(&asleep, "d1"), super::asleep("Ada"), "the window says of a computer here what the server says of its own");
        for (state, phase) in [("starting", Phase::Starting), ("no-screen", Phase::Never), ("unavailable", Phase::Never), ("refused", Phase::Ended), ("ended", Phase::Ended)] {
            assert_eq!(shown(&json!({ "state": state }), "d1").phase, phase);
        }
    }

    #[test]
    fn watching_a_computer_here_that_is_asleep_doesnt_wake_it() {
        let fake = Arc::new(Fake::new());
        let computer = Computer::at(fake.clone(), "", "screen-asleep", Settings { on: true, ..Settings::default() }, None).with_image(rivet_computer::Image::Rivet { name: "localhost/rivet-computer:test".into(), pull: false });
        let mut local = Local::new(computer.clone(), "Ada");
        let (tell, rx) = tell();
        local.ask(Ask::Open, &tell);
        let shown = told(&rx);
        assert_eq!(shown.last(), Some(&asleep("Ada")));
        assert!(local.running.is_none() && !computer.watched() && computer.state() != State::Awake, "nothing was made or woken: {:?}", fake.calls());
        local.ask(Ask::TakeOver, &tell);
        local.ask(Ask::Input(json!({ "do": "type", "text": "hello" })), &tell);
        assert!(!computer.taken_over(), "there's no screen to take while it's asleep");
    }

    #[test]
    fn a_take_over_here_is_a_lease_the_viewer_keeps_and_closing_hands_back() {
        let computer = Computer::at(Arc::new(Fake::new()), "", "screen-lease", Settings { on: true, ..Settings::default() }, None);
        let mut local = Local::new(computer.clone(), "Ada");
        let (tell, rx) = tell();
        // The view's program, stood in for by one that reads its input and says nothing.
        let child = std::process::Command::new("cat").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
        let Piped { input, output: _output, stop } = Piped::of(child).unwrap();
        local.running = Some(Running { input, _stop: stop, over: Arc::default(), size: Arc::new(Mutex::new((1280, 800))) });
        local.ask(Ask::Input(json!({ "do": "type", "text": "too soon" })), &tell);
        assert!(!computer.taken_over(), "input before Take Over goes nowhere");
        local.ask(Ask::TakeOver, &tell);
        assert!(computer.taken_over(), "the Rivet's screen tools wait from now");
        assert_eq!(told(&rx).last().map(|s| s.holder.clone()), Some(Holder::Here));
        local.held = Some(Instant::now() - LEASE + Duration::from_secs(1));
        local.tick(&tell);
        assert!(computer.taken_over(), "within the lease it's kept");
        local.ask(Ask::Still, &tell);
        assert!(local.held.is_some_and(|sign| sign.elapsed() < Duration::from_secs(1)), "a sign of the viewer renews it");
        local.held = Some(Instant::now() - LEASE - Duration::from_secs(1));
        local.tick(&tell);
        assert!(!computer.taken_over() && local.held.is_none(), "a viewer gone quiet hands the screen back");
        assert_eq!(told(&rx).last().map(|s| s.holder.clone()), Some(Holder::Rivet));
        local.ask(Ask::TakeOver, &tell);
        assert!(computer.taken_over());
        drop(local);
        assert!(!computer.taken_over() && !computer.watched(), "closing the viewer hands back too");
    }

    /// What a live run needs of the Rivet whose screen it watches: one of its own tools called,
    /// as its engine would, giving whether it failed and what it said.
    type Tool<'a> = &'a dyn Fn(&str, Value) -> (bool, String, Value);

    /// Waits for something the source says, drawing each frame onto `picture` meanwhile.
    fn until(screen: &Screen, picture: &mut egui::ColorImage, frames: &mut usize, secs: u64, mut want: impl FnMut(&Said) -> bool) -> Option<Said> {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            let Ok(said) = screen.said.recv_timeout(Duration::from_millis(200)) else { continue };
            if let Said::Frame { x, y, image } = &said {
                *frames += 1;
                for row in 0..image.size[1] {
                    let at = (*y as usize + row) * picture.size[0] + *x as usize;
                    picture.pixels[at..at + image.size[0]].copy_from_slice(&image.pixels[row * image.size[0]..(row + 1) * image.size[0]]);
                }
            }
            if want(&said) {
                return Some(said);
            }
        }
        None
    }

    fn phase(said: &Said, phase: Phase, holder: Option<Holder>) -> bool {
        matches!(said, Said::Shown(s) if s.phase == phase && holder.as_ref().is_none_or(|h| *h == s.holder))
    }

    /// The whole of watching and taking over, against a real computer, through either source.
    /// `quiet` is how long after the last sign of the viewer the take-over must have ended.
    fn live(source: Box<dyn Source>, tool: Tool, quiet: Duration) {
        let mut picture = egui::ColorImage::filled([1280, 800], egui::Color32::BLACK);
        let mut frames = 0;
        let save = |name: &str, picture: &egui::ColorImage| {
            if let Ok(dir) = std::env::var("RIVET_SCREEN_LIVE_SAVE") {
                let _ = std::fs::create_dir_all(&dir);
                rivet_kit::save_png(&std::path::Path::new(&dir).join(name), picture).unwrap();
            }
        };
        let screen = Screen::open(source, &egui::Context::default());
        let first = until(&screen, &mut picture, &mut frames, 60, |s| !phase(s, Phase::Starting, None)).expect("the source says something");
        let Said::Shown(first) = first else { panic!("a frame came before anything was woken") };
        println!("asleep: {:?} {:?}", first.phase, first.sentence);
        assert_eq!(first.phase, Phase::Asleep, "watching doesn't wake the computer");

        let t = Instant::now();
        screen.ask(Ask::Wake);
        until(&screen, &mut picture, &mut frames, 300, |s| phase(s, Phase::Watching, Some(Holder::Rivet)) || phase(s, Phase::Asleep, None) || phase(s, Phase::Ended, None)).filter(|s| phase(s, Phase::Watching, None)).expect("woken and watching");
        println!("watching {:.1} s after Wake Computer", t.elapsed().as_secs_f32());
        until(&screen, &mut picture, &mut frames, 60, |s| matches!(s, Said::Frame { .. })).expect("a frame");
        println!("first frame {:.1} s after Wake Computer", t.elapsed().as_secs_f32());
        assert!(picture.pixels.iter().any(|p| *p != egui::Color32::BLACK), "the first frame isn't blank");

        let (failed, said, _) = tool("open_app", json!({ "program": "rivet-terminal" }));
        println!("the Rivet's open_app: {said}");
        assert!(!failed, "{said}");
        let (_, _, listed) = tool("list_windows", json!({}));
        let window = listed["structuredContent"]["windows"].as_array().into_iter().flatten().find(|w| w["app"].as_str().is_some_and(|a| a.contains("terminal"))).cloned().expect("Rivet Terminal's window");
        let on = &window["on_screen"];
        let (x, y) = (on["x"].as_u64().unwrap() + on["width"].as_u64().unwrap() / 2, on["y"].as_u64().unwrap() + on["height"].as_u64().unwrap() / 2);
        println!("its window: {on}");
        until(&screen, &mut picture, &mut frames, 3, |_| false);
        save("idle.png", &picture);

        screen.ask(Ask::Input(json!({ "do": "type", "text": "echo too-soon > too-soon.txt\n" })));
        until(&screen, &mut picture, &mut frames, 2, |_| false);
        let (missing, _, _) = tool("read_file", json!({ "path": "too-soon.txt" }));
        assert!(missing, "input before Take Over reaches nothing");
        println!("input before Take Over: reached nothing");

        let before = frames;
        screen.ask(Ask::TakeOver);
        until(&screen, &mut picture, &mut frames, 20, |s| phase(s, Phase::Watching, Some(Holder::Here))).expect("this window has the screen");
        let (failed, said, _) = tool("click", json!({ "x": x, "y": y }));
        println!("the Rivet's click during the take-over: {said}");
        assert!(failed && said.contains("taken over your screen"), "{said}");
        screen.ask(Ask::Input(json!({ "do": "click", "x": x, "y": y, "button": "left" })));
        screen.ask(Ask::Input(json!({ "do": "type", "text": "echo typed-from-riveting > typed.txt" })));
        screen.ask(Ask::Input(json!({ "do": "key", "keys": "Return" })));
        let signed = Instant::now();
        until(&screen, &mut picture, &mut frames, 4, |_| false);
        let (failed, read, _) = tool("read_file", json!({ "path": "typed.txt" }));
        println!("typed into Rivet Terminal, then read back with the Rivet's read_file: {:?} ({} frames meanwhile)", read.trim(), frames - before);
        assert!(!failed && read.contains("typed-from-riveting"), "{read}");
        save("typed.png", &picture);

        // The viewer stays open but shows no sign of itself, as a window that stopped drawing.
        until(&screen, &mut picture, &mut frames, quiet.as_secs() + 15, |s| phase(s, Phase::Watching, Some(Holder::Rivet))).expect("the take-over ends by itself");
        println!("a viewer gone quiet lost the screen {:.1} s after its last sign", signed.elapsed().as_secs_f32());
        assert!(signed.elapsed() >= quiet, "not before the lease ran out");
        let (failed, said, _) = tool("list_windows", json!({}));
        assert!(!failed, "the Rivet has its screen tools again: {said}");
        println!("the Rivet's list_windows after it: ok");

        screen.ask(Ask::TakeOver);
        until(&screen, &mut picture, &mut frames, 20, |s| phase(s, Phase::Watching, Some(Holder::Here))).expect("taken over again");
        for _ in 0..5 {
            until(&screen, &mut picture, &mut frames, 5, |_| false);
            screen.ask(Ask::Still);
        }
        let (failed, _, _) = tool("click", json!({ "x": x, "y": y }));
        assert!(failed, "25 seconds on, a viewer that keeps saying it's there still has the screen");
        println!("a viewer that says it's still there kept the screen for 25 s");
        screen.ask(Ask::HandBack);
        until(&screen, &mut picture, &mut frames, 20, |s| phase(s, Phase::Watching, Some(Holder::Rivet))).expect("handed back");
        assert!(!tool("list_windows", json!({})).0);
        println!("Hand Back: the Rivet's screen tools work again");
        screen.ask(Ask::TakeOver);
        until(&screen, &mut picture, &mut frames, 20, |s| phase(s, Phase::Watching, Some(Holder::Here))).expect("taken over once more");
        drop(screen);
        std::thread::sleep(Duration::from_secs(5));
        let (failed, said, _) = tool("list_windows", json!({}));
        assert!(!failed, "closing the viewer hands the screen back: {said}");
        println!("closing the viewer while it had the screen handed it back; {frames} frames in all");
    }

    fn tool_reply(reply: &Value) -> (bool, String, Value) {
        (reply["isError"].as_bool().unwrap_or(false), reply["content"][0]["text"].as_str().unwrap_or_default().to_string(), reply.clone())
    }

    /// Against a real Podman or Docker here, with the image with the Rivet apps named in
    /// RIVET_COMPUTER_LIVE_IMAGE. It makes a computer of its own and removes it.
    /// RIVET_SCREEN_LIVE_SAVE=DIR keeps pictures of the screen as the viewer put it together.
    #[test]
    #[ignore = "needs Podman or Docker, and RIVET_COMPUTER_LIVE_IMAGE"]
    fn a_computer_here_is_watched_and_taken_over_live() {
        let image = std::env::var("RIVET_COMPUTER_LIVE_IMAGE").expect("RIVET_COMPUTER_LIVE_IMAGE");
        let runtime = rivet_computer::Runtime::detect().expect("Podman or Docker");
        let computer = Computer::new(runtime, "screen-live", Settings { on: true, ..Settings::default() }).with_image(rivet_computer::Image::Rivet { name: image, pull: false });
        computer.remove().unwrap();
        assert_eq!(computer.state(), State::None);
        let used = Mutex::new(Instant::now());
        let rivets = computer.clone();
        let tool = move |name: &str, arguments: Value| {
            let reply = rivet_computer::mcp::handle(&rivets, &json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": arguments } }), &used).unwrap();
            tool_reply(&reply["result"])
        };
        live(Box::new(Local::new(computer.clone(), "Ada")), &tool, LEASE);
        assert!(!computer.taken_over() && !computer.watched(), "nothing is left marked");
        let left = computer.run("pgrep -fc '[r]ivet-computer-session view' || true", Duration::from_secs(20)).unwrap();
        println!("view programs left in the computer: {}", left.output.trim());
        assert_eq!(left.output.trim(), "0");
        computer.remove().unwrap();
    }

    /// Against a scratch Burrow Bubble server with computers: BURROW_BUBBLE_E2E_URL, a computer's
    /// BURROW_BUBBLE_E2E_TOKEN, the Rivet in RIVET_SCREEN_LIVE_RIVET, whose computer is on and
    /// asleep, and in RIVET_SCREEN_LIVE_MCP the command that is its tool server
    /// (`burrow-bubble computer-mcp SOCKET TOKENFILE`).
    #[test]
    #[ignore = "needs a scratch Burrow Bubble server with computers"]
    fn a_server_rivets_computer_is_watched_and_taken_over_live() {
        let mut server = Server::with_token(&std::env::var("BURROW_BUBBLE_E2E_URL").unwrap(), &std::env::var("BURROW_BUBBLE_E2E_TOKEN").unwrap()).unwrap();
        server.device = server.call("GET", "/api/v1/me", None).unwrap()["device"]["id"].as_str().unwrap().to_string();
        let rivet = std::env::var("RIVET_SCREEN_LIVE_RIVET").unwrap();
        let mcp: Vec<String> = std::env::var("RIVET_SCREEN_LIVE_MCP").unwrap().split_whitespace().map(str::to_string).collect();
        let tool = move |name: &str, arguments: Value| {
            let lines = format!("{}\n{}\n", json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }), json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": name, "arguments": arguments } }));
            let mut child = std::process::Command::new(&mcp[0]).args(&mcp[1..]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::null()).spawn().unwrap();
            child.stdin.take().unwrap().write_all(lines.as_bytes()).unwrap();
            let out = String::from_utf8_lossy(&child.wait_with_output().unwrap().stdout).into_owned();
            let reply: Value = serde_json::from_str(out.trim().lines().last().unwrap_or_default()).unwrap_or_default();
            tool_reply(&reply["result"])
        };
        let refused = server.call("POST", &format!("/api/v1/riveting/rivets/{rivet}/screen/take-over"), None);
        println!("Take Over with no view open: {refused:?}");
        assert!(refused.is_err());
        live(Box::new(OnServer::new(server.clone(), &rivet, "Ada")), &tool, Duration::from_secs(20));
        // A Rivet this person doesn't have: the stream is refused, and the viewer says why.
        let screen = Screen::open(Box::new(OnServer::new(server, "nobody", "Nobody")), &egui::Context::default());
        let mut picture = egui::ColorImage::filled([1280, 800], egui::Color32::BLACK);
        let ended = until(&screen, &mut picture, &mut 0, 30, |s| phase(s, Phase::Ended, None));
        let Some(Said::Shown(ended)) = ended else { panic!("a refused stream ends the view") };
        println!("a Rivet that isn't there: {:?}", ended.sentence);
    }
}
