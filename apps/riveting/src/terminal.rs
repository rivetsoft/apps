//! A terminal in a server Rivet's computer, over the whole window, opened by Open Terminal in
//! the Rivet's Computer section. Burrow Bubble runs a login shell in the computer and this follows
//! its event stream and posts the typing to it; the terminal itself is `rivet-term`'s, the one
//! Rivet Terminal draws, fed the bytes that arrive.
//!
//! Nothing here waits on the window's thread. A [Link] has a thread that posts what the window
//! asks, one request after another, and another that follows the stream.
//!
//! Opening never wakes a computer: one that's asleep is shown as asleep until the person asks
//! to wake it. The server closes a terminal whose window stops answering, so while one is open
//! its thread says every few seconds that it's still here, typing or not.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use burrow_bubble_client::{Follow, Heard, Server};
use eframe::egui::{self, Align, Layout, Rect, RichText, Vec2};
use rivet_look::theme;
use rivet_term::{Feed, Notice, Out, Session, Size, TermColors};
use serde_json::{Value, json};

use crate::desk::Rivet;
use crate::gui::App;

/// How often an open terminal says it's still here.
const STILL: Duration = Duration::from_secs(5);
/// The most typing one request carries, in bytes, under what the server takes at once.
const TYPED_MAX: usize = 6 * 1024;
/// How long a note stays under the bar.
const NOTE: Duration = Duration::from_secs(6);
const LOST: &str = "The connection to the terminal was lost. Open it again to carry on.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Starting,
    Open,
    /// The computer isn't running. Wake Computer starts it.
    Asleep,
    /// The terminal ended or couldn't open. Open Terminal opens a new one.
    Ended,
    /// This computer has no terminal to open, whatever is tried.
    Never,
}

/// What the view shows: the terminal, or a sentence in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shown {
    pub phase: Phase,
    pub sentence: String,
}

impl Shown {
    fn of(phase: Phase, sentence: impl Into<String>) -> Shown {
        Shown { phase, sentence: sentence.into() }
    }
}

/// What a link tells the view.
pub(crate) enum Said {
    Shown(Shown),
    /// A sentence to show for a moment: typing that didn't arrive.
    Note(String),
}

/// What the view asks of a link.
pub(crate) enum Ask {
    /// Open a terminal of this size, feeding what it prints to this session.
    Open(Feed, u16, u16),
    /// Wake the computer, then open one.
    Wake(Feed, u16, u16),
    Type(Vec<u8>),
    Size(u16, u16),
}

/// What the server's `state` event shows.
fn shown(e: &Value) -> Shown {
    let phase = match e["state"].as_str().unwrap_or_default() {
        "starting" => Phase::Starting,
        "open" => Phase::Open,
        "asleep" => Phase::Asleep,
        "unavailable" => Phase::Never,
        _ => Phase::Ended,
    };
    Shown::of(phase, e["sentence"].as_str().unwrap_or_default())
}

/// The view's end of a terminal on a server.
pub(crate) struct Link {
    asks: Sender<Ask>,
    pub said: Receiver<Said>,
}

/// What a link's two threads share about the stream being followed.
#[derive(Clone, Default)]
struct Stream {
    /// Set to stop following it.
    closed: Arc<AtomicBool>,
    /// The shell is started and hasn't ended.
    open: Arc<AtomicBool>,
}

impl Link {
    /// A link to the terminal of Rivet `rivet` on `server`. Nothing is opened until asked. Its
    /// threads end when it's dropped, which closes the stream, and the server ends the shell.
    /// `still` is how often it says it's still here ([STILL]; never, for a check of what the
    /// server does about a window that went quiet).
    pub(crate) fn new(server: Server, rivet: &str, ctx: &egui::Context, still: Option<Duration>) -> Link {
        let (asks, asked) = channel::<Ask>();
        let (tx, said) = channel();
        let path = format!("/api/v1/riveting/rivets/{rivet}/terminal");
        let ctx = ctx.clone();
        let run = move || {
            let tell = |s: Said| {
                let _ = tx.send(s);
                ctx.request_repaint();
            };
            let post = |body: Value| server.call("POST", &format!("{path}/input"), Some(body)).map(drop);
            let mut stream = Stream::default();
            let (mut want, mut sent, mut sign) = ((80u16, 24u16), (0u16, 0u16), Instant::now());
            loop {
                let mut waiting = Vec::new();
                match asked.recv_timeout(Duration::from_millis(100)) {
                    Ok(ask) => waiting.push(ask),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
                waiting.extend(asked.try_iter());
                let mut typed: Vec<u8> = Vec::new();
                for ask in waiting {
                    match ask {
                        Ask::Open(feed, cols, rows) => {
                            typed.clear();
                            stream.closed.store(true, Ordering::Relaxed);
                            stream = Stream::default();
                            (want, sent, sign) = ((cols, rows), (cols, rows), Instant::now());
                            tell(Said::Shown(Shown::of(Phase::Starting, "")));
                            follow(&server, &path, (cols, rows), feed, &stream, &tx, &ctx);
                        }
                        Ask::Wake(feed, cols, rows) => {
                            typed.clear();
                            stream.closed.store(true, Ordering::Relaxed);
                            stream = Stream::default();
                            tell(Said::Shown(Shown::of(Phase::Starting, "")));
                            match server.call("POST", &format!("{path}/wake"), None) {
                                Ok(_) => {
                                    (want, sent, sign) = ((cols, rows), (cols, rows), Instant::now());
                                    follow(&server, &path, (cols, rows), feed, &stream, &tx, &ctx);
                                }
                                Err(e) => tell(Said::Shown(Shown::of(Phase::Asleep, e))),
                            }
                        }
                        Ask::Type(bytes) => typed.extend(bytes),
                        Ask::Size(cols, rows) => want = (cols, rows),
                    }
                }
                if !stream.open.load(Ordering::Relaxed) {
                    continue;
                }
                // What was typed while the last request was on its way goes as one.
                for piece in typed.chunks(TYPED_MAX) {
                    match post(json!({ "bytes": rivet_computer::boat::base64(piece) })) {
                        Ok(()) => sign = Instant::now(),
                        Err(e) => {
                            if stream.open.load(Ordering::Relaxed) {
                                tell(Said::Note(e));
                            }
                            break;
                        }
                    }
                }
                if want != sent && post(json!({ "cols": want.0, "rows": want.1 })).is_ok() {
                    (sent, sign) = (want, Instant::now());
                }
                if still.is_some_and(|every| sign.elapsed() >= every) {
                    sign = Instant::now();
                    let _ = post(json!({}));
                }
            }
            stream.closed.store(true, Ordering::Relaxed);
        };
        std::thread::Builder::new().name("riveting-terminal".into()).spawn(run).expect("a thread");
        Link { asks, said }
    }

    /// A link that only says what it's given, for screenshots.
    pub(crate) fn fixed(said: Vec<Said>) -> Link {
        let (asks, _) = channel();
        let (tx, rx) = channel();
        for s in said {
            let _ = tx.send(s);
        }
        Link { asks, said: rx }
    }

    pub(crate) fn ask(&self, ask: Ask) {
        let _ = self.asks.send(ask);
    }
}

/// Follows the server's stream of a terminal on a thread, until it ends or is closed: what the
/// shell prints goes to `feed`, and each state to the view.
fn follow(server: &Server, path: &str, (cols, rows): (u16, u16), mut feed: Feed, stream: &Stream, tx: &Sender<Said>, ctx: &egui::Context) {
    let follow: Follow = server.follow_once(&format!("{path}?cols={cols}&rows={rows}"), None);
    let (stream, tx, ctx) = (stream.clone(), tx.clone(), ctx.clone());
    let relay = move || {
        let tell = |shown: Shown| {
            let _ = tx.send(Said::Shown(shown));
            ctx.request_repaint();
        };
        let mut heard = false;
        loop {
            let got = match follow.rx.recv_timeout(Duration::from_millis(200)) {
                Ok(got) => got,
                Err(RecvTimeoutError::Timeout) if !stream.closed.load(Ordering::Relaxed) => continue,
                Err(_) => break,
            };
            if stream.closed.load(Ordering::Relaxed) {
                break;
            }
            match got {
                Heard::Up => {}
                Heard::Event(e) => {
                    heard = true;
                    match e["type"].as_str() {
                        Some("out") => {
                            if let Some(bytes) = e["bytes"].as_str().and_then(crate::remote::unbase64) {
                                feed.feed(&bytes);
                            }
                        }
                        Some("state") => {
                            let now = shown(&e);
                            stream.open.store(now.phase == Phase::Open, Ordering::Relaxed);
                            let over = !matches!(now.phase, Phase::Starting | Phase::Open);
                            tell(now);
                            if over {
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                Heard::Down(why) => {
                    tell(Shown::of(Phase::Ended, if heard { LOST.to_string() } else { why }));
                    break;
                }
            }
        }
        stream.open.store(false, Ordering::Relaxed);
        feed.end();
    };
    std::thread::Builder::new().name("riveting-terminal-stream".into()).spawn(relay).expect("a thread");
}

pub(crate) struct TerminalView {
    link: Link,
    /// The Rivet whose computer it's in.
    rivet: String,
    name: String,
    shown: Shown,
    session: Session,
    /// What the session wants sent, filled as it's drawn.
    out: Arc<Mutex<Vec<Out>>>,
    /// Nothing is asked of the link until the first frame knows the terminal's size.
    asked: bool,
    /// The terminal takes the keyboard when it opens.
    wants_keys: bool,
    note: Option<(String, Instant)>,
}

/// A session for a terminal that's somewhere else, with where it leaves what it wants sent.
fn session(ctx: &egui::Context, size: Size) -> (Session, Feed, Arc<Mutex<Vec<Out>>>) {
    let out: Arc<Mutex<Vec<Out>>> = Arc::default();
    let to = out.clone();
    let (session, feed) = Session::remote(10_000, size, Some(ctx.clone()), move |o| to.lock().unwrap_or_else(|e| e.into_inner()).push(o));
    (session, feed, out)
}

const FIRST: Size = Size { cols: 80, lines: 24, cell_w: 8, cell_h: 16 };

impl TerminalView {
    fn new(link: Link, r: &Rivet, ctx: &egui::Context) -> TerminalView {
        let (session, _, out) = session(ctx, FIRST);
        TerminalView { link, rivet: r.id.clone(), name: r.name.clone(), shown: Shown::of(Phase::Starting, ""), session, out, asked: false, wants_keys: true, note: None }
    }

    /// A new terminal of `size` in place of the one shown, for the link to feed.
    fn fresh(&mut self, ctx: &egui::Context, size: Size) -> Feed {
        let (session, feed, out) = session(ctx, size);
        (self.session, self.out) = (session, out);
        self.wants_keys = true;
        feed
    }

    fn hear(&mut self) {
        let said: Vec<Said> = self.link.said.try_iter().collect();
        for s in said {
            match s {
                Said::Shown(shown) => self.shown = shown,
                Said::Note(text) => self.note = Some((text, Instant::now())),
            }
        }
        if self.note.as_ref().is_some_and(|(_, at)| at.elapsed() > NOTE) {
            self.note = None;
        }
    }
}

impl App {
    /// Opens a terminal in a server Rivet's computer.
    pub(crate) fn open_server_terminal(&mut self, r: &Rivet, server: Server) {
        self.terminal = Some(TerminalView::new(Link::new(server, &r.id, &self.ctx, Some(STILL)), r, &self.ctx));
    }

    /// For screenshots: the terminal in Nova's computer as `scene` says (open by default,
    /// starting, asleep or ended), showing what a short session printed.
    pub(crate) fn sample_terminal(&mut self, scene: &str) {
        let Some(r) = self.settings.desk.rivet("nova").cloned() else { return };
        let shown = match scene {
            "starting" => Shown::of(Phase::Starting, ""),
            "asleep" => Shown::of(Phase::Asleep, format!("{}'s computer is asleep. Wake it to open a terminal.", r.name)),
            "ended" => Shown::of(Phase::Ended, "The terminal closed after 15 minutes with nothing typed. Open it again to carry on."),
            _ => Shown::of(Phase::Open, ""),
        };
        let mut view = TerminalView::new(Link::fixed(vec![Said::Shown(shown.clone())]), &r, &self.ctx);
        view.asked = true;
        if shown.phase == Phase::Open {
            let mut feed = view.fresh(&self.ctx, FIRST);
            feed.feed(SAMPLE.replace('\n', "\r\n").as_bytes());
        }
        self.terminal = Some(view);
    }

    /// Draws the terminal over the whole window. False when none is open.
    pub(crate) fn terminal_view(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(mut view) = self.terminal.take() else { return false };
        let ctx = ui.ctx().clone();
        view.hear();
        let v = ctx.global_style().visuals.clone();
        let accent = v.selection.bg_fill;
        let weak = v.weak_text_color();
        let back = self.icon(&ctx, "go-previous-symbolic");
        let mut close = self.settings.desk.rivet(&view.rivet).is_none();
        egui::Panel::top("riveting-terminal-bar").show_separator_line(false).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: 12, right: 12, top: 10, bottom: 8 })).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                close |= rivet_look::toolbar::icon_button(ui, back.as_ref(), "<", "Close", true, false, true, Vec2::splat(28.0)).clicked();
                ui.label(RichText::new(format!("{}'s terminal", view.name)).strong().size(15.0 * rivet_look::fonts::scale()));
            });
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.add_space(36.0);
                ui.label(RichText::new(format!("A shell in {}'s computer. {} keeps using the computer while this is open.", view.name, view.name)).small().color(weak));
                if let Some((note, _)) = &view.note {
                    ui.label(RichText::new(note).small().color(theme::status(ui.ctx()).warning));
                }
            });
        });
        let colors = TermColors::from_theme(v.extreme_bg_color, v.text_color(), accent);
        let style = rivet_term::Style { font: egui::FontId::monospace(13.5), colors, cursor: rivet_term::CursorStyle::Block, padding: 10.0, bold_is_bright: false, visual_bell: false, radius: 0.0 };
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(v.extreme_bg_color).inner_margin(egui::Margin::same(8))).show(ui, |ui| {
            let space = ui.available_rect_before_wrap();
            let size = rivet_term::view::fit(&ctx, &style, space);
            // The first frame knows how big the terminal is, so it opens at that size.
            if !view.asked {
                view.asked = true;
                let feed = view.fresh(&ctx, size);
                view.link.ask(Ask::Open(feed, size.cols, size.lines));
            }
            if !matches!(view.shown.phase, Phase::Open | Phase::Starting) {
                // In place of the terminal: why it isn't shown, and what to do about it.
                ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_center_size(space.center(), Vec2::new(space.width().min(460.0), 150.0))).layout(Layout::top_down(Align::Center)), |ui| {
                    if let Some(icon) = self.icon(&ctx, "utilities-terminal-symbolic") {
                        ui.add(egui::Image::new(&icon).fit_to_exact_size(Vec2::splat(40.0)).tint(weak));
                        ui.add_space(10.0);
                    }
                    ui.add(egui::Label::new(view.shown.sentence.as_str()).wrap());
                    ui.add_space(12.0);
                    let primary = |text: &str| egui::Button::new(RichText::new(text).color(theme::on(accent))).fill(accent);
                    if view.shown.phase == Phase::Asleep && ui.add(primary("Wake Computer")).clicked() {
                        let feed = view.fresh(&ctx, size);
                        view.link.ask(Ask::Wake(feed, size.cols, size.lines));
                    }
                    if view.shown.phase == Phase::Ended && ui.button("Open Terminal").clicked() {
                        let feed = view.fresh(&ctx, size);
                        view.link.ask(Ask::Open(feed, size.cols, size.lines));
                    }
                });
                return;
            }
            let id = ui.scope_id().with("riveting-terminal");
            if view.shown.phase == Phase::Open && std::mem::take(&mut view.wants_keys) {
                ui.memory_mut(|m| m.request_focus(id));
            }
            // Ctrl+Shift+C copies what's selected and Ctrl+Shift+V pastes, as in Rivet Terminal;
            // without Shift those keys are the shell's.
            let pasted: Vec<String> = ctx.input_mut(|i| {
                if !i.modifiers.shift {
                    return Vec::new();
                }
                let mut pasted = Vec::new();
                i.events.retain(|e| match e {
                    egui::Event::Paste(text) => {
                        pasted.push(text.clone());
                        false
                    }
                    _ => true,
                });
                pasted
            });
            for text in pasted {
                rivet_term::view::paste(&view.session, &text);
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL | egui::Modifiers::SHIFT, egui::Key::C))
                && let Some(text) = rivet_term::view::selection_text(&view.session)
            {
                ctx.copy_text(text);
            }
            rivet_term::view::show(ui, id, space, &mut view.session, &style);
            for notice in view.session.poll(ctx.input(|i| i.time), &colors) {
                if let Notice::Clipboard(text) = notice {
                    ctx.copy_text(text);
                }
            }
            if view.shown.phase == Phase::Starting {
                ui.scope_builder(egui::UiBuilder::new().max_rect(Rect::from_center_size(space.center(), Vec2::new(260.0, 70.0))).layout(Layout::top_down(Align::Center)), |ui| {
                    if !self.checking {
                        rivet_look::widgets::spinner(ui);
                        ui.add_space(8.0);
                    }
                    ui.label(RichText::new("Opening the terminal…").color(weak));
                });
            }
        });
        // What the terminal wants sent: typing as it is, and only the last size.
        let out: Vec<Out> = std::mem::take(&mut *view.out.lock().unwrap_or_else(|e| e.into_inner()));
        let mut size = None;
        for o in out {
            match o {
                Out::Input(bytes) => view.link.ask(Ask::Type(bytes)),
                Out::Resize(s) => size = Some(s),
            }
        }
        if let Some(s) = size {
            view.link.ask(Ask::Size(s.cols, s.lines));
        }
        if view.note.is_some() {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
        if !close {
            self.terminal = Some(view);
        }
        true
    }
}

/// What the sample terminal shows.
const SAMPLE: &str = "\x1b[1;32mrivet@nova\x1b[0m:\x1b[1;34m~\x1b[0m$ ls\n\x1b[1;34mnotes\x1b[0m  places.csv  \x1b[1;34msite\x1b[0m\n\x1b[1;32mrivet@nova\x1b[0m:\x1b[1;34m~\x1b[0m$ wc -l places.csv\n14 places.csv\n\x1b[1;32mrivet@nova\x1b[0m:\x1b[1;34m~\x1b[0m$ cd site && git status --short\n \x1b[31mM\x1b[0m index.html\n\x1b[31m??\x1b[0m rsvp.js\n\x1b[1;32mrivet@nova\x1b[0m:\x1b[1;34m~/site\x1b[0m$ python3 -m http.server 8000\nServing HTTP on 0.0.0.0 port 8000 (http://0.0.0.0:8000/) ...\n127.0.0.1 - - [05/Dec/2026 10:14:02] \"GET / HTTP/1.1\" 200 -\n127.0.0.1 - - [05/Dec/2026 10:14:02] \"GET /rsvp.js HTTP/1.1\" 200 -\n^C\nKeyboard interrupt received, exiting.\n\x1b[1;32mrivet@nova\x1b[0m:\x1b[1;34m~/site\x1b[0m$ ";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server_files::{Listed, fetch, listed, put};

    #[test]
    fn the_servers_states_are_shown_as_the_terminal_or_what_stands_in_for_it() {
        let state = |state: &str, sentence: &str| shown(&json!({ "type": "state", "state": state, "rivet": "Ada", "sentence": sentence }));
        assert_eq!(state("starting", ""), Shown::of(Phase::Starting, ""));
        assert_eq!(state("open", ""), Shown::of(Phase::Open, ""));
        assert_eq!(state("asleep", "Ada's computer is asleep. Wake it to open a terminal.").phase, Phase::Asleep);
        assert_eq!(state("unavailable", "A terminal isn't available yet for computers where this one runs.").phase, Phase::Never);
        assert_eq!(state("ended", "The shell ended. Open the terminal again for a new one."), Shown::of(Phase::Ended, "The shell ended. Open the terminal again for a new one."));
        assert_eq!(state("refused", "This month's computer time on this server is used up.").phase, Phase::Ended);
    }

    /// The lines on a session's screen that hold something.
    fn screen(session: &Session) -> String {
        session.screen_text().into_iter().filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
    }

    /// Waits for the link to show something `want` takes, up to `secs`.
    fn until(link: &Link, secs: u64, want: impl Fn(&Shown) -> bool) -> Option<Shown> {
        let deadline = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < deadline {
            match link.said.recv_timeout(Duration::from_millis(200)) {
                Ok(Said::Shown(s)) if want(&s) => return Some(s),
                Ok(Said::Note(n)) => println!("  note: {n}"),
                _ => {}
            }
        }
        None
    }

    /// Waits for the terminal's screen to hold `want`, up to `secs`.
    fn printed(session: &Session, secs: u64, want: &str) -> String {
        let deadline = Instant::now() + Duration::from_secs(secs);
        loop {
            let text = screen(session);
            if text.contains(want) {
                return text;
            }
            assert!(Instant::now() < deadline, "{want:?} never showed. The screen:\n{text}");
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// Against a scratch Burrow Bubble server with computers (tests/terminal-live.py in rivetsoft/burrow-bubble
    /// starts one and runs this): BURROW_BUBBLE_E2E_URL, a computer's BURROW_BUBBLE_E2E_TOKEN, the
    /// Rivet in RIVET_TERMINAL_LIVE_RIVET, whose computer is on and asleep, a phone's token in
    /// RIVET_TERMINAL_LIVE_PHONE, an agent's in RIVET_TERMINAL_LIVE_AGENT, and in
    /// RIVET_TERMINAL_LIVE_IDLE the seconds the server closes an unused terminal after.
    #[test]
    #[ignore = "needs a scratch Burrow Bubble server with computers"]
    fn a_server_rivets_terminal_and_files_live() {
        let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is set"));
        let url = var("BURROW_BUBBLE_E2E_URL");
        let server = Server::with_token(&url, &var("BURROW_BUBBLE_E2E_TOKEN")).unwrap();
        let rivet = var("RIVET_TERMINAL_LIVE_RIVET");
        let idle: u64 = var("RIVET_TERMINAL_LIVE_IDLE").parse().unwrap();
        let ctx = egui::Context::default();
        let size = Size { cols: 100, lines: 30, ..FIRST };
        let running = || server.call("GET", "/api/v1/riveting", None).unwrap()["rivets"].as_array().unwrap().iter().find(|r| r["id"] == rivet.as_str()).unwrap()["computer"]["running"] == true;
        let type_in = |link: &Link, text: &str| link.ask(Ask::Type(text.as_bytes().to_vec()));

        println!("== what the server says this computer may do");
        let may = server.call("GET", "/api/v1/riveting", None).unwrap()["computers"].clone();
        println!("  terminal: {}, files: {}", may["terminal"], may["files"]);
        assert_eq!((may["terminal"].as_bool(), crate::server_files::offered(&may)), (Some(true), Some(true)));

        println!("== asleep: opening says so and wakes nothing");
        let link = Link::new(server.clone(), &rivet, &ctx, Some(STILL));
        let (session, feed, _) = super::session(&ctx, size);
        link.ask(Ask::Open(feed, size.cols, size.lines));
        let asleep = until(&link, 30, |s| s.phase != Phase::Starting).expect("a state");
        println!("  {:?}: {}", asleep.phase, asleep.sentence);
        assert_eq!(asleep.phase, Phase::Asleep);
        let files = listed(&server.call("GET", &format!("/api/v1/riveting/rivets/{rivet}/files?path="), None).unwrap());
        println!("  its files: {files:?}");
        assert!(matches!(files, Listed::Asleep(_)));
        std::thread::sleep(Duration::from_secs(2));
        assert!(!running(), "neither woke it");
        drop(session);

        println!("== Wake Computer, then the terminal opens");
        let (mut session, feed, _) = super::session(&ctx, size);
        let asked = Instant::now();
        link.ask(Ask::Wake(feed, size.cols, size.lines));
        let open = until(&link, 180, |s| s.phase != Phase::Starting).expect("a state");
        println!("  {:?} {} after {:.1}s", open.phase, open.sentence, asked.elapsed().as_secs_f32());
        assert_eq!(open.phase, Phase::Open);
        assert!(running());

        println!("== a command typed runs as rivet, and its output comes back");
        type_in(&link, "echo \"I am $(id -un) uid $(id -u) in $PWD, 6*7=$((6*7))\"; stty size; tty\r");
        let text = printed(&session, 20, "\n30 100\n");
        println!("{text}");
        assert!(text.contains("I am rivet uid 1000 in /home/rivet, 6*7=42") && text.contains("/dev/pts/"), "{text}");

        println!("== a new size reaches the shell");
        let wider = Size { cols: 132, lines: 43, ..FIRST };
        session.resize(wider);
        link.ask(Ask::Size(wider.cols, wider.lines));
        std::thread::sleep(Duration::from_secs(1));
        type_in(&link, "clear; stty size\r");
        println!("{}", printed(&session, 20, "43 132"));

        println!("== files: listed, written and read back within the home folder");
        type_in(&link, "mkdir -p site && echo '<h1>hi</h1>' > site/index.html && ln -s /etc way-out && ln -s /etc/hostname site/borrowed && echo made\r");
        printed(&session, 20, "\nmade");
        let list = |path: &str| server.call("GET", &format!("/api/v1/riveting/rivets/{rivet}/files?path={}", crate::server_files::enc(path)), None).map(|v| listed(&v));
        println!("  home: {:?}", list("").unwrap());
        println!("  site: {:?}", list("site").unwrap());
        let scratch = std::env::temp_dir().join(format!("riveting-terminal-live-{}", std::process::id()));
        let bytes: Vec<u8> = (0..200_000u32).map(|n| (n * 31 % 256) as u8).collect();
        put(&server, &rivet, "live/from the desktop.bin", &bytes).unwrap();
        fetch(&server, &rivet, "live/from the desktop.bin", &scratch.join("back.bin")).unwrap();
        assert_eq!(std::fs::read(scratch.join("back.bin")).unwrap(), bytes);
        fetch(&server, &rivet, "site/index.html", &scratch.join("index.html")).unwrap();
        println!("  wrote 200000 bytes and read the same back; site/index.html is {:?}", std::fs::read_to_string(scratch.join("index.html")).unwrap());
        type_in(&link, "clear; ls -ln live; stat -c '%U %s' 'live/from the desktop.bin'\r");
        println!("{}", printed(&session, 20, "rivet 200000"));

        println!("== nothing outside the home folder, by dots or by a link");
        for path in ["..", "../../etc", "way-out", "/etc"] {
            let refused = list(path);
            println!("  list {path}: {refused:?}");
            assert_eq!(refused, Err("That isn't in Ada's home folder.".to_string()));
        }
        for path in ["../../etc/passwd", "way-out/passwd", "site/borrowed", "/etc/passwd"] {
            let refused = fetch(&server, &rivet, path, &scratch.join("escaped"));
            println!("  read {path}: {refused:?}");
            assert_eq!(refused, Err("That isn't in Ada's home folder.".to_string()));
            assert!(!scratch.join("escaped").exists());
        }
        for path in ["../escaped", "way-out/escaped", "site/borrowed", "/tmp/escaped"] {
            let refused = put(&server, &rivet, path, b"mine now");
            println!("  write {path}: {refused:?}");
            assert_eq!(refused, Err("That isn't in Ada's home folder.".to_string()));
        }
        type_in(&link, "clear; ls /tmp/escaped /home/escaped /etc/escaped 2>&1 | wc -l; cat /etc/hostname | wc -c; echo checked\r");
        println!("{}", printed(&session, 20, "\nchecked"));

        println!("== a phone and an agent's token are refused");
        let phone = Server::with_token(&url, &var("RIVET_TERMINAL_LIVE_PHONE")).unwrap();
        let may = phone.call("GET", "/api/v1/riveting", None).unwrap()["computers"].clone();
        println!("  a phone is told: terminal {}, files {}", may["terminal"], may["files"]);
        assert_eq!((may["terminal"].as_bool(), crate::server_files::offered(&may)), (Some(false), Some(false)), "so a window paired as a phone shows no Open Terminal and no Add File");
        let on_phone = Link::new(phone.clone(), &rivet, &ctx, Some(STILL));
        let (_s, feed, _) = super::session(&ctx, size);
        on_phone.ask(Ask::Open(feed, size.cols, size.lines));
        let refused = until(&on_phone, 30, |s| s.phase != Phase::Starting).expect("a state");
        println!("  a phone's terminal: {:?}: {}", refused.phase, refused.sentence);
        assert_eq!(refused, Shown::of(Phase::Ended, "Only a paired computer can open a terminal in a Rivet's computer."));
        let typed = phone.call("POST", &format!("/api/v1/riveting/rivets/{rivet}/terminal/input"), Some(json!({ "bytes": "bHMK" })));
        let wrote = put(&phone, &rivet, "from-a-phone.txt", b"no");
        println!("  a phone typing: {typed:?}\n  a phone writing a file: {wrote:?}");
        assert!(typed.is_err() && wrote == Err("Only a paired computer can change the files in a Rivet's computer.".to_string()));
        fetch(&phone, &rivet, "site/index.html", &scratch.join("phone.html")).unwrap();
        println!("  a phone reading site/index.html: {:?}", std::fs::read_to_string(scratch.join("phone.html")).unwrap());
        let agent = Server::with_token(&url, &var("RIVET_TERMINAL_LIVE_AGENT")).unwrap();
        for (what, got) in [
            ("terminal", agent.call("GET", &format!("/api/v1/riveting/rivets/{rivet}/terminal"), None).map(drop)),
            ("typing", agent.call("POST", &format!("/api/v1/riveting/rivets/{rivet}/terminal/input"), Some(json!({ "bytes": "bHMK" }))).map(drop)),
            ("listing", agent.call("GET", &format!("/api/v1/riveting/rivets/{rivet}/files?path="), None).map(drop)),
            ("reading", fetch(&agent, &rivet, "site/index.html", &scratch.join("agent.html"))),
            ("writing", put(&agent, &rivet, "from-an-agent.txt", b"no")),
        ] {
            println!("  an agent's token, {what}: {got:?}");
            assert!(got.is_err());
        }
        assert!(list("").is_ok_and(|l| matches!(l, Listed::Folder { entries, .. } if !entries.iter().any(|e| e.name.starts_with("from-a")))), "neither wrote anything");

        println!("== nothing typed for {idle} seconds: the server closes the terminal, though this window still answers");
        type_in(&link, "clear; echo last typed\r");
        printed(&session, 20, "last typed");
        let typed = Instant::now();
        let ended = until(&link, idle + 30, |s| s.phase == Phase::Ended).expect("it ended");
        println!("  after {:.1}s: {}", typed.elapsed().as_secs_f32(), ended.sentence);
        assert!(ended.sentence.contains("with nothing typed") && typed.elapsed() >= Duration::from_secs(idle - 1));

        println!("== a window that goes quiet: the server closes its terminal after 20 seconds");
        let quiet = Link::new(server.clone(), &rivet, &ctx, None);
        let (_s, feed, _) = super::session(&ctx, size);
        quiet.ask(Ask::Open(feed, size.cols, size.lines));
        assert_eq!(until(&quiet, 60, |s| s.phase != Phase::Starting).map(|s| s.phase), Some(Phase::Open));
        let opened = Instant::now();
        let ended = until(&quiet, 60, |s| s.phase == Phase::Ended).expect("it ended");
        println!("  after {:.1}s: {}", opened.elapsed().as_secs_f32(), ended.sentence);
        assert!(ended.sentence.contains("stopped answering") && opened.elapsed() >= Duration::from_secs(19) && idle > 25, "the idle limit must be longer than the lease for this to show the lease");

        println!("== a window that closes: its shell ends");
        let last = Link::new(server.clone(), &rivet, &ctx, Some(STILL));
        let (last_session, feed, _) = super::session(&ctx, size);
        last.ask(Ask::Open(feed, size.cols, size.lines));
        assert_eq!(until(&last, 60, |s| s.phase != Phase::Starting).map(|s| s.phase), Some(Phase::Open));
        type_in(&last, "echo $$ > ~/last-shell; echo left\r");
        printed(&last_session, 20, "\nleft");
        drop(last);
        let _ = std::fs::remove_dir_all(&scratch);
    }
}
