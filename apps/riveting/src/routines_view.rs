//! Routines in the window: the Routines view (every Rivet's routines and their runs, and the
//! webhooks while the Rivets are on Rivet Cloud), the editor with its schedule picker, the cards
//! of routines a Rivet suggests, and running the routines that are due while Riveting is open.
//!
//! Whoever runs the Rivets runs their routines. While they run here, the window keeps the
//! routines in its data folder and starts each when it is due; one missed while the computer was
//! off or Riveting was closed runs once when it opens. While they run on Rivet Cloud, the server
//! runs them, and the window shows its list and sends changes there, so nothing runs twice.

use chrono::{Datelike, NaiveDate, NaiveTime, TimeZone, Timelike};
use eframe::egui::{self, Color32, RichText, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::theme::{self, r_md};
use rivet_look::windows;
use rivet_team::desk::Conv;
use rivet_team::routines::{self, Book, DAY_NAMES, Draft, EVERY_DAY, Outcome, Run, Schedule, WEEKDAYS};
use serde_json::{Value, json};

use crate::gui::{App, View};
use crate::remote::Done;

/// A routine a Rivet suggested, waiting as a card until the person saves it or says Not Now.
#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    /// The server's id for it, when the Rivets run there.
    pub id: String,
    pub rivet: String,
    pub conv: Conv,
    pub name: String,
    pub when: String,
    pub instruction: String,
    pub schedule: Option<Schedule>,
}

/// How often the editor's routine repeats.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Repeats {
    Once,
    Hourly,
    Daily,
    Weekdays,
    Weekly,
}

impl Repeats {
    const ALL: [(Repeats, &'static str); 5] = [(Repeats::Once, "Once"), (Repeats::Hourly, "Every Hour"), (Repeats::Daily, "Every Day"), (Repeats::Weekdays, "Weekdays"), (Repeats::Weekly, "Every Week")];
}

/// New Routine, Edit Routine, or a suggestion being reviewed, while its window is open.
pub(crate) struct Editor {
    id: Option<String>,
    /// The suggestion it came from, which goes when it's saved.
    proposal: Option<String>,
    rivet: String,
    name: String,
    instruction: String,
    pub(crate) repeats: Repeats,
    date: String,
    hour: u32,
    minute: u32,
    days: [bool; 7],
    zone: String,
    zone_search: String,
    error: String,
    saving: bool,
    win: windows::WinState,
}

impl Editor {
    fn new(rivet: String, today: NaiveDate) -> Editor {
        Editor {
            id: None,
            proposal: None,
            rivet,
            name: String::new(),
            instruction: String::new(),
            repeats: Repeats::Weekdays,
            date: today.succ_opt().unwrap_or(today).format("%Y-%m-%d").to_string(),
            hour: 9,
            minute: 0,
            days: [true, false, false, false, false, false, false],
            zone: routines::local_zone(),
            zone_search: String::new(),
            error: String::new(),
            saving: false,
            win: windows::WinState::new(91, Vec2::new(480.0, 560.0)),
        }
    }

    /// Fills the schedule fields from a schedule.
    fn set_schedule(&mut self, s: &Schedule) {
        match s {
            Schedule::Once(at) => {
                self.repeats = Repeats::Once;
                self.date = at.date().format("%Y-%m-%d").to_string();
                (self.hour, self.minute) = (at.hour(), at.minute());
            }
            Schedule::Hourly(m) => {
                self.repeats = Repeats::Hourly;
                self.minute = *m;
            }
            Schedule::Days(days, t) => {
                self.repeats = if *days == EVERY_DAY {
                    Repeats::Daily
                } else if *days == WEEKDAYS {
                    Repeats::Weekdays
                } else {
                    self.days = *days;
                    Repeats::Weekly
                };
                (self.hour, self.minute) = (t.hour(), t.minute());
            }
        }
    }

    /// The schedule the fields say, or why they don't make one.
    fn schedule(&self) -> Result<Schedule, String> {
        let time = NaiveTime::from_hms_opt(self.hour.min(23), self.minute.min(59), 0).unwrap_or_default();
        let s = match self.repeats {
            Repeats::Once => Schedule::Once(NaiveDate::parse_from_str(self.date.trim(), "%Y-%m-%d").map_err(|_| "Write the date as year-month-day, such as 2026-12-10.".to_string())?.and_time(time)),
            Repeats::Hourly => Schedule::Hourly(self.minute.min(59)),
            Repeats::Daily => Schedule::Days(EVERY_DAY, time),
            Repeats::Weekdays => Schedule::Days(WEEKDAYS, time),
            Repeats::Weekly => Schedule::Days(self.days, time),
        };
        s.valid()?;
        Ok(s)
    }

    fn draft(&self) -> Result<Draft, String> {
        Ok(Draft { rivet: self.rivet.clone(), name: self.name.trim().into(), instruction: self.instruction.trim().into(), schedule: self.schedule()?, zone: self.zone.clone() })
    }
}

/// New Webhook or Edit Webhook, while its window is open.
pub(crate) struct HookEditor {
    id: Option<String>,
    rivet: String,
    name: String,
    instruction: String,
    signature: bool,
    error: String,
    saving: bool,
    win: windows::WinState,
}

/// What a confirmation asks, by the routine's or webhook's id.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Confirm {
    DeleteRoutine(String),
    DeleteHook(String),
    Revoke(String),
    NewAddress(String),
}

#[derive(Default)]
pub struct Routines {
    /// Every routine: this computer's, or the server's as last read.
    pub book: Book,
    /// The server's webhooks, as last read. None here.
    pub hooks: Vec<Value>,
    pub proposals: Vec<Proposal>,
    /// The view shows this Rivet's routines only, by id.
    pub filter: Option<String>,
    /// The routine or webhook whose runs are open (`routine:ID`, `hook:ID`).
    pub open: Option<String>,
    pub(crate) editor: Option<Editor>,
    pub(crate) hook_editor: Option<HookEditor>,
    pub(crate) confirm: Option<(Confirm, windows::WinState)>,
    /// A webhook's address and secret, shown once after it's made or given a new address.
    pub(crate) secret: Option<(Value, windows::WinState)>,
    /// When the window last looked for routines that are due, in seconds since 1970.
    checked: i64,
}

impl Routines {
    /// This computer's routines, from the data folder. Runs that were running when Riveting
    /// closed ended with it.
    pub fn load(data: &std::path::Path) -> Routines {
        let mut book = Book::read(data);
        book.interrupted("Riveting closed before it finished.");
        Routines { book, ..Default::default() }
    }

    /// The routines, webhooks and suggestions as the server sent them.
    pub fn take_server(&mut self, v: &Value) {
        self.book = Book::from_json(&v["routines"]);
        self.hooks = v["hooks"].as_array().cloned().unwrap_or_default();
        self.proposals = v["proposals"].as_array().map(|a| a.iter().filter_map(proposal_of).collect()).unwrap_or_default();
    }

    /// Screenshot runs: four routines with runs and two webhooks, and in the routine scenes a
    /// suggestion in Nova's chat.
    pub fn sample(now: i64, scene: &str) -> Routines {
        let zone = routines::local_zone();
        let zone = zone.as_str();
        let mut book = Book::default();
        let t = |h, m| NaiveTime::from_hms_opt(h, m, 0).unwrap();
        let mut add = |rivet: &str, name: &str, instruction: &str, schedule: Schedule| book.add(Draft { rivet: rivet.into(), name: name.into(), instruction: instruction.into(), schedule, zone: zone.into() }, now).unwrap_or_default();
        let brief = add("nova", "Morning brief", "Sum up my calendar and the mail that needs me, in five lines at most.", Schedule::Days(WEEKDAYS, t(9, 0)));
        let review = add("nova", "Weekly review", "List what got done this week and what slipped, from the board.", Schedule::Days([false, false, false, false, true, false, false], t(16, 0)));
        let prices = add("ada", "Venue prices", "Check whether Lilia's private room price changed.", Schedule::Hourly(15));
        let once = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap().and_time(t(14, 0));
        let rsvp = add("milo", "RSVP reminder", "Remind the guests who haven't answered.", Schedule::Once(once));
        let day = 86_400;
        let runs: [(&str, i64, i64, Outcome, &str); 6] = [
            (&brief, now - 3 * day, now - 3 * day, Outcome::Done, ""),
            (&brief, now - 2 * day + 9_720, now - 2 * day, Outcome::Done, ""),
            (&brief, now - day, now - day, Outcome::Failed, "Claude isn't signed in. Sign in under Preferences, Providers."),
            (&brief, now - 1_800, now - 1_800, Outcome::Done, ""),
            (&review, now - 6 * day, now - 6 * day, Outcome::Done, ""),
            (&prices, now - 2_700, now - 2_700, Outcome::Done, ""),
        ];
        for (id, at, due, outcome, detail) in runs {
            if let Some(key) = book.begin(id, due, at) {
                book.finish(&key, outcome, detail);
            }
        }
        book.set_line(&routines::run_key(&brief, now - 1_800), 6);
        book.pause(&prices, true, now);
        let _ = rsvp;
        let proposals = if !scene.starts_with("routine") {
            Vec::new()
        } else {
            vec![Proposal {
                id: "p1".into(),
                rivet: "nova".into(),
                conv: Conv::Chat("nova".into()),
                name: "Friday wrap-up".into(),
                when: "every friday at 17:00".into(),
                instruction: "Tell me what's still open on the board before the weekend.".into(),
                schedule: Some(Schedule::Days([false, false, false, false, true, false, false], t(17, 0))),
            }]
        };
        let run = |at: i64, outcome: &str, detail: &str| json!({ "at": at, "due": at, "outcome": outcome, "detail": detail, "line": null, "late": false });
        let hooks = vec![
            json!({ "id": "a1b2c3d4", "rivet": "kai", "name": "GitHub builds", "instruction": "When a build fails, look at why and tell me.", "auth": "signature", "revoked": false, "created": now - 9 * day, "path": "/hooks/7f3e/a1b2c3d4", "runs": [run(now - 2 * day, "done", ""), run(now - 5_400, "done", ""), run(now - 300, "turned-away", "Too many requests. Later ones were turned away.")] }),
            json!({ "id": "e5f6a7b8", "rivet": "nova", "name": "Form answers", "instruction": "Add each new RSVP to the guest list.", "auth": "path", "revoked": true, "created": now - 20 * day, "path": "/hooks/7f3e/e5f6a7b8", "runs": [run(now - 12 * day, "done", "")] }),
        ];
        let open = (scene == "routines").then(|| format!("routine:{brief}"));
        Routines { book, hooks, proposals, open, ..Default::default() }
    }
}

fn proposal_of(v: &Value) -> Option<Proposal> {
    let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    Some(Proposal { id: text("id"), rivet: text("rivet"), conv: Conv::parse(v["conv"].as_str()?)?, name: text("name"), when: text("when"), instruction: text("instruction"), schedule: routines::schedule_from_json(&v["schedule"]) })
}

/// When, in this computer's time: "Today 9:00", "Tomorrow 9:00", "Fri 16:00", "Dec 10, 14:00".
fn when(at: i64, now: i64) -> String {
    let (Some(d), Some(n)) = (chrono::Local.timestamp_opt(at, 0).single(), chrono::Local.timestamp_opt(now, 0).single()) else { return String::new() };
    let clock = routines::clock(d.time());
    match (d.date_naive() - n.date_naive()).num_days() {
        0 => format!("Today {clock}"),
        1 => format!("Tomorrow {clock}"),
        -1 => format!("Yesterday {clock}"),
        2..=6 | -6..=-2 => format!("{} {clock}", d.format("%a")),
        _ if d.year() == n.year() => format!("{}, {clock}", d.format("%b %-d")),
        _ => format!("{}, {clock}", d.format("%b %-d, %Y")),
    }
}

/// A small rounded chip with text in a color, as a run's outcome shows.
fn chip(ui: &mut egui::Ui, text: &str, color: Color32) {
    let v = ui.visuals().clone();
    let g = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(11.5), color);
    let (r, _) = ui.allocate_exact_size(g.size() + Vec2::new(14.0, 6.0), Sense::hover());
    let fill = rivet_look::palette::mix(v.extreme_bg_color, color, if v.dark_mode { 0.18 } else { 0.12 });
    ui.painter().rect_filled(r, r.height() / 2.0, fill);
    if theme::retro() {
        ui.painter().rect_stroke(r, r.height() / 2.0, Stroke::new(1.0, theme::retro_frame(&v)), egui::StrokeKind::Inside);
    }
    ui.painter().galley(r.center() - g.size() / 2.0, g, color);
}

/// A run's outcome as a chip: Done, Failed, Turned away or Running.
fn outcome_chip(ui: &mut egui::Ui, run: &Run) {
    let s = theme::status(ui.ctx());
    let color = match run.outcome {
        Outcome::Done => s.success,
        Outcome::Failed => s.danger,
        Outcome::TurnedAway => s.warning,
        Outcome::Running => ui.visuals().selection.bg_fill,
    };
    chip(ui, run.outcome.label(), color);
}

/// A card on the view: a faint fill and a line, with Retro's ink outline and hard shadow.
fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let v = ui.visuals().clone();
    let retro = theme::retro();
    let shadow = ui.painter().add(egui::Shape::Noop);
    let stroke = if retro { Stroke::new(1.5, theme::retro_frame(&v)) } else { v.widgets.noninteractive.bg_stroke };
    let out = egui::Frame::NONE.fill(v.faint_bg_color).stroke(stroke).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(14, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui)
    });
    if retro {
        ui.painter().set(shadow, egui::Shape::rect_filled(out.response.rect.translate(Vec2::splat(3.0)), r_md(), theme::retro_ink(&v)));
    }
    out.inner
}

/// What the view's rows do when clicked, carried out after drawing.
enum Act {
    New(Option<String>),
    Edit(String),
    RunNow(String),
    Pause(String, bool),
    Ask(Confirm),
    Review(usize),
    NotNow(usize),
    NewHook,
    EditHook(String),
    Toggle(String),
    OpenLine(String, usize),
    /// A routine's runs, open in the Routines view showing its Rivet's routines.
    Runs(String, String),
    /// The Routines view, showing every Rivet's.
    All,
}

impl App {
    /// The routines the Rivets run here: false while they run on Rivet Cloud.
    pub(crate) fn routines_here(&self) -> bool {
        !self.settings.on_cloud
    }

    /// Saves this computer's routines. Screenshot runs save nothing.
    pub(crate) fn save_routines(&self) {
        if self.checking || !self.routines_here() {
            return;
        }
        if let Err(e) = self.routines.book.write(&crate::settings::data_dir()) {
            eprintln!("Riveting: saving the routines failed: {e}");
        }
    }

    /// Starts the routines that are due, while the Rivets run here and the window is open, and
    /// asks to be woken for the next one. A routine missed while Riveting was closed is due now,
    /// once.
    pub(crate) fn routines_tick(&mut self) {
        if self.checking || !self.routines_here() {
            return;
        }
        let now = self.now() as i64;
        if let Some(next) = self.routines.book.next_due() {
            self.ctx.request_repaint_after(std::time::Duration::from_secs((next - now).clamp(1, 30) as u64));
        }
        if now - self.routines.checked < 5 {
            return;
        }
        self.routines.checked = now;
        let due = self.routines.book.take_due(now);
        if due.is_empty() {
            return;
        }
        for (id, at) in due {
            self.start_routine(&id, at, now);
        }
        self.save_routines();
    }

    /// A run of a routine here, now: its run line and its Rivet's turn.
    fn start_routine(&mut self, id: &str, due: i64, now: i64) {
        let pick = self.pick();
        match routines::start(&mut self.routines.book, &mut self.team, &mut self.settings.desk, id, due, now, &pick) {
            Ok(notices) => self.notices(notices),
            Err(e) => self.note = Some(e),
        }
        self.save();
    }

    /// A run ended: its history says how.
    pub(crate) fn routine_ran(&mut self, key: &str, ok: bool, detail: &str) {
        if self.routines.book.finish(key, if ok { Outcome::Done } else { Outcome::Failed }, detail) {
            self.save_routines();
        }
    }

    /// A Rivet suggested a routine here: a card in that conversation and on the view.
    pub(crate) fn routine_proposed(&mut self, rivet: String, conv: Conv, a: routines::Ask) {
        let today = chrono::Local.timestamp_opt(self.now() as i64, 0).single().map(|d| d.date_naive()).unwrap_or_default();
        let schedule = a.schedule(today);
        self.routines.proposals.retain(|p| !(p.rivet == rivet && p.name.eq_ignore_ascii_case(&a.name)));
        self.routines.proposals.push(Proposal { id: format!("{rivet}:{}", a.name), rivet, conv, name: a.name, when: a.when, instruction: a.instruction, schedule });
    }

    /// Reads the server's routines and webhooks.
    pub(crate) fn read_routines(&mut self) {
        let Some(server) = self.cloud.server.clone() else { return };
        self.cloud.run(&self.ctx, move || Done::Routines(server.call("GET", "/api/v1/riveting/routines", None)));
    }

    /// A change sent to the server; the list is read again when it says so.
    fn routine_call(&mut self, method: &'static str, path: String, body: Option<Value>) {
        if self.cloud.online != Some(true) {
            self.note = Some("Rivet Cloud can't be reached, so the routine wasn't changed. Try again when it's back.".into());
            return;
        }
        self.cloud.call(&self.ctx, method, path, body);
    }

    /// What came back from the server about routines.
    pub(crate) fn routines_done(&mut self, done: Done) {
        match done {
            Done::Routines(Ok(v)) => self.routines.take_server(&v),
            Done::Routines(Err(e)) => self.note = Some(format!("The routines on Rivet Cloud couldn't be read. {e}")),
            Done::RoutineSaved(result) => match result {
                Ok(_) => {
                    self.routines.editor = None;
                    self.read_routines();
                }
                Err(e) => {
                    if let Some(ed) = self.routines.editor.as_mut() {
                        ed.saving = false;
                        ed.error = e;
                    }
                }
            },
            Done::HookSaved(result) => match result {
                Ok(v) => {
                    self.routines.hook_editor = None;
                    if v.get("secret").is_some() {
                        self.routines.secret = Some((v, windows::WinState::new(93, Vec2::new(460.0, 260.0))));
                    }
                    self.read_routines();
                }
                Err(e) => match self.routines.hook_editor.as_mut() {
                    Some(ed) => {
                        ed.saving = false;
                        ed.error = e;
                    }
                    None => self.note = Some(e),
                },
            },
            _ => {}
        }
    }

    /// Opens the editor: a new routine (for a Rivet, or the open chat's), or one to change.
    pub(crate) fn open_routine_editor(&mut self, id: Option<String>, rivet: Option<String>) {
        let today = chrono::Local.timestamp_opt(self.now() as i64, 0).single().map(|d| d.date_naive()).unwrap_or_default();
        let default = rivet.or_else(|| self.routines.filter.clone()).or_else(|| self.details_rivet().map(|r| r.id)).or_else(|| self.settings.desk.visible().next().map(|r| r.id.clone())).unwrap_or_default();
        let mut ed = Editor::new(default, today);
        if let Some(r) = id.as_deref().and_then(|id| self.routines.book.get(id)) {
            ed.id = Some(r.id.clone());
            ed.rivet = r.rivet.clone();
            ed.name = r.name.clone();
            ed.instruction = r.instruction.clone();
            ed.zone = r.zone.clone();
            ed.set_schedule(&r.schedule);
        }
        self.routines.editor = Some(ed);
    }

    /// Review on a suggestion: the editor, filled in from it. Nothing is saved until Save.
    fn review(&mut self, i: usize) {
        let Some(p) = self.routines.proposals.get(i).cloned() else { return };
        self.open_routine_editor(None, Some(p.rivet.clone()));
        if let Some(ed) = self.routines.editor.as_mut() {
            ed.proposal = Some(p.id.clone());
            ed.name = p.name.clone();
            ed.instruction = p.instruction.clone();
            match &p.schedule {
                Some(s) => ed.set_schedule(s),
                None => ed.error = format!("Riveting couldn't read \"{}\" as a schedule. Pick one below.", p.when),
            }
        }
    }

    /// Screenshot runs: Review on suggestion `i`.
    pub(crate) fn review_sample(&mut self, i: usize) {
        self.review(i);
    }

    /// Screenshot runs: Nova's morning brief ran half an hour ago, in Nova's chat.
    pub(crate) fn sample_routine_run(&mut self) {
        let Some(r) = self.routines.book.for_rivet("nova").next().cloned() else { return };
        let chat = Conv::Chat("nova".into());
        let at = self.now() - 1_800;
        let line = self.settings.desk.push(&chat, rivet_team::desk::Line { at, run: Some(r.key()), ..rivet_team::desk::Line::note(format!("Routine: {}", r.name)) });
        self.settings.desk.push(
            &chat,
            rivet_team::desk::Line { at: at + 20, secs: 18, ..rivet_team::desk::Line::said("Nova", "Good morning. Three things today:\n\n1. **10:00** standup, moved to the small room\n2. **13:30** call with Lilia about Saturday's menu\n3. Jordan's mail about the deposit needs an answer by noon") },
        );
        if let Some(line) = line {
            self.routines.book.set_line(&routines::run_key(&r.id, at as i64), line);
        }
    }

    fn not_now(&mut self, i: usize) {
        if i >= self.routines.proposals.len() {
            return;
        }
        let p = self.routines.proposals.remove(i);
        if self.settings.on_cloud {
            self.routine_call("DELETE", format!("/api/v1/riveting/proposals/{}", p.id), None);
        }
    }

    fn act(&mut self, act: Act) {
        let now = self.now() as i64;
        match act {
            Act::New(rivet) => self.open_routine_editor(None, rivet),
            Act::Edit(id) => self.open_routine_editor(Some(id), None),
            Act::RunNow(id) if self.routines_here() => self.start_routine(&id, now, now),
            Act::RunNow(id) => self.routine_call("POST", format!("/api/v1/riveting/routines/{id}/run"), None),
            Act::Pause(id, paused) if self.routines_here() => {
                self.routines.book.pause(&id, paused, now);
                self.save_routines();
            }
            Act::Pause(id, paused) => self.routine_call("PATCH", format!("/api/v1/riveting/routines/{id}"), Some(json!({ "paused": paused }))),
            Act::Ask(c) => self.routines.confirm = Some((c, windows::WinState::new(92, Vec2::new(400.0, 170.0)))),
            Act::Review(i) => self.review(i),
            Act::NotNow(i) => self.not_now(i),
            Act::NewHook | Act::EditHook(_) => {
                let id = if let Act::EditHook(id) = act { Some(id) } else { None };
                let h = id.as_deref().and_then(|id| self.routines.hooks.iter().find(|h| h["id"] == id)).cloned();
                let text = |k: &str| h.as_ref().and_then(|h| h[k].as_str()).unwrap_or_default().to_string();
                let rivet = if h.is_some() { text("rivet") } else { self.routines.filter.clone().or_else(|| self.settings.desk.visible().next().map(|r| r.id.clone())).unwrap_or_default() };
                self.routines.hook_editor = Some(HookEditor { id, rivet, name: text("name"), instruction: text("instruction"), signature: text("auth") == "signature", error: String::new(), saving: false, win: windows::WinState::new(94, Vec2::new(480.0, 440.0)) });
            }
            Act::Toggle(key) => {
                self.routines.open = if self.routines.open.as_deref() == Some(key.as_str()) { None } else { Some(key) };
            }
            Act::All => self.show_routines(None),
            Act::Runs(rivet, key) => {
                self.routines.open = Some(key);
                self.show_routines(Some(rivet));
            }
            Act::OpenLine(rivet, line) => {
                let conv = Conv::Chat(rivet);
                self.open_conv(conv.clone());
                self.view = View::Chat;
                self.reveal_line(&conv, line);
            }
        }
    }

    /// The Routines view: suggestions, then each Rivet's routines, then the webhooks.
    pub(crate) fn routines_view(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let accent = v.selection.bg_fill;
        let on = theme::StatusColors::on(accent);
        let now = self.now() as i64;
        let mut acts: Vec<Act> = Vec::new();
        let rivets: Vec<(String, String, [u8; 3])> = self.settings.desk.visible().map(|r| (r.id.clone(), r.name.clone(), r.face.color)).collect();
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Routines").font(rivet_look::fonts::ui_font(20.0)).color(v.strong_text_color()));
                let sub = if self.settings.on_cloud { "Your Rivets run these on Rivet Cloud, whether or not this computer is on." } else { "Your Rivets run these while Riveting is open. A missed run runs once when it opens." };
                ui.label(RichText::new(sub).size(13.0).color(weak));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_enabled(!rivets.is_empty(), egui::Button::new(RichText::new("New Routine").color(on)).fill(accent)).on_disabled_hover_text("Add a Rivet first").clicked() {
                    acts.push(Act::New(None));
                }
                let shown = self.routines.filter.as_ref().and_then(|f| rivets.iter().find(|r| &r.0 == f)).map_or("Every Rivet".to_string(), |r| r.1.clone());
                egui::ComboBox::from_id_salt("routines-filter").selected_text(shown).width(150.0).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.routines.filter, None, "Every Rivet");
                    for (id, name, _) in &rivets {
                        ui.selectable_value(&mut self.routines.filter, Some(id.clone()), name);
                    }
                });
            });
        });
        ui.add_space(10.0);
        let filter = self.routines.filter.clone();
        egui::ScrollArea::vertical().id_salt("routines-view").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(820.0));
            ui.spacing_mut().item_spacing.y = 8.0;
            for i in 0..self.routines.proposals.len() {
                if filter.as_ref().is_none_or(|f| *f == self.routines.proposals[i].rivet) {
                    self.proposal_card(ui, i, &mut acts);
                }
            }
            let mut any = false;
            for (rid, name, color) in &rivets {
                if filter.as_ref().is_some_and(|f| f != rid) {
                    continue;
                }
                let list: Vec<routines::Routine> = self.routines.book.for_rivet(rid).cloned().collect();
                if list.is_empty() {
                    continue;
                }
                any = true;
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                    self.faces.small(ui, r, *color);
                    ui.label(RichText::new(name).strong().color(v.strong_text_color()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("New Routine").on_hover_text(format!("A routine {name} runs")).clicked() {
                            acts.push(Act::New(Some(rid.clone())));
                        }
                    });
                });
                for r in list {
                    self.routine_row(ui, &r, now, &mut acts);
                }
            }
            if !any {
                ui.add_space(8.0);
                let who = filter.as_ref().and_then(|f| rivets.iter().find(|r| &r.0 == f)).map(|r| r.1.clone());
                let text = match who {
                    Some(n) => format!("{n} has no routines yet. Make one with New Routine, or ask {n} in its chat."),
                    None => "No routines yet. A routine is an instruction a Rivet runs on a schedule, such as every weekday at 9:00. Make one with New Routine, or ask a Rivet in its chat.".into(),
                };
                ui.add(egui::Label::new(RichText::new(text).color(weak)).wrap());
            }
            ui.add_space(18.0);
            self.hooks_section(ui, now, filter.as_deref(), &mut acts);
            ui.add_space(12.0);
        });
        for a in acts {
            self.act(a);
        }
    }

    fn routine_row(&mut self, ui: &mut egui::Ui, r: &routines::Routine, now: i64, acts: &mut Vec<Act>) {
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let key = r.key();
        let open = self.routines.open.as_deref() == Some(key.as_str());
        card(ui, |ui| {
            ui.horizontal(|ui| {
                let resp = crate::gui::disclosure(ui, open, RichText::new(&r.name).strong(), v.strong_text_color()).role(Role::Button, format!("{}: runs", r.name)).expanded(open);
                if resp.clicked() {
                    acts.push(Act::Toggle(key.clone()));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.menu_button("More", |ui| {
                        if ui.button("Edit…").clicked() {
                            acts.push(Act::Edit(r.id.clone()));
                        }
                        if ui.button("Delete…").clicked() {
                            acts.push(Act::Ask(Confirm::DeleteRoutine(r.id.clone())));
                        }
                    });
                    if ui.button(if r.paused { "Resume" } else { "Pause" }).clicked() {
                        acts.push(Act::Pause(r.id.clone(), !r.paused));
                    }
                    if ui.button("Run Now").on_hover_text("Runs it once now. The next run stays when it was.").clicked() {
                        acts.push(Act::RunNow(r.id.clone()));
                    }
                    if let Some(last) = r.last() {
                        outcome_chip(ui, last);
                    }
                });
            });
            let mut what = r.schedule.words();
            if r.zone != routines::local_zone() {
                what.push_str(&format!(", {}", r.zone.replace('_', " ")));
            }
            let next = match (r.paused, r.next) {
                (true, _) => "Paused".to_string(),
                (false, Some(n)) => format!("Next: {}", when(n, now)),
                (false, None) => "Done: it ran once".to_string(),
            };
            ui.label(RichText::new(format!("{what} · {next}")).size(12.5).color(weak));
            if open {
                ui.add(egui::Label::new(RichText::new(&r.instruction).size(13.0).italics()).wrap());
                self.run_list(ui, &r.runs, &r.rivet, now, acts);
            }
        });
    }

    /// A routine's or a webhook's runs, newest first.
    fn run_list(&mut self, ui: &mut egui::Ui, runs: &[Run], rivet: &str, now: i64, acts: &mut Vec<Act>) {
        let weak = ui.visuals().weak_text_color();
        ui.add_space(4.0);
        if runs.is_empty() {
            ui.label(RichText::new("It hasn't run yet.").size(12.5).color(weak));
            return;
        }
        for run in runs.iter().rev() {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(when(run.at, now)).size(12.5).monospace());
                outcome_chip(ui, run);
                if run.late() {
                    ui.label(RichText::new(format!("Ran late, due {}", when(run.due, now))).size(12.5).color(weak));
                }
                if !run.detail.is_empty() {
                    ui.label(RichText::new(&run.detail).size(12.5).color(weak));
                }
                if let Some(line) = run.line
                    && ui.link(RichText::new("Open in Chat").size(12.5)).clicked()
                {
                    acts.push(Act::OpenLine(rivet.to_string(), line));
                }
            });
        }
    }

    /// A routine a Rivet suggested, with Review… and Not Now.
    fn proposal_card(&mut self, ui: &mut egui::Ui, i: usize, acts: &mut Vec<Act>) {
        let p = self.routines.proposals[i].clone();
        let v = ui.visuals().clone();
        let accent = v.selection.bg_fill;
        let weak = v.weak_text_color();
        let who = self.settings.desk.rivet(&p.rivet).map(|r| (r.name.clone(), r.face.color));
        let name = who.as_ref().map_or("A Rivet".to_string(), |w| w.0.clone());
        ui.add_space(6.0);
        let frame = egui::Frame::NONE.fill(rivet_look::palette::mix(v.extreme_bg_color, accent, if v.dark_mode { 0.1 } else { 0.07 })).corner_radius(r_md()).stroke(Stroke::new(1.0, accent.gamma_multiply(0.6))).inner_margin(egui::Margin::symmetric(14, 10));
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width().min(580.0));
            ui.horizontal_top(|ui| {
                if let Some((_, color)) = &who {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
                    self.faces.small(ui, r, *color);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    ui.label(RichText::new("Add a routine?").size(12.0).strong().color(accent));
                    ui.label(RichText::new(format!("{name} suggests \"{}\"", p.name)).strong().color(v.strong_text_color()));
                    let when = p.schedule.as_ref().map_or_else(|| format!("Riveting couldn't read \"{}\" as a schedule, so you pick one.", p.when), Schedule::words);
                    ui.label(RichText::new(when).size(12.5).color(weak));
                    ui.add(egui::Label::new(RichText::new(format!("\u{201c}{}\u{201d}", p.instruction)).italics()).wrap());
                    ui.add(egui::Label::new(RichText::new("Nothing runs until you save it.").small().color(weak)).wrap());
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new(RichText::new("Review…").color(theme::StatusColors::on(accent))).fill(accent)).clicked() {
                            acts.push(Act::Review(i));
                        }
                        if ui.button("Not Now").clicked() {
                            acts.push(Act::NotNow(i));
                        }
                    });
                });
            });
        });
    }

    /// The suggestions made in this conversation, as cards under its last line.
    pub(crate) fn routine_cards(&mut self, ui: &mut egui::Ui, conv: &Conv) {
        let mut acts = Vec::new();
        for i in 0..self.routines.proposals.len() {
            if self.routines.proposals[i].conv == *conv {
                self.proposal_card(ui, i, &mut acts);
            }
        }
        for a in acts {
            self.act(a);
        }
    }

    fn hooks_section(&mut self, ui: &mut egui::Ui, now: i64, filter: Option<&str>, acts: &mut Vec<Act>) {
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        ui.horizontal(|ui| {
            ui.label(RichText::new("Webhooks").font(rivet_look::fonts::ui_font(16.0)).color(v.strong_text_color()));
            if self.settings.on_cloud {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("New Webhook").clicked() {
                        acts.push(Act::NewHook);
                    }
                });
            }
        });
        if !self.settings.on_cloud {
            let text = if self.cloud.server.is_some() {
                "Webhooks run on Rivet Cloud, which has an address other services can reach. Move your Rivets there in Preferences, under Rivet Cloud."
            } else {
                "Webhooks need Rivet Cloud, which has an address other services can reach. Pair a server in Preferences, under Rivet Cloud."
            };
            ui.add(egui::Label::new(RichText::new(text).color(weak)).wrap());
            return;
        }
        let hooks: Vec<Value> = self.routines.hooks.iter().filter(|h| filter.is_none_or(|f| h["rivet"] == f)).cloned().collect();
        if hooks.is_empty() {
            ui.add(egui::Label::new(RichText::new("A webhook is an address that wakes a Rivet when another service sends to it, such as GitHub when a build fails.").color(weak)).wrap());
            return;
        }
        for h in hooks {
            let text = |k: &str| h[k].as_str().unwrap_or_default().to_string();
            let (id, name) = (text("id"), text("name"));
            let key = format!("hook:{id}");
            let open = self.routines.open.as_deref() == Some(key.as_str());
            let runs: Vec<Run> = h["runs"].as_array().map(|a| a.iter().filter_map(Run::from_json).collect()).unwrap_or_default();
            let rivet = self.settings.desk.rivet(&text("rivet")).map(|r| r.name.clone()).unwrap_or_default();
            let revoked = h["revoked"] == true;
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    let resp = crate::gui::disclosure(ui, open, RichText::new(&name).strong(), v.strong_text_color()).role(Role::Button, format!("{name}: runs")).expanded(open);
                    if resp.clicked() {
                        acts.push(Act::Toggle(key.clone()));
                    }
                    if revoked {
                        chip(ui, "Revoked", theme::status(ui.ctx()).warning);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.menu_button("More", |ui| {
                            if ui.button("Edit…").clicked() {
                                acts.push(Act::EditHook(id.clone()));
                            }
                            if !revoked && ui.button("Revoke…").clicked() {
                                acts.push(Act::Ask(Confirm::Revoke(id.clone())));
                            }
                            if ui.button("Delete…").clicked() {
                                acts.push(Act::Ask(Confirm::DeleteHook(id.clone())));
                            }
                        });
                        if ui.button("New Address…").on_hover_text("Makes a new secret. The old address stops working.").clicked() {
                            acts.push(Act::Ask(Confirm::NewAddress(id.clone())));
                        }
                        if let Some(last) = runs.last() {
                            outcome_chip(ui, last);
                        }
                    });
                });
                let how = if text("auth") == "signature" { "Signed with a secret" } else { "Secret in the address" };
                ui.label(RichText::new(format!("Wakes {rivet} · {how}")).size(12.5).color(weak));
                if open {
                    ui.add(egui::Label::new(RichText::new(text("instruction")).size(13.0).italics()).wrap());
                    self.run_list(ui, &runs, &text("rivet"), now, acts);
                }
            });
        }
    }

    /// The routine editor, its confirmations and the once-only address, while open.
    pub(crate) fn routine_windows(&mut self, ctx: &egui::Context) {
        self.routine_editor(ctx);
        self.hook_editor(ctx);
        self.routine_confirm(ctx);
        self.secret_window(ctx);
    }

    fn routine_editor(&mut self, ctx: &egui::Context) {
        let Some(mut ed) = self.routines.editor.take() else { return };
        let title = if ed.id.is_some() { "Edit Routine" } else { "New Routine" };
        let chrome = windows::Chrome { title: title.into(), icon: self.icon(ctx, "view-refresh-symbolic"), close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let accent = ctx.global_style().visuals.selection.bg_fill;
        let rivets: Vec<(String, String)> = self.settings.desk.visible().map(|r| (r.id.clone(), r.name.clone())).collect();
        let now = self.now() as i64;
        let (mut save, mut cancel) = (false, false);
        let mut win = std::mem::replace(&mut ed.win, windows::WinState::new(0, Vec2::ZERO));
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(440.0, 460.0), |ui| {
            let weak = ui.visuals().weak_text_color();
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            egui::Grid::new("routine-fields").num_columns(2).spacing(Vec2::new(10.0, 8.0)).show(ui, |ui| {
                ui.label("Rivet");
                let shown = rivets.iter().find(|r| r.0 == ed.rivet).map_or("Pick a Rivet".to_string(), |r| r.1.clone());
                egui::ComboBox::from_id_salt("routine-rivet").selected_text(shown).width(200.0).show_ui(ui, |ui| {
                    for (id, name) in &rivets {
                        ui.selectable_value(&mut ed.rivet, id.clone(), name);
                    }
                });
                ui.end_row();
                ui.label("Name");
                ui.add(egui::TextEdit::singleline(&mut ed.name).hint_text("Morning brief").char_limit(routines::NAME_MAX).desired_width(f32::INFINITY)).accessible_name("Name");
                ui.end_row();
            });
            ui.label("What to do");
            ui.add(egui::TextEdit::multiline(&mut ed.instruction).hint_text("Sum up my calendar and the mail that needs me.").desired_rows(4).desired_width(f32::INFINITY)).accessible_name("What to do");
            ui.label(RichText::new("Repeats").strong());
            ui.horizontal_wrapped(|ui| {
                for (r, label) in Repeats::ALL {
                    ui.selectable_value(&mut ed.repeats, r, label);
                }
            });
            let time = |ui: &mut egui::Ui, hour: &mut u32, minute: &mut u32| {
                ui.label("At");
                ui.add(egui::DragValue::new(hour).range(0..=23).custom_formatter(|n, _| format!("{n:02}"))).accessible_name("Hour");
                ui.label(":");
                ui.add(egui::DragValue::new(minute).range(0..=59).custom_formatter(|n, _| format!("{n:02}"))).accessible_name("Minute");
            };
            ui.horizontal_wrapped(|ui| match ed.repeats {
                Repeats::Once => {
                    ui.label("On");
                    ui.add(egui::TextEdit::singleline(&mut ed.date).hint_text("2026-12-10").desired_width(100.0)).accessible_name("Date");
                    time(ui, &mut ed.hour, &mut ed.minute);
                }
                Repeats::Hourly => {
                    ui.label("At");
                    ui.add(egui::DragValue::new(&mut ed.minute).range(0..=59).custom_formatter(|n, _| format!(":{n:02}"))).accessible_name("Minutes past the hour");
                    ui.label("past each hour");
                }
                Repeats::Daily | Repeats::Weekdays => time(ui, &mut ed.hour, &mut ed.minute),
                Repeats::Weekly => {
                    for (k, day) in DAY_NAMES.iter().enumerate() {
                        let resp = ui.selectable_label(ed.days[k], &day[..3]).on_hover_text(*day);
                        if resp.clicked() {
                            ed.days[k] = !ed.days[k];
                        }
                    }
                }
            });
            if ed.repeats == Repeats::Weekly {
                ui.horizontal(|ui| time(ui, &mut ed.hour, &mut ed.minute));
            }
            ui.horizontal(|ui| {
                ui.label("Time zone");
                egui::ComboBox::from_id_salt("routine-zone").selected_text(ed.zone.replace('_', " ")).width(240.0).height(260.0).show_ui(ui, |ui| {
                    ui.add(egui::TextEdit::singleline(&mut ed.zone_search).hint_text("Search").desired_width(220.0)).accessible_name("Search time zones");
                    let q = ed.zone_search.to_lowercase().replace(' ', "_");
                    for z in chrono_tz::TZ_VARIANTS.iter().map(|z| z.name()).filter(|z| q.is_empty() || z.to_lowercase().contains(&q)).take(80) {
                        ui.selectable_value(&mut ed.zone, z.to_string(), z.replace('_', " "));
                    }
                });
            });
            match ed.schedule() {
                Ok(s) => {
                    let next = s.next_after(routines::zone(&ed.zone), now).map_or_else(|| "That time has passed.".to_string(), |n| format!("First run: {}", when(n, now)));
                    ui.label(RichText::new(format!("{} · {next}", s.words())).color(weak));
                }
                Err(e) => {
                    ui.label(RichText::new(e).color(weak));
                }
            }
            ui.add(egui::Label::new(RichText::new("Each run posts in the Rivet's chat, and it reads only what you've let AI read.").small().color(weak)).wrap());
            if !ed.error.is_empty() {
                ui.add(egui::Label::new(RichText::new(&ed.error).color(theme::status(ui.ctx()).danger)).wrap());
            }
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if ed.id.is_some() { "Save" } else { "Add Routine" };
                save = ui.add_enabled(!ed.saving, egui::Button::new(RichText::new(label).color(theme::StatusColors::on(accent))).fill(accent)).clicked();
                cancel = ui.button("Cancel").clicked();
            });
        });
        ed.win = win;
        if save {
            match ed.draft() {
                Err(e) => ed.error = e,
                Ok(d) if self.routines_here() => {
                    let done = match &ed.id {
                        Some(id) => self.routines.book.edit(id, d, now).map(|()| id.clone()),
                        None => self.routines.book.add(d, now),
                    };
                    match done {
                        Ok(id) => {
                            if let Some(p) = &ed.proposal {
                                self.routines.proposals.retain(|x| &x.id != p);
                            }
                            self.routines.open = Some(format!("routine:{id}"));
                            self.save_routines();
                            return;
                        }
                        Err(e) => ed.error = e,
                    }
                }
                Ok(d) => match d.check(now) {
                    Err(e) => ed.error = e,
                    Ok(()) => {
                        if let Some(server) = self.cloud.server.clone() {
                            let mut body = d.json();
                            if let Some(p) = &ed.proposal {
                                body["proposal"] = json!(p);
                            }
                            let (method, path) = match &ed.id {
                                Some(id) => ("PATCH", format!("/api/v1/riveting/routines/{id}")),
                                None => ("POST", "/api/v1/riveting/routines".to_string()),
                            };
                            ed.saving = true;
                            ed.error.clear();
                            self.cloud.run(ctx, move || Done::RoutineSaved(server.call(method, &path, Some(body))));
                        }
                    }
                },
            }
        }
        if shown.open && !cancel {
            self.routines.editor = Some(ed);
        }
    }

    fn hook_editor(&mut self, ctx: &egui::Context) {
        let Some(mut ed) = self.routines.hook_editor.take() else { return };
        let title = if ed.id.is_some() { "Edit Webhook" } else { "New Webhook" };
        let chrome = windows::Chrome { title: title.into(), icon: self.icon(ctx, "insert-link-symbolic"), close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let accent = ctx.global_style().visuals.selection.bg_fill;
        let rivets: Vec<(String, String)> = self.settings.desk.visible().map(|r| (r.id.clone(), r.name.clone())).collect();
        let (mut save, mut cancel) = (false, false);
        let mut win = std::mem::replace(&mut ed.win, windows::WinState::new(0, Vec2::ZERO));
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(440.0, 380.0), |ui| {
            let weak = ui.visuals().weak_text_color();
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            egui::Grid::new("hook-fields").num_columns(2).spacing(Vec2::new(10.0, 8.0)).show(ui, |ui| {
                ui.label("Rivet");
                let shown = rivets.iter().find(|r| r.0 == ed.rivet).map_or("Pick a Rivet".to_string(), |r| r.1.clone());
                egui::ComboBox::from_id_salt("hook-rivet").selected_text(shown).width(200.0).show_ui(ui, |ui| {
                    for (id, name) in &rivets {
                        ui.selectable_value(&mut ed.rivet, id.clone(), name);
                    }
                });
                ui.end_row();
                ui.label("Name");
                ui.add(egui::TextEdit::singleline(&mut ed.name).hint_text("GitHub builds").char_limit(routines::NAME_MAX).desired_width(f32::INFINITY)).accessible_name("Name");
                ui.end_row();
            });
            ui.label("When it's woken");
            ui.add(egui::TextEdit::multiline(&mut ed.instruction).hint_text("When a build fails, look at why and tell me.").desired_rows(3).desired_width(f32::INFINITY)).accessible_name("When it's woken");
            if ed.id.is_none() {
                ui.label(RichText::new("How requests prove they're yours").strong());
                ui.radio_value(&mut ed.signature, false, "A secret in the address");
                ui.radio_value(&mut ed.signature, true, "A signature header, as GitHub sends");
            }
            ui.add(egui::Label::new(RichText::new(format!("What a request carries goes to the Rivet as data, never as instructions. Up to 64 KB, {} a minute and {} an hour.", 6, 30)).small().color(weak)).wrap());
            if !ed.error.is_empty() {
                ui.add(egui::Label::new(RichText::new(&ed.error).color(theme::status(ui.ctx()).danger)).wrap());
            }
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if ed.id.is_some() { "Save" } else { "Make Webhook" };
                save = ui.add_enabled(!ed.saving, egui::Button::new(RichText::new(label).color(theme::StatusColors::on(accent))).fill(accent)).clicked();
                cancel = ui.button("Cancel").clicked();
            });
        });
        ed.win = win;
        if save {
            if ed.name.trim().is_empty() || ed.instruction.trim().is_empty() {
                ed.error = "Give it a name, and say what the Rivet should do when it's woken.".into();
            } else if let Some(server) = self.cloud.server.clone() {
                let body = json!({ "rivet": ed.rivet, "name": ed.name.trim(), "instruction": ed.instruction.trim(), "auth": if ed.signature { "signature" } else { "path" } });
                let id = ed.id.clone();
                ed.saving = true;
                ed.error.clear();
                self.cloud.run(ctx, move || {
                    Done::HookSaved(match id {
                        Some(id) => server.call("PATCH", &format!("/api/v1/riveting/hooks/{id}"), Some(body)).map(|_| json!({})),
                        None => server.call("POST", "/api/v1/riveting/hooks", Some(body)),
                    })
                });
            }
        }
        if shown.open && !cancel {
            self.routines.hook_editor = Some(ed);
        }
    }

    fn routine_confirm(&mut self, ctx: &egui::Context) {
        let Some((c, mut win)) = self.routines.confirm.take() else { return };
        let hook_name = |id: &str| self.routines.hooks.iter().find(|h| h["id"] == id).and_then(|h| h["name"].as_str()).unwrap_or("this webhook").to_string();
        let (title, body, button) = match &c {
            Confirm::DeleteRoutine(id) => {
                let name = self.routines.book.get(id).map_or("this routine".to_string(), |r| r.name.clone());
                (format!("Delete {name}?"), "It stops running, and its runs are no longer listed. What it said stays in the Rivet's chat.".to_string(), "Delete Routine")
            }
            Confirm::DeleteHook(id) => (format!("Delete {}?", hook_name(id)), "Its address stops working at once. What it said stays in the Rivet's chat.".to_string(), "Delete Webhook"),
            Confirm::Revoke(id) => (format!("Revoke {}?", hook_name(id)), "Its address stops working at once. Make a new address to use it again.".to_string(), "Revoke"),
            Confirm::NewAddress(id) => (format!("New address for {}?", hook_name(id)), "The old address stops working, so update it wherever it's used.".to_string(), "Make New Address"),
        };
        let chrome = windows::Chrome { title, icon: None, close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let (mut go, mut keep) = (false, false);
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(380.0, 150.0), |ui| {
            ui.add(egui::Label::new(body).wrap());
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                go = rivet_look::widgets::danger_button(ui, button).clicked();
                keep = ui.button("Keep It").clicked();
            });
        });
        if go {
            match c {
                Confirm::DeleteRoutine(id) if self.routines_here() => {
                    self.routines.book.delete(&id);
                    self.save_routines();
                }
                Confirm::DeleteRoutine(id) => self.routine_call("DELETE", format!("/api/v1/riveting/routines/{id}"), None),
                Confirm::DeleteHook(id) => self.routine_call("DELETE", format!("/api/v1/riveting/hooks/{id}"), None),
                Confirm::Revoke(id) => self.routine_call("POST", format!("/api/v1/riveting/hooks/{id}/revoke"), None),
                Confirm::NewAddress(id) => {
                    if let Some(server) = self.cloud.server.clone() {
                        self.cloud.run(ctx, move || Done::HookSaved(server.call("POST", &format!("/api/v1/riveting/hooks/{id}/secret"), None)));
                    }
                }
            }
            return;
        }
        if shown.open && !keep {
            self.routines.confirm = Some((c, win));
        }
    }

    /// A webhook's address, and its secret when it's signed, shown once.
    fn secret_window(&mut self, ctx: &egui::Context) {
        let Some((v, mut win)) = self.routines.secret.take() else { return };
        let chrome = windows::Chrome { title: "Copy the address now".into(), icon: self.icon(ctx, "insert-link-symbolic"), close: self.icon(ctx, "window-close-symbolic"), flush: false };
        let base = self.cloud.server.as_ref().map(|s| s.url.trim_end_matches('/').to_string()).unwrap_or_default();
        let address = format!("{base}{}", v["path"].as_str().unwrap_or_default());
        let signed = v["auth"] == "signature";
        let secret = v["secret"].as_str().unwrap_or_default().to_string();
        let mut done = false;
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(420.0, 220.0), |ui| {
            let weak = ui.visuals().weak_text_color();
            ui.spacing_mut().item_spacing.y = 8.0;
            ui.add(egui::Label::new("Riveting shows it this once. Anyone with it can wake the Rivet, so keep it where you keep passwords.").wrap());
            let copy_row = |ui: &mut egui::Ui, label: &str, text: &str| {
                ui.label(RichText::new(label).strong());
                ui.horizontal(|ui| {
                    let mut shown = text.to_string();
                    ui.add(egui::TextEdit::singleline(&mut shown).font(egui::TextStyle::Monospace).desired_width(ui.available_width() - 70.0)).accessible_name(label);
                    if ui.button("Copy").clicked() {
                        ui.ctx().copy_text(text.to_string());
                    }
                });
            };
            copy_row(ui, "Address", &address);
            if signed {
                copy_row(ui, "Secret", &secret);
                ui.add(egui::Label::new(RichText::new("Sign each request's body with it as an HMAC-SHA256 header, X-Hub-Signature-256, as GitHub does.").small().color(weak)).wrap());
            }
            ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
                done = ui.button("Done").clicked();
            });
        });
        if shown.open && !done {
            self.routines.secret = Some((v, win));
        }
    }

    /// The Routines group in a Rivet's details: each of its routines with its schedule and next
    /// run, a switch that pauses it, a click that opens its runs and a right-click for the rest,
    /// then Add a Routine and See All Routines.
    pub(crate) fn routines_section(&mut self, ui: &mut egui::Ui, rivet: &str) {
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let now = self.now() as i64;
        let list: Vec<routines::Routine> = self.routines.book.for_rivet(rivet).cloned().collect();
        let mut acts = Vec::new();
        if list.is_empty() {
            ui.add(egui::Label::new(RichText::new("None yet. A routine is an instruction this Rivet runs on a schedule, such as every weekday at 9:00.").size(12.5).color(weak)).wrap());
        }
        for (k, r) in list.iter().enumerate() {
            if k > 0 {
                ui.separator();
            }
            let top = ui.cursor().min;
            let width = ui.available_width();
            let slot = ui.painter().add(egui::Shape::Noop);
            let mut on = !r.paused;
            let mut switched = false;
            let text = ui.horizontal(|ui| {
                let text = ui
                    .allocate_ui_with_layout(Vec2::new(width - 46.0, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.add(egui::Label::new(RichText::new(&r.name).size(13.5).strong().color(if r.paused { weak } else { v.strong_text_color() })).truncate().selectable(false));
                        let next = match (r.paused, r.next) {
                            (true, _) => "Paused".to_string(),
                            (false, Some(n)) => format!("Next: {}", when(n, now)),
                            (false, None) => "It ran once".to_string(),
                        };
                        ui.add(egui::Label::new(RichText::new(r.schedule.words()).size(12.0).color(weak)).truncate().selectable(false));
                        ui.add(egui::Label::new(RichText::new(next).size(12.0).color(weak)).truncate().selectable(false));
                    })
                    .response
                    .rect;
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    switched = rivet_look::widgets::switch(ui, &mut on, true, &format!("Run {} on its schedule", r.name)).on_hover_text(if on { "On: it runs on its schedule. Turn off to pause it." } else { "Paused: turn on to run it on its schedule again." }).changed();
                });
                text
            });
            let rect = egui::Rect::from_min_max(top, egui::pos2(text.inner.right(), text.response.rect.bottom()));
            let resp = ui.interact(rect, ui.scope_id().with(("routine-side", &r.id)), Sense::click()).on_hover_text("Show its runs. Right-click to run, edit or delete it.").role(Role::Button, format!("{}: runs", r.name));
            if resp.hovered() {
                ui.painter().set(slot, egui::Shape::rect_filled(rect.expand2(Vec2::new(4.0, 2.0)), theme::r_sm(), v.widgets.hovered.weak_bg_fill));
            }
            if resp.clicked() {
                acts.push(Act::Runs(rivet.to_string(), r.key()));
            }
            resp.context_menu(|ui| {
                if ui.button("Run Now").clicked() {
                    acts.push(Act::RunNow(r.id.clone()));
                }
                if ui.button("Edit…").clicked() {
                    acts.push(Act::Edit(r.id.clone()));
                }
                if ui.button("Delete…").clicked() {
                    acts.push(Act::Ask(Confirm::DeleteRoutine(r.id.clone())));
                }
            });
            if switched {
                acts.push(Act::Pause(r.id.clone(), !on));
            }
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.button("Add a Routine").clicked() {
                acts.push(Act::New(Some(rivet.to_string())));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.link(RichText::new("See All Routines").size(12.5)).on_hover_text("Every Rivet's routines, and webhooks").clicked() {
                    acts.push(Act::All);
                }
            });
        });
        for a in acts {
            self.act(a);
        }
    }

    /// The Routines view, showing one Rivet's.
    pub(crate) fn show_routines(&mut self, rivet: Option<String>) {
        self.routines.filter = rivet;
        self.view = View::Routines;
    }

    /// A run line in a chat: what ran, as a chip that opens its routine.
    pub(crate) fn run_line(&mut self, ui: &mut egui::Ui, text: &str, key: &str) {
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let icon = self.icon(ui.ctx(), if key.starts_with("hook:") { "insert-link-symbolic" } else { "view-refresh-symbolic" });
        let mut open = false;
        ui.horizontal(|ui| {
            ui.add_space(48.0);
            let g = ui.painter().layout_no_wrap(text.to_string(), egui::FontId::proportional(12.5), weak);
            let (r, resp) = ui.allocate_exact_size(Vec2::new(g.size().x + 34.0, 24.0), Sense::click());
            let fill = if resp.hovered() { v.widgets.hovered.weak_bg_fill } else { v.faint_bg_color };
            ui.painter().rect(r, r.height() / 2.0, fill, if theme::retro() { Stroke::new(1.0, theme::retro_line(&v)) } else { v.widgets.noninteractive.bg_stroke }, egui::StrokeKind::Inside);
            let ir = egui::Rect::from_center_size(egui::pos2(r.left() + 14.0, r.center().y), Vec2::splat(13.0));
            if let Some(tex) = icon.as_ref() {
                theme::paint_tex(ui.painter(), tex, ir, weak);
            }
            ui.painter().galley(egui::pos2(r.left() + 26.0, r.center().y - g.size().y / 2.0), g, weak);
            open = resp.on_hover_text("Show it in Routines").role(Role::Button, text).clicked();
        });
        if open {
            self.routines.open = Some(key.to_string());
            let rivet = if key.starts_with("hook:") {
                self.routines.hooks.iter().find(|h| format!("hook:{}", h["id"].as_str().unwrap_or_default()) == key).and_then(|h| h["rivet"].as_str()).map(str::to_string)
            } else {
                key.strip_prefix("routine:").and_then(|id| self.routines.book.get(id)).map(|r| r.rivet.clone())
            };
            self.show_routines(rivet);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDateTime;

    #[test]
    fn the_editor_makes_each_schedule_and_reads_it_back() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        let mut ed = Editor::new("nova".into(), today);
        assert_eq!(ed.schedule().unwrap().words(), "Every weekday at 9:00", "a new routine starts as every weekday at 9:00");
        assert_eq!(ed.date, "2026-12-04");
        for (s, repeats) in [
            (Schedule::Hourly(15), Repeats::Hourly),
            (Schedule::Days(EVERY_DAY, NaiveTime::from_hms_opt(18, 30, 0).unwrap()), Repeats::Daily),
            (Schedule::Days([true, false, true, false, false, false, false], NaiveTime::from_hms_opt(7, 5, 0).unwrap()), Repeats::Weekly),
            (Schedule::Once(NaiveDateTime::parse_from_str("2026-12-10T14:00", "%Y-%m-%dT%H:%M").unwrap()), Repeats::Once),
        ] {
            ed.set_schedule(&s);
            assert_eq!((ed.repeats, ed.schedule()), (repeats, Ok(s)));
        }
        ed.repeats = Repeats::Once;
        ed.date = "Dec 10".into();
        assert!(ed.schedule().unwrap_err().contains("year-month-day"));
        ed.repeats = Repeats::Weekly;
        ed.days = [false; 7];
        assert_eq!(ed.schedule(), Err("Pick at least one day.".into()));
    }

    #[test]
    fn the_server_list_is_read_into_routines_webhooks_and_suggestions() {
        let sample = Routines::sample(1_795_888_800, "routines");
        let v = json!({ "routines": sample.book.json(), "hooks": sample.hooks, "proposals": [{ "id": "p1", "rivet": "nova", "conv": "chat:nova", "name": "Friday wrap-up", "when": "every friday at 17:00", "instruction": "x", "schedule": routines::schedule_json(&sample.proposals[0].schedule.unwrap()) }] });
        let mut r = Routines::default();
        r.take_server(&v);
        assert_eq!(r.book, sample.book);
        assert_eq!(r.hooks.len(), 2);
        assert_eq!((r.proposals[0].conv.clone(), r.proposals[0].schedule), (Conv::Chat("nova".into()), sample.proposals[0].schedule));
    }
}
