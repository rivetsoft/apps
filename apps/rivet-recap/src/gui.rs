//! Rivet Recap's window. The sidebar lists the meetings kept, by day, with where each is
//! (recording, transcribing, done); **Record** at its top is the meeting being recorded, or where
//! one starts. A meeting's page shows its notes, the transcript and who spoke, and renames it in
//! place. The tray process does the recording (`daemon`); the window asks it to start
//! and stop and follows how it's doing, so the window can close mid-meeting.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use eframe::egui::{self, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::chooser::Chooser;
use rivet_look::fonts::ui_font;
use rivet_look::icons::IconTheme;
use rivet_look::keys::{self, Action, Scope};
use rivet_look::live::LiveLook;
use rivet_look::palette::mix;
use rivet_look::quick::{QuickEvent, QuickPanel, QuickRow, QuickText, fuzzy_score};
use rivet_look::theme::{Mode, r_button, r_lg, r_md, r_sm};
use rivet_look::toolbar::{self as tb, BUTTON, GROUP_GAP, SPACING};
use rivet_look::windows::{self, WinState};
use serde_json::json;

use crate::ipc::{self, Now, Status, TrackNow};
use crate::meeting::{self, Meeting, Phase};
use crate::settings::Settings;
use crate::transcribe::Saved;

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-recap", retro: include_str!("../data/rivet-recap.svg"), modern: include_str!("../data/rivet-recap-modern.svg") };

/// A transcript's phase and progress, by when the transcript last changed.
type Phases = (Option<SystemTime>, Option<(String, f32)>);

/// What the page shows: recording (or starting a recording), or a meeting kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    Now,
    Meeting(PathBuf),
}

/// The sentence the notice's Copy a Notice button copies, for the person to say or paste.
pub const NOTICE: &str = "I'm recording this call on my computer to take notes. Tell me if you'd rather I didn't.";

/// Something asked for from a menu, a row or a key, done once the frame's drawing is over.
#[derive(Clone, Debug, PartialEq)]
enum Act {
    Open(PathBuf),
    Rename(PathBuf),
    OpenNote(PathBuf),
    ShowInFiles(PathBuf),
    Delete(PathBuf),
    Record,
    Stop,
    Find,
    Prefs(crate::prefs::Page),
    Sidebar,
    MenuBar,
    Actions,
    Close,
    Quit,
}

pub struct RecapApp {
    pub(crate) look: LiveLook,
    shot: Option<rivet_kit::Shot>,
    pub(crate) s: Settings,
    place: Place,
    /// What the tray process says, kept fresh by a thread.
    status: Arc<Mutex<Status>>,
    /// The tray process answers.
    connected: Arc<AtomicBool>,
    /// A request on its way, and what to say if it fails.
    asking: Option<Receiver<Result<Status, String>>>,
    /// The title as typed: the next meeting's, or the one recording.
    title: String,
    title_for: Option<PathBuf>,
    /// The notes of the meeting shown, the folder they're for, and when they last changed.
    notes: String,
    notes_for: Option<PathBuf>,
    notes_changed: Option<Instant>,
    meetings: Vec<Meeting>,
    meetings_read: Option<Instant>,
    /// Each meeting's transcript phase, by when its transcript last changed.
    phases: HashMap<PathBuf, Phases>,
    /// The transcript of the meeting shown, by when it last changed.
    shown_transcript: Option<(PathBuf, Option<SystemTime>, Option<Saved>)>,
    /// A title being typed in place of the shown meeting's.
    renaming: Option<String>,
    rename_focus: bool,
    quick: Option<QuickPanel>,
    /// Quick Actions (Ctrl+Shift+P).
    actions: Option<QuickPanel>,
    /// Quit was asked for while a meeting records.
    confirm_quit: bool,
    /// Quitting: the tray process isn't started again.
    quitting: Arc<AtomicBool>,
    /// The recording notice, before the first recording.
    notice: bool,
    notice_win: WinState,
    confirm_delete: Option<PathBuf>,
    /// The lines along the bottom: what was done, and problems.
    lines: rivet_look::status::Lines,
    /// The window, for the time a line is said at.
    ctx: egui::Context,
    /// The menus on the panel's App Menu.
    appmenu: rivet_menu::AppMenu,
    /// What was chosen in the menus, done with the frame's other acts.
    menu_acts: Vec<Act>,
    pub(crate) icons: IconTheme,
    pub(crate) prefs_open: bool,
    pub(crate) prefs_page: crate::prefs::Page,
    pub(crate) prefs_win: WinState,
    pub(crate) app_icon: Option<egui::TextureHandle>,
    pub(crate) ps: crate::prefs::State,
    /// The folder picker, for choosing a vault.
    pub(crate) chooser: Chooser<()>,
    /// Show the notice and then record (`rivet-recap --record`, from the tray's Record).
    record_after_notice: bool,
    /// Checks: transcripts and phases drawn instead of read, and the day that is today.
    sample_transcript: Option<Saved>,
    sample_phases: HashMap<PathBuf, Phase>,
    today: Option<chrono::NaiveDate>,
    /// Rivet Notes is installed, looked for once.
    notes_app: bool,
    /// The naming step, after speakers are found.
    naming: bool,
    naming_win: WinState,
}

impl RecapApp {
    pub fn new(cc: &eframe::CreationContext, screenshot: Option<PathBuf>, record: bool) -> RecapApp {
        let shot = screenshot.map(rivet_kit::Shot::new);
        let live = shot.is_none();
        let mut s = if live { Settings::load() } else { Settings::default() };
        if !live {
            match std::env::var("RIVET_RECAP_THEME").as_deref() {
                Ok("light") => (s.theme, s.follow_desktop_colors) = (Mode::Light, false),
                Ok("dark") => (s.theme, s.follow_desktop_colors) = (Mode::Dark, false),
                _ => {}
            }
        }
        let mut app = RecapApp {
            look: LiveLook::new(),
            shot,
            s,
            place: Place::Now,
            status: Arc::default(),
            connected: Arc::new(AtomicBool::new(!live)),
            asking: None,
            title: String::new(),
            title_for: None,
            notes: String::new(),
            notes_for: None,
            notes_changed: None,
            meetings: Vec::new(),
            meetings_read: None,
            phases: HashMap::new(),
            shown_transcript: None,
            renaming: None,
            rename_focus: false,
            quick: None,
            actions: None,
            confirm_quit: false,
            quitting: Arc::default(),
            notice: false,
            notice_win: WinState::new(81, Vec2::new(460.0, 210.0)),
            confirm_delete: None,
            lines: rivet_look::status::Lines::new(),
            ctx: cc.egui_ctx.clone(),
            appmenu: match live {
                true => rivet_menu::AppMenu::start(),
                false if std::env::var("RIVET_APPMENU").as_deref() == Ok("1") => rivet_menu::AppMenu::shown_for_check(),
                false => rivet_menu::AppMenu::inert(),
            },
            menu_acts: Vec::new(),
            icons: IconTheme::new("hicolor"),
            prefs_open: false,
            prefs_page: Default::default(),
            prefs_win: WinState::new(83, Vec2::new(720.0, 520.0)),
            app_icon: None,
            ps: if live { Default::default() } else { crate::prefs::State::sample() },
            chooser: Chooser::default(),
            record_after_notice: false,
            sample_transcript: None,
            sample_phases: HashMap::new(),
            today: None,
            notes_app: if live { crate::note::notes_program().is_some() } else { true },
            naming: false,
            naming_win: WinState::new(84, Vec2::new(520.0, 460.0)),
        };
        if live {
            if app.s.tray && !crate::settings::autostart_path().exists() {
                let _ = crate::settings::set_autostart(true);
            }
            app.follow(cc.egui_ctx.clone());
            if record {
                app.record();
            }
        } else {
            app.scene();
        }
        app
    }

    fn say(&mut self, text: impl Into<String>, trouble: bool) {
        let line = if trouble { rivet_look::status::Line::problem(text, "", "") } else { rivet_look::status::Line::done(text) };
        self.lines.say(&self.ctx, line);
    }

    fn live(&self) -> bool {
        self.shot.is_none()
    }

    /// Start the tray process if it isn't running, and follow its status on a thread.
    fn follow(&self, ctx: egui::Context) {
        let (status, connected, quitting) = (self.status.clone(), self.connected.clone(), self.quitting.clone());
        std::thread::spawn(move || {
            let mut started = false;
            loop {
                if quitting.load(Ordering::Relaxed) {
                    return;
                }
                if !ipc::running() && !started {
                    started = true;
                    if let Ok(exe) = std::env::current_exe() {
                        let _ = rivet_xdg::launch::spawn(&exe, &["--tray".into()]);
                    }
                    for _ in 0..30 {
                        if ipc::running() {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(100));
                    }
                }
                let _ = ipc::watch(|st| {
                    connected.store(true, Ordering::Relaxed);
                    let changed = status.lock().map(|mut s| std::mem::replace(&mut *s, st.clone()) != st).unwrap_or(false);
                    if changed {
                        ctx.request_repaint();
                    }
                    true
                });
                connected.store(false, Ordering::Relaxed);
                ctx.request_repaint();
                std::thread::sleep(Duration::from_secs(1));
            }
        });
    }

    /// Checks show made-up meetings, on 7 December 2026. RIVET_RECAP_SCENE picks a state:
    /// `recording` (the default: a meeting recording, with notes), `nomic` (recording with no
    /// microphone), `idle` (nothing recording), `meeting` (a meeting kept, with its transcript and
    /// speakers), `long` (a meeting with a long transcript), `transcribing` (one being transcribed), `rename` (renaming one in place), `quick`
    /// (finding one), `empty` (no meetings yet), `novault` (a note that waits for a vault),
    /// `notice` (the recording notice), `delete` (deleting a meeting), `transcript` (live lines
    /// beside the notes), `naming` or `prefs` (Preferences; RIVET_RECAP_PREFS picks the page,
    /// RIVET_RECAP_SERVICE the transcription service, and RIVET_RECAP_VAULTS=none leaves Notes
    /// with no vaults).
    fn scene(&mut self) {
        self.meetings = meeting::sample();
        self.meetings_read = Some(Instant::now());
        self.today = chrono::NaiveDate::from_ymd_opt(2026, 12, 7);
        self.meetings[0].note = "/home/you/Notes/Meetings/2026-12-07 Weekly sync.md".into();
        self.sample_phases.insert(self.meetings[1].dir.clone(), Phase::Transcribing(0.6));
        let started = meeting::sample()[0].started;
        let track = |label: &str, peak: f32, rms: f32| TrackNow { label: label.into(), problem: String::new(), live: true, peak, rms };
        let recording = Now { dir: PathBuf::from("/home/you/.local/share/rivet-recap/meetings/2026-12-07-1600-planning"), title: "Planning".into(), started: started + 2 * 3600, seconds: 724.0, tracks: vec![track("You", 0.42, 0.11), track("Others", 0.71, 0.24)] };
        self.notes = "Beta on Friday? Depends on legal.\n\n- Sam sends the pricing draft to legal today\n- Kit: keep the old export for one more release\n- Book a room for the demo\n\nAsk about the migration owner next week.".into();
        let scene = std::env::var("RIVET_RECAP_SCENE").unwrap_or_default();
        let mut st = Status { recording: Some(recording), problem: None, last: None };
        let mut named = crate::transcribe::sample();
        named.phase = "final".into();
        named.progress = 1.0;
        for (l, who) in named.others.iter_mut().zip(["Sam Ortiz", "Kit Lee"]) {
            l.speaker = who.into();
        }
        let first = self.meetings[0].dir.clone();
        match scene.as_str() {
            "idle" => {
                st.recording = None;
                st.last = Some(first);
                self.title = String::new();
            }
            "nomic" => {
                if let Some(n) = st.recording.as_mut() {
                    n.tracks[0] = TrackNow { label: "You".into(), problem: "No microphone found. Recording the call's sound only.".into(), live: false, peak: 0.0, rms: 0.0 };
                }
            }
            "meeting" | "meetings" | "rename" | "quick" | "novault" | "long" => {
                st.recording = None;
                self.place = Place::Meeting(first);
                self.sample_transcript = Some(if scene == "long" { crate::transcribe::long_sample() } else { named });
                match scene.as_str() {
                    "rename" => {
                        self.renaming = Some("Weekly sync: beta plan".into());
                        self.rename_focus = true;
                    }
                    "quick" => self.quick = Some(QuickPanel { query: "s".into(), sel: 0, focus: true }),
                    "novault" => {
                        self.meetings[0].note.clear();
                        self.meetings[0].note_problem = crate::note::NO_VAULT.into();
                    }
                    _ => {}
                }
            }
            "transcribing" => {
                st.recording = None;
                self.place = Place::Meeting(self.meetings[1].dir.clone());
                let mut t = crate::transcribe::sample();
                t.progress = 0.6;
                self.sample_transcript = Some(t);
            }
            "empty" => {
                st.recording = None;
                self.meetings.clear();
            }
            "notice" => {
                st.recording = None;
                self.notice = true;
            }
            "delete" => {
                st.recording = None;
                self.place = Place::Meeting(self.meetings[2].dir.clone());
                self.sample_transcript = Some(named);
                self.confirm_delete = Some(self.meetings[2].dir.clone());
            }
            "prefs" => {
                st.recording = None;
                self.prefs_open = true;
                self.prefs_page = crate::prefs::Page::from_name(&std::env::var("RIVET_RECAP_PREFS").unwrap_or_default());
                if let Ok(id) = std::env::var("RIVET_RECAP_SERVICE") {
                    self.s.transcriber = id;
                }
            }
            "transcript" => {
                self.sample_transcript = Some(crate::transcribe::sample());
            }
            "naming" => {
                st.recording = None;
                self.naming = true;
            }
            _ => {}
        }
        if let Some(n) = &st.recording {
            self.title = n.title.clone();
            self.title_for = Some(n.dir.clone());
            self.meetings.insert(0, Meeting { dir: n.dir.clone(), title: n.title.clone(), started: n.started, ended: None, state: meeting::State::Recording, note: String::new(), note_problem: String::new(), people: String::new() });
        }
        self.notes_for = match &self.place {
            Place::Now => st.recording.as_ref().map(|n| n.dir.clone()),
            Place::Meeting(d) => Some(d.clone()),
        };
        if let Ok(mut s) = self.status.lock() {
            *s = st;
        }
    }

    fn status(&self) -> Status {
        self.status.lock().map(|s| s.clone()).unwrap_or_default()
    }

    fn ask(&mut self, req: serde_json::Value, ctx: &egui::Context) {
        if !self.live() || self.asking.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(ipc::ask(req));
            ctx.request_repaint();
        });
        self.asking = Some(rx);
    }

    /// Record, after the notice the first time.
    fn record(&mut self) {
        if !self.s.notice_seen {
            self.notice = true;
        }
        self.record_after_notice = true;
        self.place = Place::Now;
    }

    fn take_answer(&mut self) {
        let Some(rx) = &self.asking else { return };
        if let Ok(r) = rx.try_recv() {
            self.asking = None;
            match r {
                Ok(st) => {
                    if let Some(p) = &st.problem {
                        self.say(p.clone(), true);
                    }
                    if let Ok(mut s) = self.status.lock() {
                        *s = st;
                    }
                    self.meetings_read = None;
                }
                Err(e) => self.say(format!("Couldn't reach Recap's recorder: {e}. Open Rivet Recap again to start it."), true),
            }
        }
    }

    /// The folder whose notes the page shows: the meeting open, or the one recording.
    fn notes_dir(&self, st: &Status) -> Option<PathBuf> {
        match &self.place {
            Place::Now => st.recording.as_ref().map(|n| n.dir.clone()),
            Place::Meeting(d) => Some(d.clone()),
        }
    }

    /// Keep the notes with the meeting shown: read them when it changes, and write them a second
    /// after typing stops.
    fn keep_notes(&mut self, st: &Status) {
        let dir = self.notes_dir(st);
        if dir != self.notes_for && self.live() {
            self.save_notes();
            self.notes = dir.as_ref().and_then(|d| std::fs::read_to_string(d.join("notes.md")).ok()).unwrap_or_default();
            self.notes_for = dir;
        }
        let now = st.recording.as_ref().map(|n| n.dir.clone());
        if now != self.title_for {
            self.title = st.recording.as_ref().map(|n| n.title.clone()).unwrap_or_default();
            self.title_for = now;
        }
        if self.notes_changed.is_some_and(|t| t.elapsed() >= Duration::from_secs(1)) {
            self.save_notes();
        }
    }

    fn save_notes(&mut self) {
        if self.notes_changed.take().is_none() || !self.live() {
            return;
        }
        if let Some(d) = &self.notes_for
            && let Err(e) = std::fs::write(d.join("notes.md"), &self.notes)
        {
            self.say(format!("Couldn't save your notes: {e}"), true);
        }
    }

    fn read_meetings(&mut self) {
        if !self.live() || self.meetings_read.is_some_and(|t| t.elapsed() < Duration::from_secs(3)) {
            return;
        }
        self.meetings_read = Some(Instant::now());
        self.meetings = meeting::list(&meeting::root());
        if let Place::Meeting(d) = &self.place
            && !self.meetings.iter().any(|m| &m.dir == d)
        {
            self.place = Place::Now;
        }
    }

    /// Where a meeting is: recording, transcribing, waiting for names, or done.
    fn phase(&mut self, m: &Meeting, recording: Option<&Path>) -> Phase {
        if recording == Some(m.dir.as_path()) {
            return Phase::Recording;
        }
        if !self.live() {
            return self.sample_phases.get(&m.dir).copied().unwrap_or(Phase::of(m.state, None));
        }
        let stamp = std::fs::metadata(Saved::path(&m.dir)).and_then(|md| md.modified()).ok();
        let fresh = self.phases.get(&m.dir).is_some_and(|(s, _)| *s == stamp);
        if !fresh {
            self.phases.insert(m.dir.clone(), (stamp, meeting::transcript_phase(&m.dir)));
        }
        let t = self.phases.get(&m.dir).and_then(|(_, t)| t.as_ref()).map(|(p, n)| (p.as_str(), *n));
        Phase::of(m.state, t)
    }

    /// A meeting's transcript, read again when it changes.
    fn transcript_of(&mut self, dir: &Path) -> Option<Saved> {
        if let Some(s) = &self.sample_transcript {
            return Some(s.clone());
        }
        let stamp = std::fs::metadata(Saved::path(dir)).and_then(|md| md.modified()).ok();
        let fresh = self.shown_transcript.as_ref().is_some_and(|(d, s, _)| d == dir && *s == stamp);
        if !fresh {
            self.shown_transcript = Some((dir.to_path_buf(), stamp, Saved::load(dir)));
        }
        self.shown_transcript.as_ref().and_then(|(_, _, t)| t.clone())
    }

    fn today(&self) -> chrono::NaiveDate {
        self.today.unwrap_or_else(|| chrono::Local::now().date_naive())
    }

    /// One of Rivet's own symbolic icons when it has one by these names, else the icon theme's.
    fn symbol(&mut self, ctx: &egui::Context, names: &[&str]) -> Option<egui::TextureHandle> {
        let px = (16.0 * ctx.pixels_per_point()).round() as u32 * 2;
        names.iter().find_map(|n| self.icons.symbolic(ctx, n, px)).or_else(|| self.icons.texture(ctx, names, px))
    }

    fn do_act(&mut self, act: Act, ctx: &egui::Context) {
        match act {
            Act::Open(d) => {
                self.renaming = None;
                let recording = self.status().recording.map(|n| n.dir);
                self.place = if recording.as_ref() == Some(&d) { Place::Now } else { Place::Meeting(d) };
            }
            Act::Rename(d) => {
                let title = self.meetings.iter().find(|m| m.dir == d).map(|m| m.title.clone()).unwrap_or_default();
                self.place = Place::Meeting(d);
                self.renaming = Some(title);
                self.rename_focus = true;
            }
            Act::OpenNote(note) => {
                if self.live()
                    && let Err(e) = crate::note::open_in_notes(&note, &self.s)
                {
                    self.say(format!("Couldn't open the note: {e}"), true);
                }
            }
            Act::ShowInFiles(d) => {
                if self.live()
                    && let Err(e) = rivet_xdg::launch::show_folder(&d)
                {
                    self.say(format!("Couldn't open the folder: {e}"), true);
                }
            }
            Act::Delete(d) => self.confirm_delete = Some(d),
            Act::Record => self.record(),
            Act::Stop => {
                self.save_notes();
                self.ask(json!({"do": "stop"}), ctx);
            }
            Act::Find => {
                self.actions = None;
                self.quick = Some(QuickPanel::new());
            }
            Act::Prefs(page) => {
                self.prefs_page = page;
                self.prefs_open = true;
            }
            Act::Sidebar => {
                self.s.show_sidebar = !self.s.show_sidebar;
                self.s.save();
            }
            Act::MenuBar => {
                self.s.show_menubar = !self.s.show_menubar;
                self.s.save();
            }
            Act::Actions => {
                self.quick = None;
                self.actions = Some(QuickPanel::new());
            }
            Act::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Act::Quit if self.status().recording.is_some() => self.confirm_quit = true,
            Act::Quit => self.quit(ctx),
        }
    }

    /// Quit the tray process too, stopping a recording and keeping it, then close the window.
    fn quit(&mut self, ctx: &egui::Context) {
        self.save_notes();
        if self.live() {
            self.quitting.store(true, Ordering::Relaxed);
            if ipc::running() {
                let _ = ipc::ask(json!({"do": "quit"}));
            }
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// The meeting shown, when the page is one.
    fn shown_meeting(&self) -> Option<&Meeting> {
        match &self.place {
            Place::Meeting(d) => self.meetings.iter().find(|x| &x.dir == d),
            Place::Now => None,
        }
    }

    /// What an action does now, from a key, a menu or Quick Actions; None when it can't now.
    fn act_of(&mut self, id: &str) -> Option<Act> {
        let recording = self.status().recording.is_some();
        let idle = self.asking.is_none();
        let shown = self.shown_meeting().cloned();
        Some(match id {
            "record" if !recording && idle => Act::Record,
            "stop_recording" if recording && idle => Act::Stop,
            "quick_open" if !self.prefs_open => Act::Find,
            "rename" => Act::Rename(shown?.dir),
            "open_in_notes" if self.notes_app => Act::OpenNote(PathBuf::from(shown.filter(|m| !m.note.is_empty())?.note)),
            "show_in_files" => Act::ShowInFiles(shown?.dir),
            "delete_meeting" => Act::Delete(shown?.dir),
            "sidebar" => Act::Sidebar,
            "menu_bar" => Act::MenuBar,
            "quick_actions" => Act::Actions,
            "preferences" if self.prefs_open => {
                self.prefs_open = false;
                return None;
            }
            "preferences" => Act::Prefs(crate::prefs::Page::Recording),
            "keyboard_shortcuts" => Act::Prefs(crate::prefs::Page::Keyboard),
            "about" => Act::Prefs(crate::prefs::Page::About),
            "close_window" => Act::Close,
            "quit" => Act::Quit,
            _ => return None,
        })
    }

    /// Give a meeting the title typed. The one recording is renamed by the recorder, which holds it.
    fn commit_rename(&mut self, dir: &Path, title: &str, ctx: &egui::Context) {
        let t = title.split_whitespace().collect::<Vec<_>>().join(" ");
        if t.is_empty() {
            return;
        }
        let recording = self.status().recording.map(|n| n.dir);
        if recording.as_deref() == Some(dir) {
            self.ask(json!({"do": "title", "title": t}), ctx);
            self.title = t.clone();
        } else if self.live() {
            match Meeting::load(dir) {
                Some(mut m) => {
                    if let Err(e) = m.rename(&t) {
                        self.say(e, true);
                        return;
                    }
                }
                None => {
                    self.say("Couldn't rename the meeting: it's gone from its folder.", true);
                    return;
                }
            }
        }
        if let Some(m) = self.meetings.iter_mut().find(|m| m.dir == dir) {
            m.title = t;
        }
    }

    /// The keys, through the keymap: those with Ctrl or an F key anywhere, none while a dialog
    /// asks something.
    fn keys(&mut self, ctx: &egui::Context) -> Vec<Act> {
        if self.notice || self.confirm_delete.is_some() || self.naming || self.confirm_quit {
            return Vec::new();
        }
        let typing = ctx.memory(|m| m.focused().is_some());
        let hits = self.s.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => !typing,
            Scope::Text => false,
        });
        hits.into_iter().filter_map(|id| self.act_of(id)).collect()
    }

    /// Quick Actions: every action, with its keys now.
    fn actions_panel(&mut self, ctx: &egui::Context) -> Option<Act> {
        let mut panel = self.actions.take()?;
        let recording = self.status().recording.is_some();
        let leave_out = ["quick_actions", if recording { "record" } else { "stop_recording" }];
        let (sidebar, bar) = (self.s.show_sidebar, self.s.show_menubar);
        let state = |a: &Action| match a.id {
            "sidebar" => Some(sidebar),
            "menu_bar" => Some(bar),
            _ => None,
        };
        match keys::quick_actions(ctx, &mut panel, &self.s.keys, &leave_out, state) {
            Some(keys::Quick::Run(id)) => self.act_of(id),
            Some(keys::Quick::Close) => None,
            None => {
                self.actions = Some(panel);
                None
            }
        }
    }

    /// The toolbar, as in Rivet Calendar: the sidebar's switch at the left; Record (or the
    /// recording's clock and Stop) and the menu at the right.
    fn toolbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, st: &Status) -> Option<Act> {
        let mut act = None;
        let side = self.symbol(ctx, &["sidebar-show-symbolic"]);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = SPACING;
            let on = self.s.show_sidebar;
            let tip = tip(if on { "Hide the sidebar" } else { "Show the sidebar" }, &self.s.keys, &crate::keys::SIDEBAR);
            if tb::icon_button(ui, side.as_ref(), "◧", &tip, true, false, true, BUTTON).clicked() {
                self.s.show_sidebar = !on;
                self.s.save();
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = SPACING;
                if self.appmenu.placement(self.s.show_menubar) == rivet_menu::Placement::Hamburger {
                    rivet_menu::hamburger(ui, "Menu", |m| self.menus(m));
                    ui.add_space(GROUP_GAP - SPACING);
                }
                let busy = self.asking.is_some();
                match &st.recording {
                    Some(n) => {
                        if ui.add_enabled(!busy, egui::Button::new("Stop").min_size(Vec2::new(64.0, BUTTON.y))).on_hover_text("Stop recording and keep the meeting").clicked() {
                            act = Some(Act::Stop);
                        }
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new(meeting::clock(n.seconds as i64)).font(FontId::monospace(13.5)).color(ui.visuals().strong_text_color()));
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 5.0, rivet_look::theme::status(ui.ctx()).danger);
                    }
                    None if self.place != Place::Now && record_button(ui, "Record", Vec2::new(0.0, BUTTON.y), !busy).on_hover_text("Record a meeting").clicked() => act = Some(Act::Record),
                    None => {}
                }
            });
        });
        act
    }

    /// The menus, written once: the hamburger, the menu bar and the panel's App Menu draw them.
    /// What's chosen is done with the frame's other acts.
    fn menus(&mut self, m: &mut rivet_menu::Menus) {
        use crate::keys as k;
        let st = self.status();
        let idle = self.asking.is_none();
        let map = &self.s.keys;
        let mut ids: Vec<&'static str> = Vec::new();
        let mut run = |on: bool, a: &Action| {
            if on {
                ids.push(a.id);
            }
        };
        let shown = self.shown_meeting().cloned();
        m.menu("Meeting", |m| {
            if st.recording.is_some() {
                run(m.action(map, &k::STOP, idle), &k::STOP);
            } else {
                run(m.action(map, &k::RECORD, idle), &k::RECORD);
            }
            run(m.action(map, &k::FIND, !self.meetings.is_empty()), &k::FIND);
            m.separator();
            let on = shown.is_some();
            run(m.action(map, &k::RENAME, on), &k::RENAME);
            if self.notes_app && shown.as_ref().is_some_and(|x| !x.note.is_empty()) {
                run(m.action(map, &k::OPEN_IN_NOTES, true), &k::OPEN_IN_NOTES);
            }
            run(m.action(map, &k::SHOW_IN_FILES, on), &k::SHOW_IN_FILES);
            run(m.action(map, &k::DELETE, on), &k::DELETE);
            m.separator();
            run(m.action(map, &k::PREFERENCES, true), &k::PREFERENCES);
            m.separator();
            run(m.action(map, &k::CLOSE_WINDOW, true), &k::CLOSE_WINDOW);
            run(m.action(map, &k::QUIT, true), &k::QUIT);
        });
        m.menu("View", |m| {
            run(m.action_check(map, &k::SIDEBAR, self.s.show_sidebar), &k::SIDEBAR);
            run(m.action_check(map, &k::MENU_BAR, self.s.show_menubar), &k::MENU_BAR);
            m.separator();
            run(m.action(map, &k::QUICK_ACTIONS, true), &k::QUICK_ACTIONS);
        });
        m.menu("Help", |m| {
            run(m.action(map, &k::KEYBOARD_SHORTCUTS, true), &k::KEYBOARD_SHORTCUTS);
            run(m.action(map, &k::ABOUT, true), &k::ABOUT);
        });
        for id in ids {
            let act = match id {
                "preferences" => Some(Act::Prefs(crate::prefs::Page::Recording)),
                id => self.act_of(id),
            };
            self.menu_acts.extend(act);
        }
    }

    /// The sidebar: Record at the top, then the meetings by day.
    fn sidebar(&mut self, ui: &mut egui::Ui, st: &Status, side: Color32) -> Option<Act> {
        let v = ui.visuals().clone();
        let mut act = None;
        let recording = st.recording.as_ref().map(|n| n.dir.clone());
        let red = rivet_look::theme::status(ui.ctx()).danger;
        // Record, or the meeting recording.
        let (title, sub) = match &st.recording {
            Some(n) => (n.title.clone(), format!("Recording · {}", meeting::clock(n.seconds as i64))),
            None => ("Record a Meeting".to_string(), String::new()),
        };
        let h = if sub.is_empty() { rivet_look::sidebar::ROW } else { rivet_look::list::TWO_LINE };
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());
        let resp = resp.role(Role::Button, title.as_str());
        let text = rivet_look::list::paint(ui.painter(), r, &v, side, self.place == Place::Now, resp.hovered(), None).text;
        let dot = Pos2::new(r.left() + 16.0, r.center().y);
        if st.recording.is_some() {
            ui.painter().circle_filled(dot, 5.0, red);
        } else {
            ui.painter().circle_stroke(dot, 6.0, Stroke::new(1.5, red));
            ui.painter().circle_filled(dot, 3.0, red);
        }
        let w = r.width() - 40.0;
        self.two_lines(ui, r, 32.0, &title, &sub, text, w);
        if resp.clicked() {
            self.renaming = None;
            self.place = Place::Now;
        }
        ui.add_space(14.0);
        heading(ui, "Meetings");
        ui.add_space(4.0);
        if self.meetings.is_empty() {
            ui.add(egui::Label::new(egui::RichText::new("Meetings you record show up here.").font(ui_font(12.5)).color(v.weak_text_color())).wrap());
            return act;
        }
        let today = self.today();
        let now = chrono::Local::now().timestamp();
        let meetings = self.meetings.clone();
        egui::ScrollArea::vertical().id_salt("recap-meetings").auto_shrink([false, false]).show(ui, |ui| {
            let mut day = None;
            for m in &meetings {
                let d = m.started_local().date_naive();
                if day != Some(d) {
                    if day.is_some() {
                        ui.add_space(6.0);
                    }
                    day = Some(d);
                    ui.label(egui::RichText::new(meeting::day_heading(d, today)).font(ui_font(11.5)).color(v.weak_text_color()));
                    ui.add_space(2.0);
                }
                let phase = self.phase(m, recording.as_deref());
                let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), rivet_look::list::TWO_LINE), Sense::click());
                let resp = resp.role(Role::Button, m.title.as_str());
                let selected = self.place == Place::Meeting(m.dir.clone());
                let text = rivet_look::list::paint(ui.painter(), r, &v, side, selected, resp.hovered(), None).text;
                let length = match &st.recording {
                    Some(n) if n.dir == m.dir => n.seconds as i64,
                    _ => m.length(now),
                };
                let sub = format!("{} · {}", m.started_local().format("%H:%M"), meeting::length_words(length));
                let (label, color) = phase_face(ui.ctx(), phase, &v);
                let lg = ui.painter().layout_no_wrap(label.clone(), ui_font(11.5), if selected { text } else { color });
                ui.painter().galley(Pos2::new(r.right() - 10.0 - lg.size().x, r.top() + 25.0), lg.clone(), color);
                self.two_lines(ui, r, 10.0, &m.title, &sub, text, r.width() - 20.0);
                if resp.clicked() {
                    act = Some(Act::Open(m.dir.clone()));
                }
                let resp = resp.on_hover_text(format!("{} · {label}", m.title));
                rivet_menu::context(&resp, |menu| {
                    if menu.item("Open", "", true) {
                        act = Some(Act::Open(m.dir.clone()));
                    }
                    if menu.item("Rename", &self.s.keys.shown(&crate::keys::RENAME), true) {
                        act = Some(Act::Rename(m.dir.clone()));
                    }
                    if self.notes_app && !m.note.is_empty() && menu.item("Open in Rivet Notes", "", true) {
                        act = Some(Act::OpenNote(PathBuf::from(&m.note)));
                    }
                    if menu.item("Show in Files", "", true) {
                        act = Some(Act::ShowInFiles(m.dir.clone()));
                    }
                    menu.separator();
                    if menu.item("Delete Meeting…", "", phase != Phase::Recording) {
                        act = Some(Act::Delete(m.dir.clone()));
                    }
                });
                ui.add_space(2.0);
            }
        });
        act
    }

    /// A row's title, and the quieter line under it when there is one, cut short to `w`.
    #[allow(clippy::too_many_arguments)]
    fn two_lines(&self, ui: &egui::Ui, r: Rect, x: f32, title: &str, sub: &str, text: Color32, w: f32) {
        let v = ui.visuals();
        let weak = if text == v.strong_text_color() || text == v.text_color() { v.weak_text_color() } else { text.gamma_multiply(0.8) };
        let t = rivet_look::widgets::one_line(ui.painter(), title, ui_font(13.5), text, w);
        if sub.is_empty() {
            ui.painter().galley(Pos2::new(r.left() + x, r.center().y - t.size().y / 2.0), t, text);
            return;
        }
        ui.painter().galley(Pos2::new(r.left() + x, r.top() + 6.0), t, text);
        let s = rivet_look::widgets::one_line(ui.painter(), sub, ui_font(11.5), weak, w * 0.6);
        ui.painter().galley(Pos2::new(r.left() + x, r.top() + 25.0), s, weak);
    }

    fn page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, st: &Status) -> Option<Act> {
        match self.place.clone() {
            Place::Now => {
                if !self.connected.load(Ordering::Relaxed) {
                    rivet_look::empty::page(ui, None, "Starting Recap's recorder…", "", "");
                    return None;
                }
                match &st.recording {
                    Some(n) => self.recording_page(ui, ctx, n),
                    None => self.idle_page(ui, ctx, st),
                }
            }
            Place::Meeting(d) => match self.meetings.iter().find(|m| m.dir == d).cloned() {
                Some(m) => self.meeting_page(ui, ctx, &m, st),
                None => {
                    rivet_look::empty::page(ui, None, "This meeting is gone", "It was deleted or moved.", "");
                    None
                }
            },
        }
    }

    fn idle_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, st: &Status) -> Option<Act> {
        let v = ui.visuals().clone();
        let mut act = None;
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.22).max(16.0));
            ui.label(egui::RichText::new("Record a meeting").font(ui_font(18.0)).color(v.strong_text_color()));
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Recap records your microphone and the call's sound on this computer.").color(v.weak_text_color()));
            ui.add_space(18.0);
            let w = 340.0f32.min(ui.available_width());
            ui.add(egui::TextEdit::singleline(&mut self.title).hint_text("Meeting title").desired_width(w).font(ui_font(14.0)).margin(egui::Margin::symmetric(10, 7)));
            ui.add_space(10.0);
            let busy = self.asking.is_some();
            let enter = !busy && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.notice && !self.prefs_open && self.quick.is_none();
            if record_button(ui, "Record", Vec2::new(150.0, 36.0), !busy).clicked() || enter {
                act = Some(Act::Record);
            }
            if let Some(last) = st.last.as_ref().and_then(|d| self.meetings.iter().find(|m| &m.dir == d).cloned()) {
                ui.add_space(28.0);
                let now = chrono::Local::now().timestamp();
                ui.label(egui::RichText::new("Last meeting").font(ui_font(11.5)).color(v.weak_text_color()));
                let r = ui.add(egui::Label::new(egui::RichText::new(&last.title).font(ui_font(14.0)).color(v.hyperlink_color)).sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(format!("Open {}", last.title));
                if r.clicked() {
                    act = Some(Act::Open(last.dir.clone()));
                }
                ui.label(egui::RichText::new(format!("{} · {}", last.started_local().format("%H:%M"), meeting::length_words(last.length(now)))).font(ui_font(12.0)).color(v.weak_text_color()));
            }
        });
        let _ = ctx;
        act
    }

    fn recording_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, n: &Now) -> Option<Act> {
        let v = ui.visuals().clone();
        let red = rivet_look::theme::status(ctx).danger;
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 20.0).max(160.0);
            let r = ui.add(egui::TextEdit::singleline(&mut self.title).hint_text("Meeting title").desired_width(w).font(ui_font(22.0)).frame(egui::Frame::NONE)).on_hover_text("Rename");
            if (r.lost_focus() || r.ctx.input(|i| i.key_pressed(egui::Key::Enter)) && r.has_focus()) && self.title.trim() != n.title && !self.title.trim().is_empty() {
                let (dir, t) = (n.dir.clone(), self.title.clone());
                self.commit_rename(&dir, &t, ctx);
            }
        });
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 4.0, red);
            let started = chrono::DateTime::from_timestamp(n.started, 0).map(|t| t.with_timezone(&chrono::Local).format("%H:%M").to_string()).unwrap_or_default();
            ui.label(egui::RichText::new(format!("Recording · {} · started at {started}", meeting::clock(n.seconds as i64))).color(v.weak_text_color()));
        });
        ui.add_space(12.0);
        card(ui, "Sound", None, |ui| {
            for t in &n.tracks {
                meter(ui, t);
                ui.add_space(2.0);
            }
        });
        ui.add_space(12.0);
        let saved = self.transcript_of(&n.dir);
        self.notes_and_transcript(ui, saved.as_ref(), Phase::Recording);
        None
    }

    /// A meeting kept: its title (renamed in place), when and how long, its note, who spoke,
    /// the notes typed and the transcript.
    fn meeting_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, m: &Meeting, st: &Status) -> Option<Act> {
        let v = ui.visuals().clone();
        let mut act = None;
        let recording = st.recording.as_ref().map(|n| n.dir.clone());
        let phase = self.phase(m, recording.as_deref());
        let folder = self.symbol(ctx, &["folder-open-symbolic", "folder-symbolic", "document-open-symbolic"]);
        let trash = self.symbol(ctx, &["user-trash-symbolic"]);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = SPACING;
                if tb::icon_button(ui, trash.as_ref(), "🗑", "Delete Meeting", phase != Phase::Recording, false, true, BUTTON).clicked() {
                    act = Some(Act::Delete(m.dir.clone()));
                }
                if tb::icon_button(ui, folder.as_ref(), "📁", "Show in Files", true, false, true, BUTTON).clicked() {
                    act = Some(Act::ShowInFiles(m.dir.clone()));
                }
                if self.notes_app && !m.note.is_empty() && ui.add(egui::Button::new("Open in Rivet Notes").min_size(Vec2::new(0.0, BUTTON.y))).on_hover_text("Open the meeting's note").clicked() {
                    act = Some(Act::OpenNote(PathBuf::from(&m.note)));
                }
                ui.add_space(GROUP_GAP);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let w = ui.available_width();
                    if let Some(text) = self.renaming.as_mut() {
                        let r = ui.add(egui::TextEdit::singleline(text).font(ui_font(22.0)).desired_width(w).margin(egui::Margin::symmetric(6, 2)));
                        if std::mem::take(&mut self.rename_focus) {
                            r.request_focus();
                        }
                        let (enter, esc) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
                        if esc {
                            self.renaming = None;
                        } else if enter || r.lost_focus() {
                            let t = self.renaming.take().unwrap_or_default();
                            self.commit_rename(&m.dir, &t, ctx);
                        }
                    } else {
                        let g = rivet_look::widgets::one_line(ui.painter(), &m.title, ui_font(22.0), v.strong_text_color(), w);
                        let (r, resp) = ui.allocate_exact_size(Vec2::new(g.size().x.min(w), g.size().y + 4.0), Sense::click());
                        if resp.hovered() {
                            ui.painter().rect_filled(r.expand2(Vec2::new(6.0, 1.0)), r_sm(), mix(v.extreme_bg_color, v.text_color(), 0.06));
                        }
                        ui.painter().galley(Pos2::new(r.left(), r.top() + 2.0), g, v.strong_text_color());
                        let resp = resp.role(Role::Button, format!("Rename {}", m.title)).on_hover_cursor(egui::CursorIcon::Text).on_hover_text("Rename (F2)");
                        if resp.clicked() {
                            act = Some(Act::Rename(m.dir.clone()));
                        }
                    }
                });
            });
        });
        let now = chrono::Local::now().timestamp();
        let (label, color) = phase_face(ctx, phase, &v);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let mut when = format!("{}, {} · {}", meeting::day_heading(m.started_local().date_naive(), self.today()), m.started_local().format("%H:%M"), meeting::length_words(m.length(now)));
            if m.state == meeting::State::StoppedEarly {
                when.push_str(" · stopped early");
            }
            ui.label(egui::RichText::new(format!("{when} · ")).color(v.weak_text_color()));
            ui.label(egui::RichText::new(label).color(color));
        });
        if !m.note_problem.is_empty() {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&m.note_problem).color(rivet_look::theme::status(ctx).warning));
                if [crate::note::NO_VAULT, crate::note::VAULT_GONE].contains(&m.note_problem.as_str()) && ui.button("Choose a Vault…").clicked() {
                    act = Some(Act::Prefs(crate::prefs::Page::Notes));
                }
            });
        }
        let saved = self.transcript_of(&m.dir);
        let speakers = saved.as_ref().map(speakers).unwrap_or_default();
        if !speakers.is_empty() {
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                ui.label(egui::RichText::new("Speakers").font(ui_font(12.5)).color(v.weak_text_color()));
                ui.add_space(2.0);
                for (i, s) in speakers.iter().enumerate() {
                    chip(ui, s, i);
                }
            });
        }
        ui.add_space(14.0);
        self.notes_and_transcript(ui, saved.as_ref(), phase);
        act
    }

    /// The notes typed and the transcript, side by side when there's room.
    fn notes_and_transcript(&mut self, ui: &mut egui::Ui, saved: Option<&Saved>, phase: Phase) {
        let h = (ui.available_height() - 4.0).max(120.0);
        if ui.available_width() > 640.0 {
            side_by_side(ui, h, |ui| self.notes_box(ui, h), |ui| transcript_box(ui, h, saved, phase));
        } else {
            self.notes_box(ui, h * 0.5);
            ui.add_space(10.0);
            transcript_box(ui, h * 0.5 - 10.0, saved, phase);
        }
    }

    fn notes_box(&mut self, ui: &mut egui::Ui, h: f32) {
        let mut changed = false;
        card(ui, "Notes", Some(h), |ui| {
            egui::ScrollArea::vertical().id_salt("notes").auto_shrink([false, false]).show(ui, |ui| {
                let r = ui.add(egui::TextEdit::multiline(&mut self.notes).frame(egui::Frame::NONE).desired_width(f32::INFINITY).desired_rows(8).font(ui_font(14.0)).hint_text("Type notes as the meeting goes.")).role(Role::MultilineTextInput, "Notes");
                changed = r.changed();
            });
        });
        if changed {
            self.notes_changed = Some(Instant::now());
        }
    }

    /// Find a meeting by its title (Ctrl+P), or run Record or Preferences.
    fn quick_panel(&mut self, ctx: &egui::Context) -> Option<Act> {
        let mut quick = self.quick.take()?;
        let now = chrono::Local::now().timestamp();
        let today = self.today();
        let typed = quick.query.trim().to_string();
        let mut ranked: Vec<(i32, QuickRow, Act)> = Vec::new();
        for (i, m) in self.meetings.iter().enumerate() {
            let score = if typed.is_empty() { Some(-(i as i32)) } else { fuzzy_score(&m.title, &typed) };
            if let Some(s) = score {
                let sub = format!("{}, {} · {}", meeting::day_heading(m.started_local().date_naive(), today), m.started_local().format("%H:%M"), meeting::length_words(m.length(now)));
                ranked.push((s, QuickRow::Item { icon: None, name: m.title.clone(), sub }, Act::Open(m.dir.clone())));
            }
        }
        let recording = self.status().recording.is_some();
        let commands = [if recording { (crate::keys::STOP, Act::Stop) } else { (crate::keys::RECORD, Act::Record) }, (crate::keys::PREFERENCES, Act::Prefs(crate::prefs::Page::Recording))];
        for (action, a) in commands {
            if let Some(s) = if typed.is_empty() { Some(-1000) } else { fuzzy_score(action.label, &typed) } {
                ranked.push((s - 1, QuickRow::Command { group: "Recap".into(), label: action.label.into(), keys: self.s.keys.shown(&action), state: None }, a));
            }
        }
        ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
        let (rows, acts): (Vec<QuickRow>, Vec<Act>) = ranked.into_iter().map(|(_, r, a)| (r, a)).unzip();
        let find = self.symbol(ctx, &["edit-find-symbolic"]);
        let text = QuickText { hint: "Find a meeting…", empty: "No matching meetings", legend: "Up/Down choose   ·   Enter open   ·   Esc close", none: "" };
        match quick.show(ctx, "recap-quick", &rows, &text, find.as_ref()) {
            Some(QuickEvent::Pick(i)) => acts.get(i).cloned(),
            Some(QuickEvent::Close) => None,
            None => {
                self.quick = Some(quick);
                None
            }
        }
    }

    fn notice_window(&mut self, ctx: &egui::Context) {
        if !self.notice {
            return;
        }
        let chrome = windows::Chrome { title: "Before you record".into(), icon: None, close: None, flush: false };
        let mut record = false;
        let mut copy = false;
        let shown = windows::show(ctx, &mut self.notice_win, &chrome, ctx.content_rect().shrink(40.0), Vec2::new(420.0, 200.0), |ui| {
            ui.add(egui::Label::new("Tell the people on the call that you're recording, since some places require their consent.").wrap());
            ui.add_space(14.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new("Record").min_size(Vec2::new(90.0, 30.0))).clicked() {
                    record = true;
                }
                if ui.add(egui::Button::new("Copy a Notice").min_size(Vec2::new(110.0, 30.0))).on_hover_text(NOTICE).clicked() {
                    copy = true;
                }
            });
        });
        if copy {
            ctx.copy_text(NOTICE.into());
            self.say("Copied. Paste it in the meeting's chat, or say it.", false);
        }
        if record {
            self.notice = false;
            self.s.notice_seen = true;
            self.s.save();
            self.record_after_notice = true;
        } else if !shown.open {
            self.notice = false;
            self.record_after_notice = false;
        }
    }

    fn naming_window(&mut self, ctx: &egui::Context) {
        if !self.naming {
            return;
        }
        let chrome = windows::Chrome { title: "Who spoke?".into(), icon: None, close: None, flush: false };
        let last = self.status().last.clone();
        let mut recognize = self.s.voices;
        let mut done = false;
        let shown = windows::show(ctx, &mut self.naming_win, &chrome, ctx.content_rect().shrink(6.0), Vec2::new(480.0, 420.0), |ui| {
            ui.add(egui::Label::new("Nothing is named until you confirm. A guess is only a suggestion.").wrap());
            ui.add_space(8.0);
            for (speaker, preview, guess, cue) in [("Speaker 1", "Let's start with the beta.", "Sam Ortiz", "Thanks, Sam."), ("Speaker 2", "I'll send the pricing today.", "Kit Lee", "Kit, can you send it?")] {
                ui.label(egui::RichText::new(speaker).strong());
                ui.label(egui::RichText::new(preview).color(ui.visuals().weak_text_color()));
                ui.horizontal(|ui| {
                    let _ = ui.button(guess);
                    ui.label(egui::RichText::new(cue).small().color(ui.visuals().weak_text_color()));
                });
                ui.add_space(8.0);
            }
            ui.checkbox(&mut recognize, "Recognize these voices next time");
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Use These Names").clicked() {
                    if let Some(dir) = last.clone() {
                        crate::speakers::confirm(&dir, &[("Speaker 1".into(), "Sam Ortiz".into()), ("Speaker 2".into(), "Kit Lee".into())]);
                        crate::note::publish(&dir);
                    }
                    done = true;
                }
                if ui.button("Skip").clicked() {
                    done = true;
                }
            });
        });
        if recognize != self.s.voices {
            self.s.voices = recognize;
            self.s.save();
        }
        if done || !shown.open {
            self.naming = false;
        }
    }

    fn confirm_window(&mut self, ctx: &egui::Context) {
        let Some(dir) = self.confirm_delete.clone() else { return };
        let Some(m) = self.meetings.iter().find(|m| m.dir == dir).cloned() else {
            self.confirm_delete = None;
            return;
        };
        let title = format!("Delete {}?", m.title);
        let q = rivet_look::dialog::Question::danger(&title, "Delete Meeting").line("Its recording, transcript and notes move to the trash. A note in Rivet Notes stays.");
        let Some(answer) = rivet_look::dialog::confirm(ctx, "recap-delete", &q) else { return };
        self.confirm_delete = None;
        if answer == rivet_look::dialog::Answer::Yes {
            match m.delete() {
                Ok(()) => {
                    self.meetings.retain(|x| x.dir != m.dir);
                    if self.place == Place::Meeting(m.dir.clone()) {
                        self.place = Place::Now;
                    }
                    self.say(format!("{} moved to the trash.", m.title), false);
                }
                Err(e) => self.say(e, true),
            }
        }
    }

    /// Quit while a meeting records: asks first, since quitting stops the recording.
    fn quit_window(&mut self, ctx: &egui::Context) {
        if !self.confirm_quit {
            return;
        }
        let q = rivet_look::dialog::Question::danger("Stop Recording and Quit?", "Quit").line("The meeting so far is kept.").no("Keep Recording");
        let Some(answer) = rivet_look::dialog::confirm(ctx, "recap-quit", &q) else { return };
        self.confirm_quit = false;
        if answer == rivet_look::dialog::Answer::Yes {
            self.quit(ctx);
        }
    }

    fn bottom(&mut self, ui: &mut egui::Ui) {
        if !self.lines.is_empty() {
            self.lines.panel(ui, "recap-note");
        }
    }
}

/// A tooltip's words, with the action's key now after them when it has one.
fn tip(text: &str, map: &rivet_look::keys::Keymap, a: &Action) -> String {
    match map.shown(a) {
        k if k.is_empty() => text.to_string(),
        k => format!("{text} ({k})"),
    }
}

/// How a phase reads in the list and on a meeting's page: its words and their color.
fn phase_face(ctx: &egui::Context, phase: Phase, v: &egui::Visuals) -> (String, Color32) {
    let s = rivet_look::theme::status(ctx);
    match phase {
        Phase::Recording => (phase.label().into(), s.danger),
        Phase::Transcribing(p) => (format!("{} {}%", phase.label(), (p * 100.0).round() as i32), v.selection.bg_fill),
        Phase::Naming | Phase::Failed => (phase.label().into(), s.warning),
        Phase::Done => (phase.label().into(), v.weak_text_color()),
    }
}

/// Who spoke, in the order they first did.
fn speakers(saved: &Saved) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (who, _) in saved.merged() {
        if !out.contains(&who) {
            out.push(who);
        }
    }
    if out.len() == 2 && out.iter().any(|w| w == "Others") && out.iter().any(|w| w == "You") {
        return Vec::new();
    }
    out
}

/// A section's heading: small capitals, or a tag in the Retro style.
fn heading(ui: &mut egui::Ui, text: &str) {
    if rivet_look::style::retro(ui.ctx()) {
        rivet_look::ink::tag_heading(ui, text, 12.0, rivet_look::style::drawn(ui.ctx()).bold(0), 0);
    } else {
        let weak = ui.visuals().weak_text_color().gamma_multiply(0.85);
        ui.label(egui::RichText::new(text.to_uppercase()).font(ui_font(10.5)).color(weak));
    }
}

/// Two columns of height `h` splitting the width, each laid out top to bottom like the page
/// they sit in. Returns the rectangles they took.
fn side_by_side(ui: &mut egui::Ui, h: f32, left: impl FnOnce(&mut egui::Ui), right: impl FnOnce(&mut egui::Ui)) -> [Rect; 2] {
    let gap = 12.0;
    let w = (ui.available_width() - gap) / 2.0;
    let column = egui::Layout::top_down(egui::Align::Min);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        let a = ui.allocate_ui_with_layout(Vec2::new(w, h), column, left).response.rect;
        let b = ui.allocate_ui_with_layout(Vec2::new(w, h), column, right).response.rect;
        [a, b]
    })
    .inner
}

/// A card on the page, with its heading, filling `h` when given.
fn card(ui: &mut egui::Ui, title: &str, h: Option<f32>, body: impl FnOnce(&mut egui::Ui)) {
    let v = ui.visuals().clone();
    let retro = rivet_look::theme::retro();
    let fill = mix(v.extreme_bg_color, v.text_color(), if v.dark_mode { 0.045 } else { 0.03 });
    let mut frame = egui::Frame::NONE.fill(fill).corner_radius(if retro { r_button() } else { r_lg() }).inner_margin(egui::Margin { left: 14, right: 14, top: 10, bottom: 12 });
    if retro {
        frame = frame.stroke(Stroke::new(1.5, rivet_look::theme::retro_line(&v)));
    }
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        if let Some(h) = h {
            ui.set_height((h - 22.0).max(60.0));
        }
        heading(ui, title);
        ui.add_space(6.0);
        body(ui);
    });
}

fn transcript_box(ui: &mut egui::Ui, h: f32, saved: Option<&Saved>, phase: Phase) {
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    card(ui, "Transcript", Some(h), |ui| {
        if let Phase::Transcribing(p) = phase {
            rivet_look::widgets::progress_bar(ui, p, 6.0, "Transcribing");
            ui.add_space(6.0);
        }
        if let Some(s) = saved
            && !s.problem.is_empty()
        {
            ui.add(egui::Label::new(egui::RichText::new(&s.problem).color(rivet_look::theme::status(ui.ctx()).warning)).wrap());
            ui.add_space(6.0);
        }
        egui::ScrollArea::vertical().id_salt("transcript").auto_shrink([false, false]).stick_to_bottom(phase == Phase::Recording).show(ui, |ui| match saved {
            Some(saved) if !saved.merged().is_empty() => {
                for (who, line) in saved.merged() {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&who).font(ui_font(13.0)).color(v.strong_text_color()));
                        ui.label(egui::RichText::new(crate::transcribe::stamp(line.start_ms)).font(FontId::monospace(11.5)).color(weak));
                    });
                    ui.add(egui::Label::new(egui::RichText::new(&line.text).font(ui_font(14.0))).wrap());
                    ui.add_space(8.0);
                }
            }
            _ => {
                let text = match phase {
                    Phase::Recording => "The transcript shows up here as the meeting goes.",
                    Phase::Transcribing(_) => "The transcript shows up here when it's ready.",
                    _ => "No transcript for this meeting.",
                };
                ui.label(egui::RichText::new(text).color(weak));
            }
        });
    });
}

/// A speaker's name on a small rounded tag, tinted by the order they spoke in.
fn chip(ui: &mut egui::Ui, name: &str, i: usize) {
    let v = ui.visuals().clone();
    let tint = if rivet_look::theme::retro() { rivet_look::style::drawn(ui.ctx()).bold(i) } else { v.selection.bg_fill };
    let fill = mix(v.extreme_bg_color, tint, if v.dark_mode { 0.28 } else { 0.16 });
    let g = ui.painter().layout_no_wrap(name.to_string(), ui_font(12.5), v.strong_text_color());
    let (r, _) = ui.allocate_exact_size(g.size() + Vec2::new(18.0, 8.0), Sense::hover());
    let radius = if rivet_look::theme::retro() { r_button() } else { (r.height() / 2.0).min(255.0) as u8 };
    ui.painter().rect_filled(r, radius, fill);
    ui.painter().galley(r.center() - g.size() / 2.0, g, v.strong_text_color());
}

/// The red Record button.
fn record_button(ui: &mut egui::Ui, label: &str, size: Vec2, enabled: bool) -> egui::Response {
    let red = rivet_look::theme::status(ui.ctx()).danger;
    let on = rivet_look::theme::on(red);
    let b = egui::Button::new(egui::RichText::new(format!("●  {label}")).font(ui_font(14.0)).color(on)).fill(red).min_size(size).corner_radius(if rivet_look::theme::retro() { r_button() } else { r_md() });
    ui.add_enabled(enabled, b)
}

/// A track's meter: its name, and a bar for how loud it is with a tick at its peak, or what's
/// wrong in place of the bar.
fn meter(ui: &mut egui::Ui, t: &TrackNow) {
    let v = ui.visuals().clone();
    ui.horizontal(|ui| {
        ui.add_sized(Vec2::new(64.0, 22.0), egui::Label::new(egui::RichText::new(&t.label).font(ui_font(13.0))));
        if !t.problem.is_empty() {
            ui.label(egui::RichText::new(&t.problem).color(rivet_look::theme::status(ui.ctx()).warning));
            return;
        }
        // Speech sits far below full scale: the bar is scaled so ordinary talk fills most of it.
        ui.allocate_ui(Vec2::new(ui.available_width().min(520.0), 22.0), |ui| rivet_look::widgets::level(ui, (t.rms * 3.0).clamp(0.0, 1.0), (t.peak * 1.5).clamp(0.0, 1.0), &format!("{} level", t.label)));
        if !t.live {
            ui.label(egui::RichText::new("Waiting for sound…").color(v.weak_text_color()));
        }
    });
}

impl eframe::App for RecapApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(shot) = &self.shot {
            rivet_kit::scripted_click("RIVET_RECAP", shot.frames(), raw);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.style);
        self.look.frame(&ctx, &self.s.choice(), self.live());
        self.chooser.watch(frame);
        if let Some(((), paths)) = self.chooser.show(&ctx)
            && let Some(p) = paths.first()
        {
            self.s.vault = p.to_string_lossy().into_owned();
            self.s.save();
        }
        self.take_answer();
        if self.record_after_notice && !self.notice && self.asking.is_none() {
            self.record_after_notice = false;
            if self.live() {
                let title = self.title.trim().to_string();
                self.ask(json!({"do": "record", "title": title}), &ctx);
            }
        }
        let st = self.status();
        self.read_meetings();
        self.keep_notes(&st);
        if self.live() {
            let transcribing = self.meetings.first().is_some_and(|m| matches!(self.phases.get(&m.dir), Some((_, Some((p, _)))) if p == "live"));
            ctx.request_repaint_after(Duration::from_millis(if st.recording.is_some() {
                100
            } else if transcribing {
                500
            } else {
                1000
            }));
        }
        let mut acts: Vec<Act> = Vec::new();
        acts.extend(self.keys(&ctx));
        let v = ctx.global_style().visuals.clone();
        let chrome = v.panel_fill;
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m));
        if appmenu.placement(self.s.show_menubar) == rivet_menu::Placement::Bar {
            egui::Panel::top("recap-menubar").show_separator_line(false).frame(egui::Frame::NONE.fill(chrome).inner_margin(egui::Margin::symmetric(8, 2))).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut rivet_menu::Menus::draw(ui)));
            });
        }
        tb::panel("recap-toolbar", chrome).show(ui, |ui| acts.extend(self.toolbar(ui, &ctx, &st)));
        self.bottom(ui);
        let sidebar = self.s.show_sidebar;
        if sidebar {
            egui::Panel::left("recap-sidebar")
                .show_separator_line(false)
                .resizable(false)
                .exact_size(rivet_look::sidebar::TREE_WIDTH)
                .frame(egui::Frame::NONE.fill(chrome).inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 8 }))
                .show(ui, |ui| acts.extend(self.sidebar(ui, &st, chrome)));
        }
        let around = tb::Around { left: sidebar, right: false, bottom: !self.lines.is_empty() };
        let (outer, inner) = tb::inset(&v, around);
        egui::CentralPanel::no_frame().frame(outer).show(ui, |ui| {
            inner.inner_margin(egui::Margin { left: 24, right: 24, top: 18, bottom: 16 }).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.visuals_mut().panel_fill = v.extreme_bg_color;
                acts.extend(self.page(ui, &ctx, &st));
            });
        });
        acts.extend(self.quick_panel(&ctx));
        acts.extend(self.actions_panel(&ctx));
        acts.append(&mut self.menu_acts);
        for a in acts {
            self.do_act(a, &ctx);
        }
        self.notice_window(&ctx);
        self.confirm_window(&ctx);
        self.quit_window(&ctx);
        self.naming_window(&ctx);
        self.prefs_window(&ctx);
        rivet_look::crash::show_unseen(&ctx, &crate::CRASH);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_notes();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcribe::Line;

    #[test]
    fn speakers_are_named_people_in_the_order_they_spoke() {
        let line = |start, speaker: &str| Line { start_ms: start, end_ms: start + 1000, text: "Hi.".into(), speaker: speaker.into() };
        let mut s = Saved::default();
        s.others = vec![line(0, ""), line(5000, "")];
        s.you = vec![line(2000, "")];
        assert!(speakers(&s).is_empty(), "You and Others alone aren't worth a row");
        s.others = vec![line(0, "Sam Ortiz"), line(3000, "Kit Lee"), line(6000, "Sam Ortiz")];
        assert_eq!(speakers(&s), ["Sam Ortiz", "You", "Kit Lee"]);
    }

    #[test]
    fn a_long_transcript_stacks_in_its_column() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1400.0, 820.0))), ..Default::default() };
        let saved = crate::transcribe::long_sample();
        let mut cols = [Rect::NOTHING; 2];
        let mut out = ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                cols = side_by_side(ui, 600.0, |ui| card(ui, "Notes", Some(600.0), |ui| drop(ui.label("Beta on Friday?"))), |ui| transcript_box(ui, 600.0, Some(&saved), Phase::Done));
            });
        });
        out.textures_delta.clear();
        assert!(cols[0].right() < cols[1].left() && cols[1].right() <= 1400.0, "the columns sit side by side in the window: {cols:?}");
        let tree = out.platform_output.accesskit_update.expect("AccessKit is on");
        let mut who: Vec<_> = tree.nodes.iter().filter(|(_, n)| n.role() == egui::accesskit::Role::Label && matches!(n.value(), Some("Speaker 1" | "Speaker 2" | "You"))).filter_map(|(_, n)| n.bounds()).collect();
        who.sort_by(|a, b| a.y0.total_cmp(&b.y0));
        assert!(who.len() >= 3, "only {} lines were laid out", who.len());
        for w in who.windows(2) {
            assert!((w[0].x0 - w[1].x0).abs() < 1.0, "a line sits beside the one before it: {:?} then {:?}", w[0], w[1]);
            assert!(w[1].y0 > w[0].y1, "a line overlaps the one before it");
        }
        assert!(who.iter().all(|b| (b.x0 as f32) < cols[1].left() + 40.0), "the lines start at the transcript card's left");
    }
}
