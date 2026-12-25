//! Rivet Calendar's window: a toolbar (today, back and on, the view), a sidebar (a small month
//! and the calendars), the days as a month, a week, a day or a list, an event's details
//! (`details`) and an editor for it, each in a window of its own inside the app.

use std::path::PathBuf;

use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use eframe::egui::accesskit::Role;
use eframe::egui::{self, Align2, Color32, Key, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_cal::alarm::Reminder;
use rivet_cal::oauth::Provider;
use rivet_cal::{Event, Occurrence, Store, Watch, When};
use rivet_look::a11y::Access;
use rivet_look::chooser::{Ask, Chooser, Filter};
use rivet_look::dialog::{self, Answer, Question};
use rivet_look::fonts::ui_font;
use rivet_look::glyphs::Glyph;
use rivet_look::icons::IconTheme;
use rivet_look::keys::Scope;
use rivet_look::live::LiveLook;
use rivet_look::palette::mix;
use rivet_look::theme::{on, r_button, r_md, r_sm, r_xs, retro_ink, retro_line};
use rivet_look::widgets::{self, one_line};
use rivet_look::windows::{self, WinState};
use rivet_look::{sidebar, toolbar};
use rivet_menu::{AppMenu, Menus, Placement};

use crate::notices::{self, Fix, Notice};
use crate::settings::{Settings, View};
use crate::t;
use rivet_cal::face::{DayWords, day_words};

mod accounts;
mod details;
mod prefs;

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-calendar", retro: include_str!("../data/rivet-calendar.svg"), modern: include_str!("../data/rivet-calendar-modern.svg") };

/// Colours for calendars that have none, and to choose from for a new one.
pub use rivet_cal::face::COLORS;

/// How tall an hour is in the week and day views.
const HOUR: f32 = 48.0;
const GUTTER: f32 = 56.0;
const CHIP: f32 = 20.0;

/// A time as the person likes it: `14:00` or `2:00 PM`.
pub fn clock(t: NaiveTime, h24: bool) -> String {
    if h24 { t.format("%H:%M").to_string() } else { t.format("%-I:%M %p").to_string() } // check-app: allow (a time or a date as typed in the editor, or written in the file)
}

/// A time typed in: `9`, `9:30`, `0930`, `9am`, `2:30 pm`.
fn parse_time(s: &str) -> Option<NaiveTime> {
    let t = s.trim().to_lowercase().replace(' ', "");
    let (t, pm, am) = match (t.strip_suffix("pm"), t.strip_suffix("am")) {
        (Some(r), _) => (r.to_string(), true, false),
        (_, Some(r)) => (r.to_string(), false, true),
        _ => (t, false, false),
    };
    let (h, m) = match t.split_once(':').or_else(|| t.split_once('.')) {
        Some((h, m)) => (h.parse::<u32>().ok()?, m.parse::<u32>().ok()?),
        // Digits only, so cutting the minutes off can't split a character ("9時").
        None if t.len() > 2 && t.bytes().all(|b| b.is_ascii_digit()) => (t[..t.len() - 2].parse().ok()?, t[t.len() - 2..].parse().ok()?),
        None => (t.parse().ok()?, 0),
    };
    if (pm || am) && h > 12 {
        return None;
    }
    let h = match (pm, am, h) {
        (true, _, 12) => 12,
        (true, _, h) => h + 12,
        (_, true, 12) => 0,
        (_, _, h) => h,
    };
    NaiveTime::from_hms_opt(h, m, 0)
}

/// A date typed in: `2026-11-24` (or with slashes).
fn parse_date(s: &str) -> Option<NaiveDate> {
    let s = s.trim().replace('/', "-");
    // All four digits of the year: "26-1-2" is a slip, not the year 26.
    if s.split('-').next().is_none_or(|y| y.len() != 4) {
        return None;
    }
    NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok()
}

/// People typed in the Invite box: `Ada <ada@example.com>, sam@example.com`. With `all`, all of
/// it; otherwise only what comes before the last comma, semicolon or new line, and the rest is
/// still being typed. An entry without an address is kept as typed, so its chip shows it's wrong.
fn parse_people(typed: &str, all: bool) -> (Vec<rivet_look::people::Person>, String) {
    let (done, rest) = if all {
        (typed, "")
    } else {
        match typed.rfind([',', ';', '\n']) {
            Some(i) => (&typed[..i], &typed[i + 1..]),
            None => ("", typed),
        }
    };
    let mut out: Vec<rivet_look::people::Person> = Vec::new();
    for part in done.split([',', ';', '\n']).map(str::trim).filter(|p| !p.is_empty()) {
        let (name, email) = match part.rsplit_once('<') {
            Some((n, e)) => (n.trim().trim_matches('"'), e.trim().trim_end_matches('>').trim()),
            None => ("", part),
        };
        if !out.iter().any(|p| p.email.eq_ignore_ascii_case(email)) {
            out.push(rivet_look::people::Person::new(name, email));
        }
    }
    (out, rest.trim_start().to_string())
}

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// What a launch asks the window to show: a day, an event on it, and a feed to subscribe to or
/// an `.ics` file to add. A later launch hands it to the window already open.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Launch {
    pub date: Option<NaiveDate>,
    pub event: Option<String>,
    pub open: Option<String>,
}

impl Launch {
    /// A feed's address as it is; a file as a whole path, from `dir` (else the folder this runs in).
    pub fn resolve(arg: &str, dir: Option<&std::path::Path>) -> String {
        let path = std::path::Path::new(arg);
        if is_feed_address(arg) || arg.starts_with("file://") || path.is_absolute() {
            return arg.to_string();
        }
        match dir.map(PathBuf::from).or_else(|| std::env::current_dir().ok()) {
            Some(d) => d.join(path).to_string_lossy().into_owned(),
            None => arg.to_string(),
        }
    }

    /// What's handed to the window already open.
    pub fn message(&self) -> rivet_xdg::instance::Message {
        let mut m = rivet_xdg::instance::Message::from_args(Vec::<String>::new());
        if let Some(d) = self.date {
            m.push("date", d.format("%Y-%m-%d").to_string()); // check-app: allow (a time or a date as typed in the editor, or written in the file)
        }
        if let Some(e) = &self.event {
            m.push("event", e.clone());
        }
        if let Some(o) = &self.open {
            m.push("open", o.clone());
        }
        m
    }

    /// What a later launch handed over.
    pub fn from_message(m: &rivet_xdg::instance::Message) -> Launch {
        let date = m.get("date").and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok());
        let open = m.get("open").map(|o| Launch::resolve(o, m.dir().as_deref()));
        Launch { date, event: m.get("event").map(String::from), open }
    }
}

/// The first day of the week `day` is in.
/// One letter for each weekday, Monday first, for the small month: each short name's first
/// letter, or its last where every name starts the same ("周一" to "周日").
fn weekday_initials() -> Vec<String> {
    let names: Vec<String> = (0..7).map(|i| rivet_cal::face::weekday_name(i, false)).collect();
    let same_start = names.iter().all(|n| n.chars().next() == names[0].chars().next());
    names.iter().map(|n| if same_start { n.chars().last() } else { n.chars().next() }.map(String::from).unwrap_or_default()).collect()
}

fn week_of(day: NaiveDate, monday_first: bool) -> NaiveDate {
    let back = if monday_first { day.weekday().num_days_from_monday() } else { day.weekday().num_days_from_sunday() };
    day - Duration::days(back as i64)
}

/// How an event repeats, as the editor offers it.
#[derive(Clone, Debug, Default, PartialEq)]
enum Repeat {
    #[default]
    Never,
    Daily,
    Weekly,
    /// Monday to Friday.
    Weekdays,
    Monthly,
    Yearly,
    /// A rule the editor doesn't make itself: kept as it is.
    Other(String),
}

impl Repeat {
    fn from_rule(r: Option<&str>) -> Repeat {
        match r.map(|r| r.trim().trim_start_matches("RRULE:").to_ascii_uppercase()) {
            None => Repeat::Never,
            Some(r) => match r.as_str() {
                "FREQ=DAILY" => Repeat::Daily,
                "FREQ=WEEKLY" => Repeat::Weekly,
                "FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR" | "FREQ=DAILY;BYDAY=MO,TU,WE,TH,FR" => Repeat::Weekdays,
                "FREQ=MONTHLY" => Repeat::Monthly,
                "FREQ=YEARLY" => Repeat::Yearly,
                _ => Repeat::Other(r),
            },
        }
    }

    fn rule(&self) -> Option<String> {
        match self {
            Repeat::Never => None,
            Repeat::Daily => Some("FREQ=DAILY".into()),
            Repeat::Weekly => Some("FREQ=WEEKLY".into()),
            Repeat::Weekdays => Some("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR".into()),
            Repeat::Monthly => Some("FREQ=MONTHLY".into()),
            Repeat::Yearly => Some("FREQ=YEARLY".into()),
            Repeat::Other(r) => Some(r.clone()),
        }
    }

    /// Its name in the editor: an offered one's, or the rule in words for one it doesn't make.
    fn label(&self, start: Option<NaiveDate>, was: Option<&When>) -> String {
        if let (Repeat::Other(r), Some(d)) = (self, start) {
            return rivet_cal::face::repeat_words(r, d, was.and_then(When::zone));
        }
        let id = match self {
            Repeat::Never => "never",
            Repeat::Daily => "daily",
            Repeat::Weekly => "weekly",
            Repeat::Weekdays => "weekdays",
            Repeat::Monthly => "monthly",
            Repeat::Yearly => "yearly",
            Repeat::Other(_) => "custom",
        };
        match id {
            "never" => t!("repeat-never"),
            "daily" => t!("repeat-daily"),
            "weekly" => t!("repeat-weekly"),
            "weekdays" => t!("repeat-weekdays"),
            "monthly" => t!("repeat-monthly"),
            "yearly" => t!("repeat-yearly"),
            _ => t!("repeat-custom"),
        }
        .to_string()
    }
}

/// The search box in the toolbar, while it's open, and what it found.
#[derive(Default)]
struct Search {
    query: String,
    /// The box takes the keyboard next frame.
    focus: bool,
    /// The result the arrow keys are on.
    chosen: usize,
    /// What the query found, for the calendars' version and the calendars hidden then.
    found: Option<(String, u64, Vec<String>, Vec<Occurrence>)>,
    /// The search's work kept between keystrokes, for the calendars' version in `found`.
    memo: rivet_cal::store::SearchMemo,
    /// When the query last changed, and whether the last search took longer than a frame: then
    /// the next waits for a pause in the typing.
    typed: f64,
    slow: bool,
}

/// The pause in typing a slow search waits for, in seconds.
const SEARCH_PAUSE: f64 = 0.15;

/// The most results a search shows.
const MOST_FOUND: usize = 200;
/// The search box's width in the toolbar.
const SEARCH_W: f32 = 200.0;

/// The reminders the editor offers: for an event at a time, how long before it starts; for an
/// all-day one, a time on the day or the day before.
fn reminder_choices(all_day: bool) -> Vec<Reminder> {
    let before = |m: i64| Reminder::Before(Duration::minutes(m));
    if all_day { vec![Reminder::None, before(-9 * 60), before(15 * 60)] } else { vec![Reminder::None, before(0), before(5), before(10), before(15), before(30), before(60), before(24 * 60)] }
}

/// A reminder in words: "10 minutes before", "On the day at 09:00".
fn reminder_label(r: Reminder, all_day: bool, h24: bool) -> String {
    match r {
        Reminder::None => t!("remind-none").into(),
        Reminder::Before(d) if all_day && d > Duration::days(-1) && d < Duration::days(1) => {
            let at = |m: i64| clock(NaiveTime::from_num_seconds_from_midnight_opt((m.rem_euclid(24 * 60) * 60) as u32, 0).unwrap_or(NaiveTime::MIN), h24);
            let m = d.num_minutes();
            let time = at(-m);
            if m <= 0 { t!("remind-on-the-day", time = time.as_str()) } else { t!("remind-day-before", time = time.as_str()) }
        }
        Reminder::Before(d) if d == Duration::zero() => t!("remind-at-start").into(),
        Reminder::Before(d) if d > Duration::zero() => {
            let m = d.num_minutes();
            if m % (24 * 60) == 0 {
                t!("remind-days", n = m / (24 * 60))
            } else if m % 60 == 0 {
                t!("remind-hours", n = m / 60)
            } else {
                t!("remind-minutes", n = m)
            }
        }
        _ => t!("remind-custom").into(),
    }
}

/// The event being made or changed.
struct Editor {
    /// The event as it was (None: a new one), its calendar, and the occurrence clicked.
    was: Option<(Event, PathBuf, When)>,
    /// The occurrence's start and end, as shown when it opened (moves are worked out from it).
    shown_start: NaiveDateTime,
    /// The date and time fields, the repeat and the reminder as they opened: only what's changed
    /// is written.
    opened: (bool, [String; 4], Repeat, Reminder),
    title: String,
    location: String,
    notes: String,
    all_day: bool,
    start_date: String,
    start_time: String,
    end_date: String,
    end_time: String,
    cal: PathBuf,
    repeat: Repeat,
    remind: Reminder,
    /// For a repeating event: the change is for every occurrence (else only the one clicked).
    every: bool,
    /// Asking before deleting.
    confirm: bool,
    problem: String,
    focus: bool,
    /// People invited, and what's typed for the next one.
    invitees: Vec<rivet_look::people::Person>,
    typing: rivet_look::people::Typing,
    /// The details it was opened from, shown again when it's left without saving.
    back: Option<details::Details>,
}

/// A calendar being made, or renamed and recoloured.
struct CalEdit {
    dir: Option<PathBuf>,
    name: String,
    color: [u8; 3],
    /// Subscribing: the feed's address (None: a calendar of one's own).
    feed: Option<String>,
}

/// Adding the Burrow Bubble account.
struct AccountEdit {
    /// The Burrow Bubble server this computer is paired with.
    paired: String,
}

impl AccountEdit {
    fn cloud(paired: String) -> AccountEdit {
        AccountEdit { paired }
    }
}

/// An `.ics` file being put in a calendar.
struct Import {
    file: String,
    text: String,
    count: usize,
    cal: PathBuf,
}

/// A span's occurrences, as worked out for one version of the calendars and the ones hidden.
type OccKey = ((NaiveDate, NaiveDate, u64, Vec<String>), Vec<Occurrence>);

/// How often the loader looks at the folder on its own.
const LOOK: std::time::Duration = std::time::Duration::from_secs(3);

/// Something running on a thread (a feed being read), and what it'll say.
/// What finishing a job leads to, besides its note: closing the account windows once an
/// account was added, or clearing a sign-in notice once signed in again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Then {
    #[default]
    Nothing,
    Added,
    SignedIn,
}

enum Done {
    Note(Result<String, String>),
    /// What went wrong, whether anything changed, and how many changes to Burrow Bubble's
    /// calendars still wait to be sent.
    Sync(Vec<rivet_cal::caldav::SyncFailure>, rivet_cal::caldav::Synced, usize),
}

/// How a sync went: the Burrow Bubble account's, for its cloud icon, and every account's.
#[derive(Default)]
struct CloudSync {
    since: Option<std::time::SystemTime>,
    synced: Option<std::time::SystemTime>,
    error: Option<String>,
    waiting: usize,
}

type Job = std::sync::mpsc::Receiver<Done>;

/// The views, with the keys that show them.
/// A view's name in the person's language: its action's.
fn view_words(v: View) -> &'static str {
    crate::keys::VIEWS.iter().find(|(w, _)| *w == v).map_or("", |(_, a)| a.words())
}

/// A line at the foot of the sidebar, and what it can do.
struct Foot {
    text: String,
    /// Its tooltip, which says what a click does; empty when it does nothing.
    tip: String,
    mark: Mark,
    /// Anything but when the calendars last synced: with the sidebar hidden, a bar shows it.
    news: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    Busy,
    Note,
    Problem,
    Synced,
}

/// The calendars a sync couldn't reach, named in one line: "Work and Family".
fn problems_named(problems: &[rivet_cal::caldav::SyncFailure]) -> Option<String> {
    let mut names: Vec<&str> = Vec::new();
    for p in problems {
        let n = if p.calendar.is_empty() { p.account.as_str() } else { p.calendar.as_str() };
        if !names.contains(&n) {
            names.push(n);
        }
    }
    match names.as_slice() {
        [] => None,
        [one] => Some(one.to_string()),
        names => Some(rivet_cal::face::and_list(&names.iter().map(|n| n.to_string()).collect::<Vec<_>>())),
    }
}

/// The calendars, read on a thread so the window never waits on a folder of thousands of events.
/// It looks at the folder every few seconds on its own (see `Watch`), and at once when asked
/// after a change made here; it answers with the calendars read again, only when something
/// changed, tagged with the latest change it was asked after (an answer older than a change made
/// here since is dropped, and the next one has it), and only then wakes the window.
struct Loader {
    ask: std::sync::mpsc::Sender<u64>,
    got: std::sync::mpsc::Receiver<(u64, Store)>,
}

impl Loader {
    fn start(root: PathBuf, ctx: egui::Context) -> Loader {
        let (ask, asks) = std::sync::mpsc::channel::<u64>();
        let (send, got) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut store = Store::open(&root);
            // The first time: a calendar to put things in.
            if store.calendars.is_empty() && store.create_calendar(t!("first-calendar"), COLORS[0]).is_err() {
                store = Store::open(&root);
            }
            let mut watch = Watch::new(&root);
            if send.send((0, store.clone())).is_err() {
                return;
            }
            ctx.request_repaint();
            let mut generation = 0;
            loop {
                match asks.recv_timeout(LOOK) {
                    Ok(g) => generation = generation.max(g),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                }
                // Several asks waiting are one look.
                while let Ok(g) = asks.try_recv() {
                    generation = generation.max(g);
                }
                if !watch.changed() {
                    continue;
                }
                store.reload();
                if send.send((generation, store.clone())).is_err() {
                    return;
                }
                ctx.request_repaint();
            }
        });
        Loader { ask, got }
    }
}

pub struct CalendarApp {
    s: Settings,
    look: LiveLook,
    store: Store,
    root: PathBuf,
    /// Reading the calendars (None in checks, which read their sample at once).
    loader: Option<Loader>,
    /// Whether the calendars have been read the first time.
    loaded: bool,
    /// Changes made here, counted, so an answer from the loader from before one is dropped.
    generation: u64,
    /// Bumped whenever the calendars may differ, so the occurrences worked out are worked out again.
    version: u64,
    /// Occurrences already worked out: by span, version and the calendars hidden.
    occ_cache: std::cell::RefCell<Vec<OccKey>>,
    /// The day the views are around (the one picked).
    day: NaiveDate,
    /// A day or event in the month grid had the keyboard last frame, so the arrow keys move
    /// between days instead of changing the month.
    grid_keys: bool,
    /// The small month's first day.
    mini: NaiveDate,
    editor: Option<Editor>,
    editor_win: WinState,
    /// An event's details, shown when it's clicked.
    details: Option<details::Details>,
    details_win: WinState,
    cal_edit: Option<CalEdit>,
    cal_win: WinState,
    /// Asking before a calendar goes to the trash: its folder and name.
    trash_ask: Option<(PathBuf, String)>,
    import: Option<Import>,
    /// What's being done on a thread, and what it'll say when done.
    job: Option<(String, Job)>,
    /// What the running job leads to (`run_then`).
    then: Then,
    /// When subscriptions were last looked at to see which are due.
    feeds_checked: f64,
    /// A word from the last thing done ("Holidays: 24 events").
    note: Option<String>,
    account_edit: Option<AccountEdit>,
    /// Adding an account: the setup every Rivet app shares.
    account_setup: Option<rivet_accounts::ui::Setup>,
    /// The shared accounts as last looked at (`rivet_accounts::store::stamp`), and when.
    accounts_seen: (u64, f64),
    /// Waiting for a sign-in in the browser: set to stop waiting.
    signing_in: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    /// Asking before an account is removed: its id and name.
    account_ask: Option<(String, String)>,
    /// Asking before an account is moved to Burrow Bubble: its id and name.
    move_ask: Option<(String, String)>,
    /// What couldn't sync, and other notices, one line each in the bar along the bottom.
    notices: Vec<Notice>,
    /// The account a Sign In Again is for, while the browser is open.
    signing_account: Option<String>,
    /// When the calendars on servers were last synced, and a sync asked for soon (a change here).
    synced_at: f64,
    /// The Burrow Bubble server's address, open for Change Address… when its server moved.
    server_address: Option<burrow_bubble_client::ui::address::Address>,
    cloud_sync: CloudSync,
    /// Every account's sync together, for the foot of the sidebar.
    servers: CloudSync,
    /// Checks: the view's menu held open.
    view_menu: bool,
    /// Quick Actions (Ctrl+Shift+P).
    actions: Option<rivet_look::quick::QuickPanel>,
    /// Quit was asked for, from a key or a menu.
    quit: bool,
    /// The editor's Save was asked for from the keyboard.
    save_asked: bool,
    search: Option<Search>,
    /// Checks: the sync status BURROW_BUBBLE_STATUS names, for the toolbar's cloud icon.
    sync_sample: Option<burrow_bubble_client::status::Status>,
    /// Which Burrow Bubble calendars AI can read, as the server said.
    ai: burrow_bubble_client::ai::Shared,
    /// Checks: the accounts shown in place of this computer's.
    sample_accounts: Option<Vec<rivet_cal::caldav::Account>>,
    sync_soon: Option<f64>,
    /// An event to open once the window is up (`--event`).
    open_uid: Option<String>,
    /// The week and day views scrolled to the morning once.
    scrolled: bool,
    /// The desktop's file picker, for a calendar file to import.
    chooser: Chooser<()>,
    shot: Option<rivet_kit::Shot>,
    /// Rivet's own symbols, for Retro's buttons.
    icons: IconTheme,
    /// Preferences, and the toolbar's menu.
    prefs: prefs::Prefs,
    /// The menus on a panel's App Menu, when one shows them.
    appmenu: AppMenu,
    /// What later launches hand over (a day, an event, a feed or a file).
    inbox: Option<std::sync::mpsc::Receiver<rivet_xdg::instance::Message>>,
    /// Files dropped on the window are being taken (on Wayland, once the window is up).
    drops: bool,
}

/// Which Burrow Bubble calendars AI can read: asked once now when there's a Burrow Bubble account,
/// and each answer marks their folders.
fn ai_live(root: &std::path::Path, ctx: &egui::Context) -> burrow_bubble_client::ai::Shared {
    let (root, ctx) = (root.to_path_buf(), ctx.clone());
    let ai = burrow_bubble_client::ai::Shared::new(Some(std::sync::Arc::new(move || ctx.request_repaint())), Some(std::sync::Arc::new(move |a: &burrow_bubble_client::ai::Access| rivet_cal::caldav::mark_cloud(&root, a))));
    if rivet_cal::caldav::accounts().iter().any(|a| a.cloud) {
        ai.refresh();
    }
    ai
}

fn account_who(id: &str) -> String {
    rivet_cal::caldav::accounts().into_iter().find(|a| a.id == id).map(|a| if a.user.contains('@') { a.user } else { a.name }).unwrap_or_default()
}

/// Checks: RIVET_CALENDAR_STATUS=several,signin,missing. Sample accounts only, never a person's.
fn sample_status(which: &str) -> Vec<Notice> {
    use rivet_cal::caldav::{Account, Error, ErrorKind, SyncFailure};
    let accounts = vec![
        Account { id: "rivet".into(), user: "rivet@example.com".into(), name: "Rivet".into(), provider: Some(Provider::Google), ..Default::default() },
        Account { id: "work".into(), user: "rivet@work.example".into(), name: "Work".into(), provider: Some(Provider::Google), ..Default::default() },
        Account { id: "studio".into(), user: "studio@example.org".into(), name: "Studio".into(), provider: Some(Provider::Google), ..Default::default() },
    ];
    let mut failures = Vec::new();
    let mut add = |account: &str, calendar: &str, error: &str, kind: ErrorKind| failures.push(SyncFailure { account: account.into(), calendar: calendar.into(), error: Error::new(kind, error) });
    for w in which.split(',') {
        match w.trim() {
            "several" => {
                for name in ["Personal", "Work", "Family", "Holidays"] {
                    add("rivet", name, "The server didn't answer.", ErrorKind::Other);
                }
            }
            "signin" => add("work", "Work", "Google didn't sign in: invalid_grant", ErrorKind::Refused),
            "missing" => add("studio", "Studio", "This build has no Google client ID: remove the account and add it again with your own.", ErrorKind::Other),
            _ => {}
        }
    }
    notices::from_sync(&failures, &accounts)
}

/// Sample calendars for screenshot runs (checks never show the person's own), around today.
fn sample_root() -> PathBuf {
    let root = std::env::temp_dir().join(format!("rivet-calendar-sample-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let mut store = Store::open(&root);
    let today = Local::now().date_naive();
    let at = |d: i64, h: u32, m: u32| When::Floating((today + Duration::days(d)).and_hms_opt(h, m, 0).unwrap());
    let day = |d: i64| When::Date(today + Duration::days(d));
    if let (Ok(personal), Ok(work), Ok(home)) = (store.create_calendar("Personal", COLORS[0]), store.create_calendar("Work", COLORS[1]), store.create_calendar("Family", COLORS[2])) {
        let mut add = |dir: &PathBuf, title: &str, s: When, e: When, rule: Option<&str>, place: &str| {
            let mut ev = Event::new(title, s, e);
            ev.rrule = rule.map(String::from);
            ev.location = place.into();
            let _ = store.save(dir, &ev);
        };
        add(&work, "Standup", at(-(today.weekday().num_days_from_monday() as i64), 9, 30), at(-(today.weekday().num_days_from_monday() as i64), 9, 45), Some("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR"), "");
        add(&work, "Design review", at(0, 13, 0), at(0, 14, 30), None, "Room 4");
        add(&work, "Release planning", at(2, 10, 0), at(2, 11, 30), None, "");
        add(&personal, "Lunch with Sam", at(0, 12, 0), at(0, 13, 0), None, "Café Lumen");
        add(&personal, "Gym", at(1, 18, 0), at(1, 19, 0), Some("FREQ=WEEKLY"), "");
        add(&personal, "Dentist", at(5, 8, 30), at(5, 9, 15), None, "");
        add(&home, "Trip to the coast", day(8), day(11), None, "");
        add(&home, "Mum's birthday", day(-3), day(-2), Some("FREQ=YEARLY"), "");
        add(&home, "Bins out", day(3), day(4), Some("FREQ=WEEKLY"), "");
        // One invitation in two calendars, as a server puts it in each: shown once.
        let t = |h: u32| (today + Duration::days(1)).and_hms_opt(h, 0, 0).unwrap().format("%Y%m%dT%H%M%S").to_string(); // check-app: allow (a time or a date as typed in the editor, or written in the file)
        let shared = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:offsite@example.org\r\nSUMMARY:Team offsite\r\nDTSTART:{}\r\nDTEND:{}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n", t(11), t(13));
        for dir in [&work, &home] {
            let _ = std::fs::write(dir.join("offsite.ics"), &shared);
        }
    }
    // A subscription, made from text (checks never download).
    if let Ok(dir) = store.create_calendar("Holidays", COLORS[3]) {
        let d = |n: i64| (today + Duration::days(n)).format("%Y%m%d").to_string(); // check-app: allow (a time or a date as typed in the editor, or written in the file)
        let text = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:h1\r\nSUMMARY:Founders' Day\r\nDTSTART;VALUE=DATE:{}\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:h2\r\nSUMMARY:Harvest Festival\r\nDTSTART;VALUE=DATE:{}\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n", d(2), d(13));
        let _ = std::fs::write(dir.join(".rivet-feed"), "url=webcal://example.org/holidays.ics\n");
        let _ = std::fs::write(dir.join(".read-only"), "");
        let _ = rivet_cal::feed::apply(&dir, &text);
    }
    root
}

/// Checks: RIVET_CALENDAR_DETAILS=meet, meet-html, teams, zoom or plain puts sample meetings in
/// Work today (as Google, Microsoft and Zoom write them) and gives the one to open.
fn sample_meetings(root: &std::path::Path, which: &str) -> Option<String> {
    let store = Store::open(root);
    let work = store.calendars.iter().find(|c| c.name == "Work")?.dir.clone();
    let today = Local::now().date_naive();
    let t = |h: u32, m: u32| today.and_hms_opt(h, m, 0).map(|t| t.format("%Y%m%dT%H%M%S").to_string()).unwrap_or_default(); // check-app: allow (a time or a date as typed in the editor, or written in the file)
    let day = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"][today.weekday().num_days_from_monday() as usize];
    let people = "ORGANIZER;CN=Jo Park:mailto:jo@example.com\r\nATTENDEE;CN=Jo Park;PARTSTAT=ACCEPTED:mailto:jo@example.com\r\nATTENDEE;CN=Sam Ortiz;PARTSTAT=ACCEPTED:mailto:sam@example.com\r\nATTENDEE;CN=Kit Moreno;PARTSTAT=TENTATIVE:mailto:kit@example.com\r\nATTENDEE;CN=Ada Lin;PARTSTAT=DECLINED:mailto:ada@example.com\r\nATTENDEE;PARTSTAT=NEEDS-ACTION:mailto:riley@example.org\r\nATTENDEE;CN=Mo Rahman;PARTSTAT=ACCEPTED;ROLE=OPT-PARTICIPANT:mailto:mo@example.com\r\nATTENDEE;CUTYPE=RESOURCE;CN=Studio B;PARTSTAT=ACCEPTED:mailto:studio-b@resource.example.com\r\n";
    let meet = "\\n\\n-::~:~::~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~::~:~::-\\nJoin with Google Meet: https://meet.google.com/abc-defg-hij\\nOr dial: (US) +1 234-567-8901 PIN: 123456789#\\nMore phone numbers: https://tel.meet/abc-defg-hij?pin=123456789\\n\\nLearn more about Meet at: https://support.google.com/a/users/answer/9282720\\n\\nPlease do not edit this section.\\n-::~:~::~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~:~::~:~::-";
    let events = [
        (
            "meet",
            format!(
                "UID:production@example.com\r\nSUMMARY:Production Meeting\r\nDTSTART:{}\r\nDTEND:{}\r\nRRULE:FREQ=WEEKLY;BYDAY={day}\r\nX-GOOGLE-CONFERENCE:https://meet.google.com/abc-defg-hij\r\n{people}DESCRIPTION:Run sheet: https://docs.example.org/run-sheet\\nBring the cue list for Friday.{meet}\r\n",
                t(8, 45),
                t(9, 0)
            ),
        ),
        (
            "meet-html",
            format!(
                "UID:production-html@example.com\r\nSUMMARY:Production Meeting\r\nDTSTART:{}\r\nDTEND:{}\r\nRRULE:FREQ=WEEKLY;INTERVAL=2;BYDAY={day}\r\n{people}DESCRIPTION:<b>Agenda</b><br><ul><li>Cue list for Friday</li><li>Who's on <i>lights</i></li></ul>Run sheet: <a href=\"https://docs.example.org/run-sheet\">run sheet</a>{meet}\r\n",
                t(8, 45),
                t(9, 0)
            ),
        ),
        (
            "teams",
            format!(
                "UID:review@example.com\r\nSUMMARY:Quarterly review\r\nDTSTART:{}\r\nDTEND:{}\r\nLOCATION:Microsoft Teams Meeting\r\nORGANIZER;CN=Sam Ortiz:mailto:sam@example.com\r\nATTENDEE;CN=Jo Park;PARTSTAT=ACCEPTED:mailto:jo@example.com\r\nATTENDEE;CN=Kit Moreno;PARTSTAT=NEEDS-ACTION:mailto:kit@example.com\r\nCONFERENCE;VALUE=URI;FEATURE=AUDIO,VIDEO;LABEL=Microsoft Teams:https://teams.microsoft.com/l/meetup-join/19%3ameeting_sample%40thread.v2/0\r\nCONFERENCE;VALUE=URI;FEATURE=PHONE:tel:+13235550100,,123456789#\r\nDESCRIPTION:Numbers for Q4 are in the shared folder.\r\n",
                t(15, 0),
                t(16, 0)
            ),
        ),
        (
            "zoom",
            format!(
                "UID:crit@example.com\r\nSUMMARY:Design crit\r\nDTSTART:{}\r\nDTEND:{}\r\nLOCATION:https://us02web.zoom.us/j/81234567890?pwd=sample\r\nDESCRIPTION:Bring two directions for the poster.\\n\\n──────────\\nSam Ortiz is inviting you to a scheduled Zoom meeting.\\n\\nJoin Zoom Meeting\\nhttps://us02web.zoom.us/j/81234567890?pwd=sample\\n\\nMeeting ID: 812 3456 7890\\nPasscode: 123456\\n\\n---\\n\\nOne tap mobile\\n+16465550123\\,\\,81234567890#\\,\\,\\,\\,*123456# US (New York)\\n──────────\r\n",
                t(17, 0),
                t(17, 30)
            ),
        ),
        ("plain", format!("UID:plain@example.com\r\nSUMMARY:Lunch with Sam\r\nDTSTART:{}\r\nDTEND:{}\r\nLOCATION:Café Lumen\r\nDESCRIPTION:Try the soup.\r\n", t(12, 0), t(13, 0))),
    ];
    let (_, body) = events.iter().find(|(id, _)| *id == which)?;
    let uid = body.lines().next()?.trim_start_matches("UID:").trim().to_string();
    let text = format!("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Rivet//Calendar sample//EN\r\nBEGIN:VEVENT\r\n{body}END:VEVENT\r\nEND:VCALENDAR\r\n");
    std::fs::write(work.join(format!("{which}.ics")), text).ok()?;
    Some(uid)
}

impl CalendarApp {
    /// `launch.open`: a feed's address to subscribe to, or an `.ics` file to put in a calendar.
    pub fn new(_cc: &eframe::CreationContext, launch: Launch, screenshot: Option<PathBuf>, inbox: Option<rivet_xdg::instance::Inbox>) -> CalendarApp {
        let Launch { date, event, open } = launch;
        let checking = screenshot.is_some();
        if checking {
            rivet_xdg::settings::hold();
        }
        let mut s = if checking { Settings::default() } else { Settings::load() };
        // Checks: RIVET_CALENDAR_VIEW=day|week|month|agenda.
        if let Some(v) = std::env::var("RIVET_CALENDAR_VIEW").ok().filter(|_| checking) {
            s.view = View::from(&v);
        }
        // Checks: RIVET_CALENDAR_SIDEBAR=hidden hides the sidebar.
        s.show_sidebar &= !(checking && std::env::var_os("RIVET_CALENDAR_SIDEBAR").is_some_and(|v| v == "hidden"));
        // Checks: RIVET_CALENDAR_THEME=light|dark, with the app's own colours so a render doesn't
        // follow whatever this computer's desktop is using.
        if checking && let Ok(v) = std::env::var("RIVET_CALENDAR_THEME") {
            s.look.for_shot(if v == "light" { "light" } else { "dark" });
        }
        // Checks: RIVET_CALENDAR_MENUBAR=1 shows the menu bar in place of the menu button.
        s.show_menubar |= checking && std::env::var_os("RIVET_CALENDAR_MENUBAR").is_some();
        let root = if checking { sample_root() } else { s.root() };
        let sample_event = std::env::var("RIVET_CALENDAR_DETAILS").ok().filter(|_| checking).and_then(|w| sample_meetings(&root, &w));
        // Checks read their sample now; a window reads the calendars on a thread.
        let (store, loader) = if checking { (Store::open(&root), None) } else { (Store { root: root.clone(), calendars: Vec::new() }, Some(Loader::start(root.clone(), _cc.egui_ctx.clone()))) };
        let ai = if checking { burrow_bubble_client::ai::Shared::sample(burrow_bubble_client::ai::Access::sample("calendar", false, &[("personal", true, false), ("work", false, false)])) } else { ai_live(&root, &_cc.egui_ctx) };
        let day = date.unwrap_or_else(|| Local::now().date_naive());
        // Checks: RIVET_CALENDAR_EDIT=1 opens the editor on the first event today.
        let open_uid = event.or(sample_event).or_else(|| std::env::var_os("RIVET_CALENDAR_EDIT").filter(|_| checking).map(|_| String::new()));
        let mut app = CalendarApp {
            loaded: loader.is_none(),
            loader,
            generation: 0,
            version: 0,
            occ_cache: Default::default(),
            s,
            look: LiveLook::new(),
            store,
            root,
            day,
            grid_keys: false,
            mini: day.with_day(1).unwrap_or(day),
            editor: None,
            editor_win: WinState::new(41, Vec2::new(480.0, 540.0)),
            details: None,
            details_win: details::new_win(),
            cal_edit: open.as_deref().filter(|o| is_feed_address(o)).map(|u| CalEdit { dir: None, name: String::new(), color: COLORS[1], feed: Some(u.to_string()) }),
            cal_win: WinState::new(42, Vec2::new(380.0, 250.0)),
            trash_ask: None,
            import: None,
            job: None,
            then: Then::Nothing,
            // Subscriptions are looked at a little after starting (not before the first frame).
            feeds_checked: if checking { f64::INFINITY } else { -1e9 },
            note: None,
            account_edit: None,
            account_setup: None,
            accounts_seen: (0, 0.0),
            signing_in: None,
            account_ask: None,
            move_ask: None,
            synced_at: if checking { f64::INFINITY } else { -1e9 },
            // Checks: BURROW_BUBBLE_ADDRESS opens the Burrow Bubble address window that way.
            server_address: if checking { burrow_bubble_client::ui::address::Address::sample() } else { None },
            cloud_sync: CloudSync::default(),
            servers: CloudSync::default(),
            view_menu: false,
            actions: None,
            quit: false,
            save_asked: false,
            search: None,
            sync_sample: if checking { burrow_bubble_client::status::Status::sample(t!("sync-what")) } else { None },
            ai,
            sample_accounts: checking.then(Vec::new),
            sync_soon: None,
            open_uid,
            scrolled: false,
            notices: Vec::new(),
            signing_account: None,
            chooser: Chooser::default(),
            shot: screenshot.map(rivet_kit::Shot::new),
            icons: IconTheme::new("hicolor"),
            prefs: prefs::Prefs::new(),
            appmenu: if checking { AppMenu::inert() } else { AppMenu::start() },
            inbox: inbox.map(|i| {
                let ctx = _cc.egui_ctx.clone();
                i.serve(move || ctx.request_repaint())
            }),
            drops: false,
        };
        if let Some(path) = open.filter(|o| !is_feed_address(o)) {
            app.ask_import(&path);
        }
        // Checks: RIVET_CALENDAR_ACCOUNT=1 opens the add-account setup at its list, with an
        // account Mail added; =google, =google-own, =microsoft-own and =icloud open it at that
        // provider (with one's own app's fields filled in for -own); =other at Other Server;
        // =burrow-bubble as on a computer paired with a server.
        if checking && std::env::var_os("RIVET_CALENDAR_ACCOUNT").is_some_and(|w| w == "burrow-bubble") {
            app.account_edit = Some(AccountEdit::cloud("https://cloud.example.org".into()));
        } else if checking && let Some(which) = std::env::var_os("RIVET_CALENDAR_ACCOUNT") {
            app.account_setup = Some(accounts::sample_setup(&which.to_string_lossy()));
        }
        // Checks: RIVET_CALENDAR_PROBLEM=1 shows the bar a problem is told in.
        if checking && std::env::var_os("RIVET_CALENDAR_PROBLEM").is_some() {
            app.fail(t!("cant-save-read-only").into());
        }
        // Checks: RIVET_CALENDAR_SUBSCRIBE=1 opens the subscribe dialog.
        if checking && std::env::var_os("RIVET_CALENDAR_SUBSCRIBE").is_some() {
            app.cal_edit = Some(CalEdit { dir: None, name: String::new(), color: COLORS[1], feed: Some(String::new()) });
        }
        // Checks: RIVET_CALENDAR_AI=1 puts Personal and Work on a Burrow Bubble account, with AI
        // on for Personal and off for Work; =window also opens Work's Calendar window.
        if checking && let Ok(which) = std::env::var("RIVET_CALENDAR_AI") {
            app.sample_accounts = Some(vec![rivet_cal::caldav::Account { id: "burrow-bubble".into(), url: "https://cloud.example.org/dav/".into(), name: "Burrow Bubble".into(), cloud: true, ..Default::default() }]);
            for (name, path) in [("Personal", "personal"), ("Work", "work")] {
                if let Some(c) = app.store.calendars.iter().find(|c| c.name == name) {
                    let _ = std::fs::write(c.dir.join(".rivet-caldav"), format!("account=burrow-bubble\nurl=https://cloud.example.org/dav/calendars/you/{path}/\n"));
                    let _ = rivet_xdg::ai::mark(&c.dir, path == "work");
                }
            }
            app.store.reload();
            if which == "window"
                && let Some(c) = app.store.calendars.iter().find(|c| c.name == "Work")
            {
                app.cal_edit = Some(CalEdit { dir: Some(c.dir.clone()), name: c.name.clone(), color: c.color.unwrap_or(COLORS[1]), feed: None });
            }
        }
        // Checks: RIVET_CALENDAR_MENU=1 opens the toolbar's menu, =view the view's.
        let menu = std::env::var_os("RIVET_CALENDAR_MENU").filter(|_| checking);
        app.view_menu = menu.as_ref().is_some_and(|m| m == "view");
        app.prefs.show_menu = menu.is_some() && !app.view_menu;
        // Checks: RIVET_CALENDAR_PREFS opens Preferences on a page: general, accounts (a Google,
        // a CalDAV and a Burrow Bubble account, the first needing its sign-in again), cloud (paired,
        // with Personal and Work on the Burrow Bubble account), cloud-new (paired, its calendars
        // not added yet), cloud-pair (not paired) or keyboard.
        if checking && let Ok(which) = std::env::var("RIVET_CALENDAR_PREFS") {
            app.open_prefs(prefs::Page::from_name(&which));
            app.prefs.sample(match which.as_str() {
                "cloud-pair" => "none",
                "cloud-new" => "off",
                _ => "",
            });
            let cloud = rivet_cal::caldav::Account { id: "burrow-bubble".into(), url: "https://cloud.example.org/dav/".into(), name: "Burrow Bubble".into(), cloud: true, ..Default::default() };
            let link = |app: &mut CalendarApp, name: &str, account: &str, url: &str| {
                if let Some(c) = app.store.calendars.iter().find(|c| c.name == name) {
                    let _ = std::fs::write(c.dir.join(".rivet-caldav"), format!("account={account}\nurl={url}\n"));
                }
            };
            match which.as_str() {
                "accounts" => {
                    app.sample_accounts = Some(vec![
                        rivet_cal::caldav::Account { id: "google".into(), user: "sam@example.com".into(), name: "Sam".into(), provider: Some(Provider::Google), ..Default::default() },
                        rivet_cal::caldav::Account { id: "caldav".into(), url: "https://nextcloud.example.org/remote.php/dav/".into(), user: "sam".into(), name: "Studio".into(), ..Default::default() },
                        cloud,
                    ]);
                    link(&mut app, "Work", "google", "https://calendar.example.com/work/");
                    link(&mut app, "Family", "caldav", "https://nextcloud.example.org/remote.php/dav/calendars/sam/family/");
                    link(&mut app, "Personal", "burrow-bubble", "https://cloud.example.org/dav/calendars/you/personal/");
                    app.notices = notices::from_sync(&[rivet_cal::caldav::SyncFailure { account: "google".into(), calendar: "Work".into(), error: rivet_cal::caldav::Error::new(rivet_cal::caldav::ErrorKind::Refused, "Google didn't sign in: invalid_grant") }], &app.accounts());
                }
                "cloud" => {
                    app.sample_accounts = Some(vec![cloud]);
                    link(&mut app, "Personal", "burrow-bubble", "https://cloud.example.org/dav/calendars/you/personal/");
                    link(&mut app, "Work", "burrow-bubble", "https://cloud.example.org/dav/calendars/you/work/");
                    app.ai = burrow_bubble_client::ai::Shared::sample(burrow_bubble_client::ai::Access::sample("calendar", true, &[("personal", true, false), ("work", false, false)]));
                    app.sync_sample = app.sync_sample.take().or_else(|| Some(burrow_bubble_client::status::Status::sample_of("synced", t!("sync-what"))));
                }
                _ => {}
            }
            app.store.reload();
        }
        // Checks: RIVET_CALENDAR_SYNC=synced, syncing or problem shows that at the foot of the
        // sidebar, last synced 4 minutes ago.
        if checking && let Ok(which) = std::env::var("RIVET_CALENDAR_SYNC") {
            let now = std::time::SystemTime::now();
            let synced = Some(now - std::time::Duration::from_secs(4 * 60));
            app.servers = match which.as_str() {
                "syncing" => CloudSync { since: Some(now), synced, ..Default::default() },
                "problem" => CloudSync { synced, error: Some("Work".into()), ..Default::default() },
                _ => CloudSync { synced, ..Default::default() },
            };
        }
        // Checks: RIVET_CALENDAR_STATUS=several,signin,missing fills the status bar.
        if checking && let Ok(which) = std::env::var("RIVET_CALENDAR_STATUS") {
            app.s.look.follow_desktop_colors = false;
            app.notices = sample_status(&which);
        }
        // Checks: RIVET_CALENDAR_SEARCH=WORDS opens the search box with them typed.
        if let Some(q) = std::env::var("RIVET_CALENDAR_SEARCH").ok().filter(|_| checking) {
            app.search = Some(Search { query: q, ..Default::default() });
        }
        // Reminders run with the session, so they show with the window closed too.
        if !checking {
            let on = app.s.reminders;
            std::thread::spawn(move || crate::reminders::keep(on));
        }
        app
    }

    /// The accounts: this computer's, or a check's sample.
    fn accounts(&self) -> Vec<rivet_cal::caldav::Account> {
        self.sample_accounts.clone().unwrap_or_else(rivet_cal::caldav::accounts)
    }

    /// A calendar's name on its Burrow Bubble server, for its AI switch; None for any other.
    fn cloud_id(&self, dir: &std::path::Path) -> Option<String> {
        rivet_cal::caldav::cloud_id(&rivet_cal::caldav::link(dir)?, &self.accounts())
    }

    /// Open the import dialog on an `.ics` file.
    fn ask_import(&mut self, path: &str) {
        let path = path.strip_prefix("file://").map(rivet_xdg::places::percent_decode).unwrap_or_else(|| path.to_string());
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let count = rivet_cal::feed::split(&text).len();
                let Some((cal, _)) = self.writable().into_iter().next() else {
                    self.fail(t!("import-all-read-only").into());
                    return;
                };
                if count == 0 {
                    self.fail(t!("no-events-in", file = file_label(&path)));
                    return;
                }
                self.import = Some(Import { file: file_label(&path), text, count, cal });
            }
            Err(e) => self.fail(t!("cant-open-file", file = file_label(&path), error = e.to_string())),
        }
    }

    /// Read due subscriptions again on a thread, now and then.
    fn tend_feeds(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if self.job.is_none() && now - self.feeds_checked > 600.0 && self.store.calendars.iter().any(|c| c.feed.is_some()) {
            self.feeds_checked = now;
            let root = self.root.clone();
            let (tx, rx) = std::sync::mpsc::channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let changed = rivet_cal::feed::refresh_due(&root);
                let _ = tx.send(Done::Note(Ok(if changed { t!("subscriptions-updated").into() } else { String::new() })));
                ctx.request_repaint();
            });
            self.job = Some((String::new(), rx));
        }
        // Accounts added, changed or removed in another app or on the Online Accounts page: looked at
        // every 2 seconds; one removed there is removed here too.
        if self.shot.is_none() && self.job.is_none() && now - self.accounts_seen.1 > 2.0 {
            let stamp = rivet_accounts::store::stamp();
            if stamp != self.accounts_seen.0 {
                let gone = rivet_cal::caldav::let_go_of_removed(&self.root);
                if !gone.is_empty() {
                    self.note = Some(t!("removed", names = rivet_cal::face::and_list(&gone)));
                    self.store.reload();
                }
            }
            self.accounts_seen = (stamp, now);
        }
        // Calendars on servers: every 5 minutes, and a few seconds after a change here.
        let has_accounts = self.store.calendars.iter().any(|c| c.account.is_some());
        let soon = self.sync_soon.is_some_and(|t| now >= t);
        if self.job.is_none() && has_accounts && (soon || now - self.synced_at > 300.0) {
            self.synced_at = now;
            self.sync_soon = None;
            self.cloud_sync.since = Some(std::time::SystemTime::now());
            self.servers.since = self.cloud_sync.since;
            let root = self.root.clone();
            let (tx, rx) = std::sync::mpsc::channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let (done, problems) = rivet_cal::caldav::sync_all(&root);
                let cloud: Vec<String> = rivet_cal::caldav::accounts().into_iter().filter(|a| a.cloud).map(|a| a.id).collect();
                let waiting = std::fs::read_dir(&root).into_iter().flatten().flatten().map(|e| e.path()).filter(|d| rivet_cal::caldav::link(d).is_some_and(|l| cloud.contains(&l.account))).map(|d| rivet_cal::caldav::unsent(&d)).sum();
                let _ = tx.send(Done::Sync(problems, done, waiting));
                ctx.request_repaint();
            });
            self.job = Some((String::new(), rx));
        }
        // No job running: a frame when the next one is due (a running one wakes the window when done).
        if self.job.is_none() {
            let feeds = self.store.calendars.iter().any(|c| c.feed.is_some()).then_some(self.feeds_checked + 600.0);
            let sync = has_accounts.then(|| self.sync_soon.unwrap_or(f64::INFINITY).min(self.synced_at + 300.0));
            if let Some(due) = feeds.into_iter().chain(sync).reduce(f64::min).filter(|d| d.is_finite()) {
                ctx.request_repaint_after_secs((due - now).max(0.0) as f32);
            }
        }
        if let Some((_, rx)) = &self.job
            && let Ok(r) = rx.try_recv()
        {
            self.job = None;
            self.notices.retain(|n| !n.working);
            match r {
                Done::Note(Ok(n)) => {
                    let then = std::mem::take(&mut self.then);
                    let added = then == Then::Added;
                    let signed_in = then == Then::SignedIn;
                    self.note = Some(n).filter(|n| !n.is_empty());
                    if self.cal_edit.as_ref().is_some_and(|c| c.feed.is_some() && c.dir.is_none()) {
                        self.cal_edit = None;
                    }
                    if added {
                        self.account_edit = None;
                        self.account_setup = None;
                        // Its calendars are brought down now, in the background.
                        self.sync_soon = Some(0.0);
                    }
                    if signed_in {
                        if let Some(id) = self.signing_account.take() {
                            self.notices.retain(|n| n.account != id);
                        }
                        self.sync_soon = Some(0.0);
                    }
                    self.signing_in = None;
                }
                Done::Note(Err(e)) => {
                    self.then = Then::Nothing;
                    self.signing_in = None;
                    if let Some(id) = self.signing_account.take() {
                        self.notices.retain(|n| n.account != id);
                        if e != "Signing in was stopped." {
                            let who = account_who(&id);
                            let fix = (!rivet_cal::caldav::no_client(&e)).then_some(Fix::SignIn);
                            self.notices.push(Notice { account: id, who, working: false, text: t!("sign-in-failed").into(), detail: e, fix });
                        }
                    } else if let Some(st) = self.account_setup.as_mut() {
                        st.problem = Some(e).filter(|e| e != "Signing in was stopped.");
                    } else {
                        self.fail(e);
                    }
                }
                Done::Sync(problems, done, waiting) => {
                    self.signing_in = None;
                    let accounts = rivet_cal::caldav::accounts();
                    if accounts.iter().any(|a| a.cloud) {
                        self.ai.refresh();
                    }
                    let cloud_problem = problems.iter().find(|p| accounts.iter().any(|a| a.cloud && a.id == p.account)).map(|p| p.error.message.clone());
                    let now = std::time::SystemTime::now();
                    self.cloud_sync = CloudSync { since: None, synced: if cloud_problem.is_none() { Some(now) } else { self.cloud_sync.synced }, error: cloud_problem, waiting };
                    let failed = problems_named(&problems);
                    self.servers = CloudSync { since: None, synced: if failed.is_none() { Some(now) } else { self.servers.synced }, error: failed, waiting: 0 };
                    self.notices.retain(|n| n.account.is_empty());
                    if problems.is_empty() {
                        // A copy made of this computer's version is said, as it's a second event to look at.
                        self.note = match done.copies {
                            0 => (done != rivet_cal::caldav::Synced::default()).then(|| t!("synced").into()),
                            n => Some(t!("synced-copies", count = n)),
                        };
                    } else {
                        self.note = None;
                        self.notices.extend(notices::from_sync(&problems, &rivet_cal::caldav::accounts()));
                    }
                }
            }
            self.changed();
        }
    }

    /// Run `work` on a thread, saying `what` meanwhile.
    fn run(&mut self, ctx: &egui::Context, what: &str, work: impl FnOnce() -> Result<String, String> + Send + 'static) {
        self.run_then(ctx, what, Then::Nothing, work);
    }

    /// Run `work` as `run` does, and do `then` once it worked.
    fn run_then(&mut self, ctx: &egui::Context, what: &str, then: Then, work: impl FnOnce() -> Result<String, String> + Send + 'static) {
        self.then = then;
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Done::Note(work()));
            ctx.request_repaint();
        });
        self.job = Some((what.to_string(), rx));
    }

    /// A notice that isn't about one account, in place of the last one like it.
    fn fail(&mut self, text: String) {
        self.notices.retain(|n| !n.account.is_empty() || n.working);
        self.notices.push(Notice { account: String::new(), who: String::new(), working: false, text, detail: String::new(), fix: None });
    }

    /// Sign in to an account again. The calendars stay; the new token replaces the old one.
    fn sign_in_again(&mut self, ctx: &egui::Context, id: &str) {
        if self.job.is_some() {
            return;
        }
        let id = id.to_string();
        let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.signing_in = Some(flag.clone());
        self.signing_account = Some(id.clone());
        self.notices.retain(|n| n.account != id);
        self.notices.insert(0, Notice { account: id.clone(), who: account_who(&id), working: true, text: t!("sign-in-finish").into(), detail: String::new(), fix: Some(Fix::Stop) });
        self.run_then(ctx, "", Then::SignedIn, move || rivet_cal::caldav::sign_in_again(&id, &flag).map(|()| t!("signed-in").into()));
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        if self.notices.is_empty() {
            return;
        }
        let lines: Vec<rivet_look::status::Line> = self
            .notices
            .iter()
            .map(|n| rivet_look::status::Line {
                who: n.who.clone(),
                mark: if n.working { rivet_look::status::Mark::Working } else { rivet_look::status::Mark::Problem },
                text: n.text.clone(),
                detail: n.detail.clone(),
                fix: match n.fix {
                    Some(Fix::SignIn) => t!("fix-sign-in").into(),
                    Some(Fix::Retry) => t!("fix-retry").into(),
                    Some(Fix::Stop) => t!("fix-stop").into(),
                    None => String::new(),
                },
                slot: String::new(),
            })
            .collect();
        let Some(act) = rivet_look::status::panel(ui, "calendar-status", &lines) else { return };
        let k = match act {
            rivet_look::status::Click::Dismiss(k) | rivet_look::status::Click::Fix(k) => k,
        };
        let Some(n) = self.notices.get(k).cloned() else { return };
        match act {
            rivet_look::status::Click::Dismiss(_) => {
                self.notices.retain(|x| x.account != n.account || x.text != n.text);
            }
            rivet_look::status::Click::Fix(_) => match n.fix {
                Some(Fix::Retry) => {
                    self.notices.retain(|x| x.account != n.account || x.text != n.text);
                    self.sync_soon = Some(0.0);
                }
                Some(Fix::SignIn) => self.sign_in_again(ui.ctx(), &n.account),
                Some(Fix::Stop) => {
                    if let Some(flag) = self.signing_in.take() {
                        flag.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                }
                None => {}
            },
        }
    }

    /// What a later launch handed over: its day, its event, and a feed or a file to ask about.
    fn take_launches(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.inbox else { return };
        let launches: Vec<Launch> = rx.try_iter().map(|m| Launch::from_message(&m)).collect();
        for l in launches {
            if let Some(d) = l.date {
                self.day = d;
                self.mini = d.with_day(1).unwrap_or(d);
            }
            if l.event.is_some() {
                self.open_uid = l.event;
            }
            match l.open {
                Some(o) if is_feed_address(&o) => self.cal_edit = Some(CalEdit { dir: None, name: String::new(), color: COLORS[1], feed: Some(o) }),
                Some(o) => self.ask_import(&o),
                None => {}
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
    }

    /// Files dropped on the window: an `.ics` file is asked about as Import Events does.
    fn take_drops(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        if self.shot.is_some() {
            return;
        }
        if !self.drops {
            self.drops = true;
            rivet_kit::wldrop::start_for(frame, ctx);
        }
        let files = rivet_kit::wldrop::show(ctx, ctx.content_rect(), t!("drop-add"), "");
        if let Some(p) = files.first() {
            if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("ics") || x.eq_ignore_ascii_case("ical")) {
                self.ask_import(&p.to_string_lossy());
            } else {
                self.fail(t!("not-calendar-file", file = file_label(&p.to_string_lossy())));
            }
        }
    }

    /// The colours of the other calendars an occurrence is also in (three at most).
    fn also_colors(&self, o: &Occurrence) -> Vec<Color32> {
        o.also.iter().take(3).map(|&c| self.color_of(c)).collect()
    }

    /// For an event in several calendars: which ones.
    fn in_calendars(&self, o: &Occurrence) -> Option<String> {
        if o.also.is_empty() {
            return None;
        }
        let names: Vec<&str> = std::iter::once(o.cal).chain(o.also.iter().copied()).filter_map(|c| self.store.calendars.get(c)).map(|c| c.name.as_str()).collect();
        (names.len() > 1).then(|| t!("in-calendars", names = rivet_cal::face::and_list(&names.iter().map(|n| n.to_string()).collect::<Vec<_>>())))
    }

    /// Stripes down the right of a filled shape, one in each other calendar's colour.
    fn also_stripes(&self, p: &egui::Painter, r: Rect, o: &Occurrence) {
        let clip = p.with_clip_rect(r);
        for (k, c) in self.also_colors(o).into_iter().enumerate() {
            let x = r.right() - 4.0 * (k as f32 + 1.0);
            clip.rect_filled(Rect::from_min_max(Pos2::new(x, r.top()), Pos2::new(x + 4.0, r.bottom())), 0.0, c);
            clip.vline(x, r.y_range(), Stroke::new(1.0, Color32::from_black_alpha(40)));
        }
    }

    fn color_of(&self, cal: usize) -> Color32 {
        rgb(self.store.calendars.get(cal).and_then(|c| c.color).unwrap_or(COLORS[cal % COLORS.len()]))
    }

    fn writable(&self) -> Vec<(PathBuf, String)> {
        self.store.calendars.iter().filter(|c| !c.read_only).map(|c| (c.dir.clone(), c.name.clone())).collect()
    }

    /// A span's occurrences, worked out once for each version of the calendars (a frame asks
    /// for the same ones several times, and thousands of events take a while).
    fn occurrences(&self, from: NaiveDate, to: NaiveDate) -> Vec<Occurrence> {
        let key = (from, to, self.version, self.s.hidden.clone());
        if let Some((_, v)) = self.occ_cache.borrow().iter().find(|(k, _)| *k == key) {
            return v.clone();
        }
        let v = self.store.occurrences(from, to, &self.s.hidden);
        let mut cache = self.occ_cache.borrow_mut();
        cache.retain(|(k, _)| k.2 == self.version && k.3 == self.s.hidden);
        if cache.len() >= 8 {
            cache.remove(0);
        }
        cache.push((key, v.clone()));
        v
    }

    /// Something changed here (an event saved, a calendar made), or on disk by a job: the
    /// occurrences are worked out again, and the loader looks at the folder now.
    fn changed(&mut self) {
        self.generation += 1;
        self.version += 1;
        if let Some(l) = &self.loader {
            let _ = l.ask.send(self.generation);
        }
    }

    /// Move the view on (or back) by one of its own steps.
    fn step(&mut self, by: i64) {
        self.day = match self.s.view {
            View::Day => self.day + Duration::days(by),
            View::Week => self.day + Duration::days(7 * by),
            View::Month | View::Agenda => {
                let m = self.day.year() * 12 + self.day.month0() as i32 + by as i32;
                let (y, mo) = (m.div_euclid(12), m.rem_euclid(12) as u32 + 1);
                NaiveDate::from_ymd_opt(y, mo, 1).map(|f| f.with_day(self.day.day().min(days_in(y, mo))).unwrap_or(f)).unwrap_or(self.day)
            }
        };
        self.mini = self.day.with_day(1).unwrap_or(self.day);
    }

    fn set_view(&mut self, v: View) {
        if self.s.view != v {
            self.s.view = v;
            self.scrolled = false;
            self.s.save();
        }
    }

    /// The editor on a new event: at `start` (a whole day when there's no time).
    fn new_event(&mut self, day: NaiveDate, at: Option<NaiveTime>) {
        let Some((dir, _)) = self.writable().into_iter().next() else {
            self.fail(t!("all-read-only").into());
            return;
        };
        let start = at.unwrap_or(NaiveTime::from_hms_opt(9, 0, 0).unwrap_or(NaiveTime::MIN));
        let end = start + Duration::hours(1);
        let h24 = self.s.clock_24;
        self.editor = Some(Editor {
            was: None,
            shown_start: day.and_time(start),
            opened: Default::default(),
            title: String::new(),
            location: String::new(),
            notes: String::new(),
            all_day: at.is_none() && self.s.view == View::Month,
            start_date: day.format("%Y-%m-%d").to_string(), // check-app: allow (a time or a date as typed in the editor, or written in the file)
            start_time: clock(start, h24),
            end_date: day.format("%Y-%m-%d").to_string(), // check-app: allow (a time or a date as typed in the editor, or written in the file)
            end_time: clock(end, h24),
            cal: dir,
            repeat: Repeat::Never,
            remind: Reminder::None,
            every: true,
            confirm: false,
            problem: String::new(),
            focus: true,
            invitees: Vec::new(),
            typing: Default::default(),
            back: None,
        });
    }

    /// The editor on an occurrence of an event.
    fn edit(&mut self, o: &Occurrence) {
        let Some(ev) = self.store.event(o).cloned() else { return };
        let Some(cal) = self.store.calendars.get(o.cal) else { return };
        let read_only = cal.read_only.then(|| cal.name.clone());
        let h24 = self.s.clock_24;
        // A whole-day event's last day is the day before its end.
        let last = if o.all_day { (o.end - Duration::days(1)).date().max(o.start.date()) } else { o.end.date() };
        let master = if ev.recurrence_id.is_some() { cal.items[o.item].events.iter().find(|e| e.uid == ev.uid && e.recurrence_id.is_none()).map(|e| e.rrule.clone()) } else { None };
        let repeat = Repeat::from_rule(master.flatten().as_deref().or(ev.rrule.as_deref()));
        let fields = [
            o.start.date().format("%Y-%m-%d").to_string(), // check-app: allow (a time or a date as typed in the editor, or written in the file)
            clock(o.start.time(), h24),
            last.format("%Y-%m-%d").to_string(), // check-app: allow (a time or a date as typed in the editor, or written in the file)
            clock(o.end.time(), h24),
        ];
        self.editor = Some(Editor {
            shown_start: o.start,
            opened: (o.all_day, fields.clone(), repeat.clone(), rivet_cal::alarm::reminder(&ev)),
            title: ev.summary.clone(),
            location: ev.location.clone(),
            notes: ev.description.clone(),
            all_day: o.all_day,
            start_date: fields[0].clone(),
            start_time: fields[1].clone(),
            end_date: fields[2].clone(),
            end_time: fields[3].clone(),
            cal: cal.dir.clone(),
            repeat,
            remind: rivet_cal::alarm::reminder(&ev),
            every: !o.repeats,
            confirm: false,
            problem: String::new(),
            focus: false,
            invitees: ev.invitees().iter().map(|(n, e)| rivet_look::people::Person::new(n, e)).collect(),
            typing: Default::default(),
            back: None,
            was: Some((ev, cal.dir.clone(), o.original.clone())),
        });
        if let Some(name) = read_only {
            self.fail(t!("calendar-read-only", name = name.as_str()));
        }
    }

    /// Save what the editor holds. Gives why it couldn't.
    fn save_editor(&mut self) -> Result<(), String> {
        let Some(ed) = &self.editor else { return Ok(()) };
        save_edit(&mut self.store, ed)
    }

    fn delete_editor(&mut self, every: bool) -> Result<(), String> {
        let Some(Editor { was: Some((ev, dir, original)), .. }) = &self.editor else { return Ok(()) };
        let (ev, dir, original) = (ev.clone(), dir.clone(), original.clone());
        self.delete_event(&ev, &dir, &original, every)
    }

    /// Delete an event, or only the occurrence of it at `original` when it repeats and not `every`.
    fn delete_event(&mut self, ev: &Event, dir: &std::path::Path, original: &When, every: bool) -> Result<(), String> {
        let repeating = ev.rrule.is_some() || ev.recurrence_id.is_some();
        let r = if repeating && !every { self.store.delete_occurrence(dir, &ev.uid, ev.recurrence_id.as_ref().unwrap_or(original)) } else { self.store.delete(dir, &ev.uid) };
        r.map_err(|e| t!("cant-delete-event", error = e.to_string()))
    }

    fn keys(&mut self, ctx: &egui::Context) {
        // The details: E edits the event, Esc closes them (a question over them takes it itself).
        if self.editor.is_none() && self.details.as_ref().is_some_and(|d| !d.confirm) && !ctx.text_edit_focused() {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::E)) && !self.details_read_only() {
                self.edit_from_details();
                return;
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
                self.details = None;
                return;
            }
        }
        if self.details.is_some() && self.editor.is_none() {
            // Delete asks first, as the button does.
            if !ctx.text_edit_focused() && !self.details_read_only() && self.details.as_ref().is_some_and(|d| !d.confirm) && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Delete)) {
                self.ask_delete_from_details();
            }
            return;
        }
        // The editor: Save's key saves.
        if self.editor.as_ref().is_some_and(|e| !e.confirm) && self.s.keys.take(ctx, |s| s == Scope::Window).contains(&"save") {
            self.save_asked = true;
            return;
        }
        if self.editor.is_some() || self.cal_edit.is_some() || self.trash_ask.is_some() || self.import.is_some() || self.account_edit.is_some() || self.account_setup.is_some() || self.account_ask.is_some() || self.move_ask.is_some() {
            // A question over the editor takes Esc itself, and keeps the editor.
            if !ctx.text_edit_focused() && ctx.input(|i| i.key_pressed(Key::Escape)) && !self.editor.as_ref().is_some_and(|e| e.confirm) {
                // An editor opened from the details goes back to them.
                if let Some(ed) = self.editor.take() {
                    self.details = ed.back;
                }
                self.cal_edit = None;
                self.trash_ask = None;
                self.import = None;
                self.account_edit = None;
                self.account_setup = None;
                self.account_ask = None;
                self.move_ask = None;
                if let Some(flag) = self.signing_in.take() {
                    flag.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
            return;
        }
        // Preferences has the plain keys while it's open (Esc closes it).
        let browse = !self.prefs.open && !ctx.text_edit_focused();
        let hits = self.s.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => browse,
            Scope::Text => false,
        });
        for id in hits {
            self.act(id);
        }
        // The month grid has the keyboard: its own arrows move between days.
        if browse && !(self.grid_keys && self.s.view == View::Month) {
            let k = |key: Key| ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
            if k(Key::ArrowLeft) {
                self.step(-1);
            }
            if k(Key::ArrowRight) {
                self.step(1);
            }
        }
    }

    /// Do what an action does: from a key, a menu or Quick Actions.
    pub(super) fn act(&mut self, id: &str) {
        let color = COLORS[self.store.calendars.len() % COLORS.len()];
        match id {
            "new_event" => self.new_event(self.day, None),
            "new_calendar" => self.cal_edit = Some(CalEdit { dir: None, name: String::new(), color, feed: None }),
            "subscribe" => self.cal_edit = Some(CalEdit { dir: None, name: String::new(), color, feed: Some(String::new()) }),
            "import" if self.shot.is_none() => self.chooser.ask((), Ask::open(t!("picker-import")).filter(Filter::calendars()).filter(Filter::all()).in_folder(Some(&rivet_xdg::places::home()))),
            "sync" if self.can_sync() => self.sync_soon = Some(0.0),
            "quit" | "close_window" => self.quit = true,
            "today" => {
                self.day = Local::now().date_naive();
                self.mini = self.day.with_day(1).unwrap_or(self.day);
            }
            "later" => self.step(1),
            "earlier" => self.step(-1),
            "sidebar" => {
                self.s.show_sidebar = !self.s.show_sidebar;
                self.s.save();
            }
            "menu_bar" => self.toggle_menubar(),
            "quick_actions" => self.actions = Some(rivet_look::quick::QuickPanel::new()),
            "preferences" => self.open_prefs(prefs::Page::General),
            "keyboard_shortcuts" => self.open_prefs(prefs::Page::Keyboard),
            "find" => self.search.get_or_insert_with(Search::default).focus = true,
            "about" => self.open_prefs(prefs::Page::About),
            id => {
                if let Some((v, _)) = crate::keys::VIEWS.iter().find(|(_, a)| a.id == id) {
                    self.set_view(*v);
                }
            }
        }
    }

    /// A tooltip's words, with the action's key now after them when it has one.
    fn tip(&self, text: &str, a: &rivet_look::keys::Action) -> String {
        match self.s.keys.shown(a) {
            k if k.is_empty() => text.to_string(),
            k => t!("tip-with-keys", tip = text, keys = k),
        }
    }

    /// A tooltip's words with a key that can't change, and the action's key now beside it.
    fn tip_beside(&self, text: &str, fixed: &str, a: &rivet_look::keys::Action) -> String {
        match self.s.keys.shown(a) {
            k if k.is_empty() => t!("tip-with-keys", tip = text, keys = fixed),
            k => t!("tip-with-keys", tip = text, keys = format!("{fixed}, {k}")),
        }
    }

    /// Whether a calendar syncs with a server, and no sync is running.
    pub(super) fn can_sync(&self) -> bool {
        self.store.calendars.iter().any(|c| c.account.is_some()) && self.job.is_none()
    }

    /// Quick Actions: every action, with its keys now.
    fn actions_panel(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.actions.take() else { return };
        let (view, sidebar, bar) = (self.s.view, self.s.show_sidebar, self.s.show_menubar);
        let state = |a: &rivet_look::keys::Action| match a.id {
            "sidebar" => Some(sidebar),
            "menu_bar" => Some(bar),
            id => crate::keys::VIEWS.iter().find(|(_, x)| x.id == id).map(|(v, _)| *v == view),
        };
        let mut leave_out = vec!["quick_actions"];
        if !self.can_sync() {
            leave_out.push("sync");
        }
        match rivet_look::keys::quick_actions(ctx, &mut panel, &self.s.keys, &leave_out, state) {
            Some(rivet_look::keys::Quick::Run(id)) => self.act(id),
            Some(rivet_look::keys::Quick::Close) => {}
            None => self.actions = Some(panel),
        }
    }
}

/// Save what the editor holds. Gives why it couldn't.
fn save_edit(store: &mut Store, ed: &Editor) -> Result<(), String> {
    let sd = parse_date(&ed.start_date).ok_or(t!("bad-start-date"))?;
    let ed_date = parse_date(&ed.end_date).ok_or(t!("bad-end-date"))?;
    let (start, end) = if ed.all_day {
        if ed_date < sd {
            return Err(t!("ends-before-starts-date").into());
        }
        (When::Date(sd), When::Date(ed_date + Duration::days(1)))
    } else {
        let st = parse_time(&ed.start_time).ok_or(t!("bad-start-time"))?;
        let et = parse_time(&ed.end_time).ok_or(t!("bad-end-time"))?;
        let (s, e) = (sd.and_time(st), ed_date.and_time(et));
        if e < s {
            return Err(t!("ends-before-starts").into());
        }
        (When::from_local(s), When::from_local(e))
    };
    let title = ed.title.trim().to_string();
    let mut people = ed.invitees.clone();
    people.extend(parse_people(&ed.typing.text, true).0);
    if let Some(bad) = people.iter().find(|p| !rivet_look::people::is_address(&p.email)) {
        return Err(t!("bad-email", address = bad.email.as_str()));
    }
    let invitees: Vec<(String, String)> = people.iter().map(|p| (p.name.clone(), p.email.clone())).collect();
    let result = match &ed.was {
        None => {
            let mut ev = Event::new(&title, start, end);
            ev.location = ed.location.trim().to_string();
            ev.description = ed.notes.trim_end().to_string();
            ev.set_invitees(&invitees);
            ev.rrule = ed.repeat.rule();
            if let Reminder::Before(d) = ed.remind {
                rivet_cal::alarm::set_reminder(&mut ev, Some(d));
            }
            store.save(&ed.cal, &ev)
        }
        Some((was, dir, original)) => {
            // Only what was changed here goes into the event as it is now: a sync or another
            // program may have changed it since the editor opened.
            let fill = |ev: &mut Event| {
                if title != was.summary.trim() {
                    ev.summary = title.clone();
                }
                if ed.location.trim() != was.location.trim() {
                    ev.location = ed.location.trim().to_string();
                }
                if ed.notes.trim_end() != was.description.trim_end() {
                    ev.description = ed.notes.trim_end().to_string();
                }
                if invitees != was.invitees() {
                    ev.set_invitees(&invitees);
                }
                match ed.remind {
                    _ if ed.remind == ed.opened.3 => {}
                    Reminder::Before(d) => rivet_cal::alarm::set_reminder(ev, Some(d)),
                    Reminder::None => rivet_cal::alarm::set_reminder(ev, None),
                    Reminder::Other => {}
                }
            };
            let timed = (ed.all_day, [ed.start_date.clone(), ed.start_time.clone(), ed.end_date.clone(), ed.end_time.clone()]) != (ed.opened.0, ed.opened.1.clone());
            let stored = |id: &Option<When>| store.calendars.iter().filter(|c| &c.dir == dir).flat_map(|c| c.items.iter()).flat_map(|i| i.events.iter()).find(|e| e.uid == was.uid && &e.recurrence_id == id).cloned();
            let repeating = was.rrule.is_some() || was.recurrence_id.is_some();
            if repeating && !ed.every {
                // Only this one: a changed occurrence beside the series.
                let id = Some(was.recurrence_id.clone().unwrap_or_else(|| original.clone()));
                let changed = stored(&id);
                let new = changed.is_none();
                let mut one = changed.unwrap_or_else(|| stored(&None).unwrap_or_else(|| was.clone()));
                fill(&mut one);
                one.rrule = None;
                one.exdates.clear();
                one.rdates.clear();
                one.recurrence_id = id;
                if new || timed {
                    (one.start, one.end) = in_zones_of(was, start, end);
                }
                store.save(dir, &one)
            } else {
                // The series (or the one event): moved by as much as the occurrence was.
                let master = stored(&None).or_else(|| stored(&was.recurrence_id)).unwrap_or_else(|| was.clone());
                let mut m = master.clone();
                fill(&mut m);
                if ed.repeat != ed.opened.2 {
                    m.rrule = ed.repeat.rule();
                }
                if timed {
                    let moved = start.local() - ed.shown_start;
                    let length = end.local() - start.local();
                    let new_start = master.start.local() + moved;
                    if ed.all_day {
                        m.start = When::Date(new_start.date());
                        m.end = When::Date((new_start + length).date().max(new_start.date() + Duration::days(1)));
                    } else {
                        let ends = if master.all_day() { &master.start } else { &master.end };
                        m.start = keep_kind(&master.start, new_start);
                        m.end = keep_kind(ends, new_start + length);
                    }
                }
                let moving = ed.cal != *dir;
                let moved_over = if moving { store.move_event(dir, &ed.cal, &m.uid) } else { Ok(()) };
                moved_over.and_then(|()| store.save_series(if moving { &ed.cal } else { dir }, &m))
            }
        }
    };
    result.map_err(|e| t!("cant-save-event", error = e.to_string()))
}

/// A new start and end, each in the zone the event wrote its own in (a flight's can differ).
fn in_zones_of(ev: &Event, start: When, end: When) -> (When, When) {
    if start.is_date() || ev.all_day() {
        return (start, end);
    }
    (keep_kind(&ev.start, start.local()), keep_kind(&ev.end, end.local()))
}

/// A new start or end (`t`, on this computer's clock) in the form the event's start was written
/// in: an event in a named zone stays in it, one in UTC stays in UTC.
fn keep_kind(like: &When, t: NaiveDateTime) -> When {
    let here = chrono::TimeZone::from_local_datetime(&Local, &t).earliest();
    match (like, here) {
        (When::Floating(_), _) => When::Floating(t),
        (When::Zoned(_, z), Some(h)) => match rivet_cal::event::zone(z) {
            Some(tz) => When::Zoned(h.with_timezone(&tz).naive_local(), z.clone()),
            None => When::from_local(t),
        },
        (When::Utc(_), Some(h)) => When::Utc(h.with_timezone(&chrono::Utc)),
        _ => When::from_local(t),
    }
}

fn days_in(y: i32, m: u32) -> u32 {
    let next = if m == 12 { NaiveDate::from_ymd_opt(y + 1, 1, 1) } else { NaiveDate::from_ymd_opt(y, m + 1, 1) };
    next.and_then(|n| n.pred_opt()).map(|d| d.day()).unwrap_or(28)
}

// ------------------------------------------------------------------ drawing

impl eframe::App for CalendarApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.look.style);
        self.look.frame(&ctx, &self.s.look.choice(), self.shot.is_none());
        rivet_look::crash::show_unseen(&ctx, &crate::CRASH);
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m));
        self.take_launches(&ctx);
        self.take_drops(&ctx, frame);
        self.chooser.watch(frame);
        if let Some(((), paths)) = self.chooser.show(&ctx)
            && let Some(p) = paths.first()
        {
            self.ask_import(&p.to_string_lossy());
        }
        // Changes made elsewhere (another program, a sync) show within seconds: the loader wakes
        // the window when it has them, so nothing here runs on a timer.
        if let Some(l) = &self.loader {
            while let Ok((generation, store)) = l.got.try_recv() {
                // The first reading is always taken (nothing made here can be in it yet).
                if generation >= self.generation || !self.loaded {
                    self.store = store;
                    self.loaded = true;
                    self.version += 1;
                }
            }
        }
        // A new day: today moves.
        let midnight = (Local::now().date_naive() + Duration::days(1)).and_time(NaiveTime::MIN) - Local::now().naive_local();
        ctx.request_repaint_after(midnight.to_std().unwrap_or_default());
        if self.loaded
            && let Some(uid) = self.open_uid.take()
        {
            let found = self.occurrences(self.day, self.day + Duration::days(1)).into_iter().find(|o| uid.is_empty() || self.store.event(o).is_some_and(|e| e.uid == uid));
            if let Some(o) = found {
                // Checks: RIVET_CALENDAR_EDIT=1 opens the editor; otherwise an event opens on its details.
                if self.shot.is_some() && std::env::var_os("RIVET_CALENDAR_EDIT").is_some() {
                    self.edit(&o);
                } else {
                    self.show_details(&o);
                }
                // Checks: RIVET_CALENDAR_DELETE=1 asks before deleting the event opened.
                if let Some(ed) = self.editor.as_mut().filter(|_| self.shot.is_some() && std::env::var_os("RIVET_CALENDAR_DELETE").is_some()) {
                    ed.confirm = true;
                }
            }
        }
        self.tend_feeds(&ctx);
        self.keys(&ctx);
        let v = ctx.global_style().visuals.clone();
        let accent = v.selection.bg_fill;
        // As in Rivet Files and Riveting: the toolbar and the sidebar are one surface, and the
        // days are set into it on a lower one, rounded where they meet it.
        let chrome = v.panel_fill;
        if self.placement() == Placement::Bar {
            let bar = egui::Frame::NONE.fill(chrome).inner_margin(egui::Margin::symmetric(6, 2));
            egui::Panel::top("calendar-menubar").show_separator_line(false).frame(bar).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut Menus::draw(ui)));
            });
        }
        toolbar::panel("calendar-toolbar", chrome).show(ui, |ui| self.toolbar(ui));
        self.status_bar(ui);
        let sidebar = self.s.show_sidebar;
        // With the sidebar hidden, its foot is a bar along the bottom while it has news.
        let foot_bar = !sidebar && self.foot().is_some_and(|f| f.news);
        if foot_bar {
            egui::Panel::bottom("calendar-foot").show_separator_line(false).frame(egui::Frame::NONE.fill(chrome).inner_margin(egui::Margin { left: rivet_look::toolbar::SIDE_PAD, right: rivet_look::toolbar::SIDE_PAD, top: 4, bottom: 5 })).show(ui, |ui| self.sidebar_foot(ui));
        }
        if sidebar {
            egui::Panel::left("calendar-sidebar").show_separator_line(false).resizable(false).exact_size(sidebar::NAV_WIDTH).frame(sidebar::frame(&v)).show(ui, |ui| self.sidebar(ui, accent, chrome));
        }
        let around = rivet_look::toolbar::Around { left: sidebar, right: false, bottom: foot_bar || !self.notices.is_empty() };
        let (outer, inner) = rivet_look::toolbar::inset(&v, around);
        egui::CentralPanel::no_frame().frame(outer).show(ui, |ui| {
            inner.inner_margin(egui::Margin { left: 10, right: 12, top: 8, bottom: 10 }).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                // The views draw on the surface they're set on.
                ui.visuals_mut().panel_fill = v.extreme_bg_color;
                match self.s.view {
                    _ if self.search.as_ref().is_some_and(|s| !s.query.trim().is_empty()) => self.results(ui, accent),
                    View::Month => self.month(ui, accent),
                    View::Week => self.days(ui, accent, 7),
                    View::Day => self.days(ui, accent, 1),
                    View::Agenda => self.agenda(ui, accent),
                }
            });
        });
        self.prefs_window(&ctx);
        self.details_window(&ctx);
        if details::LINK_REFUSED.swap(false, std::sync::atomic::Ordering::Relaxed) {
            self.fail(t!("link-refused").into());
        }
        self.editor_window(&ctx);
        self.calendar_window(&ctx);
        self.trash_window(&ctx);
        self.import_window(&ctx);
        self.account_window(&ctx);
        self.setup_window(&ctx);
        self.account_remove_window(&ctx);
        self.move_window(&ctx);
        self.server_address_window(&ctx);
        self.actions_panel(&ctx);
        if std::mem::take(&mut self.quit) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}

impl CalendarApp {
    /// How the Burrow Bubble account syncs, or None, so nothing shows, when there's no such
    /// account or this computer isn't paired.
    fn cloud_status(&self) -> Option<burrow_bubble_client::status::Status> {
        if self.sync_sample.is_some() {
            return self.sync_sample.clone();
        }
        let ids: Vec<&String> = self.store.calendars.iter().filter_map(|c| c.account.as_ref()).collect();
        if ids.is_empty() || !rivet_cal::caldav::accounts().iter().any(|a| a.cloud && ids.contains(&&a.id)) || !burrow_bubble_client::apps::on(&burrow_bubble_client::apps::CALENDAR) {
            return None;
        }
        let c = &self.cloud_sync;
        let s = burrow_bubble_client::status::Status::for_pairing(true)?;
        Some(burrow_bubble_client::status::Status { what: t!("sync-what").into(), syncing: c.since, synced: c.synced, error: c.error.clone(), waiting: c.waiting, ..s })
    }

    /// What the toolbar's title says: the month, the week or the day shown. `short` is the form
    /// for a narrow window.
    fn title(&self, short: bool) -> String {
        match (self.s.view, short) {
            (View::Month | View::Agenda, false) => day_words(self.day, DayWords::MonthYear),
            (View::Month | View::Agenda, true) => day_words(self.day, DayWords::MonthShortOfYear),
            (View::Day, false) => day_words(self.day, DayWords::Full),
            (View::Day, true) => day_words(self.day, DayWords::Short),
            (View::Week, _) => {
                let a = week_of(self.day, self.s.monday_first);
                let b = a + Duration::days(6);
                match (a.month() == b.month(), short) {
                    (true, false) => t!("week-in-month", from = a.day(), to = b.day(), month = rivet_cal::face::month_name(b.month(), true), year = b.year().to_string()),
                    (true, true) => t!("week-in-month-short", from = a.day(), to = b.day(), month = rivet_cal::face::month_name(b.month(), false)),
                    (false, false) => t!("range", from = day_words(a, DayWords::MonthShort), to = day_words(b, DayWords::MonthShortYear)),
                    (false, true) => t!("range", from = day_words(a, DayWords::MonthShort), to = day_words(b, DayWords::MonthShort)),
                }
            }
        }
    }

    /// The toolbar, as in Rivet Files and Riveting: the sidebar's switch, Today and the arrows at
    /// the left, the view, New Event and the menu at the right, and what's shown in the middle of
    /// the window. As the window narrows, the title takes its short form, then Today becomes its
    /// icon, then the title leaves the middle for the room between the groups and is cut short.
    fn toolbar(&mut self, ui: &mut egui::Ui) {
        use rivet_look::toolbar::{self as tb, BUTTON, GROUP_GAP, SPACING};
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let edge = ui.max_rect();
        let font = ui_font(16.0);
        let button_font = egui::TextStyle::Button.resolve(ui.style());
        let width = |t: &str, f: &egui::FontId| ui.painter().layout_no_wrap(t.to_string(), f.clone(), Color32::WHITE).size().x;
        let pad = ui.spacing().button_padding.x;
        let view = view_words(self.s.view);
        let today_text = width(crate::keys::TODAY.words(), &button_font) + 2.0 * pad;
        let choice = width(view, &button_font) + 2.0 * pad + 12.0 + ui.spacing().item_spacing.x;
        let (long, short) = (self.title(false), self.title(true));
        let (long_w, short_w) = (width(&long, &font), width(&short, &font));
        let left = |today: f32| BUTTON.x + GROUP_GAP + today + 2.0 * (SPACING + BUTTON.x);
        let hamburger = self.placement() == Placement::Hamburger;
        let find_w = if self.search.is_some() { SEARCH_W } else { BUTTON.x };
        let right = choice + GROUP_GAP + BUTTON.x + if hamburger { GROUP_GAP + BUTTON.x } else { 0.0 } + SPACING + find_w;
        // A title fits in the middle when half of it, and a gap, fit on each side of the middle.
        let fits = |today: f32, w: f32| edge.center().x - w / 2.0 - 16.0 >= edge.left() + left(today) && edge.center().x + w / 2.0 + 16.0 <= edge.right() - right;
        let (today_icon, title, title_w, centered) = if fits(today_text, long_w) {
            (false, long, long_w, true)
        } else if fits(today_text, short_w) {
            (false, short, short_w, true)
        } else {
            (true, short, short_w, fits(BUTTON.x, short_w))
        };
        let (mut left_end, mut right_start) = (edge.left(), edge.right());
        let row = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = SPACING;
            let on = self.s.show_sidebar;
            if tb::icon_button(ui, Glyph::Sidebar, "", &self.tip(if on { t!("tip-hide-sidebar") } else { t!("tip-show-sidebar") }, &crate::keys::SIDEBAR), true, false, true, BUTTON).clicked() {
                self.s.show_sidebar = !on;
                self.s.save();
            }
            ui.add_space(GROUP_GAP - SPACING);
            let today = if today_icon {
                let t = self.icons.symbolic(&ctx, "x-office-calendar-symbolic", 32);
                tb::icon_button(ui, t.as_ref(), crate::keys::TODAY.words(), &self.tip(crate::keys::TODAY.words(), &crate::keys::TODAY), true, false, true, BUTTON)
            } else {
                let b = ui.add(egui::Button::new(crate::keys::TODAY.words()).min_size(Vec2::new(0.0, BUTTON.y)));
                match self.s.keys.shown(&crate::keys::TODAY) {
                    k if k.is_empty() => b,
                    k => b.on_hover_text(k),
                }
            };
            if today.clicked() {
                self.day = Local::now().date_naive();
                self.mini = self.day.with_day(1).unwrap_or(self.day);
            }
            if tb::icon_button(ui, Glyph::Back, "", &self.tip_beside(t!("tip-previous"), t!("keys-left"), &crate::keys::EARLIER), true, false, true, BUTTON).clicked() {
                self.step(-1);
            }
            if tb::icon_button(ui, Glyph::Forward, "", &self.tip_beside(t!("tip-next"), t!("keys-right"), &crate::keys::LATER), true, false, true, BUTTON).clicked() {
                self.step(1);
            }
            left_end = ui.min_rect().right();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = SPACING;
                if hamburger {
                    let menu = rivet_menu::hamburger(ui, t!("menu-button"), |m| self.menus(m));
                    if self.prefs.show_menu {
                        egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&menu));
                    }
                    ui.add_space(GROUP_GAP - SPACING);
                }
                if tb::icon_button(ui, Glyph::Add, "", &self.tip(crate::keys::NEW_EVENT.words(), &crate::keys::NEW_EVENT), true, false, true, BUTTON).clicked() {
                    self.new_event(self.day, None);
                }
                ui.add_space(GROUP_GAP - SPACING);
                let chevron = self.icons.symbolic(&ctx, "pan-down-symbolic", 32);
                let shown = self.s.view;
                let mut pick = None;
                let keys: Vec<String> = crate::keys::VIEWS.iter().map(|(_, a)| self.s.keys.shown(a)).filter(|k| !k.is_empty()).collect();
                let view_tip = if keys.is_empty() { t!("tip-view").to_string() } else { t!("tip-with-keys", tip = t!("tip-view"), keys = keys.join(", ")) };
                let map = &self.s.keys;
                let choice = tb::choice_button(ui, view, chevron.as_ref(), &view_tip, |ui| {
                    let mut m = Menus::popup(ui);
                    for (w, a) in crate::keys::VIEWS {
                        if m.radio(view_words(w), &map.shown(&a), shown == w) {
                            pick = Some(w);
                        }
                    }
                });
                if self.view_menu {
                    egui::Popup::open_id(ui.ctx(), egui::Popup::default_response_id(&choice));
                }
                if let Some(w) = pick {
                    self.set_view(w);
                }
                self.search_box(ui);
                right_start = ui.min_rect().left();
            });
        });
        let r = row.response.rect;
        let (x0, x1) = if centered { (edge.center().x - title_w / 2.0, edge.center().x + title_w / 2.0) } else { (left_end + 12.0, right_start - 12.0) };
        if x1 - x0 >= 24.0 {
            let at = Rect::from_min_max(Pos2::new(x0, r.top()), Pos2::new(x1, r.bottom()));
            ui.scope_builder(egui::UiBuilder::new().max_rect(at).layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight)), |ui| {
                ui.add(egui::Label::new(egui::RichText::new(&title).font(font).color(v.strong_text_color())).truncate());
            });
        }
    }

    /// What the foot of the sidebar says: what's being done or was just done, else when the
    /// calendars on servers last synced. None with nothing to say.
    fn foot(&self) -> Option<Foot> {
        let busy = |text: String| Some(Foot { text, tip: String::new(), mark: Mark::Busy, news: true });
        if !self.loaded {
            return busy(t!("reading").into());
        }
        if let Some((w, _)) = self.job.as_ref().filter(|(w, _)| !w.is_empty()) {
            return busy(w.clone());
        }
        if self.servers.since.is_some() {
            return busy(t!("syncing").into());
        }
        if let Some(n) = &self.note {
            return Some(Foot { text: n.clone(), tip: t!("foot-dismiss").into(), mark: Mark::Note, news: true });
        }
        if let Some(e) = &self.servers.error {
            return Some(Foot { text: t!("foot-cant-sync").into(), tip: t!("foot-cant-sync-tip", names = e.as_str()), mark: Mark::Problem, news: true });
        }
        let synced = self.servers.synced.map(|t| t!("foot-synced", ago = ago(t.elapsed().map_or(0, |a| a.as_secs()))));
        let has = self.store.calendars.iter().any(|c| c.account.is_some());
        let text = synced.or_else(|| has.then(|| t!("foot-not-synced").into()))?;
        Some(Foot { text, tip: crate::keys::SYNC.words().into(), mark: Mark::Synced, news: false })
    }

    /// The foot of the sidebar: syncing with the calendars' servers, how it went, and what was
    /// just done; the Burrow Bubble account's icon at the right.
    fn sidebar_foot(&mut self, ui: &mut egui::Ui) {
        let Some(f) = self.foot() else { return };
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let can_sync = self.store.calendars.iter().any(|c| c.account.is_some()) && self.job.is_none() && self.servers.since.is_none();
        let mut sync = false;
        let mut dismiss = false;
        ui.horizontal(|ui| {
            ui.set_min_height(28.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(s) = self.cloud_status() {
                    match burrow_bubble_client::ui::sync_status::show(ui, &s) {
                        Some(burrow_bubble_client::ui::sync_status::Pressed::SyncNow) => sync = true,
                        Some(burrow_bubble_client::ui::sync_status::Pressed::Preferences) => self.open_prefs(prefs::Page::Cloud),
                        _ => {}
                    }
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if f.mark == Mark::Busy {
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                        widgets::paint_spinner(ui, r.center(), false);
                    } else if (can_sync || matches!(f.mark, Mark::Synced | Mark::Problem)) && toolbar::icon_button(ui, Glyph::Refresh, "", crate::keys::SYNC.words(), can_sync, false, true, Vec2::splat(24.0)).clicked() {
                        sync = true;
                    }
                    let color = if f.mark == Mark::Problem { rivet_look::theme::status(&ctx).danger } else { v.weak_text_color() };
                    let label = ui.add(egui::Label::new(egui::RichText::new(&f.text).size(12.5 * rivet_look::fonts::scale()).color(color)).truncate().sense(if f.tip.is_empty() { Sense::hover() } else { Sense::click() }));
                    let label = label.role(Role::Label, f.text.clone());
                    let label = if f.news { label.announce() } else { label };
                    if !f.tip.is_empty() && label.on_hover_text(&f.tip).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        match f.mark {
                            Mark::Note => dismiss = true,
                            _ => sync = can_sync,
                        }
                    }
                });
            });
        });
        if dismiss {
            self.note = None;
        }
        if sync {
            self.sync_soon = Some(0.0);
            ctx.request_repaint();
        }
    }

    /// The sidebar: the small month and the calendars, which scroll, over its foot.
    fn sidebar(&mut self, ui: &mut egui::Ui, accent: Color32, side: Color32) {
        let foot = self.foot().is_some();
        let room = if foot { 34.0 } else { 0.0 };
        egui::ScrollArea::vertical().id_salt("calendar-sidebar").max_height((ui.available_height() - room).max(40.0)).auto_shrink([false, false]).show(ui, |ui| self.sidebar_body(ui, accent, side));
        if foot {
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| self.sidebar_foot(ui));
        }
    }

    fn sidebar_body(&mut self, ui: &mut egui::Ui, accent: Color32, side: Color32) {
        let v = ui.visuals().clone();
        let retro = rivet_look::style::retro(ui.ctx());
        // ---- the small month
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(day_words(self.mini, DayWords::MonthYear)).font(ui_font(13.5)).color(v.strong_text_color()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let small = Vec2::new(24.0, 22.0);
                if toolbar::icon_button(ui, Glyph::Forward, "", t!("next-month"), true, false, true, small).clicked() {
                    self.mini = add_months(self.mini, 1);
                }
                if toolbar::icon_button(ui, Glyph::Back, "", t!("previous-month"), true, false, true, small).clicked() {
                    self.mini = add_months(self.mini, -1);
                }
            });
        });
        ui.add_space(4.0);
        let w = ui.available_width();
        let cell = w / 7.0;
        let first = week_of(self.mini, self.s.monday_first);
        let busy: std::collections::HashSet<NaiveDate> = self.occurrences(first, first + Duration::days(42)).iter().flat_map(|o| o.days().collect::<Vec<_>>()).collect();
        let (head, _) = ui.allocate_exact_size(Vec2::new(w, 18.0), Sense::hover());
        let initials = weekday_initials();
        for i in 0..7 {
            let d = first + Duration::days(i);
            let name = &initials[d.weekday().num_days_from_monday() as usize];
            ui.painter().text(Pos2::new(head.left() + cell * (i as f32 + 0.5), head.center().y), Align2::CENTER_CENTER, name, ui_font(10.5), v.weak_text_color());
        }
        let today = Local::now().date_naive();
        for row in 0..6 {
            let (line, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
            for col in 0..7 {
                let d = first + Duration::days(row * 7 + col);
                let r = Rect::from_center_size(Pos2::new(line.left() + cell * (col as f32 + 0.5), line.center().y), Vec2::splat(24.0));
                let resp = ui.interact(r, egui::Id::unique(("mini", d)), Sense::click()).role(Role::Button, day_words(d, DayWords::Full)).selected(d == self.day);
                let p = ui.painter();
                if d == today {
                    day_mark(p, r.center(), 11.0, accent, &v, retro, true);
                } else if d == self.day {
                    day_mark(p, r.center(), 11.0, mix(side, v.text_color(), 0.14), &v, retro, true);
                } else if resp.hovered() {
                    day_mark(p, r.center(), 11.0, mix(side, v.text_color(), 0.07), &v, retro, false);
                }
                let ink = if d == today {
                    on(accent)
                } else if d.month() != self.mini.month() {
                    v.weak_text_color().gamma_multiply(0.6)
                } else {
                    v.text_color()
                };
                p.text(r.center(), Align2::CENTER_CENTER, d.day().to_string(), ui_font(11.5), ink);
                if busy.contains(&d) && d != today {
                    p.circle_filled(Pos2::new(r.center().x, r.bottom() - 2.0), 1.6, accent);
                }
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.day = d;
                    if d.month() != self.mini.month() {
                        self.mini = d.with_day(1).unwrap_or(d);
                    }
                }
            }
        }
        ui.add_space(14.0);
        // ---- the calendars
        ui.horizontal(|ui| {
            sidebar::heading(ui, t!("calendars"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let plus = toolbar::icon_button(ui, Glyph::Add, "", t!("tip-new-calendar"), true, false, true, Vec2::new(24.0, 22.0));
                // A shortcut to what the menu's File menu adds.
                egui::Popup::menu(&plus).show(|ui| self.add_items(&mut Menus::popup(ui)));
            });
        });
        ui.add_space(2.0);
        let mut toggle: Option<String> = None;
        let mut edit: Option<usize> = None;
        let mut refresh: Option<PathBuf> = None;
        let mut trash: Option<usize> = None;
        let mut sync_now = false;
        let mut cloud_switch: Option<bool> = None;
        let shot = self.shot.is_some();
        let mut remove_account: Option<String> = None;
        let mut move_account: Option<String> = None;
        let mut change_address = false;
        let accounts = self.accounts();
        let ai = self.ai.clone();
        for (i, cal) in self.store.calendars.iter().enumerate() {
            let shown = !self.s.hidden.contains(&cal.id);
            let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), sidebar::ROW), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(r, if retro { r_button() } else { r_md() }, rivet_look::list::hover_fill(&v, side));
            }
            let c = self.color_of(i);
            let bx = Rect::from_center_size(Pos2::new(r.left() + 20.0, r.center().y), Vec2::splat(16.0));
            widgets::paint_check(ui.painter(), &v, bx, shown, Some(c));
            // A subscription says so; another calendar that can't be written too.
            let name = if cal.feed.is_some() || !cal.read_only { cal.name.clone() } else { t!("calendar-read-only-name", name = cal.name.as_str()) };
            let marks = if cal.feed.is_some() || cal.ai_off { 22.0 } else { 0.0 };
            let g = one_line(ui.painter(), &name, ui_font(14.0), if shown { v.text_color() } else { v.weak_text_color() }, r.right() - bx.right() - 20.0 - marks);
            ui.painter().galley(Pos2::new(bx.right() + 10.0, r.center().y - g.size().y / 2.0), g, v.text_color());
            if cal.feed.is_some() {
                // A subscription: a small mark at the end of its row.
                let at = Pos2::new(r.right() - 12.0, r.center().y);
                // Two arcs and a dot: the usual sign for a feed.
                for rad in [3.5f32, 6.5] {
                    let arc = (0..=8).map(|j| at + Vec2::new(-3.0, 3.0) + Vec2::angled(-std::f32::consts::FRAC_PI_2 + j as f32 / 8.0 * std::f32::consts::FRAC_PI_2) * rad).collect();
                    ui.painter().add(egui::Shape::line(arc, Stroke::new(1.3, v.weak_text_color())));
                }
                ui.painter().circle_filled(at + Vec2::new(-3.0, 3.0), 1.3, v.weak_text_color());
            }
            if cal.ai_off {
                // Hidden from AI: a small circle with a line through it at the end of its row.
                let at = Pos2::new(r.right() - 12.0, r.center().y);
                ui.painter().circle_stroke(at, 5.0, Stroke::new(1.3, v.weak_text_color()));
                ui.painter().line_segment([at + Vec2::new(-3.5, 3.5), at + Vec2::new(3.5, -3.5)], Stroke::new(1.3, v.weak_text_color()));
            }
            let tip = match (&cal.feed, &cal.account) {
                (Some(url), _) => {
                    let when = rivet_cal::feed::fetched(&cal.dir).and_then(|t| t.elapsed().ok()).map(|a| ago(a.as_secs())).unwrap_or_else(|| t!("feed-not-yet").into());
                    t!("feed-tip", url = url.as_str(), when = when)
                }
                (None, Some(id)) => {
                    let name = accounts.iter().find(|a| &a.id == id).map(|a| a.name.clone()).unwrap_or_else(|| id.clone());
                    if cal.ai_off { format!("{}\n{}", t!("synced-with", name = name.as_str()), burrow_bubble_client::ui::ai::hidden_text()) } else { t!("synced-with", name = name.as_str()) }
                }
                _ => String::new(),
            };
            let resp = resp.role(Role::CheckBox, if cal.feed.is_some() || !cal.read_only { cal.name.clone() } else { t!("calendar-read-only-name", name = cal.name.as_str()) }).toggled(shown);
            let resp = if tip.is_empty() { resp } else { resp.described(tip.replace('\n', ". ")) };
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            let resp = if tip.is_empty() { resp } else { resp.on_hover_text(tip) };
            if resp.clicked() {
                toggle = Some(cal.id.clone());
            }
            rivet_menu::context(&resp, |m| {
                if m.item(t!("item-rename"), "", true) {
                    edit = Some(i);
                }
                if cal.feed.is_some() && m.item(t!("item-refresh"), "", true) {
                    refresh = Some(cal.dir.clone());
                }
                if cal.account.is_some() && m.item(crate::keys::SYNC.words(), "", true) {
                    sync_now = true;
                }
                if let Some(id) = rivet_cal::caldav::link(&cal.dir).and_then(|l| rivet_cal::caldav::cloud_id(&l, &accounts))
                    && let Some(ui) = m.ui()
                {
                    burrow_bubble_client::ui::ai::item_switch(ui, &ai, "calendar", &id);
                    burrow_bubble_client::ui::ai::error(ui, &ai);
                }
                m.separator();
                match &cal.account {
                    // A server's calendar goes with its account (deleting it on the server is for the server).
                    Some(id) => {
                        if accounts.iter().any(|a| &a.id == id && a.cloud) {
                            let on = shot || burrow_bubble_client::apps::on(&burrow_bubble_client::apps::CALENDAR);
                            if m.check(burrow_bubble_client::apps::CALENDAR.data.map_or("", |d| d.label_text()), "", on) && !shot {
                                cloud_switch = Some(!on);
                            }
                            if m.item(t!("item-change-server"), "", true) {
                                change_address = true;
                            }
                        }
                        if accounts.iter().any(|a| &a.id == id && !a.cloud) && m.item(t!("item-move-to-bubble"), "", true) {
                            move_account = Some(id.clone());
                        }
                        if m.item(t!("item-remove-account"), "", true) {
                            remove_account = Some(id.clone());
                        }
                    }
                    None => {
                        if m.item(if cal.feed.is_some() { t!("item-unsubscribe") } else { t!("item-trash") }, "", true) {
                            trash = Some(i);
                        }
                    }
                }
            });
        }
        if let Some(id) = toggle {
            match self.s.hidden.iter().position(|h| *h == id) {
                Some(i) => {
                    self.s.hidden.remove(i);
                }
                None => self.s.hidden.push(id),
            }
            self.s.save();
        }
        if let Some(i) = edit {
            let c = &self.store.calendars[i];
            self.cal_edit = Some(CalEdit { dir: Some(c.dir.clone()), name: c.name.clone(), color: c.color.unwrap_or(COLORS[i % COLORS.len()]), feed: None });
        }
        if let Some(i) = trash {
            let c = &self.store.calendars[i];
            self.trash_ask = Some((c.dir.clone(), c.name.clone()));
        }
        if let Some(on) = cloud_switch {
            match burrow_bubble_client::apps::set(burrow_bubble_client::apps::CALENDAR.id, on) {
                Ok(()) => sync_now |= on,
                Err(e) => self.fail(e),
            }
        }
        if sync_now {
            self.sync_soon = Some(ui.ctx().input(|i| i.time));
        }
        if change_address {
            let current = burrow_bubble_client::saved_address().unwrap_or_default();
            self.server_address = Some(burrow_bubble_client::ui::address::Address::opened(&current));
        }
        if let Some(id) = remove_account {
            let name = accounts.iter().find(|a| a.id == id).map(|a| a.name.clone()).unwrap_or_else(|| id.clone());
            self.account_ask = Some((id, name));
        }
        if let Some(id) = move_account {
            let name = accounts.iter().find(|a| a.id == id).map(|a| a.name.clone()).unwrap_or_else(|| id.clone());
            self.move_ask = Some((id, name));
        }
        if let Some(dir) = refresh
            && self.job.is_none()
        {
            let name = self.store.calendars.iter().find(|c| c.dir == dir).map(|c| c.name.clone()).unwrap_or_default();
            let ctx = ui.ctx().clone();
            self.run(&ctx, &t!("refreshing", name = name.as_str()), move || rivet_cal::feed::refresh(&dir).map(|n| format!("{name}: {}", events_word(n))));
        }
        if self.store.calendars.is_empty() {
            sidebar::empty(ui, t!("no-calendars"), t!("no-calendars-line"));
        }
    }

    /// An event's chip in a month cell or the all-day strip.
    fn chip(&self, ui: &mut egui::Ui, r: Rect, o: &Occurrence, id: egui::Id) -> egui::Response {
        let v = ui.visuals().clone();
        let resp = ui.interact(r, id, Sense::click());
        let c = self.color_of(o.cal);
        let title = self.store.event(o).map(|e| if e.summary.trim().is_empty() { t!("untitled").to_string() } else { e.summary.clone() }).unwrap_or_default();
        let p = ui.painter();
        if o.all_day {
            p.rect_filled(r, r_xs(), if resp.hovered() { mix(c, Color32::WHITE, 0.12) } else { c });
            self.also_stripes(p, r, o);
            if rivet_look::style::retro(ui.ctx()) {
                p.rect_stroke(r, r_xs(), Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Inside);
            }
            let g = one_line(p, &title, ui_font(11.5), on(c), r.width() - 10.0 - 4.0 * o.also.len().min(3) as f32);
            p.galley(Pos2::new(r.left() + 6.0, r.center().y - g.size().y / 2.0), g, on(c));
        } else {
            if resp.hovered() {
                p.rect_filled(r, r_xs(), mix(v.panel_fill, v.text_color(), 0.07));
            }
            // A dot for each calendar it's in, overlapping, its own on top.
            let dots: Vec<Color32> = std::iter::once(c).chain(self.also_colors(o)).collect();
            let more = 4.0 * (dots.len() - 1) as f32;
            for (k, d) in dots.iter().enumerate().rev() {
                let at = Pos2::new(r.left() + 6.0 + 4.0 * k as f32, r.center().y);
                if k > 0 {
                    p.circle_filled(at, 4.0, v.panel_fill);
                }
                p.circle_filled(at, 3.0, *d);
            }
            let time = clock(o.start.time(), self.s.clock_24);
            let tg = p.layout_no_wrap(time, ui_font(11.0), v.weak_text_color());
            let tw = tg.size().x + more;
            p.galley(Pos2::new(r.left() + 13.0 + more, r.center().y - tg.size().y / 2.0), tg, v.weak_text_color());
            let g = one_line(p, &title, ui_font(11.5), v.text_color(), r.width() - 18.0 - tw);
            p.galley(Pos2::new(r.left() + 17.0 + tw, r.center().y - g.size().y / 2.0), g, v.text_color());
        }
        let name = if o.all_day { t!("all-day-event", title = title.as_str()) } else { format!("{} {title}", clock(o.start.time(), self.s.clock_24)) };
        let resp = resp.role(Role::Button, name);
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        match self.in_calendars(o) {
            Some(t) => resp.on_hover_text(t),
            None => resp,
        }
    }

    fn month(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let v = ui.visuals().clone();
        let first_of = self.day.with_day(1).unwrap_or(self.day);
        let first = week_of(first_of, self.s.monday_first);
        let all = self.occurrences(first, first + Duration::days(42));
        let area = ui.available_rect_before_wrap();
        ui.allocate_rect(area, Sense::hover());
        let head = 26.0;
        let (cw, ch) = (area.width() / 7.0, (area.height() - head) / 6.0);
        let line = Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.09));
        let today = Local::now().date_naive();
        let retro = rivet_look::style::retro(ui.ctx());
        for i in 0..7 {
            let d = first + Duration::days(i);
            ui.painter().text(Pos2::new(area.left() + cw * (i as f32 + 0.5), area.top() + head / 2.0), Align2::CENTER_CENTER, rivet_cal::face::weekday_name(d.weekday().num_days_from_monday() as usize, false), ui_font(11.5), v.weak_text_color());
        }
        let mut open: Option<Occurrence> = None;
        let mut new_on: Option<NaiveDate> = None;
        let mut go_day: Option<NaiveDate> = None;
        let mut keyed = false;
        // Arrow keys move the selected day while the grid has the keyboard (the keys were left
        // for this, in `keys`). Focus follows, so the ring moves with it.
        let by = if self.grid_keys {
            ui.input_mut(|i| {
                let none = egui::Modifiers::NONE;
                if i.consume_key(none, Key::ArrowLeft) {
                    Some(-1)
                } else if i.consume_key(none, Key::ArrowRight) {
                    Some(1)
                } else if i.consume_key(none, Key::ArrowUp) {
                    Some(-7)
                } else if i.consume_key(none, Key::ArrowDown) {
                    Some(7)
                } else {
                    None
                }
            })
        } else {
            None
        };
        if let Some(by) = by {
            self.day += Duration::days(by);
            self.mini = self.day.with_day(1).unwrap_or(self.day);
        }
        let follow = by.is_some();
        for row in 0..6 {
            for col in 0..7 {
                let d = first + Duration::days(row * 7 + col);
                let r = Rect::from_min_size(Pos2::new(area.left() + cw * col as f32, area.top() + head + ch * row as f32), Vec2::new(cw, ch));
                let cell_id = egui::Id::unique(("month-cell", d));
                if follow && d == self.day {
                    ui.memory_mut(|m| m.request_focus(cell_id));
                }
                let resp = ui.interact(r, cell_id, Sense::click()).role(Role::GridCell, day_words(d, DayWords::Full)).selected(d == self.day).described(t!("month-cell-help"));
                if resp.has_focus() {
                    keyed = true;
                }
                let p = ui.painter();
                if d == self.day {
                    rivet_look::theme::paint_selected(p, r.shrink(1.0), if retro { r_button() } else { r_sm() }, &v, v.panel_fill, false);
                }
                p.rect_stroke(r, egui::CornerRadius::ZERO, line, egui::StrokeKind::Inside);
                // The day's number: today's on the accent.
                let n = Pos2::new(r.left() + 16.0, r.top() + 14.0);
                if d == today {
                    day_mark(p, n, 11.0, accent, &v, retro, true);
                }
                let ink = if d == today {
                    on(accent)
                } else if d == self.day && rivet_look::theme::beige_drawn() {
                    rivet_look::theme::selected_text(&v, v.text_color())
                } else if d.month() != first_of.month() {
                    v.weak_text_color().gamma_multiply(0.6)
                } else {
                    v.text_color()
                };
                p.text(n, Align2::CENTER_CENTER, d.day().to_string(), ui_font(12.0), ink);
                let mine: Vec<&Occurrence> = all.iter().filter(|o| o.days().any(|x| x == d)).collect();
                let room = ((r.height() - 30.0) / (CHIP + 2.0)).floor().max(0.0) as usize;
                let fits = if mine.len() > room { room.saturating_sub(1) } else { mine.len() };
                for (k, o) in mine.iter().take(fits).enumerate() {
                    let cr = Rect::from_min_size(Pos2::new(r.left() + 4.0, r.top() + 28.0 + k as f32 * (CHIP + 2.0)), Vec2::new(r.width() - 8.0, CHIP));
                    let chip = self.chip(ui, cr, o, egui::Id::unique(("chip", d, o.cal, o.item, o.ev, o.start)));
                    if chip.has_focus() {
                        keyed = true;
                    }
                    if chip.clicked() {
                        open = Some((*o).clone());
                    }
                }
                if mine.len() > fits {
                    let mr = Rect::from_min_size(Pos2::new(r.left() + 4.0, r.top() + 28.0 + fits as f32 * (CHIP + 2.0)), Vec2::new(r.width() - 8.0, CHIP));
                    let more = ui.interact(mr, egui::Id::unique(("more", d)), Sense::click()).role(Role::Button, t!("more-on", count = mine.len() - fits, day = day_words(d, DayWords::Long)));
                    ui.painter().text(Pos2::new(mr.left() + 6.0, mr.center().y), Align2::LEFT_CENTER, t!("more", count = mine.len() - fits), ui_font(11.5), if more.hovered() { v.text_color() } else { v.weak_text_color() });
                    if more.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        go_day = Some(d);
                    }
                }
                let keyboard = resp.clicked() && ui.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Space));
                if keyboard {
                    match mine.first() {
                        Some(o) => open = Some((*o).clone()),
                        None => new_on = Some(d),
                    }
                } else if resp.double_clicked() {
                    new_on = Some(d);
                } else if resp.clicked() {
                    self.day = d;
                }
            }
        }
        if let Some(o) = open {
            self.show_details(&o);
        }
        if let Some(d) = new_on {
            self.day = d;
            self.new_event(d, None);
        }
        if let Some(d) = go_day {
            self.day = d;
            self.set_view(View::Day);
        }
        self.grid_keys = keyed || follow;
    }

    /// The week (`n` = 7) or one day: a strip of whole-day events, then the hours.
    fn days(&mut self, ui: &mut egui::Ui, accent: Color32, n: i64) {
        let v = ui.visuals().clone();
        let first = if n == 7 { week_of(self.day, self.s.monday_first) } else { self.day };
        let all = self.occurrences(first, first + Duration::days(n));
        let today = Local::now().date_naive();
        let line = Stroke::new(1.0, mix(v.panel_fill, v.text_color(), 0.09));
        let retro = rivet_look::style::retro(ui.ctx());
        let w = ui.available_width();
        // The hours' column, wide enough for "All day" in the person's language.
        let all_day_w = ui.painter().layout_no_wrap(t!("all-day").to_string(), ui_font(10.5), v.weak_text_color()).size().x;
        let gutter = GUTTER.max((all_day_w + 16.0).ceil());
        let col = (w - gutter) / n as f32;
        // ---- the days' names
        let (head, _) = ui.allocate_exact_size(Vec2::new(w, 44.0), Sense::hover());
        for i in 0..n {
            let d = first + Duration::days(i);
            let x = head.left() + gutter + col * (i as f32 + 0.5);
            let p = ui.painter();
            p.text(Pos2::new(x, head.top() + 11.0), Align2::CENTER_CENTER, rivet_cal::face::weekday_name(d.weekday().num_days_from_monday() as usize, false), ui_font(11.0), v.weak_text_color());
            let c = Pos2::new(x, head.top() + 30.0);
            if d == today {
                day_mark(p, c, 13.0, accent, &v, retro, true);
            }
            p.text(c, Align2::CENTER_CENTER, d.day().to_string(), ui_font(15.0), if d == today { on(accent) } else { v.text_color() });
        }
        // ---- whole-day events
        let whole: Vec<&Occurrence> = all.iter().filter(|o| o.all_day).collect();
        // A week has room for four rows, a day for more; what doesn't fit is counted in the last.
        let most = if n == 1 { 12 } else { 4 };
        let rows = (0..n).map(|i| whole.iter().filter(|o| o.days().any(|x| x == first + Duration::days(i))).count()).max().unwrap_or(0).min(most);
        let mut open: Option<Occurrence> = None;
        let mut go: Option<NaiveDate> = None;
        if rows > 0 {
            let (strip, _) = ui.allocate_exact_size(Vec2::new(w, rows as f32 * (CHIP + 2.0) + 6.0), Sense::hover());
            ui.painter().text(Pos2::new(strip.left() + gutter - 8.0, strip.top() + CHIP / 2.0 + 2.0), Align2::RIGHT_CENTER, t!("all-day"), ui_font(10.5), v.weak_text_color());
            for i in 0..n {
                let d = first + Duration::days(i);
                let mine: Vec<&&Occurrence> = whole.iter().filter(|o| o.days().any(|x| x == d)).collect();
                let fits = if mine.len() > rows { rows - 1 } else { mine.len() };
                let at = |k: usize| Rect::from_min_size(Pos2::new(strip.left() + gutter + col * i as f32 + 2.0, strip.top() + 2.0 + k as f32 * (CHIP + 2.0)), Vec2::new(col - 4.0, CHIP));
                for (k, o) in mine.iter().take(fits).enumerate() {
                    if self.chip(ui, at(k), o, egui::Id::unique(("allday", d, o.cal, o.item, o.ev))).clicked() {
                        open = Some((**o).clone());
                    }
                }
                if mine.len() > fits {
                    // In the week, the day shows them; in the day, the agenda does.
                    let r = at(fits);
                    let more = ui.interact(r, egui::Id::unique(("allday-more", d)), Sense::click()).role(Role::Button, t!("more-on", count = mine.len() - fits, day = day_words(d, DayWords::Long)));
                    ui.painter().text(Pos2::new(r.left() + 6.0, r.center().y), Align2::LEFT_CENTER, t!("more", count = mine.len() - fits), ui_font(11.5), if more.hovered() { v.text_color() } else { v.weak_text_color() });
                    if more.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        go = Some(d);
                    }
                }
            }
            ui.painter().hline(strip.x_range(), strip.bottom(), line);
        }
        // ---- the hours
        let mut new_at: Option<NaiveDateTime> = None;
        let mut area = egui::ScrollArea::vertical().id_salt(("calendar-hours", n)).auto_shrink([false, false]);
        if !self.scrolled {
            self.scrolled = true;
            area = area.vertical_scroll_offset(HOUR * 7.5);
        }
        area.show(ui, |ui| {
            let (grid, _) = ui.allocate_exact_size(Vec2::new(w, HOUR * 24.0), Sense::hover());
            for h in 0..24 {
                let y = grid.top() + h as f32 * HOUR;
                ui.painter().hline(egui::Rangef::new(grid.left() + gutter, grid.right()), y, line);
                if h > 0 {
                    let label = clock(NaiveTime::from_hms_opt(h, 0, 0).unwrap_or(NaiveTime::MIN), self.s.clock_24);
                    ui.painter().text(Pos2::new(grid.left() + gutter - 8.0, y), Align2::RIGHT_CENTER, label, ui_font(10.5), v.weak_text_color());
                }
            }
            for i in 0..n {
                let d = first + Duration::days(i);
                let x0 = grid.left() + gutter + col * i as f32;
                ui.painter().vline(x0, grid.y_range(), line);
                let colr = Rect::from_min_size(Pos2::new(x0, grid.top()), Vec2::new(col, grid.height()));
                // Double-click an empty hour: a new event there.
                let bg = ui.interact(colr, egui::Id::unique(("day-col", d)), Sense::CLICK).role(Role::GenericContainer, day_words(d, DayWords::Long));
                if bg.double_clicked()
                    && let Some(p) = bg.interact_pointer_pos()
                {
                    let mins = (((p.y - grid.top()) / HOUR * 60.0) / 30.0).floor() as i64 * 30;
                    new_at = Some(d.and_time(NaiveTime::MIN) + Duration::minutes(mins.clamp(0, 23 * 60 + 30)));
                }
                // The day's timed events, side by side where they overlap.
                let (lo, hi) = (d.and_time(NaiveTime::MIN), (d + Duration::days(1)).and_time(NaiveTime::MIN));
                let mine: Vec<&Occurrence> = all.iter().filter(|o| !o.all_day && o.start < hi && (o.end > lo || o.start >= lo)).collect();
                for (o, slot, of) in side_by_side(&mine, lo, hi) {
                    let s = o.start.max(lo);
                    // Never shorter than a line of text.
                    let e = o.end.min(hi).max(s + Duration::minutes(28));
                    let y0 = grid.top() + (s - lo).num_minutes() as f32 / 60.0 * HOUR;
                    let y1 = grid.top() + (e - lo).num_minutes() as f32 / 60.0 * HOUR;
                    let wid = (col - 6.0) / of as f32;
                    let r = Rect::from_min_max(Pos2::new(x0 + 3.0 + wid * slot as f32, y0 + 1.0), Pos2::new(x0 + 3.0 + wid * (slot + 1) as f32 - 2.0, y1 - 1.0));
                    let resp = ui.interact(r, egui::Id::unique(("block", d, o.cal, o.item, o.ev, o.start)), Sense::click());
                    let c = self.color_of(o.cal);
                    let p = ui.painter();
                    if retro {
                        // Retro: solid, outlined in ink, with a hard shadow.
                        p.rect_filled(r.translate(Vec2::splat(3.0)), r_button(), retro_ink(&v));
                        p.rect(r, r_button(), if resp.hovered() { mix(c, Color32::WHITE, 0.12) } else { c }, Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Inside);
                    } else {
                        p.rect_filled(r, r_sm(), if resp.hovered() { mix(c, Color32::WHITE, 0.12) } else { c.gamma_multiply(0.92) });
                    }
                    self.also_stripes(p, r.shrink(1.0), o);
                    let ink = on(c);
                    let title = self.store.event(o).map(|e| if e.summary.trim().is_empty() { t!("untitled").to_string() } else { e.summary.clone() }).unwrap_or_default();
                    let clip = p.with_clip_rect(r.shrink(1.0));
                    let g = one_line(&clip, &title, ui_font(12.0), ink, r.width() - 10.0);
                    let gh = g.size().y;
                    // A short one: its title in the middle of it, its time left out.
                    let top = if r.height() < 34.0 { r.center().y - gh / 2.0 } else { r.top() + 4.0 };
                    clip.galley(Pos2::new(r.left() + 6.0, top), g, ink);
                    if r.height() >= 34.0 {
                        let when = format!("{} – {}", clock(o.start.time(), self.s.clock_24), clock(o.end.time(), self.s.clock_24));
                        clip.text(Pos2::new(r.left() + 6.0, r.top() + 6.0 + gh), Align2::LEFT_TOP, when, ui_font(10.5), ink.gamma_multiply(0.85));
                    }
                    let when = t!("times-to", from = clock(o.start.time(), self.s.clock_24), to = clock(o.end.time(), self.s.clock_24));
                    let resp = resp.role(Role::Button, format!("{when}, {title}"));
                    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    let resp = match self.in_calendars(o) {
                        Some(t) => resp.on_hover_text(t),
                        None => resp,
                    };
                    if resp.clicked() {
                        open = Some((*o).clone());
                    }
                }
                // Now, as a line across today.
                if d == today {
                    let t = Local::now().naive_local();
                    ui.ctx().request_repaint_after(std::time::Duration::from_secs(60 - t.second() as u64));
                    let y = grid.top() + (t - lo).num_minutes() as f32 / 60.0 * HOUR;
                    let red = rivet_look::theme::status(ui.ctx()).danger;
                    ui.painter().hline(egui::Rangef::new(x0, x0 + col), y, Stroke::new(2.0, red));
                    ui.painter().circle_filled(Pos2::new(x0, y), 4.0, red);
                }
            }
        });
        if let Some(o) = open {
            self.show_details(&o);
        }
        if let Some(d) = go {
            self.day = d;
            self.set_view(if n == 1 { View::Agenda } else { View::Day });
        }
        if let Some(t) = new_at {
            self.day = t.date();
            self.new_event(t.date(), Some(t.time()));
        }
    }

    /// The toolbar's Find button, or the search box once it's open. Esc empties the box, then
    /// closes it; the arrow keys and Enter go through the results.
    fn search_box(&mut self, ui: &mut egui::Ui) {
        use rivet_look::search::{SearchBox, SearchKey};
        let Some(search) = self.search.as_mut() else {
            let tip = self.tip(crate::keys::FIND.words(), &crate::keys::FIND);
            if rivet_look::toolbar::icon_button(ui, Glyph::Find, "", &tip, true, false, true, rivet_look::toolbar::BUTTON).clicked() {
                self.act(crate::keys::FIND.id);
            }
            return;
        };
        let count = search.found.as_ref().map_or(0, |f| f.3.len());
        let out = SearchBox::new(&mut search.query, "calendar-search", t!("search-hint")).width(SEARCH_W).focus(std::mem::take(&mut search.focus)).results(true, false).show(ui);
        if out.changed {
            search.chosen = 0;
            search.typed = ui.ctx().input(|i| i.time);
        }
        match out.key {
            Some(SearchKey::Close) => self.search = None,
            Some(SearchKey::Down) => search.chosen = (search.chosen + 1).min(count.saturating_sub(1)),
            Some(SearchKey::Up) => search.chosen = search.chosen.saturating_sub(1),
            Some(SearchKey::Enter) => {
                let chosen = search.chosen;
                if let Some(o) = search.found.as_ref().and_then(|f| f.3.get(chosen)).cloned() {
                    self.open_found(&o);
                }
            }
            _ => {}
        }
    }

    /// A result, opened: its day in the view, and its details.
    fn open_found(&mut self, o: &Occurrence) {
        self.day = o.start.date();
        self.mini = self.day.with_day(1).unwrap_or(self.day);
        self.show_details(o);
    }

    /// What the search box found, in every calendar shown: upcoming events first, then earlier
    /// ones, each at its next occurrence (or its last).
    fn results(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let v = ui.visuals().clone();
        let Some(search) = self.search.as_mut() else { return };
        let query = search.query.clone();
        let now = ui.ctx().input(|i| i.time);
        let only_typed = search.found.as_ref().is_some_and(|f| f.0 != query && f.1 == self.version && f.2 == self.s.hidden);
        let waiting = only_typed && search.slow && now < search.typed + SEARCH_PAUSE;
        if waiting {
            // The results so far stay up until the typing pauses.
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(search.typed + SEARCH_PAUSE - now));
        } else if search.found.as_ref().is_none_or(|f| f.0 != query || f.1 != self.version || f.2 != self.s.hidden) {
            if search.found.as_ref().is_some_and(|f| f.1 != self.version) {
                search.memo = Default::default();
            }
            let started = std::time::Instant::now();
            let found = self.store.search(&query, &self.s.hidden, Local::now().date_naive(), MOST_FOUND, &mut search.memo);
            search.slow = started.elapsed() > std::time::Duration::from_millis(16);
            search.found = Some((query.clone(), self.version, self.s.hidden.clone(), found));
        }
        let query = search.found.as_ref().map_or(query, |f| f.0.clone());
        let chosen = search.chosen;
        let found = search.found.as_ref().map(|f| f.3.clone()).unwrap_or_default();
        if found.is_empty() {
            let icon = self.icons.texture(ui.ctx(), &["edit-find-symbolic", "system-search-symbolic"], (rivet_look::empty::ICON * ui.ctx().pixels_per_point()) as u32);
            rivet_look::empty::page(ui, icon.as_ref(), &t!("search-none", query = query.trim()), t!("search-none-line"), "");
            return;
        }
        let today = Local::now().date_naive().and_time(NaiveTime::MIN);
        let retro = rivet_look::style::retro(ui.ctx());
        let mut open: Option<Occurrence> = None;
        egui::ScrollArea::vertical().id_salt("calendar-results").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(760.0));
            let whens: Vec<String> = found
                .iter()
                .map(|o| {
                    let day = day_words(o.start.date(), DayWords::Long);
                    if o.all_day { day } else { format!("{day}, {}", clock(o.start.time(), self.s.clock_24)) }
                })
                .collect();
            let widest = whens.iter().map(|w| ui.painter().layout_no_wrap(w.clone(), ui_font(12.0), v.weak_text_color()).size().x).fold(0.0, f32::max);
            let title_at = title_column(widest, ui.available_width());
            let mut last: Option<bool> = None;
            for (i, o) in found.iter().enumerate() {
                let upcoming = o.end > today || o.start >= today;
                if last != Some(upcoming) {
                    last = Some(upcoming);
                    ui.add_space(10.0);
                    let label = if upcoming { t!("search-upcoming") } else { t!("search-earlier") };
                    if retro {
                        rivet_look::ink::tag_heading(ui, label, 12.0, if upcoming { accent } else { rivet_look::style::drawn(ui.ctx()).bold(i) }, i);
                    } else {
                        ui.label(egui::RichText::new(label).font(ui_font(13.0)).color(if upcoming { accent } else { v.strong_text_color() }));
                    }
                    ui.add_space(2.0);
                }
                let resp = self.event_row(ui, o, &whens[i], title_at, i == chosen, "");
                if i == chosen {
                    resp.scroll_to_me(None);
                }
                if resp.clicked() {
                    open = Some(o.clone());
                }
            }
        });
        if let Some(o) = open {
            self.open_found(&o);
        }
    }

    /// One event on a line, as the agenda and the search results show it: its calendar's color,
    /// `when`, then its title and place from `title_at` across. `chosen`: the arrow keys are on it.
    /// `day`: said first to a screen reader (the agenda's first event of a day).
    fn event_row(&self, ui: &mut egui::Ui, o: &Occurrence, when: &str, title_at: f32, chosen: bool, day: &str) -> egui::Response {
        let v = ui.visuals().clone();
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
        if resp.hovered() || chosen {
            ui.painter().rect_filled(r, r_button(), mix(v.panel_fill, v.text_color(), if chosen { 0.1 } else { 0.06 }));
        }
        // Its calendar's colour as a bar, split between the calendars it's in.
        let colors: Vec<Color32> = std::iter::once(self.color_of(o.cal)).chain(self.also_colors(o)).collect();
        let bar = Rect::from_min_size(Pos2::new(r.left() + 8.0, r.top() + 8.0), Vec2::new(4.0, r.height() - 16.0));
        let part = bar.height() / colors.len() as f32;
        for (k, c) in colors.iter().enumerate() {
            let seg = Rect::from_min_size(Pos2::new(bar.left(), bar.top() + part * k as f32), Vec2::new(4.0, part));
            ui.painter().rect_filled(seg, if colors.len() == 1 { egui::CornerRadius::same(r_xs()) } else { egui::CornerRadius::ZERO }, *c);
        }
        let wg = one_line(ui.painter(), when, ui_font(12.0), v.weak_text_color(), title_at - 30.0);
        ui.painter().galley(Pos2::new(r.left() + 22.0, r.center().y - wg.size().y / 2.0), wg, v.weak_text_color());
        let title = self.store.event(o).map(|e| if e.summary.trim().is_empty() { t!("untitled").to_string() } else { e.summary.clone() }).unwrap_or_default();
        if let Some(ev) = self.store.event(o) {
            let g = one_line(ui.painter(), &title, ui_font(13.5), v.text_color(), r.width() - title_at - 20.0);
            let gw = g.size().x;
            ui.painter().galley(Pos2::new(r.left() + title_at, r.center().y - g.size().y / 2.0), g, v.text_color());
            if !ev.location.is_empty() {
                let lg = one_line(ui.painter(), &ev.location, ui_font(12.0), v.weak_text_color(), r.width() - title_at - 20.0 - gw - 12.0);
                ui.painter().galley(Pos2::new(r.left() + title_at + 12.0 + gw, r.center().y - lg.size().y / 2.0), lg, v.weak_text_color());
            }
        }
        let resp = resp.role(Role::Button, format!("{day}{when}, {title}")).on_hover_cursor(egui::CursorIcon::PointingHand);
        match self.in_calendars(o) {
            Some(t) => resp.on_hover_text(t),
            None => resp,
        }
    }

    fn agenda(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let v = ui.visuals().clone();
        const DAYS: i64 = 60;
        let all = self.occurrences(self.day, self.day + Duration::days(DAYS));
        let mut open: Option<Occurrence> = None;
        let retro = rivet_look::style::retro(ui.ctx());
        let mut heads = 0;
        if all.is_empty() {
            let icon = self.icons.texture(ui.ctx(), &["x-office-calendar-symbolic", "office-calendar-symbolic"], (rivet_look::empty::ICON * ui.ctx().pixels_per_point()) as u32);
            let title = t!("agenda-empty", days = DAYS, day = day_words(self.day, DayWords::Month));
            if rivet_look::empty::page(ui, icon.as_ref(), &title, t!("agenda-empty-line"), crate::keys::NEW_EVENT.words()) {
                self.new_event(self.day, None);
            }
            return;
        }
        egui::ScrollArea::vertical().id_salt("calendar-agenda").auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(760.0));
            let today = Local::now().date_naive();
            let mut last: Option<NaiveDate> = None;
            for o in &all {
                let d = o.start.date().max(self.day);
                let new_day = last != Some(d);
                if new_day {
                    last = Some(d);
                    ui.add_space(10.0);
                    let label = if d == today { t!("agenda-today", day = day_words(d, DayWords::Long)) } else { day_words(d, DayWords::Long) };
                    if retro {
                        rivet_look::ink::tag_heading(ui, &label, 12.0, if d == today { accent } else { rivet_look::style::drawn(ui.ctx()).bold(heads) }, heads);
                        heads += 1;
                    } else {
                        ui.label(egui::RichText::new(label).font(ui_font(13.0)).color(if d == today { accent } else { v.strong_text_color() }));
                    }
                    ui.add_space(2.0);
                }
                let when = if o.all_day { t!("all-day").to_string() } else { format!("{} – {}", clock(o.start.time(), self.s.clock_24), clock(o.end.time(), self.s.clock_24)) };
                let day = if new_day { format!("{}, ", day_words(d, DayWords::Long)) } else { String::new() };
                let resp = self.event_row(ui, o, &when, 140.0, false, &day);
                if resp.clicked() {
                    open = Some(o.clone());
                }
            }
        });
        if let Some(o) = open {
            self.show_details(&o);
        }
    }

    fn editor_window(&mut self, ctx: &egui::Context) {
        if self.editor.is_none() {
            return;
        }
        let title = if self.editor.as_ref().is_some_and(|e| e.was.is_some()) { t!("editor-title") } else { crate::keys::NEW_EVENT.words() };
        let chrome = windows::Chrome { title: title.into(), icon: None, close: None, flush: false };
        let area = ctx.content_rect().shrink(16.0);
        let writable = self.writable();
        let h24 = self.s.clock_24;
        let read_only = self.editor.as_ref().and_then(|e| e.was.as_ref()).is_some_and(|(_, dir, _)| self.store.calendars.iter().any(|c| &c.dir == dir && c.read_only));
        // Microsoft calendars don't take guests added here, so there's no Invite for them.
        let microsoft: Vec<PathBuf> = {
            let ids: Vec<String> = self.accounts().into_iter().filter(|a| a.provider == Some(Provider::Microsoft)).map(|a| a.id).collect();
            self.store.calendars.iter().filter(|c| c.account.as_ref().is_some_and(|a| ids.contains(a))).map(|c| c.dir.clone()).collect()
        };
        let mut act: Option<&'static str> = std::mem::take(&mut self.save_asked).then_some("save").filter(|_| !read_only);
        let mut win = std::mem::replace(&mut self.editor_win, WinState::new(41, Vec2::ZERO));
        let Some(ed) = self.editor.as_mut() else { return };
        let shown = windows::show(ctx, &mut win, &chrome, area, Vec2::new(380.0, 420.0), |ui| {
            let v = ui.visuals().clone();
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            let title_field = ui.add(egui::TextEdit::singleline(&mut ed.title).hint_text(t!("field-title")).font(ui_font(17.0)).desired_width(f32::INFINITY)).accessible_name(t!("field-title"));
            if ed.focus {
                ed.focus = false;
                title_field.request_focus();
            }
            ui.add_space(2.0);
            // The labels' column, as wide as its widest, so Invite under the grid lines up with it.
            let label_w = [t!("field-all-day"), t!("field-starts"), t!("field-ends"), t!("field-calendar"), t!("field-repeats"), t!("field-remind"), t!("field-place"), t!("field-invite")]
                .iter()
                .map(|t| ui.painter().layout_no_wrap(t.to_string(), egui::TextStyle::Body.resolve(ui.style()), v.text_color()).size().x)
                .fold(0.0, f32::max)
                .ceil();
            egui::Grid::new("event-fields").num_columns(2).min_col_width(label_w).spacing([12.0, 8.0]).show(ui, |ui| {
                let l = ui.label(t!("field-all-day"));
                ui.checkbox(&mut ed.all_day, "").labelled_by(l.id);
                ui.end_row();
                ui.label(t!("field-starts"));
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut ed.start_date).desired_width(104.0).hint_text("2026-11-24")).accessible_name(t!("field-start-date"));
                    if !ed.all_day {
                        ui.add(egui::TextEdit::singleline(&mut ed.start_time).desired_width(74.0).hint_text(if h24 { "09:00" } else { "9:00 AM" })).accessible_name(t!("field-start-time"));
                    }
                });
                ui.end_row();
                ui.label(t!("field-ends"));
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut ed.end_date).desired_width(104.0).hint_text("2026-11-24")).accessible_name(t!("field-end-date"));
                    if !ed.all_day {
                        ui.add(egui::TextEdit::singleline(&mut ed.end_time).desired_width(74.0).hint_text(if h24 { "10:00" } else { "10:00 AM" })).accessible_name(t!("field-end-time"));
                    }
                });
                ui.end_row();
                ui.label(t!("field-calendar"));
                let name = writable.iter().find(|(d, _)| *d == ed.cal).map(|(_, n)| n.clone()).unwrap_or_else(|| t!("read-only-calendar").into());
                // One occurrence stays in its series' calendar.
                let fixed = ed.was.as_ref().filter(|(e, _, _)| !ed.every && (e.rrule.is_some() || e.recurrence_id.is_some()));
                if let Some((_, dir, _)) = fixed {
                    ed.cal = dir.clone();
                }
                let free = fixed.is_none();
                ui.add_enabled_ui(free, |ui| {
                    egui::ComboBox::from_id_salt("event-calendar")
                        .selected_text(name)
                        .width(200.0)
                        .show_ui(ui, |ui| {
                            for (dir, n) in &writable {
                                ui.selectable_value(&mut ed.cal, dir.clone(), n);
                            }
                        })
                        .response
                        .accessible_name(t!("field-calendar"));
                })
                .response
                .on_disabled_hover_text(t!("calendar-all-only"));
                ui.end_row();
                ui.label(t!("field-repeats"));
                let first = parse_date(&ed.start_date);
                let was = ed.was.as_ref().map(|(ev, _, _)| &ev.start);
                egui::ComboBox::from_id_salt("event-repeat")
                    .selected_text(ed.repeat.label(first, was))
                    .width(200.0)
                    .show_ui(ui, |ui| {
                        let mut options = vec![Repeat::Never, Repeat::Daily, Repeat::Weekdays, Repeat::Weekly, Repeat::Monthly, Repeat::Yearly];
                        if let Repeat::Other(r) = &ed.repeat {
                            options.push(Repeat::Other(r.clone()));
                        }
                        for r in options {
                            let label = r.label(first, was);
                            ui.selectable_value(&mut ed.repeat, r, label);
                        }
                    })
                    .response
                    .accessible_name(t!("field-repeats"));
                ui.end_row();
                ui.label(t!("field-remind"));
                let (all_day, h24) = (ed.all_day, self.s.clock_24);
                egui::ComboBox::from_id_salt("event-remind")
                    .selected_text(reminder_label(ed.remind, all_day, h24))
                    .width(200.0)
                    .show_ui(ui, |ui| {
                        let mut options = reminder_choices(all_day);
                        if !options.contains(&ed.remind) {
                            options.push(ed.remind);
                        }
                        for r in options {
                            ui.selectable_value(&mut ed.remind, r, reminder_label(r, all_day, h24));
                        }
                    })
                    .response
                    .accessible_name(t!("field-remind"));
                ui.end_row();
                ui.label(t!("field-place"));
                ui.add(egui::TextEdit::singleline(&mut ed.location).desired_width(f32::INFINITY).hint_text(t!("optional"))).accessible_name(t!("field-place"));
                ui.end_row();
            });
            // The people as chips, with addresses from Contacts suggested while typing.
            let find = |typed: &str, taken: &[rivet_look::people::Person]| -> Vec<rivet_look::people::Person> {
                if typed.trim().is_empty() {
                    return Vec::new();
                }
                let book = rivet_card::Store::open(&rivet_card::default_root());
                book.suggest(typed.trim(), 8).into_iter().filter(|h| !taken.iter().any(|t| t.email.eq_ignore_ascii_case(&h.email))).take(6).map(|h| rivet_look::people::Person::new(&h.name, &h.email)).collect()
            };
            let invites = !microsoft.contains(&ed.cal);
            if invites {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.allocate_ui_with_layout(Vec2::new(label_w, 30.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.set_min_size(Vec2::new(label_w, 30.0));
                        ui.label(t!("field-invite"));
                    });
                    let radius = rivet_look::theme::r_button().min(rivet_look::theme::r_md());
                    let w = ui.available_width();
                    ui.allocate_ui_with_layout(Vec2::new(w, 30.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        egui::Frame::NONE.fill(v.text_edit_bg_color()).stroke(v.widgets.inactive.bg_stroke).corner_radius(radius).inner_margin(egui::Margin::symmetric(5, 2)).show(ui, |ui| {
                            ui.set_width(w - 12.0);
                            rivet_look::people::field(ui, egui::Id::unique("event-invite"), t!("field-invite"), &mut ed.invitees, &mut ed.typing, &find, &parse_people, false, "name@example.com", 0.0, |_| {});
                        });
                    });
                });
            }
            // Long notes (a service's joining instructions) scroll in their box, so Save stays in view.
            let room = (ui.available_height() - 64.0 - if ed.problem.is_empty() { 0.0 } else { 24.0 }).max(72.0);
            egui::ScrollArea::vertical().id_salt("event-notes").max_height(room).auto_shrink([false, true]).show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(&mut ed.notes).desired_rows(4).desired_width(f32::INFINITY).hint_text(t!("field-notes"))).accessible_name(t!("field-notes"));
            });
            // A repeating event: is this change for all of them or this one? Said beside Save.
            let repeating = ed.was.as_ref().is_some_and(|(e, _, _)| e.rrule.is_some() || e.recurrence_id.is_some());
            if !ed.problem.is_empty() {
                ui.label(egui::RichText::new(&ed.problem).color(rivet_look::theme::status(ui.ctx()).danger).size(12.5 * rivet_look::fonts::scale()));
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ed.was.is_some() && !read_only && ui.add(rivet_look::widgets::with_role(ui, egui::Button::new(t!("button-delete")), rivet_look::glow::Role::Danger)).clicked() {
                    ed.confirm = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_enabled_ui(!read_only, |ui| widgets::primary_button(ui, t!("button-save"))).inner.clicked() {
                        act = Some("save");
                    }
                    if ui.button(t!("button-cancel")).clicked() {
                        act = Some("cancel");
                    }
                    if repeating && !read_only {
                        ui.add_space(4.0);
                        widgets::segmented(ui, &mut ed.every, &[(false, t!("this-one")), (true, t!("every-one"))]).on_hover_text(t!("this-or-every-tip"));
                    }
                });
            });
        });
        self.editor_win = win;
        if !shown.open {
            self.details = self.editor.take().and_then(|e| e.back);
            return;
        }
        if let Some(ed) = self.editor.as_mut().filter(|e| e.confirm) {
            let repeating = ed.was.as_ref().is_some_and(|(e, _, _)| e.rrule.is_some() || e.recurrence_id.is_some());
            let title = ed.title.trim();
            let head = match (repeating && !ed.every, title.is_empty()) {
                (true, true) => t!("delete-occurrence-ask").to_string(),
                (true, false) => t!("delete-titled-occurrence-ask", title = title),
                (false, true) => t!("delete-ask").to_string(),
                (false, false) => t!("delete-titled-ask", title = title),
            };
            let line = if repeating && !ed.every { t!("delete-occurrence-line") } else { t!("delete-line") };
            match dialog::confirm(ctx, "calendar-delete-event", &Question::danger(&head, t!("delete-button")).line(line)) {
                Some(Answer::Yes) => act = Some("delete"),
                Some(Answer::No) => ed.confirm = false,
                None => {}
            }
        }
        match act {
            Some("save") => match self.save_editor() {
                Ok(()) => {
                    self.editor = None;
                    self.sync_soon = Some(ctx.input(|i| i.time) + 3.0);
                    self.changed();
                }
                Err(p) => {
                    if let Some(ed) = self.editor.as_mut() {
                        ed.problem = p;
                    }
                }
            },
            Some("delete") => {
                let every = self.editor.as_ref().is_some_and(|e| e.every);
                match self.delete_editor(every) {
                    Ok(()) => {
                        self.editor = None;
                        self.sync_soon = Some(ctx.input(|i| i.time) + 3.0);
                        self.changed();
                    }
                    Err(p) => {
                        if let Some(ed) = self.editor.as_mut() {
                            ed.problem = p;
                            ed.confirm = false;
                        }
                    }
                }
            }
            Some("cancel") => self.details = self.editor.take().and_then(|e| e.back),
            _ => {}
        }
    }

    /// Whether the details' event is in a calendar that can only be read.
    fn details_read_only(&self) -> bool {
        self.details.as_ref().is_some_and(|d| self.store.calendars.iter().any(|c| c.dir == d.dir && c.read_only))
    }

    fn calendar_window(&mut self, ctx: &egui::Context) {
        let cloud = self.cal_edit.as_ref().and_then(|ce| ce.dir.as_deref()).and_then(|d| self.cloud_id(d));
        let ai = self.ai.clone();
        let Some(ce) = self.cal_edit.as_mut() else { return };
        let title = match (&ce.dir, &ce.feed) {
            (Some(_), _) => t!("cal-edit-title"),
            (None, Some(_)) => t!("subscribe-title"),
            (None, None) => t!("new-calendar-title"),
        };
        let chrome = windows::Chrome { title: title.into(), icon: None, close: None, flush: false };
        let busy = self.job.is_some();
        let area = ctx.content_rect().shrink(16.0);
        let mut act = None;
        let shown = windows::show(ctx, &mut self.cal_win, &chrome, area, Vec2::new(320.0, 200.0), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);
            if let Some(url) = &mut ce.feed {
                ui.add(egui::TextEdit::singleline(url).hint_text(t!("feed-hint")).desired_width(f32::INFINITY)).accessible_name(t!("feed-address"));
            }
            let hint = if ce.feed.is_some() { t!("name-feed-hint") } else { t!("name") };
            ui.add(egui::TextEdit::singleline(&mut ce.name).hint_text(hint).desired_width(f32::INFINITY)).accessible_name(t!("name"));
            ui.horizontal(|ui| {
                for (n, c) in COLORS.into_iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                    let resp = resp.role(Role::RadioButton, t!("color-n", n = n + 1)).selected(ce.color == c);
                    ui.painter().circle_filled(r.center(), 10.0, rgb(c));
                    if rivet_look::style::retro(ui.ctx()) {
                        ui.painter().circle_stroke(r.center(), 9.25, Stroke::new(1.5, retro_line(ui.visuals())));
                    }
                    if ce.color == c {
                        ui.painter().circle_stroke(r.center(), 12.0, Stroke::new(2.0, ui.visuals().text_color()));
                    }
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        ce.color = c;
                    }
                }
            });
            if let Some(id) = &cloud {
                ui.separator();
                burrow_bubble_client::ui::ai::item_switch(ui, &ai, "calendar", id);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = match (&ce.dir, &ce.feed) {
                    (Some(_), _) => t!("button-save"),
                    (None, Some(_)) if busy => t!("subscribing"),
                    (None, Some(_)) => t!("subscribe"),
                    (None, None) => t!("make-calendar"),
                };
                let ready = match &ce.feed {
                    Some(u) if ce.dir.is_none() => !u.trim().is_empty() && !busy,
                    _ => !ce.name.trim().is_empty(),
                };
                if ui.add_enabled_ui(ready, |ui| widgets::primary_button(ui, label)).inner.clicked() {
                    act = Some(true);
                }
                if ui.button(t!("button-cancel")).clicked() {
                    act = Some(false);
                }
            });
        });
        if !shown.open || act == Some(false) {
            self.cal_edit = None;
            return;
        }
        // Subscribing reads the feed first, on a thread; the dialog stays until it's done.
        if act == Some(true)
            && let Some(CalEdit { dir: None, feed: Some(url), name, color }) = self.cal_edit.as_ref().map(|c| CalEdit { dir: c.dir.clone(), feed: c.feed.clone(), name: c.name.clone(), color: c.color })
        {
            let root = self.root.clone();
            self.run(ctx, t!("subscribing"), move || {
                rivet_cal::feed::subscribe(&root, &url, &name, color).map(|dir| {
                    let n = std::fs::read_dir(&dir).map(|r| r.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "ics")).count()).unwrap_or(0);
                    t!("subscribed", events = events_word(n))
                })
            });
            return;
        }
        if act == Some(true)
            && let Some(ce) = self.cal_edit.take()
        {
            let r = match &ce.dir {
                Some(d) => self.store.set_calendar(d, ce.name.trim(), ce.color),
                None => self.store.create_calendar(ce.name.trim(), ce.color).map(|_| ()),
            };
            if let Err(e) = r {
                self.fail(t!("cant-save-calendar", error = e.to_string()));
            }
            self.changed();
        }
    }
}

/// An address to subscribe to (else it's a file to import).
pub fn is_feed_address(s: &str) -> bool {
    let s = s.trim().to_ascii_lowercase();
    s.starts_with("webcal://") || s.starts_with("webcals://") || s.starts_with("https://") || s.starts_with("http://")
}

/// A file's name, for saying which.
fn file_label(path: &str) -> String {
    std::path::Path::new(path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| path.to_string())
}

/// What adding an account says: how many calendars came with it.
fn added_calendars(d: Vec<PathBuf>) -> String {
    t!("added-calendars", count = d.len())
}

fn events_word(n: usize) -> String {
    t!("events-count", count = n)
}

/// How long ago, in a few words.
fn ago(secs: u64) -> String {
    match secs {
        0..60 => t!("ago-now").into(),
        60..3600 => t!("ago-minutes", count = secs / 60),
        3600..86_400 => t!("ago-hours", count = secs / 3600),
        _ => t!("ago-days", count = secs / 86_400),
    }
}

impl CalendarApp {
    /// Asking before a calendar goes to the trash.
    fn trash_window(&mut self, ctx: &egui::Context) {
        let Some((dir, name)) = self.trash_ask.clone() else { return };
        let feed = self.store.calendars.iter().any(|c| c.dir == dir && c.feed.is_some());
        let (title, line, yes) = if feed { (t!("unsubscribe-ask", name = name.as_str()), t!("unsubscribe-line"), t!("unsubscribe-button")) } else { (t!("trash-ask", name = name.as_str()), t!("trash-line"), t!("trash-button")) };
        match dialog::confirm(ctx, "calendar-trash", &Question::danger(&title, yes).line(line)) {
            Some(Answer::No) => self.trash_ask = None,
            Some(Answer::Yes) => {
                self.trash_ask = None;
                if let Err(e) = self.store.trash_calendar(&dir) {
                    self.fail(t!("cant-trash", name = name.as_str(), error = e.to_string()));
                }
                self.s.hidden.retain(|h| Some(h.as_str()) != dir.file_name().and_then(|n| n.to_str()));
                self.changed();
            }
            None => {}
        }
    }

    /// Adding the Burrow Bubble account this computer is paired with. Other accounts are added
    /// with the shared setup (`accounts.rs`).
    fn account_window(&mut self, ctx: &egui::Context) {
        let busy = self.job.is_some();
        let Some(ae) = self.account_edit.as_mut() else { return };
        let chrome = windows::Chrome { title: t!("bubble-add-title").into(), icon: None, close: None, flush: false };
        let tall = 200.0;
        let mut win = WinState::new(45, Vec2::new(440.0, tall));
        let mut act = None;
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(400.0, tall), |ui| {
            let v = ui.visuals().clone();
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);
            ui.add(egui::Label::new(t!("bubble-syncs", server = ae.paired.as_str())).wrap());
            ui.label(egui::RichText::new(t!("bubble-app-password")).color(v.weak_text_color()).size(12.5 * rivet_look::fonts::scale()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_enabled_ui(!busy, |ui| widgets::primary_button(ui, if busy { t!("adding") } else { t!("add-account") })).inner.clicked() {
                    act = Some(true);
                }
                if ui.button(t!("button-cancel")).clicked() {
                    act = Some(false);
                }
            });
        });
        if !shown.open || act == Some(false) {
            self.account_edit = None;
            return;
        }
        if act == Some(true) {
            let root = self.root.clone();
            self.run_then(ctx, t!("adding-bubble"), Then::Added, move || rivet_cal::caldav::add_cloud(&root).map(added_calendars));
        }
    }

    /// Asking before an account (and its calendars here) is removed.
    /// Change Address… for a Burrow Bubble server that moved: its calendars sync on at the new
    /// address with nothing sent again.
    fn server_address_window(&mut self, ctx: &egui::Context) {
        let Some(mut address) = self.server_address.take() else { return };
        let current = if self.shot.is_some() { Some("https://cloud.example.org".to_string()) } else { burrow_bubble_client::saved_address() };
        let chrome = windows::Chrome { title: t!("server-address-title").into(), icon: None, close: None, flush: false };
        let mut win = WinState::new(47, Vec2::new(460.0, 240.0));
        let mut moved = false;
        let shown = windows::show(ctx, &mut win, &chrome, ctx.content_rect().shrink(16.0), Vec2::new(420.0, 200.0), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            match &current {
                Some(url) => {
                    ui.label(t!("paired-with", url = url.as_str()));
                    moved = address.show(ui, url).is_some();
                }
                None => {
                    ui.label(t!("not-paired"));
                }
            }
        });
        if moved {
            self.sync_soon = Some(0.0);
        }
        if shown.open {
            self.server_address = Some(address);
        }
    }

    fn account_remove_window(&mut self, ctx: &egui::Context) {
        let Some((id, name)) = self.account_ask.clone() else { return };
        let title = t!("remove-ask", name = name.as_str());
        match dialog::confirm(ctx, "calendar-remove-account", &Question::danger(&title, t!("remove-button")).line(t!("remove-line"))) {
            Some(Answer::No) => self.account_ask = None,
            Some(Answer::Yes) => {
                self.account_ask = None;
                if let Err(e) = rivet_cal::caldav::remove_account(&self.root, &id) {
                    self.fail(t!("cant-remove", name = name.as_str(), error = e.to_string()));
                }
                self.changed();
            }
            None => {}
        }
    }

    /// Moving an account to the paired Burrow Bubble server, so it syncs when this app isn't open.
    /// A computer that isn't paired is offered Preferences' Burrow Bubble page, which pairs it.
    fn move_window(&mut self, ctx: &egui::Context) {
        let Some((id, name)) = self.move_ask.clone() else { return };
        let paired = self.shot.is_some() || rivet_cal::caldav::paired_cloud().is_some();
        let title = t!("move-ask", name = name.as_str());
        let q = if paired { Question::new(&title, t!("move-button")).line(t!("move-line")).no(t!("keep-here")) } else { Question::new(&title, t!("pair-button")).line(t!("pair-first")).no(t!("keep-here")) };
        let answer = dialog::confirm(ctx, "calendar-move-account", &q);
        if answer.is_some() {
            self.move_ask = None;
        }
        if answer != Some(Answer::Yes) {
            return;
        }
        if !paired {
            self.open_prefs(prefs::Page::Cloud);
            return;
        }
        let root = self.root.clone();
        let accounts = self.accounts();
        let Some(account) = accounts.into_iter().find(|a| a.id == id) else { return };
        self.run(ctx, t!("moving-to-bubble"), move || {
            rivet_cal::caldav::move_to_cloud(&account)?;
            rivet_cal::caldav::remove_account(&root, &account.id)?;
            Ok(t!("now-syncs", name = account.name.as_str()))
        });
    }

    /// Putting an `.ics` file's events in a calendar.
    fn import_window(&mut self, ctx: &egui::Context) {
        let writable = self.writable();
        let Some(im) = self.import.as_mut() else { return };
        let title = t!("import-ask", events = events_word(im.count), file = im.file.as_str());
        let q = Question::new(&title, t!("import-button")).line(t!("import-line"));
        let answer = dialog::confirm_with(ctx, "calendar-import", &q, |ui| {
            ui.horizontal(|ui| {
                ui.label(t!("into"));
                let name = writable.iter().find(|(d, _)| *d == im.cal).map(|(_, n)| n.clone()).unwrap_or_default();
                egui::ComboBox::from_id_salt("import-calendar")
                    .selected_text(name)
                    .width(220.0)
                    .show_ui(ui, |ui| {
                        for (dir, n) in &writable {
                            ui.selectable_value(&mut im.cal, dir.clone(), n);
                        }
                    })
                    .response
                    .accessible_name(t!("into"));
            });
        });
        match answer {
            Some(Answer::No) => self.import = None,
            Some(Answer::Yes) => {
                let Some(im) = self.import.take() else { return };
                match self.store.import(&im.cal, &im.text) {
                    Ok(n) => {
                        self.note = Some(t!("added-events", events = events_word(n)));
                        self.sync_soon = Some(ctx.input(|i| i.time) + 3.0);
                    }
                    Err(e) => self.fail(t!("cant-add-events", error = e.to_string())),
                }
                self.changed();
            }
            None => {}
        }
    }
}

/// Today's or the chosen day's mark behind its number: a circle, or in Retro a square sticker
/// outlined in ink, with a hard shadow when `stuck` (a hovered day gets the plain square).
fn day_mark(p: &egui::Painter, c: Pos2, radius: f32, fill: Color32, v: &egui::Visuals, retro: bool, stuck: bool) {
    if !retro {
        p.circle_filled(c, radius, fill);
        return;
    }
    let r = Rect::from_center_size(c, Vec2::splat(radius * 2.0));
    if !stuck {
        p.rect_filled(r, r_button(), fill);
        return;
    }
    p.rect_filled(r.translate(Vec2::splat(2.0)), r_button(), retro_ink(v));
    p.rect(r, r_button(), fill, Stroke::new(1.5, retro_line(v)), egui::StrokeKind::Inside);
}

fn add_months(first: NaiveDate, by: i32) -> NaiveDate {
    let m = first.year() * 12 + first.month0() as i32 + by;
    NaiveDate::from_ymd_opt(m.div_euclid(12), m.rem_euclid(12) as u32 + 1, 1).unwrap_or(first)
}

/// A day's timed events placed in columns: each with its column and how many share its group
/// (events that overlap one another, directly or through others).
fn side_by_side<'a>(evs: &[&'a Occurrence], lo: NaiveDateTime, hi: NaiveDateTime) -> Vec<(&'a Occurrence, usize, usize)> {
    let mut sorted: Vec<&Occurrence> = evs.to_vec();
    sorted.sort_by_key(|o| (o.start, std::cmp::Reverse(o.end)));
    let end_of = |o: &Occurrence| o.end.min(hi).max(o.start.max(lo) + Duration::minutes(28));
    let mut out = Vec::new();
    let mut group: Vec<(&Occurrence, usize)> = Vec::new();
    let mut cols: Vec<NaiveDateTime> = Vec::new();
    let mut group_end = lo;
    let flush = |group: &mut Vec<(&'a Occurrence, usize)>, cols: &mut Vec<NaiveDateTime>, out: &mut Vec<(&'a Occurrence, usize, usize)>| {
        let n = cols.len().max(1);
        out.extend(group.drain(..).map(|(o, c)| (o, c, n)));
        cols.clear();
    };
    for o in sorted {
        let s = o.start.max(lo);
        if !group.is_empty() && s >= group_end {
            flush(&mut group, &mut cols, &mut out);
        }
        let c = match cols.iter().position(|e| *e <= s) {
            Some(c) => c,
            None => {
                cols.push(s);
                cols.len() - 1
            }
        };
        cols[c] = end_of(o);
        group_end = group_end.max(end_of(o));
        group.push((o, c));
    }
    flush(&mut group, &mut cols, &mut out);
    out
}

/// Where titles start in search results: past the longest date, so none is cut short, giving
/// way only when there'd be too little left for a title.
fn title_column(widest: f32, row: f32) -> f32 {
    (widest.ceil() + 34.0).clamp(220.0, (row - 120.0).max(220.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Weekday;

    #[test]
    fn search_results_keep_a_long_date_whole_in_a_narrow_window() {
        // The smallest window's results are about 400 wide; a Portuguese date and time is about 230.
        let title_at = title_column(230.0, 398.0);
        assert!(title_at - 30.0 >= 230.0, "the date is cut: {title_at}");
        assert_eq!(title_column(100.0, 760.0), 220.0);
    }

    #[test]
    fn times_read_as_people_type_them() {
        let t = |h, m| NaiveTime::from_hms_opt(h, m, 0);
        assert_eq!(parse_time("9"), t(9, 0));
        assert_eq!(parse_time("9:30"), t(9, 30));
        assert_eq!(parse_time("0930"), t(9, 30));
        assert_eq!(parse_time("2:30 pm"), t(14, 30));
        assert_eq!(parse_time("12am"), t(0, 0));
        assert_eq!(parse_time("12 PM"), t(12, 0));
        assert_eq!(parse_time("25:00"), None);
    }

    #[test]
    fn times_and_dates_that_are_slips_are_turned_down() {
        for s in ["9時", "１４時", "午後9", "13pm", "4294967295pm", "ab", "9:"] {
            assert_eq!(parse_time(s), None, "{s}");
        }
        assert_eq!(parse_date("26-1-2"), None);
        assert_eq!(parse_date("2026/1/2"), NaiveDate::from_ymd_opt(2026, 1, 2));
    }

    /// The editor as it opens on an occurrence.
    fn editor_on(store: &Store, o: &Occurrence) -> Editor {
        let ev = store.event(o).unwrap().clone();
        let dir = store.calendars[o.cal].dir.clone();
        let fields = [o.start.date().to_string(), clock(o.start.time(), true), o.end.date().to_string(), clock(o.end.time(), true)];
        let repeat = Repeat::from_rule(ev.rrule.as_deref());
        Editor {
            shown_start: o.start,
            opened: (o.all_day, fields.clone(), repeat.clone(), rivet_cal::alarm::reminder(&ev)),
            title: ev.summary.clone(),
            location: ev.location.clone(),
            notes: ev.description.clone(),
            all_day: o.all_day,
            start_date: fields[0].clone(),
            start_time: fields[1].clone(),
            end_date: fields[2].clone(),
            end_time: fields[3].clone(),
            cal: dir.clone(),
            repeat,
            remind: rivet_cal::alarm::reminder(&ev),
            every: true,
            confirm: false,
            problem: String::new(),
            focus: false,
            invitees: ev.invitees().iter().map(|(n, e)| rivet_look::people::Person::new(n, e)).collect(),
            typing: Default::default(),
            back: None,
            was: Some((ev, dir, o.original.clone())),
        }
    }

    #[test]
    fn saving_writes_only_what_was_changed_into_the_event_as_it_is_now() {
        let root = std::env::temp_dir().join(format!("rivet-calendar-edit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut store = Store::open(&root);
        let dir = store.create_calendar("Work", [1, 2, 3]).unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 11, 24).unwrap();
        // A flight: it starts in one zone and ends in another.
        let zoned = |h: u32, z: &str| When::Zoned(day.and_hms_opt(h, 0, 0).unwrap(), z.into());
        let ev = Event::new("Flight", zoned(9, "Europe/London"), zoned(12, "America/New_York"));
        store.save(&dir, &ev).unwrap();
        let o = store.occurrences(day - Duration::days(1), day + Duration::days(2), &[]).remove(0);
        let mut ed = editor_on(&store, &o);
        // Meanwhile a sync brings a new place down.
        let mut synced = ev.clone();
        synced.location = "Gate 4".into();
        store.save(&dir, &synced).unwrap();
        ed.title = "Flight home".into();
        save_edit(&mut store, &ed).unwrap();
        let now = &store.calendars[0].items[0].events[0];
        assert_eq!((now.summary.as_str(), now.location.as_str()), ("Flight home", "Gate 4"));
        assert_eq!((&now.start, &now.end), (&ev.start, &ev.end), "each end stays in its own zone");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_reminder_is_written_only_when_it_was_changed() {
        let root = std::env::temp_dir().join(format!("rivet-calendar-remind-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut store = Store::open(&root);
        let dir = store.create_calendar("Work", [1, 2, 3]).unwrap();
        let day = NaiveDate::from_ymd_opt(2026, 11, 24).unwrap();
        let mut ev = Event::new("Dentist", When::Floating(day.and_hms_opt(9, 0, 0).unwrap()), When::Floating(day.and_hms_opt(10, 0, 0).unwrap()));
        // Two reminders from another program, which the editor shows as Custom.
        ev.comp.subs.push(rivet_cal::alarm::alarm_before(Duration::minutes(30)));
        ev.comp.subs.push(rivet_cal::alarm::alarm_before(Duration::minutes(5)));
        store.save(&dir, &ev).unwrap();
        let o = store.occurrences(day, day + Duration::days(1), &[]).remove(0);
        let mut ed = editor_on(&store, &o);
        assert_eq!(ed.remind, Reminder::Other);
        ed.title = "Dentist, Room 2".into();
        save_edit(&mut store, &ed).unwrap();
        assert_eq!(store.calendars[0].items[0].events[0].comp.subs("VALARM").count(), 2, "left as they were");
        let o = store.occurrences(day, day + Duration::days(1), &[]).remove(0);
        let mut ed = editor_on(&store, &o);
        ed.remind = Reminder::Before(Duration::minutes(10));
        save_edit(&mut store, &ed).unwrap();
        assert_eq!(rivet_cal::alarm::reminder(&store.calendars[0].items[0].events[0]), Reminder::Before(Duration::minutes(10)));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn reminders_are_said_in_words() {
        let before = |m: i64| Reminder::Before(Duration::minutes(m));
        assert_eq!(reminder_choices(false).iter().map(|r| reminder_label(*r, false, true)).collect::<Vec<_>>(), ["None", "When it starts", "5 minutes before", "10 minutes before", "15 minutes before", "30 minutes before", "1 hour before", "1 day before"]);
        assert_eq!(reminder_choices(true).iter().map(|r| reminder_label(*r, true, false)).collect::<Vec<_>>(), ["None", "On the day at 9:00 AM", "The day before at 9:00 AM"]);
        assert_eq!(reminder_label(before(90), false, true), "90 minutes before");
        assert_eq!(reminder_label(before(-5), false, true), "Custom");
    }

    #[test]
    fn weeks_start_on_the_chosen_day() {
        let wed = NaiveDate::from_ymd_opt(2026, 11, 25).unwrap();
        assert_eq!(week_of(wed, true).weekday(), Weekday::Mon);
        assert_eq!(week_of(wed, false).weekday(), Weekday::Sun);
    }

    #[test]
    fn overlapping_events_share_the_width() {
        let d = NaiveDate::from_ymd_opt(2026, 11, 24).unwrap();
        let o = |h: u32, e: u32| Occurrence { cal: 0, item: 0, ev: 0, start: d.and_hms_opt(h, 0, 0).unwrap(), end: d.and_hms_opt(e, 0, 0).unwrap(), all_day: false, original: When::Date(d), repeats: false, also: Vec::new() };
        let (a, b, c) = (o(9, 11), o(10, 12), o(13, 14));
        let placed = side_by_side(&[&a, &b, &c], d.and_time(NaiveTime::MIN), (d + Duration::days(1)).and_time(NaiveTime::MIN));
        let get = |x: &Occurrence| placed.iter().find(|p| std::ptr::eq(p.0, x)).map(|p| (p.1, p.2)).unwrap();
        assert_eq!(get(&a), (0, 2));
        assert_eq!(get(&b), (1, 2));
        assert_eq!(get(&c), (0, 1));
    }

    #[test]
    fn repeat_choices_keep_rules_they_dont_make() {
        assert_eq!(Repeat::from_rule(Some("FREQ=WEEKLY")), Repeat::Weekly);
        assert_eq!(Repeat::from_rule(Some("FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR")), Repeat::Weekdays);
        let odd = Repeat::from_rule(Some("FREQ=MONTHLY;BYDAY=2TU"));
        assert_eq!(odd.rule().as_deref(), Some("FREQ=MONTHLY;BYDAY=2TU"));
    }
}
