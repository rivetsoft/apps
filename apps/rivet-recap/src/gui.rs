//! Rivet Recap's window. **Now** is the meeting being recorded: its title, how long it's been,
//! a meter for each track and the notes typed during the call; when nothing records, it's where
//! a recording starts. **Meetings** lists the ones kept. The tray process does the recording
//! (`daemon`); the window asks it to start and stop and follows how it's doing, so the window can
//! close mid-meeting.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui::{self, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts::ui_font;
use rivet_look::icons::IconTheme;
use rivet_look::live::LiveLook;
use rivet_look::theme::{Mode, r_md, r_sm};
use rivet_look::toolbar;
use rivet_look::windows::{self, WinState};
use serde_json::json;

use crate::ipc::{self, Now, Status, TrackNow};
use crate::meeting::{self, Meeting};
use crate::settings::Settings;

pub const ICON_SVG: &str = include_str!("../data/rivet-recap.svg");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Now,
    Meetings,
}

/// The sentence the notice's Copy a Notice button copies, for the person to say or paste.
pub const NOTICE: &str = "I'm recording this call on my computer to take notes. Tell me if you'd rather I didn't.";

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
    /// The notes of the meeting recording, the folder they're for, and when they last changed.
    notes: String,
    notes_for: Option<PathBuf>,
    notes_changed: Option<Instant>,
    meetings: Vec<Meeting>,
    meetings_read: Option<Instant>,
    /// The recording notice, before the first recording.
    notice: bool,
    notice_win: WinState,
    confirm_delete: Option<usize>,
    confirm_win: WinState,
    /// A line along the bottom, and whether it's trouble.
    note: Option<(String, bool)>,
    pub(crate) icons: IconTheme,
    pub(crate) prefs_open: bool,
    pub(crate) prefs_page: crate::prefs::Page,
    pub(crate) prefs_win: WinState,
    pub(crate) app_icon: Option<egui::TextureHandle>,
    pub(crate) ps: crate::prefs::State,
    /// Show the notice and then record (`rivet-recap --record`, from the tray's Record).
    record_after_notice: bool,
    /// A transcript drawn for checks, instead of one read from a meeting.
    sample_transcript: Option<crate::transcribe::Saved>,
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
            notice: false,
            notice_win: WinState::new(81, Vec2::new(460.0, 210.0)),
            confirm_delete: None,
            confirm_win: WinState::new(82, Vec2::new(400.0, 190.0)),
            note: None,
            icons: IconTheme::new("hicolor"),
            prefs_open: false,
            prefs_page: Default::default(),
            prefs_win: WinState::new(83, Vec2::new(720.0, 520.0)),
            app_icon: None,
            ps: if live { Default::default() } else { crate::prefs::State::sample() },
            record_after_notice: false,
            sample_transcript: None,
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

    fn live(&self) -> bool {
        self.shot.is_none()
    }

    /// Start the tray process if it isn't running, and follow its status on a thread.
    fn follow(&self, ctx: egui::Context) {
        let (status, connected) = (self.status.clone(), self.connected.clone());
        std::thread::spawn(move || {
            let mut started = false;
            loop {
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

    /// Checks show made-up meetings. RIVET_RECAP_SCENE picks a state: `recording` (the default:
    /// a meeting recording, with notes), `nomic` (recording with no microphone), `idle` (nothing
    /// recording), `meetings` (the list), `empty` (no meetings yet), `notice` (the recording
    /// notice), `delete` (deleting a meeting), or `transcript` (live lines beside the notes), or `prefs` (Preferences; RIVET_RECAP_PREFS picks
    /// the page, RIVET_RECAP_SERVICE the transcription service).
    fn scene(&mut self) {
        self.meetings = meeting::sample();
        self.meetings_read = Some(Instant::now());
        let started = meeting::sample()[0].started;
        let track = |label: &str, peak: f32, rms: f32| TrackNow { label: label.into(), problem: String::new(), live: true, peak, rms };
        let recording = Now { dir: PathBuf::from("/home/you/.local/share/rivet-recap/meetings/2026-12-07-1400-weekly-sync"), title: "Weekly sync".into(), started, seconds: 724.0, tracks: vec![track("You", 0.42, 0.11), track("Others", 0.71, 0.24)] };
        self.notes = "Beta on Friday? Depends on legal.\n\n- Sam sends the pricing draft to legal today\n- Kit: keep the old export for one more release\n- Book a room for the demo\n\nAsk about the migration owner next week.".into();
        let scene = std::env::var("RIVET_RECAP_SCENE").unwrap_or_default();
        let mut st = Status { recording: Some(recording), problem: None, last: None };
        match scene.as_str() {
            "idle" => {
                st.recording = None;
                st.last = Some(self.meetings[0].dir.clone());
                self.title = String::new();
            }
            "nomic" => {
                if let Some(n) = st.recording.as_mut() {
                    n.tracks[0] = TrackNow { label: "You".into(), problem: "No microphone found. Recording the call's sound only.".into(), live: false, peak: 0.0, rms: 0.0 };
                }
            }
            "meetings" => {
                st.recording = None;
                self.place = Place::Meetings;
            }
            "empty" => {
                st.recording = None;
                self.place = Place::Meetings;
                self.meetings.clear();
            }
            "notice" => {
                st.recording = None;
                self.notice = true;
            }
            "delete" => {
                st.recording = None;
                self.place = Place::Meetings;
                self.confirm_delete = Some(2);
            }
            "prefs" => {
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
            self.notes_for = Some(n.dir.clone());
        }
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
            self.record_after_notice = true;
            return;
        }
        self.record_after_notice = true;
    }

    fn take_answer(&mut self) {
        let Some(rx) = &self.asking else { return };
        if let Ok(r) = rx.try_recv() {
            self.asking = None;
            match r {
                Ok(st) => {
                    if let Some(p) = &st.problem {
                        self.note = Some((p.clone(), true));
                    }
                    if let Ok(mut s) = self.status.lock() {
                        *s = st;
                    }
                    self.meetings_read = None;
                }
                Err(e) => self.note = Some((format!("Couldn't reach Recap's recorder: {e}. Open Rivet Recap again to start it."), true)),
            }
        }
    }

    /// Keep the notes with the meeting recording: read them when it starts, and write them a
    /// second after typing stops.
    fn keep_notes(&mut self, now: Option<&Now>) {
        let dir = now.map(|n| n.dir.clone());
        if dir != self.notes_for {
            self.save_notes();
            self.notes = dir.as_ref().and_then(|d| std::fs::read_to_string(d.join("notes.md")).ok()).unwrap_or_default();
            self.notes_for = dir.clone();
        }
        if dir != self.title_for {
            self.title = now.map(|n| n.title.clone()).unwrap_or_default();
            self.title_for = dir;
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
            self.note = Some((format!("Couldn't save your notes: {e}"), true));
        }
    }

    fn read_meetings(&mut self) {
        if !self.live() || self.meetings_read.is_some_and(|t| t.elapsed() < Duration::from_secs(3)) {
            return;
        }
        self.meetings_read = Some(Instant::now());
        self.meetings = meeting::list(&meeting::root());
    }

    fn toolbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let px = (16.0 * ctx.pixels_per_point()).round() as u32;
        let cog = self.icons.texture(ctx, &["preferences-system-symbolic", "emblem-system-symbolic"], px);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (p, label) in [(Place::Now, "Now"), (Place::Meetings, "Meetings")] {
                if ui.selectable_label(self.place == p, egui::RichText::new(label).size(13.5)).clicked() {
                    self.place = p;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if toolbar::icon_button(ui, cog.as_ref(), "⚙", "Preferences", true, self.prefs_open, true, Vec2::splat(30.0)).clicked() {
                    self.prefs_open = !self.prefs_open;
                }
                if let Some(n) = self.status().recording {
                    let red = rivet_look::theme::status(ui.ctx()).danger;
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(meeting::clock(n.seconds as i64)).monospace().size(13.5).strong());
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 5.0, red);
                }
            });
        });
    }

    fn now_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let st = self.status();
        if !self.connected.load(Ordering::Relaxed) {
            self.centered(ui, "Starting Recap's recorder…", None);
            return;
        }
        match st.recording {
            Some(n) => self.recording_page(ui, ctx, &n),
            None => self.idle_page(ui, ctx, &st),
        }
    }

    fn centered(&self, ui: &mut egui::Ui, text: &str, detail: Option<&str>) {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.3);
            ui.label(egui::RichText::new(text).size(15.0));
            if let Some(d) = detail {
                ui.label(egui::RichText::new(d).color(ui.visuals().weak_text_color()));
            }
        });
    }

    fn idle_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, st: &Status) {
        let weak = ui.visuals().weak_text_color();
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.18).max(16.0));
            ui.label(egui::RichText::new("Record a meeting").size(22.0).strong());
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Recap records your microphone and what this computer plays, as two tracks. Nothing is sent to the meeting.").color(weak));
            ui.add_space(18.0);
            let w = 360.0f32.min(ui.available_width());
            ui.add(egui::TextEdit::singleline(&mut self.title).hint_text("Meeting title").desired_width(w).font(ui_font(15.0)).margin(egui::Margin::symmetric(10, 8)));
            ui.add_space(12.0);
            let red = rivet_look::theme::status(ctx).danger;
            let button = egui::Button::new(egui::RichText::new("●  Record").size(15.0).color(rivet_look::theme::StatusColors::on(red))).fill(red).min_size(Vec2::new(160.0, 40.0)).corner_radius(r_md());
            let busy = self.asking.is_some();
            if ui.add_enabled(!busy, button).clicked() || (!busy && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.notice && !self.prefs_open) {
                self.record();
            }
            if let Some(last) = st.last.as_ref().and_then(|d| Meeting::load(d).or_else(|| self.meetings.iter().find(|m| &m.dir == d).cloned())) {
                ui.add_space(28.0);
                let now = chrono::Local::now().timestamp();
                ui.label(egui::RichText::new(format!("Last meeting: {}, {}", last.title, meeting::length_words(last.length(now)))).color(weak));
                if ui.link("Show Folder").clicked() {
                    self.show_folder(&last.dir);
                }
            }
        });
    }

    fn recording_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, n: &Now) {
        let v = ui.visuals().clone();
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 150.0).max(160.0);
            let r = ui.add(egui::TextEdit::singleline(&mut self.title).hint_text("Meeting title").desired_width(w).font(ui_font(18.0)).frame(egui::Frame::NONE));
            if r.lost_focus() && self.title.trim() != n.title && !self.title.trim().is_empty() {
                self.ask(json!({"do": "title", "title": self.title.trim()}), ctx);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let busy = self.asking.is_some();
                if ui.add_enabled(!busy, egui::Button::new(egui::RichText::new("Stop").size(14.0)).min_size(Vec2::new(90.0, 32.0))).on_hover_text("Stop recording and keep the meeting").clicked() {
                    self.save_notes();
                    self.ask(json!({"do": "stop"}), ctx);
                }
            });
        });
        let started = chrono::DateTime::from_timestamp(n.started, 0).map(|t| t.with_timezone(&chrono::Local).format("Started at %H:%M").to_string()).unwrap_or_default();
        ui.label(egui::RichText::new(started).color(v.weak_text_color()));
        ui.add_space(10.0);
        for t in &n.tracks {
            meter(ui, t);
            ui.add_space(4.0);
        }
        ui.add_space(12.0);
        let h = (ui.available_height() - 8.0).max(80.0);
        let wide = ui.available_width() > 640.0;
        let saved = self.transcript_for(Some(&n.dir));
        if let Some(saved) = &saved
            && !saved.problem.is_empty()
        {
            ui.label(egui::RichText::new(&saved.problem).color(rivet_look::theme::status(ctx).warning));
            ui.add_space(6.0);
        }
        if wide {
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width() * 0.48);
                    self.notes_box(ui, h);
                });
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    self.transcript_box(ui, h, saved.as_ref());
                });
            });
        } else {
            self.notes_box(ui, h * 0.55);
            ui.add_space(8.0);
            self.transcript_box(ui, h * 0.4, saved.as_ref());
        }
    }

    fn notes_box(&mut self, ui: &mut egui::Ui, h: f32) {
        let v = ui.visuals().clone();
        ui.label(egui::RichText::new("My notes").strong());
        ui.add_space(4.0);
        egui::Frame::NONE.fill(v.extreme_bg_color).stroke(v.widgets.noninteractive.bg_stroke).corner_radius(r_md()).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("notes").max_height((h - 28.0).max(60.0)).auto_shrink([false, false]).show(ui, |ui| {
                let r = ui.add(egui::TextEdit::multiline(&mut self.notes).frame(egui::Frame::NONE).desired_width(f32::INFINITY).desired_rows(8).font(ui_font(14.0)).hint_text("Type notes as the meeting goes. They're kept with the recording."));
                if r.changed() {
                    self.notes_changed = Some(Instant::now());
                }
            });
        });
    }

    fn transcript_box(&self, ui: &mut egui::Ui, h: f32, saved: Option<&crate::transcribe::Saved>) {
        let v = ui.visuals().clone();
        ui.label(egui::RichText::new("Transcript").strong());
        ui.add_space(4.0);
        egui::Frame::NONE.fill(v.extreme_bg_color).stroke(v.widgets.noninteractive.bg_stroke).corner_radius(r_md()).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("transcript").max_height((h - 28.0).max(60.0)).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| match saved {
                None => {
                    ui.label(egui::RichText::new("The transcript appears here as the meeting goes.").color(v.weak_text_color()));
                }
                Some(saved) if saved.merged().is_empty() && saved.problem.is_empty() => {
                    ui.label(egui::RichText::new("Listening…").color(v.weak_text_color()));
                }
                Some(saved) => {
                    for (who, line) in saved.merged() {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(crate::transcribe::stamp(line.start_ms)).monospace().color(v.weak_text_color()));
                            ui.label(egui::RichText::new(who).strong());
                        });
                        ui.add(egui::Label::new(&line.text).wrap());
                        ui.add_space(6.0);
                    }
                }
            });
        });
    }

    fn transcript_for(&self, dir: Option<&std::path::Path>) -> Option<crate::transcribe::Saved> {
        if let Some(s) = &self.sample_transcript {
            return Some(s.clone());
        }
        dir.and_then(crate::transcribe::Saved::load)
    }

    fn meetings_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let v = ui.visuals().clone();
        if self.meetings.is_empty() {
            self.centered(ui, "No meetings yet.", Some("Choose Record on Now, or Record in the tray."));
            return;
        }
        let now = chrono::Local::now().timestamp();
        let recording = self.status().recording.map(|n| n.dir);
        let mut open = None;
        let mut folder = None;
        let mut note = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for (i, m) in self.meetings.iter().enumerate() {
                let live = recording.as_ref() == Some(&m.dir);
                egui::Frame::NONE.fill(v.faint_bg_color).stroke(v.widgets.noninteractive.bg_stroke).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(&m.title).size(15.0).strong());
                            let when = m.started_local().format("%a %-d %b, %H:%M").to_string();
                            let state = if live { "Recording".to_string() } else { m.state.label().to_string() };
                            ui.label(egui::RichText::new(format!("{when} · {} · {state}", meeting::length_words(m.length(now)))).color(v.weak_text_color()));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !live && ui.button("Delete").clicked() {
                                self.confirm_delete = Some(i);
                            }
                            if ui.button("Show Folder").clicked() {
                                folder = Some(m.dir.clone());
                            }
                            if live && ui.button("Open").clicked() {
                                open = Some(());
                            }
                            if !m.note.is_empty() && ui.button("Open Note").clicked() {
                                note = Some(m.note.clone());
                            }
                        });
                    });
                });
                ui.add_space(8.0);
            }
        });
        if open.is_some() {
            self.place = Place::Now;
        }
        if let Some(d) = folder {
            self.show_folder(&d);
        }
        if let Some(p) = note {
            self.show_folder(std::path::Path::new(&p));
        }
        let _ = ctx;
    }

    fn show_folder(&mut self, dir: &std::path::Path) {
        if !self.live() {
            return;
        }
        if let Err(e) = rivet_xdg::launch::open_url(&format!("file://{}", dir.display())) {
            self.note = Some((format!("Couldn't open the folder: {e}"), true));
        }
    }

    fn notice_window(&mut self, ctx: &egui::Context) {
        if !self.notice {
            return;
        }
        let chrome = windows::Chrome { title: "Before you record".into(), icon: None, close: None, flush: false };
        let mut record = false;
        let mut copy = false;
        let shown = windows::show(ctx, &mut self.notice_win, &chrome, ctx.content_rect().shrink(40.0), Vec2::new(420.0, 220.0), |ui| {
            ui.add(egui::Label::new("Recording laws differ by place, and some require everyone on the call to agree. Tell the people on the call that you're recording.").wrap());
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Recap never joins the meeting or sends anything to it.").color(ui.visuals().weak_text_color()));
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
            self.note = Some(("Copied. Paste it in the meeting's chat, or say it.".into(), false));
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
        let Some(i) = self.confirm_delete else { return };
        let Some(m) = self.meetings.get(i).cloned() else {
            self.confirm_delete = None;
            return;
        };
        let chrome = windows::Chrome { title: format!("Delete {}?", m.title), icon: None, close: None, flush: false };
        let mut go = None;
        let shown = windows::show(ctx, &mut self.confirm_win, &chrome, ctx.content_rect().shrink(6.0), Vec2::new(340.0, 160.0), |ui| {
            ui.add(egui::Label::new("Its recording and notes move to the trash.").wrap());
            ui.add_space(14.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if rivet_look::widgets::danger_button(ui, "Delete Meeting").clicked() {
                    go = Some(true);
                }
                if ui.button("Keep It").clicked() {
                    go = Some(false);
                }
            });
        });
        if go.is_some() || !shown.open {
            self.confirm_delete = None;
        }
        if go == Some(true) {
            match m.delete() {
                Ok(()) => {
                    self.meetings.retain(|x| x.dir != m.dir);
                    self.note = Some((format!("{} moved to the trash.", m.title), false));
                }
                Err(e) => self.note = Some((e, true)),
            }
        }
    }

    fn bottom(&mut self, ui: &mut egui::Ui) {
        let Some((text, trouble)) = self.note.clone() else { return };
        egui::Panel::bottom("recap-note").show_separator_line(true).frame(egui::Frame::NONE.fill(ui.visuals().panel_fill).inner_margin(egui::Margin { left: 16, right: 12, top: 5, bottom: 6 })).show(ui, |ui| {
            ui.horizontal(|ui| {
                let c = if trouble { rivet_look::theme::status(ui.ctx()).danger } else { ui.visuals().text_color() };
                ui.label(egui::RichText::new(text).color(c));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").on_hover_text("Dismiss").clicked() {
                        self.note = None;
                    }
                });
            });
        });
    }
}

/// A track's meter: its name, and a bar for how loud it is with a tick at its peak, or what's
/// wrong in place of the bar.
fn meter(ui: &mut egui::Ui, t: &TrackNow) {
    let v = ui.visuals().clone();
    ui.horizontal(|ui| {
        ui.add_sized(Vec2::new(64.0, 20.0), egui::Label::new(egui::RichText::new(&t.label).strong()));
        if !t.problem.is_empty() {
            ui.label(egui::RichText::new(&t.problem).color(rivet_look::theme::status(ui.ctx()).warning));
            return;
        }
        let w = ui.available_width().min(520.0);
        let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 12.0), Sense::hover());
        let _ = resp.role(Role::ProgressIndicator, format!("{} level", t.label));
        let p = ui.painter();
        p.rect_filled(r, r_sm(), v.extreme_bg_color);
        p.rect_stroke(r, r_sm(), v.widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);
        // Speech sits far below full scale: the bar is scaled so ordinary talk fills most of it.
        let level = (t.rms * 3.0).clamp(0.0, 1.0);
        let accent = v.selection.bg_fill;
        if level > 0.0 {
            p.rect_filled(Rect::from_min_size(r.min, Vec2::new(r.width() * level, r.height())), r_sm(), accent);
        }
        let peak = (t.peak * 1.5).clamp(0.0, 1.0);
        if peak > 0.01 {
            let x = r.left() + r.width() * peak;
            p.line_segment([egui::pos2(x, r.top() + 2.0), egui::pos2(x, r.bottom() - 2.0)], Stroke::new(2.0, v.strong_text_color()));
        }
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

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.style);
        self.look.frame(&ctx, &self.s.choice(), self.live());
        self.take_answer();
        if self.record_after_notice && !self.notice && self.asking.is_none() {
            self.record_after_notice = false;
            if self.live() {
                let title = self.title.trim().to_string();
                self.ask(json!({"do": "record", "title": title}), &ctx);
            }
        }
        let st = self.status();
        self.keep_notes(st.recording.as_ref());
        self.read_meetings();
        if self.live() {
            ctx.request_repaint_after(Duration::from_millis(if st.recording.is_some() { 100 } else { 1000 }));
        }
        let v = ctx.global_style().visuals.clone();
        egui::Panel::top("recap-toolbar").show_separator_line(true).frame(toolbar::frame(v.panel_fill)).show(ui, |ui| self.toolbar(ui, &ctx));
        self.bottom(ui);
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(v.extreme_bg_color).inner_margin(egui::Margin { left: 20, right: 20, top: 16, bottom: 12 })).show(ui, |ui| match self.place {
            Place::Now => self.now_page(ui, &ctx),
            Place::Meetings => self.meetings_page(ui, &ctx),
        });
        self.notice_window(&ctx);
        self.confirm_window(&ctx);
        self.naming_window(&ctx);
        self.prefs_window(&ctx);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_notes();
    }
}
