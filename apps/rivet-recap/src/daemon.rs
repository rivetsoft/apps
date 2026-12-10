//! `rivet-recap --tray`: the process that records. It holds the tray icon (when the desktop has
//! a tray), the recording and the socket the window talks to, so a recording goes on with the
//! window closed. One runs at a time; it starts at login when the tray is on in Preferences, and
//! the window starts it when it isn't running.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::process::ExitCode;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rivet_capture::{Recorder, Source, Track, TrackState};
use rivet_xdg::tray::{self, Look, Row, Spec, Tray};
use serde_json::Value;

use crate::ipc::{self, Now, Status, TrackNow};
use crate::meeting::{self, Meeting, State};
use crate::settings::Settings;
use crate::trayicon::{self, Shown};

const BUS_NAME: &str = "io.github.ulinaaron.RivetRecap.Tray";
const APP: &str = "Rivet Recap";

const M_RECORD: i32 = 1;
const M_STOP: i32 = 2;
const M_OPEN: i32 = 3;
const M_QUIT: i32 = 4;
const M_NOW: i32 = 5;

enum Msg {
    /// A request from the window, and where its answer goes.
    Ask(Value, Sender<Status>),
    Record,
    Stop,
    Open,
    Quit,
    /// A button on the "record this meeting?" notification: the action, the app, a title.
    Heard(String, String, String),
}

struct Recording {
    rec: Recorder,
    meeting: Meeting,
}

/// The two tracks: you, and the call.
fn tracks(s: &Settings) -> [Track; 2] {
    let dev = |d: &str| (!d.is_empty()).then(|| d.to_string());
    [Track { name: "you".into(), source: Source::Microphone, device: dev(&s.microphone) }, Track { name: "others".into(), source: Source::Output, device: dev(&s.output) }]
}

fn label(name: &str) -> &'static str {
    if name == "you" { "You" } else { "Others" }
}

/// A track's trouble in words a person can act on.
fn problem_words(name: &str, why: &str) -> String {
    if name == "you" {
        if why.contains("no target node") { "No microphone found. Recording the call's sound only.".into() } else { format!("The microphone couldn't be recorded: {why}") }
    } else if why.contains("no target node") {
        "No sound output found, so the call's sound isn't recorded.".into()
    } else {
        format!("The call's sound couldn't be recorded: {why}")
    }
}

fn status_of(r: &Option<Recording>, problem: &Option<String>, last: &Option<std::path::PathBuf>) -> Status {
    let recording = r.as_ref().map(|r| Now {
        dir: r.meeting.dir.clone(),
        title: r.meeting.title.clone(),
        started: r.meeting.started,
        seconds: r.rec.seconds(),
        tracks: r
            .rec
            .tracks()
            .into_iter()
            .map(|(t, _, state, level)| TrackNow {
                label: label(&t.name).into(),
                problem: match &state {
                    TrackState::Failed(why) => problem_words(&t.name, why),
                    _ => String::new(),
                },
                live: state == TrackState::Recording,
                peak: level.peak,
                rms: level.rms,
            })
            .collect(),
    });
    Status { recording, problem: problem.clone(), last: last.clone() }
}

/// The default title: "Meeting at 14:00".
pub fn default_title(now: chrono::DateTime<chrono::Local>) -> String {
    format!("Meeting at {}", now.format("%H:%M"))
}

/// What the tray shows: its menu, and the icon for recording, transcribing (the meeting's title)
/// or neither.
fn look(r: &Option<Recording>, transcribing: Option<String>, icons: &mut Icons) -> Look {
    match r {
        Some(r) => {
            let mins = r.rec.elapsed().as_secs() / 60;
            let when = if mins == 1 { "1 minute".to_string() } else { format!("{mins} minutes") };
            Look {
                tooltip: format!("Recording {}, {when}", r.meeting.title),
                attention: true,
                rows: vec![Row::item(M_NOW, format!("Recording {}", r.meeting.title)), Row::item(M_STOP, "Stop Recording"), Row::item(M_OPEN, "Open Rivet Recap"), Row::Separator, Row::item(M_QUIT, "Quit")],
                icon: Some(icons.get(Shown::Recording)),
            }
        }
        None => {
            let (tooltip, shown) = match transcribing {
                Some(t) => (format!("Transcribing {t}"), Shown::Transcribing),
                None => ("Not recording".to_string(), Shown::Idle),
            };
            Look { tooltip, attention: false, rows: vec![Row::item(M_RECORD, "Record"), Row::item(M_OPEN, "Open Rivet Recap"), Row::Separator, Row::item(M_QUIT, "Quit")], icon: Some(icons.get(shown)) }
        }
    }
}

/// The title of the meeting last stopped while its transcript is being made.
fn transcribing(last: &Option<std::path::PathBuf>) -> Option<String> {
    let dir = last.as_ref()?;
    let m = Meeting::load(dir)?;
    let phase = meeting::transcript_phase(dir);
    matches!(meeting::Phase::of(m.state, phase.as_ref().map(|(p, n)| (p.as_str(), *n))), meeting::Phase::Transcribing(_)).then_some(m.title)
}

/// The tray's pictures for the panel as it is now, drawn again when the panel turns light or dark
/// or the desktop's style changes.
struct Icons {
    dark: bool,
    style: rivet_look::style::Style,
    checked: Instant,
    made: Vec<(Shown, tray::Pixmaps)>,
}

impl Icons {
    fn new() -> Icons {
        Icons { dark: trayicon::panel_dark(), style: rivet_look::style::desktop(), checked: Instant::now(), made: Vec::new() }
    }

    fn get(&mut self, shown: Shown) -> tray::Pixmaps {
        if self.checked.elapsed() >= Duration::from_secs(10) {
            self.checked = Instant::now();
            let (dark, style) = (trayicon::panel_dark(), rivet_look::style::desktop());
            if (dark, style) != (self.dark, self.style) {
                (self.dark, self.style) = (dark, style);
                self.made.clear();
            }
        }
        if let Some((_, p)) = self.made.iter().find(|(s, _)| *s == shown) {
            return p.clone();
        }
        let p = trayicon::pixmaps(shown, self.dark);
        self.made.push((shown, p.clone()));
        p
    }
}

pub fn run() -> ExitCode {
    let sock = ipc::socket_path();
    if ipc::running() {
        println!("Rivet Recap is already running.");
        return ExitCode::SUCCESS;
    }
    let _ = std::fs::remove_file(&sock);
    if let Some(d) = sock.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let listener = match UnixListener::bind(&sock) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("rivet-recap: couldn't listen on {} ({e})", sock.display());
            return ExitCode::FAILURE;
        }
    };
    let n = meeting::recover(&meeting::root(), None);
    if n > 0 {
        eprintln!("rivet-recap: kept {n} meeting(s) that stopped early");
    }
    let (tx, rx) = channel::<Msg>();
    let shared: Arc<Mutex<Status>> = Arc::default();
    {
        let (tx, shared) = (tx.clone(), shared.clone());
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (tx, shared) = (tx.clone(), shared.clone());
                std::thread::spawn(move || serve(stream, tx, shared));
            }
        });
    }
    let clicks = Mutex::new(tx.clone());
    let mut icons = Icons::new();
    let spec = Spec { bus_name: BUS_NAME, id: "rivet-recap", title: APP, category: "ApplicationStatus", icon: icons.get(Shown::Idle), attention_icon: icons.get(Shown::Recording) };
    let tray = Tray::start(spec, look(&None, None, &mut icons), move |e| {
        let m = match e {
            tray::Event::Activate | tray::Event::Clicked(M_OPEN | M_NOW) => Msg::Open,
            tray::Event::Clicked(M_RECORD) => Msg::Record,
            tray::Event::Clicked(M_STOP) => Msg::Stop,
            tray::Event::Clicked(M_QUIT) => Msg::Quit,
            _ => return,
        };
        if let Ok(t) = clicks.lock() {
            let _ = t.send(m);
        }
    });
    let tray = match tray {
        Ok(t) => Some(t),
        Err(tray::StartError::AlreadyRunning) => {
            println!("Rivet Recap is already running.");
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("rivet-recap: no tray icon ({e}); the window still records");
            None
        }
    };

    let mut rec: Option<Recording> = None;
    let mut problem: Option<String> = None;
    let mut last: Option<std::path::PathBuf> = None;
    let mut looked = Instant::now();
    let jobs = crate::transcribe::start();
    let mut ticked = Instant::now();
    let mut polled = Instant::now();
    let mut ears = Ears::default();
    let offer_tx = tx.clone();
    loop {
        let msg = rx.recv_timeout(Duration::from_millis(100)).ok();
        let heard = msg.is_some();
        let mut quit = false;
        match msg {
            Some(Msg::Ask(req, back)) => {
                match req["do"].as_str() {
                    Some("record") => {
                        let title = req["title"].as_str().unwrap_or_default().to_string();
                        start(&mut rec, &mut problem, &title);
                    }
                    Some("stop") => last = stopped(&mut rec, &jobs).or(last),
                    Some("transcribe") => {
                        if let Some(dir) = req["dir"].as_str() {
                            crate::transcribe::finish(&jobs, std::path::Path::new(dir));
                        }
                    }
                    Some("title") => {
                        if let (Some(r), Some(t)) = (rec.as_mut(), req["title"].as_str()) {
                            let t = t.trim();
                            if !t.is_empty() {
                                r.meeting.title = t.to_string();
                                let _ = r.meeting.save();
                            }
                        }
                    }
                    Some("quit") => quit = true,
                    _ => {}
                }
                let _ = back.send(status_of(&rec, &problem, &last));
            }
            Some(Msg::Record) => {
                if Settings::load().notice_seen {
                    start(&mut rec, &mut problem, "");
                } else {
                    open_window(&["--record"]);
                }
            }
            Some(Msg::Stop) => last = stopped(&mut rec, &jobs).or(last),
            Some(Msg::Open) => open_window(&[]),
            Some(Msg::Quit) => quit = true,
            Some(Msg::Heard(action, app, title)) => {
                ears.asking = false;
                match action.as_str() {
                    "record" => {
                        if rec.is_none() {
                            start(&mut rec, &mut problem, &title);
                        }
                    }
                    "never" => {
                        let mut s = Settings::load();
                        s.ignored = crate::people::ignore_add(&s.ignored, &app);
                        s.save();
                    }
                    _ => {}
                }
            }
            None => {}
        }
        if quit {
            stopped(&mut rec, &jobs);
            break;
        }
        if polled.elapsed() >= Duration::from_secs(2) {
            polled = Instant::now();
            notice(&mut rec, &jobs, &mut last, &offer_tx, &mut ears);
        }
        if let Some(r) = &rec
            && ticked.elapsed() >= Duration::from_secs(5)
        {
            ticked = Instant::now();
            crate::transcribe::tick(&jobs, &r.meeting.dir);
        }
        if let Ok(mut s) = shared.lock() {
            *s = status_of(&rec, &problem, &last);
        }
        if let Some(t) = &tray
            && (heard || looked.elapsed() >= Duration::from_secs(5))
        {
            looked = Instant::now();
            t.show(look(&rec, if rec.is_none() { transcribing(&last) } else { None }, &mut icons));
        }
    }
    drop(tray);
    let _ = std::fs::remove_file(&sock);
    ExitCode::SUCCESS
}

fn start(rec: &mut Option<Recording>, problem: &mut Option<String>, title: &str) {
    if rec.is_some() {
        return;
    }
    let now = chrono::Local::now();
    let cal = crate::people::happening(now);
    let title = if title.trim().is_empty() { cal.as_ref().map(|(t, _)| t.clone()).filter(|t| !t.is_empty()).unwrap_or_else(|| default_title(now)) } else { title.trim().to_string() };
    let s = Settings::load();
    let m = match Meeting::new(&meeting::root(), &title, now) {
        Ok(mut m) => {
            if let Some((_, people)) = cal {
                m.people = crate::people::join_names(&people);
                let _ = m.save();
            }
            m
        }
        Err(e) => {
            *problem = Some(format!("Couldn't make a folder for the meeting: {e}"));
            return;
        }
    };
    match Recorder::start(&m.dir, APP, &tracks(&s)) {
        Ok(r) => {
            *problem = None;
            *rec = Some(Recording { rec: r, meeting: m });
        }
        Err(e) => {
            let _ = std::fs::remove_dir_all(&m.dir);
            *problem = Some(if rivet_capture::available() { format!("Couldn't start recording: {e}") } else { "Install PipeWire's tools (pipewire-utils on Fedora, pipewire on Arch) to record.".into() });
        }
    }
}

/// Streams Recap has seen, and the one a recording is watching.
#[derive(Default)]
struct Ears {
    held: Vec<(u32, Instant)>,
    asked: Vec<u32>,
    asking: bool,
    watched: Option<u32>,
    released: Option<Instant>,
}

/// Offer to record when an app holds the microphone, and stop after it lets go.
fn notice(rec: &mut Option<Recording>, jobs: &std::sync::mpsc::Sender<crate::transcribe::Work>, last: &mut Option<std::path::PathBuf>, tx: &Sender<Msg>, ears: &mut Ears) {
    let Ok(streams) = rivet_capture::streams() else { return };
    let ids: Vec<u32> = streams.iter().filter(|s| s.input).map(|s| s.id).collect();
    ears.held.retain(|(id, _)| ids.contains(id));
    for id in &ids {
        if !ears.held.iter().any(|(i, _)| i == id) {
            ears.held.push((*id, Instant::now()));
        }
    }
    let settings = Settings::load();
    if rec.is_none() && !ears.asking && settings.ask_on_microphone {
        let ignored = crate::people::ignored(&settings.ignored);
        if let Some(s) = crate::people::offer(&streams, &ignored, &ears.held, Duration::from_secs(5))
            && !ears.asked.contains(&s.id)
        {
            ears.asked.push(s.id);
            ears.asking = true;
            ears.watched = Some(s.id);
            let (app, title, tx) = (s.app.clone(), s.title.clone(), tx.clone());
            std::thread::spawn(move || {
                let summary = if title.is_empty() { "Record this meeting?".into() } else { format!("Record {title}?") };
                let body = format!("{app} is using the microphone. Recap records you and the call on this computer.");
                let chosen = rivet_xdg::notify::ask(APP, "rivet-recap", &summary, &body, &[("record", "Record"), ("not-now", "Not Now"), ("never", "Don't Ask")]).ok().flatten().unwrap_or_default();
                let _ = tx.send(Msg::Heard(chosen, app, title));
            });
        }
    }
    if rec.is_some()
        && settings.stop_when_released
        && let Some(id) = ears.watched
    {
        if ids.contains(&id) {
            ears.released = None;
        } else if let Some(since) = ears.released {
            if since.elapsed() >= Duration::from_secs(60) {
                *last = stopped(rec, jobs).or(last.take());
                ears.watched = None;
                ears.released = None;
            }
        } else {
            ears.released = Some(Instant::now());
        }
    }
}

/// Stop and keep the meeting. A meeting with no sound and no notes isn't kept.
fn stopped(rec: &mut Option<Recording>, jobs: &std::sync::mpsc::Sender<crate::transcribe::Work>) -> Option<std::path::PathBuf> {
    let dir = stop(rec)?;
    crate::transcribe::finish(jobs, &dir);
    Some(dir)
}

fn stop(rec: &mut Option<Recording>) -> Option<std::path::PathBuf> {
    let Recording { rec: r, mut meeting } = rec.take()?;
    let kept = r.stop();
    let notes = std::fs::read_to_string(meeting.notes_path()).unwrap_or_default();
    if kept.is_empty() && notes.trim().is_empty() {
        let _ = std::fs::remove_dir_all(&meeting.dir);
        return None;
    }
    meeting.state = State::Recorded;
    meeting.ended = Some(chrono::Local::now().timestamp());
    let _ = meeting.save();
    Some(meeting.dir)
}

/// The window, as a program of its own.
fn open_window(args: &[&str]) {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).args(args).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
    }
}

/// One client: a request and its answer, or a status ten times a second while it watches.
fn serve(stream: UnixStream, tx: Sender<Msg>, shared: Arc<Mutex<Status>>) {
    let mut out = match stream.try_clone() {
        Ok(s) => s,
        Err(_) => return,
    };
    let mut line = String::new();
    if BufReader::new(stream).read_line(&mut line).is_err() {
        return;
    }
    let Ok(req) = serde_json::from_str::<Value>(&line) else { return };
    if req["do"].as_str() == Some("watch") {
        loop {
            let st = shared.lock().map(|s| s.clone()).unwrap_or_default();
            if writeln!(out, "{}", st.to_json()).is_err() {
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    let (back, answer) = channel();
    if tx.send(Msg::Ask(req, back)).is_err() {
        return;
    }
    if let Ok(st) = answer.recv_timeout(Duration::from_secs(10)) {
        let _ = writeln!(out, "{}", st.to_json());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_menu_follows_the_recording() {
        let mut icons = Icons::new();
        let idle = look(&None, None, &mut icons);
        assert!(!idle.attention);
        assert_eq!(idle.rows[0], Row::item(M_RECORD, "Record"));
        assert_eq!(problem_words("you", "no target node available"), "No microphone found. Recording the call's sound only.");
        let busy = look(&None, Some("Weekly sync".into()), &mut icons);
        assert_eq!(busy.tooltip, "Transcribing Weekly sync");
        assert!(!busy.attention);
        assert!(idle.icon.is_some() && busy.icon.is_some() && idle.icon != busy.icon);
        assert_eq!(idle.icon.as_ref().map(|p| p.len()), Some(6));
    }
}
