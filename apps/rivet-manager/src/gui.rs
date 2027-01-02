//! The Rivet Manager window: every Rivet app as a card, with what's installed, what's out, and a
//! button to install, update or open it; a Doctor page with what the installed apps do without
//! here and how to install it; and a Settings page for the tray. It looks for new releases as soon
//! as it opens (showing the last answer until then), in the shared Rivet look.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant, SystemTime};

use eframe::egui::accesskit::Role;
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Rect, RichText, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::Access;
use rivet_look::icons::{self, IconTheme};
use rivet_look::keys::Scope;
use rivet_look::live::{Choice, LiveLook};
use rivet_look::theme::{r_button, r_lg, r_md, retro_frame, status};
use rivet_look::widgets::{self, tag};
use rivet_look::{fonts, palette, prefs, toolbar};
use rivet_menu::{AppMenu, Menus, Placement};

use crate::catalog::Kind;
use crate::doctor::{self, Action, Fix, Item, Level, Report};
use crate::install::{self, Progress, Stage};
use crate::keys;
use crate::local::{self, Running};
use crate::releases::{self, Release};
use crate::session;
use crate::settings::{self, Channel, Settings};
use crate::state::{self, Row};

mod building;
mod closing;
mod cloud;
mod intro;
mod plugins;
mod system;

/// What a key, a menu row or Quick Actions can ask for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cmd {
    Check,
    UpdateAll,
    Settings,
    CloseWindow,
    Quit,
    QuickActions,
    KeyboardShortcuts,
    Introduction,
    ReleasesPage,
    About,
}

/// Each action and the command it runs.
const BINDINGS: &[(rivet_look::keys::Action, Cmd)] = &[
    (keys::CHECK, Cmd::Check),
    (keys::UPDATE_ALL, Cmd::UpdateAll),
    (keys::SETTINGS, Cmd::Settings),
    (keys::CLOSE_WINDOW, Cmd::CloseWindow),
    (keys::QUIT, Cmd::Quit),
    (keys::QUICK_ACTIONS, Cmd::QuickActions),
    (keys::KEYBOARD_SHORTCUTS, Cmd::KeyboardShortcuts),
    (keys::INTRODUCTION, Cmd::Introduction),
    (keys::RELEASES_PAGE, Cmd::ReleasesPage),
    (keys::ABOUT, Cmd::About),
];

fn cmd_of(id: &str) -> Option<Cmd> {
    BINDINGS.iter().find(|(a, _)| a.id == id).map(|(_, c)| *c)
}

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-manager", retro: include_str!("../data/rivet-manager.svg"), modern: include_str!("../data/rivet-manager-modern.svg") };

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Apps,
    /// The system's own updates: on Rivet Mixtape, or where the person turned them on.
    System,
    Plugins,
    Doctor,
    Cloud,
    Settings,
}

/// The views, in the toolbar's switch and the View menu; System only where Rivet Manager
/// updates the system.
fn views(system: bool) -> Vec<(View, &'static str)> {
    let mut all = vec![(View::Apps, t!("view-apps")), (View::System, t!("view-system")), (View::Plugins, t!("view-plugins")), (View::Doctor, t!("view-doctor")), (View::Cloud, t!("view-cloud")), (View::Settings, t!("view-settings"))];
    all.retain(|(v, _)| *v != View::System || system);
    all
}

/// Which apps the Apps view shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Filter {
    #[default]
    All,
    Installed,
    Updates,
}

/// The name in the logos' type (Barlow Condensed Medium, as paths), for the toolbar.
const WORDMARK: &str = include_str!("../data/rivet-manager-wordmark.svg");

/// How wide the toolbar is before it shows the name beside the icon, and every view rather than
/// one choice; how wide the cards' place is before they go two across.
const BRAND_NAME_FROM: f32 = 480.0;
const VIEWS_FROM: f32 = 760.0;
const TWO_COLUMNS_FROM: f32 = 820.0;

/// A card's parts: its padding, its icon and the gap after it, the name's line, a line of the
/// description, the line under it, the gaps between, how far the "…" button reaches into the
/// padding, and the row of actions.
const CARD_PAD: f32 = 14.0;
const CARD_ICON: f32 = 64.0;
const CARD_GAP: f32 = 14.0;
const NAME_H: f32 = 22.0;
const DESC_ROW: f32 = 17.0;
const META_H: f32 = 18.0;
const LINE_GAP: f32 = 4.0;
const MORE_OUT: f32 = 4.0;
const ACTION_H: f32 = 30.0;
const ACTION_GAP: f32 = 10.0;
/// The widest a card's button gets: in a wide card the buttons keep to this, at the card's right.
const ACTION_MAX: f32 = 180.0;
/// Between two cards, across and down.
const CARD_SPACE: f32 = 12.0;

/// How tall a card's insides are when its description keeps `lines` lines: the same for every
/// card, whatever it says.
fn card_height(lines: usize) -> f32 {
    let text = tall(NAME_H) + LINE_GAP + tall(DESC_ROW) * lines as f32 + LINE_GAP + tall(META_H);
    text.max(CARD_ICON) + 14.0 + tall(ACTION_H)
}

/// A line's height at the desktop's text size: a card's lines grow with their text.
fn tall(h: f32) -> f32 {
    (h * fonts::scale()).round()
}

/// A version as a card shows it: `0.6.0`, or an edge build by its day, `Dec 17 build`.
fn day_or_version(v: &releases::Version) -> String {
    match v.edge() {
        Some((day, _)) => t!("edge-build-day", day = short_day(&day)),
        None => v.to_string(),
    }
}

/// `2026-12-17` as `Dec 17`, with its year when that isn't this one: `Dec 16, 2025`.
fn short_day(day: &str) -> String {
    short_day_in(day, this_year())
}

fn short_day_in(day: &str, now: i64) -> String {
    let mut parts = day.split('-');
    match (parts.next().and_then(|y| y.parse::<i64>().ok()), parts.next().and_then(|m| m.parse::<u32>().ok()), parts.next().and_then(|d| d.parse::<u32>().ok())) {
        (Some(y), Some(m @ 1..=12), Some(d)) => {
            let month = t!("month-short", month = m);
            // The year as written, never with a thousands separator.
            if y == now { t!("short-day", month = month, day = d) } else { t!("short-day-year", month = month, day = d, year = y.to_string()) }
        }
        _ => day.to_string(),
    }
}

/// The year it is now, in UTC.
fn this_year() -> i64 {
    let days = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400) as i64;
    // Days since 1970-01-01 to a year (Howard Hinnant's civil_from_days).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    yoe + era * 400 + i64::from(m <= 2)
}

/// What a card says an app is. The catalog's words are English; the utilities also have theirs
/// in the person's language.
fn blurb(e: &crate::catalog::Entry) -> String {
    let id = match e.id.as_str() {
        "fetch" => "utility-fetch",
        "icons" => "utility-icons",
        "cursors" => "utility-cursors",
        "build" => "utility-build",
        _ => return e.blurb.clone(),
    };
    let words = crate::I18N.text(id);
    if crate::I18N.english(id) == Some(words) { e.blurb.clone() } else { words.to_string() }
}

/// Rivet Manager TUI is Rivet Manager for the terminal, so its card sits right after Rivet
/// Manager's, in whichever group that is, installed or not. `groups` holds row indexes.
fn place_beside_manager(groups: &mut [(&str, Vec<usize>)], rows: &[Row]) {
    let is = |i: &usize, id: &str| rows.get(*i).is_some_and(|r| r.entry.id == id);
    let Some(manager) = groups.iter().position(|(_, ids)| ids.iter().any(|i| is(i, "manager"))) else { return };
    let Some((from, at)) = groups.iter().enumerate().find_map(|(g, (_, ids))| ids.iter().position(|i| is(i, "tui")).map(|at| (g, at))) else { return };
    let tui = groups[from].1.remove(at);
    let after = groups[manager].1.iter().position(|i| is(i, "manager")).map_or(0, |p| p + 1);
    groups[manager].1.insert(after, tui);
}

/// The first letter in capitals.
fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// The Settings view's pages, down its sidebar.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum SettingsPage {
    #[default]
    Updates,
    Appearance,
    Apps,
    Accounts,
    Tools,
    Keyboard,
    About,
}

impl SettingsPage {
    const ALL: [SettingsPage; 7] = [SettingsPage::Updates, SettingsPage::Appearance, SettingsPage::Apps, SettingsPage::Accounts, SettingsPage::Tools, SettingsPage::Keyboard, SettingsPage::About];

    /// The page's name in English, as RIVET_MANAGER_SETTINGS names it.
    fn name(self) -> &'static str {
        match self {
            SettingsPage::Updates => "Updates",
            SettingsPage::Appearance => "Appearance",
            SettingsPage::Apps => "Where apps go",
            SettingsPage::Accounts => "Online Accounts",
            SettingsPage::Tools => "AI Tools",
            SettingsPage::Keyboard => "Keyboard",
            SettingsPage::About => "About",
        }
    }

    fn label(self) -> &'static str {
        match self {
            SettingsPage::Updates => t!("page-updates"),
            SettingsPage::Apps => t!("page-apps"),
            SettingsPage::Accounts => t!("page-accounts"),
            p => prefs::standard_page(p.name()),
        }
    }

    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            SettingsPage::Updates => t!("page-updates-about"),
            SettingsPage::Appearance => t!("page-appearance-about"),
            SettingsPage::Apps => t!("page-apps-about"),
            SettingsPage::Accounts => t!("page-accounts-about"),
            SettingsPage::Tools => t!("page-tools-about"),
            SettingsPage::Keyboard => t!("page-keyboard-about"),
            SettingsPage::About => "",
        }
    }

    fn icons(self) -> &'static [&'static str] {
        match self {
            SettingsPage::Updates => &["software-update-available-symbolic", "view-refresh-symbolic"],
            SettingsPage::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic"],
            SettingsPage::Apps => &["folder-symbolic", "inode-directory-symbolic"],
            SettingsPage::Accounts => rivet_accounts::ui::page::ICONS,
            SettingsPage::Tools => &["system-run-symbolic", "applications-system-symbolic"],
            SettingsPage::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic"],
            SettingsPage::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }

    /// The page a name picks, for RIVET_MANAGER_SETTINGS: its English name, or apps, or the old
    /// pages' names (style, look); Updates otherwise.
    fn from_name(n: &str) -> SettingsPage {
        match n.to_ascii_lowercase().as_str() {
            "apps" => SettingsPage::Apps,
            "style" | "look" => SettingsPage::Appearance,
            n => SettingsPage::ALL.into_iter().find(|p| p.name().eq_ignore_ascii_case(n)).unwrap_or_default(),
        }
    }
}

/// What a card asked for.
enum Act {
    Install(usize),
    Open(usize),
    AskRemove(usize),
    Remove(usize),
    CancelRemove,
    Notes(usize),
    /// A compositor: put it on the login screen again, or take it off.
    AddToLogin(usize),
    TakeOffLogin(usize),
    /// Keep the app at the version it has, or let it update again.
    Keep(usize),
    LetUpdate(usize),
    /// Take away the program from before the app was renamed (Rivet Welcome).
    RemoveBefore(usize),
    /// Ask before building it from source.
    AskBuild(usize),
    /// Download it from now on rather than build it.
    Download(usize),
    /// Show how its build is going, or how it went.
    ShowBuild(usize),
    CancelBuild(usize),
}

pub struct ManagerApp {
    s: Settings,
    look: LiveLook,
    icons: IconTheme,
    shot: Option<rivet_kit::Shot>,
    ctx: egui::Context,
    rows: Vec<Row>,
    /// The apps have been looked for at least once (until then: "Looking…").
    loaded: bool,
    releases: Vec<Release>,
    checked: Option<SystemTime>,
    checking: bool,
    check_rx: Option<Receiver<Result<Vec<Release>, String>>>,
    rows_rx: Option<Receiver<Vec<Row>>>,
    /// A newer catalog is out that this version can't read: "Update Rivet Manager to see the
    /// latest apps".
    catalog_note: Option<String>,
    /// What the rows were last read from, so a change made elsewhere (the tray, rivet-tui, a
    /// terminal) shows here too, and when that was last looked at.
    seen: Vec<Option<SystemTime>>,
    watched_at: Instant,
    error: Option<String>,
    /// Installs and updates under way, by app id.
    jobs: HashMap<String, Progress>,
    /// A line under a card (what went wrong, or what just happened), by app id.
    notes: HashMap<String, (String, bool)>,
    /// Work that may wait on a password window (a compositor's removal, its login screen
    /// entry), by app id: the line to show when it's done.
    tasks: HashMap<String, Receiver<(String, bool)>>,
    confirm_remove: Option<String>,
    view: View,
    settings_page: SettingsPage,
    textures: HashMap<String, egui::TextureHandle>,
    /// Another `rivet-manager` asked this window to come forward.
    raise: Arc<AtomicBool>,
    /// What the installed apps do without here, once looked at.
    doctor: Option<Report>,
    doctor_rx: Option<Receiver<Report>>,
    cloud: cloud::CloudPage,
    plugins: plugins::PluginsPage,
    system: system::SystemPage,
    /// Another `rivet-manager` asked for the System view (1), or for the update to start (2).
    goto: Arc<std::sync::atomic::AtomicU8>,
    accounts: rivet_accounts::ui::page::Page,
    /// The introduction's step, while it shows.
    intro: Option<usize>,
    /// The menus, served to a panel that shows them.
    appmenu: AppMenu,
    /// Quick Actions (Ctrl+Shift+P), while it's open.
    quick: Option<rivet_look::quick::QuickPanel>,
    /// What's typed in the search box, and which apps show.
    search: String,
    filter: Filter,
    /// Builds from source: the question before one, and each one's progress.
    building: building::Building,
    /// The question before closing over an install or a system update.
    closing: closing::Closing,
    /// Rivet Shell, when its Settings has the Updates page: those choices are made there.
    shell_updates: Option<PathBuf>,
    /// The settings file's time when last read, and when it was last looked at: Shell
    /// Settings, rivet-tui or a person may change it under an open window.
    s_mtime: Option<std::time::SystemTime>,
    s_checked: f64,
}

/// Rivet Shell, when it's one that has `rivet-shell settings updates`.
fn shell_with_updates() -> Option<PathBuf> {
    let shell = rivet_xdg::launch::rivet_program("rivet-shell")?;
    let help = std::process::Command::new(&shell).arg("--help").stdin(std::process::Stdio::null()).output().ok()?;
    String::from_utf8_lossy(&help.stdout).contains("rivet-shell settings updates").then_some(shell)
}

fn settings_mtime() -> Option<std::time::SystemTime> {
    std::fs::metadata(settings::path()).and_then(|m| m.modified()).ok()
}

impl ManagerApp {
    /// Take in what was changed elsewhere, so it isn't written over.
    fn reload_settings(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if self.shot.is_some() || now - self.s_checked < 1.0 || ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        self.s_checked = now;
        let m = settings_mtime();
        if m != self.s_mtime {
            self.s_mtime = m;
            let channel = self.s.channel;
            self.s = Settings::load();
            self.system.reload();
            if self.s.channel != channel {
                self.refresh_rows();
            }
        }
    }

    pub fn new(cc: &eframe::CreationContext, screenshot: Option<PathBuf>, raise: Arc<AtomicBool>, goto: Arc<std::sync::atomic::AtomicU8>) -> ManagerApp {
        let mut s = Settings::load();
        let demo = screenshot.is_some();
        if demo {
            settings::hold();
            s = Settings { look: s.look, ..Settings::default() };
        }
        if let Ok(t) = std::env::var("RIVET_MANAGER_THEME") {
            s.look.for_shot(&t);
        }
        let view = match std::env::var("RIVET_MANAGER_VIEW").as_deref() {
            Ok("settings") => View::Settings,
            Ok("doctor") => View::Doctor,
            Ok("cloud") => View::Cloud,
            Ok("plugins") => View::Plugins,
            Ok("system") => View::System,
            _ => View::Apps,
        };
        let mut app = ManagerApp {
            s,
            // Checks: RIVET_MANAGER_SHELL=1 shows Settings as it is beside Rivet Shell.
            shell_updates: if demo { std::env::var_os("RIVET_MANAGER_SHELL").map(|_| PathBuf::from("rivet-shell")) } else { shell_with_updates() },
            s_mtime: settings_mtime(),
            s_checked: 0.0,
            look: LiveLook::new(),
            icons: IconTheme::new(&icons::detect_system_theme()),
            shot: screenshot.map(rivet_kit::Shot::new),
            ctx: cc.egui_ctx.clone(),
            rows: Vec::new(),
            loaded: false,
            releases: Vec::new(),
            checked: None,
            checking: false,
            check_rx: None,
            rows_rx: None,
            catalog_note: None,
            seen: Vec::new(),
            watched_at: Instant::now(),
            error: None,
            jobs: HashMap::new(),
            notes: HashMap::new(),
            tasks: HashMap::new(),
            confirm_remove: None,
            view,
            // Checks: RIVET_MANAGER_SETTINGS names the Settings page shown.
            settings_page: std::env::var("RIVET_MANAGER_SETTINGS").ok().filter(|_| demo).map(|n| SettingsPage::from_name(&n)).unwrap_or_default(),
            textures: HashMap::new(),
            raise,
            doctor: None,
            doctor_rx: None,
            cloud: if demo { cloud::CloudPage::sample() } else { cloud::CloudPage::new(&cc.egui_ctx) },
            plugins: if demo { plugins::PluginsPage::sample() } else { plugins::PluginsPage::new() },
            // Checks: RIVET_MANAGER_SYSTEM names the System view's scene (gui/system.rs).
            system: if demo { system::SystemPage::sample(&cc.egui_ctx) } else { system::SystemPage::new(&cc.egui_ctx) },
            goto,
            // Checks: RIVET_MANAGER_ACCOUNTS=add opens Add Account on the Online Accounts page.
            accounts: if demo { rivet_accounts::ui::page::Page::sample_named(&std::env::var("RIVET_MANAGER_ACCOUNTS").unwrap_or_default()) } else { Default::default() },
            // Checks: RIVET_MANAGER_INTRO names the step shown, from 1.
            intro: if demo { std::env::var("RIVET_MANAGER_INTRO").ok().and_then(|n| n.parse::<usize>().ok()).map(|n| n.saturating_sub(1)) } else { None },
            appmenu: if demo { AppMenu::inert() } else { AppMenu::start() },
            quick: None,
            building: Default::default(),
            closing: Default::default(),
            search: std::env::var("RIVET_MANAGER_SEARCH").ok().filter(|_| demo).unwrap_or_default(),
            filter: match std::env::var("RIVET_MANAGER_FILTER").ok().filter(|_| demo).as_deref() {
                Some("installed") => Filter::Installed,
                Some("updates") => Filter::Updates,
                _ => Filter::All,
            },
        };
        if !demo && !app.s.intro_seen {
            app.intro = Some(0);
        }
        if demo {
            // Checks: the releases in data/, a few apps "installed", and one installing.
            // RIVET_MANAGER_RELEASES names another list, and RIVET_MANAGER_CHANNEL the channel.
            let list = std::env::var("RIVET_MANAGER_RELEASES").ok().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| releases::parse(&t).ok()).or_else(|| releases::parse(include_str!("../data/demo-releases.json")).ok()).unwrap_or_default();
            let channel = std::env::var("RIVET_MANAGER_CHANNEL").ok().and_then(|c| Channel::parse(&c)).unwrap_or(Channel::Stable);
            app.s.channel = channel;
            if std::env::var_os("RIVET_WELCOME_INSTALLED").is_none() {
                // SAFETY: set before any other thread reads the environment.
                unsafe { std::env::set_var("RIVET_WELCOME_INSTALLED", "files=0.14.0,notes=0.7.0,terminal=0.5.0,manager=0.6.0") };
            }
            // The Doctor page: Fedora, with everything there unless RIVET_DOCTOR_MISSING names
            // what's missing, and nothing on this computer looked at.
            for (k, v) in [("RIVET_DOCTOR_MISSING", ""), ("RIVET_DOCTOR_OS", "fedora")] {
                if std::env::var_os(k).is_none() {
                    // SAFETY: set before any other thread reads the environment.
                    unsafe { std::env::set_var(k, v) };
                }
            }
            app.rows = crate::rows(&list, channel);
            app.releases = list;
            app.loaded = true;
            app.checked = Some(SystemTime::now() - std::time::Duration::from_secs(180));
            if let Ok(id) = std::env::var("RIVET_MANAGER_JOB") {
                app.jobs.insert(id, Arc::new(std::sync::Mutex::new(Stage::Downloading { got: 3_900_000, total: 9_000_000 })));
            }
            app.sample_build();
            return app;
        }
        if let Some((list, when)) = releases::load_cached() {
            app.checked = Some(when);
            app.releases = list;
        }
        app.refresh_rows();
        app.check(false);
        // The tray, when it's on (it quits at once if it's already running).
        if app.s.tray
            && let Some(exe) = local::this_exe()
        {
            let _ = std::process::Command::new(exe).arg("--tray").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().map(|mut c| std::thread::spawn(move || c.wait()));
        }
        app
    }

    fn choice(&self) -> Choice {
        self.s.look.choice()
    }

    /// Look for releases (off this thread), and for a new catalog: now when `force` (asked for),
    /// else when the last look was a few hours ago.
    fn check(&mut self, force: bool) {
        if self.checking || self.shot.is_some() {
            return;
        }
        self.checking = true;
        let (tx, rx) = channel();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let _ = rivet_install::feed::refresh(force);
            let _ = tx.send(releases::check());
            ctx.request_repaint();
        });
        self.check_rx = Some(rx);
    }

    /// Ask every app its version again (after a check, an install, a removal).
    fn refresh_rows(&mut self) {
        if self.shot.is_some() {
            return;
        }
        self.building.own = rivet_install::build::own();
        let (tx, rx) = channel();
        let (list, ctx, channel) = (self.releases.clone(), self.ctx.clone(), self.s.channel);
        std::thread::spawn(move || {
            let _ = tx.send(crate::rows(&list, channel));
            ctx.request_repaint();
        });
        self.rows_rx = Some(rx);
    }

    fn poll(&mut self) {
        if let Some(rx) = &self.check_rx
            && let Ok(r) = rx.try_recv()
        {
            self.check_rx = None;
            self.checking = false;
            match r {
                Ok(list) => {
                    self.releases = list;
                    self.checked = Some(SystemTime::now());
                    self.error = None;
                    self.refresh_rows();
                }
                Err(e) => self.error = Some(e),
            }
        }
        if let Some(rx) = &self.rows_rx
            && let Ok(rows) = rx.try_recv()
        {
            self.rows_rx = None;
            self.rows = rows;
            self.catalog_note = if self.shot.is_some() { None } else { rivet_install::feed::update_note() };
            self.seen = crate::tray::stamp(&self.rows);
            self.loaded = true;
            if self.doctor.is_some() || self.view == View::Doctor {
                self.run_doctor();
            }
        }
        if let Some(rx) = &self.doctor_rx
            && let Ok(r) = rx.try_recv()
        {
            self.doctor_rx = None;
            self.doctor = Some(r);
        }
        // Finished jobs: say how it went, and look again at what's installed.
        let done: Vec<(String, Stage)> = self.jobs.iter().filter_map(|(id, p)| p.lock().ok().filter(|s| s.finished()).map(|s| (id.clone(), s.clone()))).collect();
        if !done.is_empty() && self.shot.is_none() {
            for (id, stage) in done {
                self.jobs.remove(&id);
                self.build_finished(&id, &stage);
                let title = self.rows.iter().find(|r| r.entry.id == id).map(|r| r.entry.title.clone()).unwrap_or_default();
                match stage {
                    Stage::Done(v) => {
                        let restart = self.rows.iter().any(|r| r.entry.id == id && r.is_manager());
                        let note = if restart { t!("note-installed-restart", app = title.as_str(), version = v.to_string()) } else { t!("note-installed", app = title.as_str(), version = v.to_string()) };
                        self.notes.insert(id, (note, false));
                    }
                    Stage::Unlisted(_, e) => {
                        self.notes.insert(id, (format!("{e}."), true));
                    }
                    Stage::Failed(e) => {
                        let note = if self.building.has(&id) { t!("note-build-failed", app = title.as_str(), error = e) } else { t!("note-install-failed", app = title.as_str(), error = e) };
                        self.notes.insert(id, (note, true));
                    }
                    Stage::Cancelled => {
                        self.notes.insert(id, (t!("note-build-stopped", app = title.as_str()), false));
                    }
                    _ => {}
                }
            }
            self.refresh_rows();
        }
        let finished: Vec<(String, (String, bool))> = self.tasks.iter().filter_map(|(id, rx)| rx.try_recv().ok().map(|n| (id.clone(), n))).collect();
        if !finished.is_empty() {
            for (id, note) in finished {
                self.tasks.remove(&id);
                self.notes.insert(id, note);
            }
            self.refresh_rows();
        }
        if !self.jobs.is_empty() || !self.tasks.is_empty() {
            self.ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
        self.watch();
    }

    /// Every two seconds, read the rows again when the tray, rivet-tui or a terminal changed
    /// what's installed, kept or released since they were read.
    fn watch(&mut self) {
        if self.shot.is_some() || !self.loaded {
            return;
        }
        if self.watched_at.elapsed() >= Duration::from_secs(2) {
            self.watched_at = Instant::now();
            let idle = self.jobs.is_empty() && self.tasks.is_empty() && self.rows_rx.is_none() && !self.checking;
            let now = crate::tray::stamp(&self.rows);
            if idle && now != self.seen {
                if now.first() != self.seen.first()
                    && let Some((list, when)) = releases::load_cached()
                {
                    self.releases = list;
                    self.checked = Some(when);
                }
                self.seen = now;
                self.notes.clear();
                self.refresh_rows();
            }
        }
        self.ctx.request_repaint_after(Duration::from_secs(2));
    }

    /// Run `work` off this thread (it may wait on a password window), and show what it says
    /// under the app's card.
    fn task(&mut self, id: String, work: impl FnOnce() -> (String, bool) + Send + 'static) {
        if self.shot.is_some() || self.tasks.contains_key(&id) {
            return;
        }
        let (tx, rx) = channel();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(work());
            ctx.request_repaint();
        });
        self.notes.remove(&id);
        self.tasks.insert(id, rx);
    }

    fn start_install(&mut self, i: usize) {
        let Some(row) = self.rows.get(i) else { return };
        if self.builds(&row.entry.id) {
            self.start_build(i);
            return;
        }
        let Some((rel, _)) = row.update().or_else(|| row.installable()).or_else(|| row.install_copy()) else {
            return;
        };
        if self.shot.is_some() || self.jobs.contains_key(&row.entry.id) {
            return;
        }
        let ctx = self.ctx.clone();
        let id = row.entry.id.clone();
        let saw = row.installed.as_ref().and_then(|i| i.version.as_ref());
        let p = install::start(&row.entry, rel, saw, move || ctx.request_repaint());
        self.notes.remove(&id);
        self.building.forget(&id);
        self.jobs.insert(id, p);
    }

    fn update_all(&mut self) {
        let ids: Vec<usize> = (0..self.rows.len()).filter(|i| self.rows[*i].update().is_some()).collect();
        for i in ids {
            self.start_install(i);
        }
    }

    fn act(&mut self, a: Act) {
        match a {
            // Clicked, so a build says what it needs first. Update All doesn't ask.
            Act::Install(i) if self.rows.get(i).is_some_and(|r| self.builds(&r.entry.id)) => self.ask_build(i),
            Act::Install(i) => self.start_install(i),
            Act::AskBuild(i) => self.ask_build(i),
            Act::Download(i) => self.download_instead(i),
            Act::ShowBuild(i) => self.building.shown = self.rows.get(i).map(|r| r.entry.id.clone()),
            Act::CancelBuild(i) => {
                if let Some(r) = self.rows.get(i) {
                    self.building.cancel(&r.entry.id);
                }
            }
            Act::Open(i) => {
                if let Some(r) = self.rows.get(i)
                    && let Some(inst) = &r.installed
                    && self.shot.is_none()
                    && let Err(e) = local::open(&r.entry, &inst.path)
                {
                    self.notes.insert(r.entry.id.clone(), (t!("note-open-failed", app = r.entry.title.as_str(), error = e), true));
                }
            }
            Act::AskRemove(i) => self.confirm_remove = self.rows.get(i).map(|r| r.entry.id.clone()),
            Act::CancelRemove => self.confirm_remove = None,
            Act::Remove(i) => {
                self.confirm_remove = None;
                if let Some(r) = self.rows.get(i).cloned()
                    && r.entry.kind == Kind::Compositor
                {
                    // Taking it off the login screen asks for a password: not on this thread.
                    let title = r.entry.title.clone();
                    self.task(r.entry.id.clone(), move || match local::remove(&r.entry) {
                        Ok(()) => (t!("note-removed-settings", app = title.as_str()), false),
                        Err(e) => (t!("note-remove-failed", app = title.as_str(), error = e), true),
                    });
                } else if let Some(r) = self.rows.get(i).cloned()
                    && self.shot.is_none()
                {
                    match local::remove(&r.entry) {
                        Ok(()) => self.notes.insert(r.entry.id.clone(), (t!("note-removed", app = r.entry.title.as_str()), false)),
                        Err(e) => self.notes.insert(r.entry.id.clone(), (t!("note-remove-failed", app = r.entry.title.as_str(), error = e), true)),
                    };
                    self.refresh_rows();
                }
            }
            Act::RemoveBefore(i) => {
                if let Some(r) = self.rows.get(i).cloned()
                    && self.shot.is_none()
                {
                    let note = match local::remove_before(&r.entry) {
                        Ok(()) => (t!("note-welcome-removed").to_string(), false),
                        Err(e) => (t!("note-welcome-failed", error = e), true),
                    };
                    self.notes.insert(r.entry.id.clone(), note);
                    self.refresh_rows();
                }
            }
            Act::AddToLogin(i) => {
                if let Some(r) = self.rows.get(i).cloned() {
                    self.task(r.entry.id.clone(), move || match install::list_on_login(&r.entry, &|_| {}) {
                        Ok(()) => (t!("note-on-login", app = session::NAME), false),
                        Err(e) => (format!("{e}."), true),
                    });
                }
            }
            Act::TakeOffLogin(i) => {
                if let Some(r) = self.rows.get(i).cloned() {
                    self.task(r.entry.id.clone(), move || match session::remove(session::Ask::Window) {
                        Ok(()) => (t!("note-off-login", app = session::NAME), false),
                        Err(e) => (t!("note-still-on-login", app = session::NAME, reason = e.reason()), true),
                    });
                }
            }
            Act::Keep(i) | Act::LetUpdate(i) => {
                let Some(r) = self.rows.get(i).cloned() else {
                    return;
                };
                if self.shot.is_some() {
                    return;
                }
                let keep = matches!(a, Act::Keep(_));
                let have = r.installed.as_ref().and_then(|i| i.version.clone());
                let note = match (keep, have) {
                    (true, Some(v)) => rivet_install::pin::set(&r.entry.id, Some(&v)).map(|()| t!("note-kept", app = r.entry.title.as_str(), version = v.label())),
                    (true, None) => Err(t!("note-no-version").to_string()),
                    (false, _) => rivet_install::pin::set(&r.entry.id, None).map(|()| t!("note-updates-again", app = r.entry.title.as_str())),
                };
                let note = match note {
                    Ok(n) => (n, false),
                    Err(e) if keep => (t!("note-keep-failed", app = r.entry.title.as_str(), error = e), true),
                    Err(e) => (t!("note-allow-failed", app = r.entry.title.as_str(), error = e), true),
                };
                self.notes.insert(r.entry.id.clone(), note);
                self.refresh_rows();
            }
            Act::Notes(i) => {
                if let Some(r) = self.rows.get(i)
                    && let Some((rel, _)) = &r.latest
                {
                    open_url(&rel.url);
                }
            }
        }
    }

    fn app_texture(&mut self, ctx: &egui::Context, i: usize, px: f32) -> Option<egui::TextureHandle> {
        let row = self.rows.get(i)?;
        // Retro alone has pictures of its own; Glass and Aged Beige draw Modern's, as the apps' icons do.
        let modern = !rivet_look::style::retro(ctx);
        // The icon's length in the key: a fetched catalog's new icon is drawn as it arrives.
        let key = format!("{}-{}-{}", row.entry.id, if modern { "modern" } else { "retro" }, row.entry.icon_svg(modern).map_or(0, str::len));
        if let Some(t) = self.textures.get(&key) {
            return Some(t.clone());
        }
        let size = (px * ctx.pixels_per_point()).round() as u32;
        let tex = match row.entry.icon_svg_at(modern, size) {
            Some(svg) => icons::render_svg(svg.as_bytes(), size).map(|img| ctx.load_texture(format!("app-{key}"), img, egui::TextureOptions::LINEAR)),
            // An app found in the releases: its icon from the theme once it's installed.
            None => {
                let dist = row.entry.dist.clone();
                self.icons.texture(ctx, &[&dist, "application-x-executable", "applications-other"], size)
            }
        }?;
        self.textures.insert(key, tex.clone());
        Some(tex)
    }

    /// The keys, while no question or Quick Actions is up.
    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.confirm_remove.is_some() || self.quick.is_some() || self.building.asking() || self.closing.asking() {
            return;
        }
        let hits = self.s.keys.take(ctx, |s| s == Scope::Window || !ctx.egui_wants_keyboard_input());
        for cmd in hits.into_iter().filter_map(cmd_of) {
            self.run(cmd);
        }
    }

    /// Does what a key, a menu row or Quick Actions asked.
    fn run(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Check if !self.checking => self.check(true),
            Cmd::UpdateAll => self.update_all(),
            Cmd::Settings => self.show_settings(SettingsPage::Updates),
            Cmd::CloseWindow | Cmd::Quit => self.ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Cmd::QuickActions => self.quick = Some(rivet_look::quick::QuickPanel::new()),
            Cmd::KeyboardShortcuts => self.show_settings(SettingsPage::Keyboard),
            Cmd::Introduction => self.intro = Some(0),
            Cmd::ReleasesPage => open_url(&format!("https://github.com/{}/releases", releases::repo())),
            Cmd::About => self.show_settings(SettingsPage::About),
            Cmd::Check => {}
        }
    }

    /// The Settings view, on `page`.
    fn show_settings(&mut self, page: SettingsPage) {
        self.view = View::Settings;
        self.settings_page = page;
        self.leave_intro();
    }

    /// Quick Actions, while it's open: every action, run by its name.
    fn quick_actions(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.quick.take() else { return };
        match rivet_look::keys::quick_actions(ctx, &mut panel, &self.s.keys, &[keys::QUICK_ACTIONS.id], |_| None) {
            Some(rivet_look::keys::Quick::Run(id)) => {
                if let Some(cmd) = cmd_of(id) {
                    self.run(cmd);
                }
            }
            Some(rivet_look::keys::Quick::Close) => {}
            None => self.quick = Some(panel),
        }
    }

    /// A menu row for an action, with the key it has now.
    fn item(&mut self, m: &mut Menus, a: &rivet_look::keys::Action, enabled: bool) {
        let Some(cmd) = cmd_of(a.id) else { return };
        if m.action(&self.s.keys, a, enabled) {
            self.run(cmd);
        }
    }

    // ---------------------------------------------------------------- the toolbar and menus

    /// The app's menus, written once: under the toolbar's menu button, or on the panel.
    fn menus(&mut self, m: &mut Menus) {
        m.menu(t!("menu-file"), |m| {
            self.item(m, &keys::CHECK, !self.checking);
            let n = state::updates(&self.rows).len();
            self.item(m, &keys::UPDATE_ALL, n > 0);
            m.separator();
            self.item(m, &keys::SETTINGS, true);
            m.separator();
            self.item(m, &keys::CLOSE_WINDOW, true);
            self.item(m, &keys::QUIT, true);
        });
        m.menu(t!("menu-view"), |m| {
            for (view, label) in views(self.system.shown()) {
                if m.radio(label, "", self.view == view) {
                    self.view = view;
                    self.leave_intro();
                }
            }
        });
        m.menu(t!("menu-help"), |m| {
            self.item(m, &keys::QUICK_ACTIONS, true);
            self.item(m, &keys::KEYBOARD_SHORTCUTS, true);
            self.item(m, &keys::INTRODUCTION, true);
            self.item(m, &keys::RELEASES_PAGE, true);
            m.separator();
            self.item(m, &keys::ABOUT, true);
        });
    }

    /// Closes the introduction, as its own Skip does, so a view picked from the menus shows.
    fn leave_intro(&mut self) {
        if self.intro.take().is_some() && self.shot.is_none() {
            self.s.intro_seen = true;
            self.s.save();
        }
    }

    /// The status bar's left end: how many updates are ready, what's being looked for, or what
    /// went wrong (true).
    fn status_line(&self) -> (String, bool) {
        if self.checking && self.checked.is_none() {
            return (t!("status-looking").to_string(), false);
        }
        if let Some(e) = &self.error {
            return (t!("status-check-failed", error = e.as_str()), true);
        }
        let line = match state::updates(&self.rows).len() {
            0 if self.rows.iter().any(|r| r.installed.is_some()) => t!("status-up-to-date").to_string(),
            0 => t!("status-pick-apps").to_string(),
            n => t!("status-updates-ready", count = n),
        };
        (line, false)
    }

    /// The status bar's right end: when the last look for updates was.
    fn checked_line(&self) -> String {
        if self.checking {
            return t!("status-checking").to_string();
        }
        self.checked.map(|when| t!("status-checked", ago = releases::ago(when))).unwrap_or_default()
    }

    /// The toolbar: the menu button, the brand, the views and, on the Apps view, the search box.
    /// Narrow, the views become one choice and the brand keeps its icon only.
    fn toolbar(&mut self, ui: &mut egui::Ui, placement: Placement) {
        let w = ui.available_width();
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = toolbar::SPACING;
            if placement == Placement::Hamburger {
                rivet_menu::hamburger(ui, t!("menu-button"), |m| self.menus(m));
                ui.add_space(toolbar::GROUP_GAP);
            }
            self.brand(ui, w >= BRAND_NAME_FROM);
            ui.add_space(toolbar::GROUP_GAP + 8.0);
            let mut view = self.view;
            let views = views(self.system.shown());
            if w >= VIEWS_FROM {
                ui.scope_builder(rivet_look::a11y::area(Role::TabList, t!("view-switch")), |ui| widgets::segmented(ui, &mut view, &views));
            } else {
                let name = views.iter().find(|(v, _)| *v == view).map_or(views[0].1, |(_, n)| *n);
                toolbar::choice_button(ui, name, None, t!("view-switch"), |ui| {
                    for (v, label) in views {
                        if ui.selectable_label(view == v, label).clicked() {
                            view = v;
                            ui.close();
                        }
                    }
                });
            }
            if view != self.view {
                self.building.shown = None;
            }
            self.view = view;
            ui.add_space(toolbar::GROUP_GAP + 8.0);
            if self.view == View::Apps && self.building.shown.is_none() {
                let sw = ui.available_width().min(420.0);
                rivet_look::search::SearchBox::new(&mut self.search, "manager-search", t!("search-apps")).width(sw).show(ui);
            }
            if self.view == View::Doctor {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let busy = self.doctor_rx.is_some();
                    if ui.add_enabled(!busy && self.loaded, egui::Button::new(t!("doctor-check-again")).corner_radius(r_button())).clicked() {
                        self.run_doctor();
                    }
                    if busy {
                        widgets::spinner(ui);
                    }
                });
            }
        });
    }

    /// Rivet Manager's icon and its name, set as the brand's logos are.
    fn brand(&mut self, ui: &mut egui::Ui, name: bool) {
        let ctx = ui.ctx().clone();
        let resp = ui.scope_builder(rivet_look::a11y::area(Role::Image, "Rivet Manager"), |ui| {
            ui.spacing_mut().item_spacing.x = 7.0;
            if let Some(t) = self.logo(&ctx, 24.0) {
                ui.add(egui::Image::from_texture(&t).fit_to_exact_size(Vec2::splat(24.0)));
            }
            if name && let Some((t, size)) = self.wordmark(&ctx, 19.0) {
                let ink = ui.visuals().strong_text_color();
                ui.add(egui::Image::from_texture(&t).fit_to_exact_size(size).tint(ink));
            }
        });
        let _ = resp;
    }

    /// The name in the logos' type, `h` points tall from its tallest letter to the bottom of
    /// the g, white to be tinted.
    fn wordmark(&mut self, ctx: &egui::Context, h: f32) -> Option<(egui::TextureHandle, Vec2)> {
        let ppp = ctx.pixels_per_point();
        let key = format!("manager-wordmark-{h}-{ppp}");
        let t = match self.textures.get(&key) {
            Some(t) => t.clone(),
            None => {
                let img = icons::render_svg_tall(WORDMARK.as_bytes(), (h * ppp).round() as u32)?;
                let t = ctx.load_texture(key.clone(), img, egui::TextureOptions::LINEAR);
                self.textures.insert(key, t.clone());
                t
            }
        };
        let [w, th] = t.size();
        Some((t, Vec2::new(w as f32 / ppp, th as f32 / ppp)))
    }

    /// The status bar along the bottom: what the last look found, and when that was.
    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let (line, bad) = self.status_line();
        let checked = self.checked_line();
        ui.horizontal(|ui| {
            let weak = ui.visuals().weak_text_color();
            let color = if bad { status(ui.ctx()).danger } else { weak };
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.checking {
                    widgets::spinner(ui);
                }
                ui.add(egui::Label::new(RichText::new(checked).font(fonts::ui_font(12.0)).color(weak)).extend());
                ui.add_space(12.0);
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(line).font(fonts::ui_font(12.0)).color(color)).truncate()).announce();
                });
            });
        });
    }

    // ---------------------------------------------------------------- the apps

    fn apps_view(&mut self, ui: &mut egui::Ui) {
        if !self.loaded {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                widgets::page_spinner(ui);
                ui.add_space(8.0);
                ui.label(RichText::new(t!("apps-looking")).color(ui.visuals().weak_text_color()));
            });
            return;
        }
        let n_updates = state::updates(&self.rows).len();
        // The quieter row: which apps show, and what to do with all of them.
        let mut filter = self.filter;
        let updates = if n_updates > 0 { t!("filter-updates-count", count = n_updates) } else { t!("filter-updates").to_string() };
        let choices = [(Filter::All, t!("filter-all")), (Filter::Installed, t!("filter-installed")), (Filter::Updates, updates.as_str())];
        let seg_w: f32 = choices.iter().map(|(_, t)| ui.painter().layout_no_wrap(t.to_string(), fonts::ui_font(13.0), Color32::WHITE).size().x + 24.0).sum::<f32>() + 4.0;
        let buttons_w = 30.0 + if n_updates > 0 { 6.0 + ui.painter().layout_no_wrap(t!("apps-update-all").into(), fonts::ui_font(14.0), Color32::WHITE).size().x + 24.0 } else { 0.0 };
        // Narrow, the buttons go under the filter instead of over it.
        let one_row = ui.available_width() >= seg_w + 16.0 + buttons_w;
        let mut buttons = |ui: &mut egui::Ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let tip = t!("apps-check-tip", keys = self.s.keys.shown(&keys::CHECK));
                if toolbar::icon_button(ui, rivet_look::glyphs::Glyph::Refresh, "↻", &tip, !self.checking, false, false, Vec2::new(30.0, 28.0)).clicked() {
                    // check-app: allow
                    self.check(true);
                }
                if n_updates > 0 && primary(ui, t!("apps-update-all")) {
                    self.update_all();
                }
            });
        };
        ui.horizontal(|ui| {
            ui.scope_builder(rivet_look::a11y::area(Role::TabList, t!("filter-show")), |ui| widgets::segmented(ui, &mut filter, &choices));
            if one_row {
                buttons(ui);
            }
        });
        if !one_row {
            ui.add_space(6.0);
            ui.horizontal(|ui| buttons(ui));
        }
        self.filter = filter;
        // A newer catalog needs a newer Rivet Manager: say so, with its update when there is one.
        if let Some(note) = self.catalog_note.clone() {
            ui.add_space(8.0);
            let manager = self.rows.iter().position(|r| r.is_manager() && r.update().is_some() && !self.jobs.contains_key(&r.entry.id));
            ui.horizontal(|ui| {
                ui.label(RichText::new(note).font(fonts::ui_font(13.0)));
                if let Some(i) = manager
                    && primary(ui, t!("apps-update"))
                {
                    self.start_install(i);
                }
            });
        }
        ui.add_space(10.0);
        let words: Vec<String> = self.search.split_whitespace().map(str::to_lowercase).collect();
        let mut groups: [(&str, Vec<usize>); 5] = [(t!("group-desktop"), vec![]), (t!("group-installed"), vec![]), (t!("group-get-more"), vec![]), (if crate::catalog::builds_here() { t!("group-coming-soon") } else { t!("group-build") }, vec![]), (t!("group-utilities"), vec![])];
        for (i, r) in self.rows.iter().enumerate() {
            let busy = self.jobs.contains_key(&r.entry.id);
            let keep = match filter {
                Filter::All => true,
                Filter::Installed => r.installed.is_some(),
                Filter::Updates => r.update().is_some() || (busy && r.installed.is_some()),
            };
            let text = format!("{} {}", r.entry.title, blurb(&r.entry)).to_lowercase();
            if !keep || !words.iter().all(|w| text.contains(w.as_str())) {
                continue;
            }
            // Rivet Shell and the compositor it runs on, when Rivet Manager installed them, are a
            // pair kept together above the apps. The utilities keep to their own group below them.
            let g = if r.entry.utility {
                4
            } else if matches!(r.entry.kind, Kind::Shell | Kind::Compositor) {
                0
            } else if r.installed.is_some() {
                1
            } else if r.latest.is_some() {
                2
            } else {
                3
            };
            groups[g].1.push(i);
        }
        place_beside_manager(&mut groups, &self.rows);
        let mut acts = Vec::new();
        let retro = rivet_look::style::retro(ui.ctx());
        let empty = groups.iter().all(|(_, ids)| ids.is_empty());
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            // Retro's hard shadows fall right and down, so the cards leave room for them.
            let width = ui.available_width() - if retro { 5.0 } else { 0.0 };
            if empty {
                ui.add_space(40.0);
                let line = if !words.is_empty() {
                    t!("apps-no-match", query = self.search.trim())
                } else if filter == Filter::Updates {
                    t!("status-up-to-date").to_string()
                } else {
                    t!("apps-none-installed").to_string()
                };
                ui.vertical_centered(|ui| ui.label(RichText::new(line).color(ui.visuals().weak_text_color())));
                return;
            }
            let gap = CARD_SPACE;
            let (cols, card_w) = grid(width);
            let lines = blurb_lines(ui, self.rows.iter().map(|r| blurb(&r.entry)), card_w);
            let mut shown = 0;
            for (title, ids) in &groups {
                if ids.is_empty() {
                    continue;
                }
                if shown > 0 {
                    ui.add_space(8.0);
                }
                heading(ui, title, shown);
                shown += 1;
                ui.add_space(6.0);
                for chunk in ids.chunks(cols) {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for &i in chunk {
                            if let Some(a) = self.card(ui, i, card_w, lines) {
                                acts.push(a);
                            }
                        }
                    });
                    ui.add_space(gap - ui.spacing().item_spacing.y);
                }
            }
            if filter == Filter::All && words.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new(t!("apps-desktop-elsewhere")).color(ui.visuals().weak_text_color()));
            }
        });
        for a in acts {
            self.act(a);
        }
    }

    fn card(&mut self, ui: &mut egui::Ui, i: usize, width: f32, lines: usize) -> Option<Act> {
        let ctx = ui.ctx().clone();
        let tex = self.app_texture(&ctx, i, CARD_ICON);
        let row = self.rows.get(i)?.clone();
        let (view, acts) = self.card_view(&ctx, i, &row, tex);
        let accent = self.look.accent(&self.choice());
        let ours = row.installed.as_ref().is_some_and(|i| i.ours);
        let mut act = None;
        let out = draw_card(ui, width, lines, &view, accent, &mut |ui| {
            if row.is_manager() && local::leftover_before(&row.entry).is_some() && ui.button(t!("card-remove-welcome")).clicked() {
                act = Some(Act::RemoveBefore(i));
                ui.close();
            }
            if row.latest.is_some() && ui.button(t!("card-whats-new")).clicked() {
                act = Some(Act::Notes(i));
                ui.close();
            }
            if crate::catalog::builds_here() && row.latest.is_some() && (ours || row.installed.is_none()) {
                if self.builds(&row.entry.id) {
                    if ui.button(t!("card-download-instead")).clicked() {
                        act = Some(Act::Download(i));
                        ui.close();
                    }
                } else if ui.button(t!("card-build-source")).clicked() {
                    act = Some(Act::AskBuild(i));
                    ui.close();
                }
            }
            // Beside the system's package: the alpha or edge release it doesn't carry.
            let install_copy = match (row.install_copy(), &row.packaged) {
                (Some((_, v)), Some(_)) => Some(t!("card-switch-to", version = day_or_version(v))),
                (Some(_), None) => Some(t!("card-install-here").to_string()),
                (None, _) => None,
            };
            if let Some(label) = install_copy
                && ui.button(label).clicked()
            {
                act = Some(Act::Install(i));
                ui.close();
            }
            let known = row.installed.as_ref().is_some_and(|i| i.version.is_some());
            if ours && row.pinned.is_some() && ui.button(t!("card-allow-updates")).clicked() {
                act = Some(Act::LetUpdate(i));
                ui.close();
            } else if ours && known && row.pinned.is_none() && ui.button(t!("card-keep-version")).clicked() {
                act = Some(Act::Keep(i));
                ui.close();
            }
            if ours && !row.is_manager() && ui.button(t!("card-remove")).clicked() {
                act = Some(Act::AskRemove(i));
                ui.close();
            }
        });
        match out.clicked {
            Some(k) => acts.into_iter().nth(k).flatten(),
            None => act,
        }
    }

    /// What a card shows for `row`, and what each of its buttons asks for.
    fn card_view(&self, ctx: &egui::Context, i: usize, row: &Row, icon: Option<egui::TextureHandle>) -> (CardView, Vec<Option<Act>>) {
        let v = ctx.global_style().visuals.clone();
        let st = status(ctx);
        let weak = v.weak_text_color();
        let job = self.jobs.get(&row.entry.id).and_then(|p| p.lock().ok().map(|s| s.clone()));
        let note = self.notes.get(&row.entry.id).cloned();
        let confirming = self.confirm_remove.as_deref() == Some(row.entry.id.as_str());
        let busy = self.tasks.contains_key(&row.entry.id);
        let soon = row.installed.is_none() && row.latest.is_none();
        let ours = row.installed.as_ref().is_some_and(|i| i.ours);

        // A tag only when what the app gets isn't what every app gets.
        let tag = match &row.latest {
            Some((_, ver)) if ver.edge().is_some() => Some((Channel::Edge, t!("tag-edge"), st.danger)),
            Some((r, _)) if r.prerelease => Some((Channel::Pre, t!("tag-alpha"), st.warning)),
            Some(_) => Some((Channel::Stable, t!("tag-stable"), st.success)),
            None => None,
        }
        .filter(|(c, _, _)| *c != self.s.channel)
        .map(|(_, t, c)| (t, c));

        let login = match (&row.installed, row.session) {
            (Some(inst), Some(s)) if inst.ours && !s.shown() => Some((t!("card-not-on-login").to_string(), t!("card-add-to-login"), Act::AddToLogin(i))),
            (Some(inst), Some(session::Status::Bypassed)) if inst.ours => Some((t!("card-login-other", app = row.entry.title.as_str()), t!("card-use-installed"), Act::AddToLogin(i))),
            (None, Some(s)) if s.ours() => Some((t!("card-still-on-login").to_string(), t!("card-take-off-login"), Act::TakeOffLogin(i))),
            _ => None,
        };
        // What's going on, on the left of the status line; `news` is what the button already says.
        let mut news = false;
        let left: (String, Color32) = if let Some((text, bad)) = &note {
            (text.clone(), if *bad { st.danger } else { st.success })
        } else if confirming {
            (t!("card-remove-ask", app = row.entry.title.as_str()), v.text_color())
        } else if let Some((text, _, _)) = &login {
            (text.clone(), st.warning)
        } else if let Some(needs) = row.needs_client() {
            (needs, st.warning)
        } else {
            match (&row.installed, &row.latest) {
                (Some(inst), latest) => {
                    if let Some(to) = row.interrupted.as_ref().filter(|_| inst.ours) {
                        (t!("card-interrupted", version = to.to_string()), st.warning)
                    } else if inst.running != Running::No {
                        match inst.running {
                            Running::AppImage => (t!("card-running-appimage").to_string(), weak),
                            _ => (t!("card-running-from", folder = inst.path.parent().map(|d| d.display().to_string()).unwrap_or_default()), weak),
                        }
                    } else if !inst.ours {
                        match inst.source() {
                            local::Source::Elsewhere => (t!("card-left-alone", origin = capital(&inst.origin())), weak),
                            _ => (t!("card-updated-there", origin = capital(&inst.origin())), weak),
                        }
                    } else if row.shadows_package() {
                        (t!("card-shadows-package").to_string(), st.warning)
                    } else if let Some(withdrawn) = row.withdrawn_note() {
                        (withdrawn, st.warning)
                    } else if row.pinned.is_some() {
                        match row.available() {
                            Some((_, new)) => (t!("card-kept-new", version = day_or_version(new)), weak),
                            None => (t!("card-kept").to_string(), weak),
                        }
                    } else if let Some((_, new)) = row.update() {
                        news = true;
                        match new.edge() {
                            Some(_) if !row.leaves_edge() => (t!("card-new-out", version = day_or_version(new)), v.text_color()),
                            _ => (String::new(), weak),
                        }
                    } else if let Some((_, l)) = latest
                        && inst.version.as_ref().is_some_and(|v| v > l)
                    {
                        (t!("card-newer").to_string(), weak)
                    } else if latest.is_none() && !crate::catalog::builds_here() {
                        (t!("card-built-here").to_string(), weak)
                    } else if self.builds(&row.entry.id) {
                        (t!("card-builds").to_string(), weak)
                    } else {
                        (String::new(), weak)
                    }
                }
                (None, Some((r, ver))) => {
                    // A build's download is its source, not this archive.
                    let size = if self.builds(&row.entry.id) { String::new() } else { crate::catalog::archive(&row.entry, r).map(|(a, _)| install::size(a.size)).unwrap_or_default() };
                    if self.builds(&row.entry.id) {
                        (t!("card-builds").to_string(), weak)
                    } else if ver.edge().is_some() {
                        (size, weak)
                    } else {
                        (t!("card-released", day = short_day(releases::day(&r.published)), size = size), weak)
                    }
                }
                (None, None) if !crate::catalog::builds_here() => (t!("card-no-download").to_string(), weak),
                (None, None) => (t!("card-not-released").to_string(), weak),
            }
        };
        let version = match (&row.installed, &row.latest) {
            (Some(inst), _) => Some((t!("card-installed"), inst.version.as_ref().map(day_or_version).unwrap_or_default(), inst.version.as_ref().map(|v| v.label()).unwrap_or_default())),
            (None, Some((_, ver))) => Some((t!("card-available"), day_or_version(ver), ver.label())),
            (None, None) => None,
        };

        // The row of actions.
        let mut slots = Vec::new();
        let mut acts = Vec::new();
        if let Some(stage) = &job {
            slots.push(Slot::Progress(stage.label(), stage.fraction()));
            acts.push(None);
            if self.building.has(&row.entry.id) {
                slots.push(Slot::Button(t!("card-show-build").into(), true));
                acts.push(Some(Act::ShowBuild(i)));
                slots.push(Slot::Button(t!("card-cancel").into(), true));
                acts.push(Some(Act::CancelBuild(i)));
            }
        } else if busy {
            slots.push(Slot::Button(t!("card-working").into(), false));
            acts.push(None);
        } else if confirming {
            slots.push(Slot::Button(t!("card-cancel").into(), true));
            acts.push(Some(Act::CancelRemove));
            slots.push(Slot::Danger(t!("card-remove-button").into()));
            acts.push(Some(Act::Remove(i)));
        } else {
            if let Some((_, button, a)) = login {
                slots.push(Slot::Button(button.into(), true));
                acts.push(Some(a));
            } else if row.installed.is_some() && !row.is_manager() && !matches!(row.entry.kind, Kind::Command | Kind::Compositor) {
                slots.push(Slot::Button(if row.entry.kind == Kind::Shell { t!("card-settings") } else { t!("card-open") }.into(), true));
                acts.push(Some(Act::Open(i)));
            } else if row.installed.is_some() && row.entry.kind == Kind::Command {
                slots.push(Slot::Text(t!("card-run-in-terminal", program = row.entry.bin.as_str())));
                acts.push(None);
            } else if row.installed.is_some() && row.entry.kind == Kind::Compositor && row.session.is_some_and(|s| s.shown()) {
                slots.push(Slot::Text(t!("card-choose-on-login", app = session::NAME)));
                acts.push(None);
            }
            if let Some((_, new)) = row.update() {
                let label = if row.leaves_edge() || row.goes_back() {
                    t!("card-switch-to", version = new.to_string())
                } else if new.edge().is_some() {
                    t!("card-update").to_string()
                } else {
                    t!("card-update-to", version = new.to_string())
                };
                // Cut off halfway: the same version may be what goes in.
                let label = if row.interrupted.is_some() { t!("card-reinstall").to_string() } else { label };
                slots.push(Slot::Button(label, true));
                acts.push(Some(Act::Install(i)));
            } else if row.installed.is_none() && row.latest.is_some() {
                slots.push(Slot::Button(t!("card-install").into(), true));
                acts.push(Some(Act::Install(i)));
            } else if soon && !crate::catalog::builds_here() {
                slots.push(Slot::Text(t!("card-build-with", id = row.entry.id.as_str())));
                acts.push(None);
            } else if soon {
                slots.push(Slot::Text(t!("card-build-readme").into()));
                acts.push(None);
            }
            if slots.is_empty() && row.is_manager() {
                slots.push(Slot::Text(t!("card-using-it").into()));
                acts.push(None);
            }
        }
        let view = CardView { title: row.entry.title.clone(), icon, faded: soon, tag, blurb: blurb(&row.entry), left, news, announce: note.is_some(), version, more: !soon && job.is_none() && !busy && (row.latest.is_some() || ours || row.is_manager()), slots };
        (view, acts)
    }

    // ---------------------------------------------------------------- settings

    // ---------------------------------------------------------------- the doctor

    /// Look at what the installed apps do without, off this thread (a screenshot run waits).
    fn run_doctor(&mut self) {
        let apps: Vec<_> = self.rows.iter().filter_map(|r| Some((r.entry.clone(), r.installed.clone()?))).collect();
        if self.shot.is_some() {
            self.doctor = Some(doctor::run(&apps));
            return;
        }
        let (tx, rx) = channel();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(doctor::run(&apps));
            ctx.request_repaint();
        });
        self.doctor_rx = Some(rx);
    }

    fn doctor_view(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let Some(report) = self.doctor.clone() else {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                widgets::page_spinner(ui);
                ui.add_space(8.0);
                ui.label(RichText::new(t!("doctor-looking")).color(v.weak_text_color()));
            });
            return;
        };
        let mut todo: Option<Action> = None;
        let busy = |id: &str| self.jobs.contains_key(id) || self.tasks.contains_key(id);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let w = ui.available_width().min(680.0);
            let pad = ((ui.available_width() - w) / 2.0).max(0.0);
            ui.horizontal_top(|ui| {
                ui.add_space(pad);
                ui.vertical(|ui| {
                    ui.set_width(w);
                    doctor_summary(ui, &report);
                    for (n, g) in report.groups.iter().filter(|g| !g.items.is_empty()).enumerate() {
                        let mut items: Vec<&Item> = g.items.iter().collect();
                        items.sort_by_key(|i| std::cmp::Reverse(i.level));
                        section(ui, &g.title, n, |ui| {
                            for (k, item) in items.into_iter().enumerate() {
                                if k > 0 {
                                    ui.add_space(if item.level == Level::Here { 4.0 } else { 10.0 });
                                }
                                let owner = match &item.fix {
                                    Fix::Action(Action::Reinstall(id) | Action::LoginScreen(id) | Action::LoginProgram(id)) => id.as_str(),
                                    Fix::Action(Action::FilePicker(_)) => "files",
                                    _ => g.app.as_str(),
                                };
                                let note = matches!(item.fix, Fix::Action(_)).then(|| self.notes.get(owner)).flatten();
                                if let Some(a) = doctor_item(ui, item, busy(owner), note) {
                                    todo = Some(a);
                                }
                            }
                        });
                    }
                });
            });
        });
        let row = |id: &str| self.rows.iter().position(|r| r.entry.id == id);
        match todo {
            Some(Action::Reinstall(id)) if self.builds(&id) => {
                if let Some(i) = row(&id) {
                    self.start_build(i);
                }
            }
            Some(Action::Reinstall(id)) => {
                if let Some(r) = row(&id).map(|i| self.rows[i].clone())
                    && let Some((rel, _)) = r.latest.as_ref()
                    && self.shot.is_none()
                    && !self.jobs.contains_key(&id)
                {
                    let ctx = self.ctx.clone();
                    let saw = r.installed.as_ref().and_then(|i| i.version.as_ref());
                    let p = install::start(&r.entry, rel, saw, move || ctx.request_repaint());
                    self.notes.remove(&id);
                    self.jobs.insert(id, p);
                }
            }
            Some(Action::LoginScreen(id) | Action::LoginProgram(id)) => {
                if let Some(i) = row(&id) {
                    self.act(Act::AddToLogin(i));
                }
            }
            Some(Action::FilePicker(program)) => self.task("files".into(), move || {
                let ok = std::process::Command::new(&program).args(["--file-picker", "on"]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success());
                if ok { (t!("note-picker-on").into(), false) } else { (t!("note-picker-failed").into(), true) }
            }),
            None => {}
        }
    }

    /// Rivet Manager's icon, `px` points across.
    fn logo(&mut self, ctx: &egui::Context, px: f32) -> Option<egui::TextureHandle> {
        let style = rivet_look::style::of(ctx);
        let key = format!("manager-logo-{px}-{}", style.name());
        if let Some(t) = self.textures.get(&key) {
            return Some(t.clone());
        }
        let img = icons::render_svg(ICON.svg(style).as_bytes(), (px * ctx.pixels_per_point()) as u32)?;
        let t = ctx.load_texture(key.clone(), img, egui::TextureOptions::LINEAR);
        self.textures.insert(key, t.clone());
        Some(t)
    }

    fn settings_view(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let before = self.s.clone();
        let ctx = ui.ctx().clone();
        let px = (16.0 * ctx.pixels_per_point()).round() as u32;
        let icons: Vec<Option<egui::TextureHandle>> = SettingsPage::ALL.iter().map(|p| self.icons.texture(&ctx, p.icons(), px)).collect();
        let tabs: Vec<prefs::Tab> = SettingsPage::ALL.iter().zip(&icons).map(|(p, icon)| prefs::Tab::new(p.label(), icon.as_ref()).about(p.about()).apart(*p == SettingsPage::About)).collect();
        let page = self.settings_page;
        let current = SettingsPage::ALL.iter().position(|p| *p == page).unwrap_or(0);
        let id = egui::Id::unique("manager-settings");
        let corner = CornerRadius::same(r_lg());
        let about_icon = self.logo(&ctx, 96.0);
        let palette = self.look.palette().cloned();
        let picked = prefs::layout(ui, id, &tabs, current, page != SettingsPage::About, corner, |ui| {
            let weak = v.weak_text_color();
            let hint = |ui: &mut egui::Ui, text: &str| {
                ui.add(egui::Label::new(RichText::new(text).small().color(weak)).wrap());
            };
            match page {
                SettingsPage::Updates if self.shell_updates.is_some() => {
                    prefs::card(ui, t!("page-updates"), |ui| {
                        hint(ui, t!("settings-in-shell"));
                        ui.add_space(6.0);
                        if ui.add(egui::Button::new(t!("settings-in-shell-open")).corner_radius(r_button())).clicked()
                            && self.shot.is_none()
                            && let Some(shell) = &self.shell_updates
                            && let Err(e) = rivet_xdg::launch::spawn(shell, &["settings".into(), "updates".into()])
                        {
                            self.error = Some(e);
                        }
                    });
                    if crate::catalog::builds_here() {
                        prefs::card(ui, t!("settings-source"), |ui| {
                            ui.checkbox(&mut self.s.build_from_source, t!("settings-build-source"));
                            hint(ui, t!("settings-build-hint"));
                            self.build_files(ui);
                        });
                    }
                }
                SettingsPage::Updates => {
                    prefs::card(ui, t!("settings-tray"), |ui| {
                        ui.checkbox(&mut self.s.tray, t!("settings-keep-in-tray"));
                        hint(ui, t!("settings-tray-hint"));
                        ui.add_space(6.0);
                        ui.add_enabled(self.s.tray, egui::Checkbox::new(&mut self.s.notify, t!("settings-notify")));
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add_enabled_ui(self.s.tray, |ui| {
                                let check_label = ui.label(t!("settings-look-for"));
                                let name = |h: u32| match h {
                                    0 => t!("settings-only-at-sign-in").to_string(),
                                    24 => t!("settings-every-day").to_string(),
                                    h => t!("settings-every-hours", count = h),
                                };
                                let combo = egui::ComboBox::from_id_salt("check-hours").selected_text(name(self.s.check_hours)).show_ui(ui, |ui| {
                                    for h in [0, 3, 6, 12, 24] {
                                        ui.selectable_value(&mut self.s.check_hours, h, name(h));
                                    }
                                });
                                combo.response.labelled_by(check_label.id);
                            });
                        });
                    });
                    self.system.settings_card(ui);
                    if crate::catalog::builds_here() {
                        prefs::card(ui, t!("settings-source"), |ui| {
                            ui.checkbox(&mut self.s.build_from_source, t!("settings-build-source"));
                            hint(ui, t!("settings-build-hint"));
                            self.build_files(ui);
                        });
                    }
                    prefs::card(ui, t!("settings-versions"), |ui| {
                        widgets::segmented(ui, &mut self.s.channel, &[(Channel::Stable, t!("channel-stable")), (Channel::Pre, t!("channel-alpha")), (Channel::Edge, t!("channel-edge"))]);
                        ui.add_space(4.0);
                        hint(
                            ui,
                            match self.s.channel {
                                Channel::Stable => t!("channel-stable-hint"),
                                Channel::Pre => t!("channel-alpha-hint"),
                                Channel::Edge => t!("channel-edge-hint"),
                            },
                        );
                    });
                }
                SettingsPage::Appearance => {
                    prefs::appearance(ui, palette.as_ref(), &mut self.s.look);
                }
                SettingsPage::Apps => prefs::card(ui, t!("settings-programs"), |ui| {
                    let bin = local::bin_home();
                    let shown = rivet_xdg::text::tidy_path(&bin);
                    ui.label(t!("settings-programs-go", folder = shown));
                    if !local::bin_home_on_path() && self.shot.is_none() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(t!("settings-not-on-path")).small().color(status(ui.ctx()).warning));
                    }
                    ui.add_space(4.0);
                    hint(ui, t!("settings-others-left"));
                }),
                SettingsPage::Accounts => {
                    self.accounts.show(ui, &|ui, title, body| prefs::card(ui, title, |ui| body(ui)), true);
                }
                SettingsPage::Tools => {
                    prefs::tools(ui, "Rivet Manager", "", &rivet_install::tools::manager_tools(), &mut self.s.ai);
                }
                SettingsPage::Keyboard => {
                    rivet_look::keys::page(ui, "manager-keys", &mut self.s.keys, crate::keys::FIXED);
                }
                SettingsPage::About => {
                    prefs::about(ui, about_icon.as_ref(), "Rivet Manager", env!("CARGO_PKG_VERSION"), t!("about-line"));
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0);
                        if ui.add(egui::Button::new(t!("about-intro")).corner_radius(r_button())).clicked() {
                            self.intro = Some(0);
                        }
                        ui.add_space(6.0);
                        if ui.add(egui::Button::new(t!("about-releases")).corner_radius(r_button())).clicked() {
                            open_url(&format!("https://github.com/{}/releases", releases::repo()));
                        }
                    });
                }
            }
        });
        if let Some(i) = picked {
            self.settings_page = SettingsPage::ALL[i];
        }
        if self.s != before {
            self.s.save();
            if before.build_from_source && !self.s.build_from_source {
                self.clean_if_unused();
            }
            if self.s.channel != before.channel {
                self.refresh_rows();
            }
            if self.s.tray != before.tray && self.shot.is_none() {
                if let Err(e) = settings::set_autostart(self.s.tray) {
                    self.error = Some(e);
                }
                // On: start it now. Off: it sees the settings change and goes.
                if self.s.tray
                    && let Some(exe) = local::this_exe()
                {
                    let _ = std::process::Command::new(exe).arg("--tray").stdin(std::process::Stdio::null()).spawn().map(|mut c| std::thread::spawn(move || c.wait()));
                }
            }
        }
    }
}

/// The Doctor page's top card: how many pieces are missing, and one command for all of them.
fn doctor_summary(ui: &mut egui::Ui, r: &Report) {
    let v = ui.visuals().clone();
    let (missing, problems) = (r.count(Level::Missing), r.count(Level::Problem));
    let headline = match (missing, problems) {
        (0, 0) => t!("doctor-all-here").to_string(),
        (m, 0) => t!("doctor-missing", count = m),
        (0, p) => t!("doctor-to-fix", count = p),
        (m, p) => t!("doctor-missing-to-fix", missing = t!("doctor-missing", count = m), problems = t!("doctor-to-fix", count = p)),
    };
    let line = if missing > 0 {
        t!("doctor-line-missing")
    } else if problems > 0 {
        t!("doctor-line-problems")
    } else {
        t!("doctor-line-fine")
    };
    let retro = rivet_look::style::retro(ui.ctx());
    let fill = palette::mix(v.panel_fill, v.text_color(), if v.dark_mode { 0.05 } else { 0.035 });
    ui.add_space(6.0);
    card_frame(&v, fill, retro).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
        ui.set_width(ui.available_width() - if retro { 5.0 } else { 0.0 });
        ui.label(RichText::new(headline).font(fonts::ui_font(16.0)).strong().color(v.strong_text_color())).announce();
        ui.label(RichText::new(line).font(fonts::ui_font(12.5)).color(v.weak_text_color()));
        if let Some(all) = r.install_all() {
            ui.add_space(8.0);
            ui.label(RichText::new(t!("doctor-all-command")).font(fonts::ui_font(12.5)));
            ui.add_space(2.0);
            command_line(ui, &all);
        }
        if missing + problems > 0 {
            match r.manager {
                Some(m) => {
                    if let Some(after) = m.after() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(after).font(fonts::ui_font(12.0)).color(v.weak_text_color()));
                    }
                }
                None => {
                    ui.add_space(4.0);
                    ui.label(RichText::new(t!("doctor-unknown-system")).font(fonts::ui_font(12.0)).color(v.weak_text_color()));
                }
            }
        }
    });
    ui.add_space(10.0);
}

/// One piece: a dot for how it is, what it is and what it adds, and what to do when it's missing.
/// Returns the action asked for.
fn doctor_item(ui: &mut egui::Ui, item: &Item, busy: bool, note: Option<&(String, bool)>) -> Option<Action> {
    let v = ui.visuals().clone();
    let s = status(ui.ctx());
    let dot = match item.level {
        Level::Here => s.success,
        Level::Missing => s.info,
        Level::Problem => s.warning,
    };
    let mut asked = None;
    ui.horizontal_top(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(10.0, 18.0), Sense::hover());
        ui.painter().circle_filled(egui::pos2(r.center().x, r.top() + 9.0), 4.0, dot);
        if rivet_look::style::retro(ui.ctx()) {
            ui.painter().circle_stroke(egui::pos2(r.center().x, r.top() + 9.0), 4.0, Stroke::new(1.2, rivet_look::theme::retro_line(&v)));
        }
        ui.add_space(4.0);
        ui.vertical(|ui| {
            if item.level == Level::Here {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&item.what).font(fonts::ui_font(13.0)));
                    ui.label(RichText::new(&item.about).font(fonts::ui_font(12.5)).color(v.weak_text_color()));
                });
                return;
            }
            ui.label(RichText::new(&item.what).font(fonts::ui_font(13.5)).strong().color(v.strong_text_color()));
            ui.label(RichText::new(&item.about).font(fonts::ui_font(12.5)));
            ui.add_space(4.0);
            match &item.fix {
                Fix::None => {}
                Fix::Command { command, .. } => command_line(ui, command),
                Fix::Say(s) => {
                    ui.label(RichText::new(s).font(fonts::ui_font(12.5)).color(v.weak_text_color()));
                }
                Fix::Action(a) => {
                    let label = match a {
                        Action::Reinstall(_) => t!("doctor-install-again"),
                        Action::LoginScreen(_) => t!("doctor-add-to-login"),
                        Action::LoginProgram(_) => t!("doctor-use-installed"),
                        Action::FilePicker(_) => t!("doctor-set-up-again"),
                    };
                    ui.horizontal(|ui| {
                        if ui.add_enabled(!busy, egui::Button::new(label).corner_radius(r_button())).clicked() {
                            asked = Some(a.clone());
                        }
                        if busy {
                            widgets::spinner(ui);
                        }
                    });
                    if let Some((text, bad)) = note {
                        let color = if *bad { s.danger } else { v.weak_text_color() };
                        ui.label(RichText::new(text).font(fonts::ui_font(12.0)).color(color));
                    }
                }
            }
        });
    });
    asked
}

/// A command to paste into a terminal, with a Copy button. It's never run from here.
fn command_line(ui: &mut egui::Ui, command: &str) {
    let v = ui.visuals().clone();
    let retro = rivet_look::style::retro(ui.ctx());
    ui.horizontal(|ui| {
        let button_w = 76.0;
        egui::Frame::NONE.fill(palette::mix(v.panel_fill, v.text_color(), if v.dark_mode { 0.10 } else { 0.07 })).corner_radius(r_button()).stroke(if retro { Stroke::new(1.2, retro_frame(&v)) } else { Stroke::NONE }).inner_margin(egui::Margin::symmetric(8, 5)).show(ui, |ui| {
            ui.set_max_width((ui.available_width() - button_w - 24.0).max(120.0));
            ui.add(egui::Label::new(RichText::new(command).font(egui::FontId::monospace(12.5)).color(v.strong_text_color())).wrap());
        });
        let b = egui::Button::new(rivet_look::clip::copy_label(ui.ctx(), command)).corner_radius(r_button()).min_size(Vec2::new(button_w, 26.0));
        if ui.add(b).on_hover_text(t!("doctor-copy-tip")).clicked() {
            rivet_look::clip::copy(ui.ctx(), command);
        }
    });
}

// ---------------------------------------------------------------- a card

/// What a card shows, worked out from an app's row: drawn by [`draw_card`].
struct CardView {
    title: String,
    icon: Option<egui::TextureHandle>,
    /// Not released yet: the icon is faded.
    faded: bool,
    tag: Option<(&'static str, Color32)>,
    blurb: String,
    /// The status line's left end, and its color.
    left: (String, Color32),
    /// The left end only says what the update button already does, so it gives way first.
    news: bool,
    /// The left end is a note on what just happened, for a screen reader to say.
    announce: bool,
    /// The right end: "Installed" or "Available", the version, and the version in full.
    version: Option<(&'static str, String, String)>,
    /// The "…" menu.
    more: bool,
    slots: Vec<Slot>,
}

/// One part of a card's row of actions.
enum Slot {
    Button(String, bool),
    Danger(String),
    Text(String),
    Progress(String, f32),
}

/// What drawing a card gave: the slot clicked, and for checks, the card's rectangle and those
/// of everything in it.
struct CardOut {
    clicked: Option<usize>,
    card: Rect,
    parts: Vec<Rect>,
}

/// Where the cards go in `width`: how many across, and how wide each is.
fn grid(width: f32) -> (usize, f32) {
    let cols = if width >= TWO_COLUMNS_FROM { 2 } else { 1 };
    (cols, ((width - CARD_SPACE * (cols as f32 - 1.0)) / cols as f32).floor())
}

/// How many lines every card keeps for its description: one when all the descriptions fit on
/// one, or all but one (which ends in "…", whole on hover); two otherwise. Every card keeps the
/// same, so they are all the same height.
fn blurb_lines(ui: &egui::Ui, blurbs: impl Iterator<Item = String>, card_w: f32) -> usize {
    let text_w = card_w - CARD_PAD * 2.0 - CARD_ICON - CARD_GAP;
    let over = blurbs.filter(|b| ui.painter().layout_no_wrap(b.clone(), fonts::ui_font(12.5), Color32::WHITE).size().x > text_w).count();
    if over <= 1 { 1 } else { 2 }
}

/// A card `width` wide: the icon; the name with "…" across from it; the description in `lines`
/// lines; the status line, with what's going on and the version; and the row of actions along
/// the bottom, one wide button or two side by side. Every part is drawn in a place of its own,
/// so nothing goes over anything else, and every card with the same `lines` is the same height.
fn draw_card(ui: &mut egui::Ui, width: f32, lines: usize, c: &CardView, accent: Color32, more: &mut dyn FnMut(&mut egui::Ui)) -> CardOut {
    let ctx = ui.ctx().clone();
    let v = ui.visuals().clone();
    let fill = palette::mix(v.panel_fill, v.text_color(), if v.dark_mode { 0.05 } else { 0.035 });
    let mut out = CardOut { clicked: None, card: Rect::NOTHING, parts: Vec::new() };
    card_frame(&v, fill, rivet_look::style::retro(&ctx)).inner_margin(egui::Margin::same(CARD_PAD as i8)).show(ui, |ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width - CARD_PAD * 2.0, card_height(lines)), Sense::hover());
        out.card = rect.expand(CARD_PAD);
        draw_card_body(ui, rect, lines, c, accent, more, &mut out);
    });
    out
}

fn draw_card_body(ui: &mut egui::Ui, rect: Rect, lines: usize, c: &CardView, accent: Color32, more: &mut dyn FnMut(&mut egui::Ui), out: &mut CardOut) {
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    let small = |t: &str, col: Color32| RichText::new(t).font(fonts::ui_font(12.0)).color(col);
    let width_of = |ui: &egui::Ui, t: &str, size: f32| ui.painter().layout_no_wrap(t.to_string(), fonts::ui_font(size), Color32::WHITE).size().x;
    // A part's own place, inside the space the card already took: what's in it is clipped to it,
    // and it never makes the card bigger.
    fn place<R>(ui: &mut egui::Ui, r: Rect, layout: Layout, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(layout));
        child.set_clip_rect(r.intersect(ui.clip_rect()));
        add(&mut child)
    }

    let icon_r = Rect::from_min_size(rect.min, Vec2::splat(CARD_ICON));
    ui.interact(icon_r, egui::Id::unique(("manager-card-icon", &c.title)), Sense::hover()).role(Role::Image, t!("card-icon", app = c.title.as_str()));
    if let Some(t) = &c.icon {
        let tint = if c.faded { Color32::from_white_alpha(150) } else { Color32::WHITE };
        ui.painter().image(t.id(), icon_r, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), tint);
    }
    out.parts.push(icon_r);
    let x = icon_r.right() + CARD_GAP;

    // The "…" button is a toolbar button, taller than the name's line: it reaches up and right
    // into the card's padding, so it ends where the description starts.
    let more_r = Rect::from_min_size(egui::pos2(rect.right() + MORE_OUT - toolbar::BUTTON.x, rect.top() + tall(NAME_H) + LINE_GAP - toolbar::BUTTON.y), toolbar::BUTTON);
    if c.more {
        let r = place(ui, more_r, Layout::right_to_left(Align::Center), |ui| widgets::quiet(ui, |ui| toolbar::icon_menu_button(ui, rivet_look::glyphs::Glyph::More, "…", &t!("card-more", app = c.title.as_str()), true, |ui| more(ui)).rect));
        out.parts.push(r);
    }

    // The name, and its tag after it.
    let name_r = Rect::from_min_max(egui::pos2(x, rect.top()), egui::pos2(more_r.left() - 4.0, rect.top() + tall(NAME_H)));
    let tag_w = c.tag.map_or(0.0, |(t, _)| width_of(ui, t, 12.0) + 24.0);
    place(ui, name_r, Layout::left_to_right(Align::Center), |ui| {
        let r = ui
            .scope(|ui| {
                ui.set_max_width((name_r.width() - tag_w).max(0.0));
                ui.add(egui::Label::new(RichText::new(&c.title).font(fonts::ui_font(15.0)).strong().color(v.strong_text_color())).truncate()).rect
            })
            .inner;
        out.parts.push(r);
        if let Some((t, col)) = c.tag {
            out.parts.push(tag(ui, t, col).rect);
        }
    });

    // The description, in the lines every card keeps for it.
    let desc_r = Rect::from_min_size(egui::pos2(x, name_r.bottom() + LINE_GAP), Vec2::new(rect.right() - x, tall(DESC_ROW) * lines as f32));
    place(ui, desc_r, Layout::top_down(Align::Min), |ui| {
        let mut job = egui::text::LayoutJob::single_section(c.blurb.clone(), egui::TextFormat::simple(fonts::ui_font(12.5), v.text_color()));
        job.wrap.max_rows = lines;
        job.wrap.overflow_character = Some('…');
        let resp = ui.add(egui::Label::new(job).wrap());
        out.parts.push(resp.rect);
        if width_of(ui, &c.blurb, 12.5) > desc_r.width() * lines as f32 - 40.0 {
            resp.on_hover_text(&c.blurb);
        }
    });

    // The status line. When it can't hold both ends, news the button already gives goes first,
    // then the version's "Installed".
    let meta_r = Rect::from_min_size(egui::pos2(x, desc_r.bottom() + LINE_GAP), Vec2::new(rect.right() - x, tall(META_H)));
    let full = |what: &str, ver: &str| width_of(ui, &format!("{what} · {ver}"), 12.0);
    let tight = c.version.as_ref().is_some_and(|(what, ver, _)| width_of(ui, &c.left.0, 12.0) + 12.0 + full(what, ver) > meta_r.width());
    let left = if tight && c.news { "" } else { c.left.0.as_str() };
    let short = tight && !c.news;
    place(ui, meta_r, Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if let Some((what, ver, whole)) = &c.version {
            if ver.is_empty() {
                out.parts.push(ui.add(egui::Label::new(small(what, weak)).extend()).rect);
            } else {
                let r = ui.add(egui::Label::new(small(ver, accent)).extend()).on_hover_text(whole).rect;
                out.parts.push(r);
                if !short {
                    ui.add_space(4.0);
                    out.parts.push(ui.add(egui::Label::new(small(&format!("{what} ·"), weak)).extend()).rect);
                }
            }
            ui.add_space(12.0);
        }
        if !left.is_empty() {
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let resp = ui.add(egui::Label::new(small(left, c.left.1)).truncate());
                out.parts.push(resp.rect);
                if c.announce {
                    resp.announce();
                }
            });
        }
    });

    // The row of actions.
    let action_r = Rect::from_min_max(egui::pos2(rect.left(), rect.bottom() - tall(ACTION_H)), rect.right_bottom());
    let n = c.slots.len().max(1) as f32;
    let each = (action_r.width() - ACTION_GAP * (n - 1.0)) / n;
    let is_button = |s: &Slot| matches!(s, Slot::Button(..) | Slot::Danger(_));
    let buttons = c.slots.iter().filter(|s| is_button(s)).count();
    let others = c.slots.len() - buttons;
    let button_w = each.min(ACTION_MAX);
    // Lines and bars take what the buttons leave; buttons alone sit together at the right.
    let other_w = if others > 0 { (action_r.width() - ACTION_GAP * (n - 1.0) - button_w * buttons as f32) / others as f32 } else { 0.0 };
    let used = button_w * buttons as f32 + other_w * others as f32 + ACTION_GAP * (n - 1.0);
    let mut left = action_r.right() - used;
    for (k, slot) in c.slots.iter().enumerate() {
        let w = if is_button(slot) { button_w } else { other_w };
        let r = Rect::from_min_size(egui::pos2(left, action_r.top()), Vec2::new(w, tall(ACTION_H)));
        left += w + ACTION_GAP;
        // A danger button fills its place by stretching in a justified row.
        let layout = match slot {
            Slot::Danger(_) => Layout::left_to_right(Align::Center).with_main_justify(true).with_cross_justify(true),
            _ => Layout::left_to_right(Align::Center),
        };
        let (clicked, part) = place(ui, r, layout, |ui| match slot {
            Slot::Button(label, enabled) => {
                let b = ui.add_enabled(*enabled, egui::Button::new(label.as_str()).corner_radius(r_button()).truncate().min_size(r.size()));
                let b = if width_of(ui, label, 14.0) + 16.0 > r.width() { b.on_hover_text(label) } else { b };
                let b = b.role(Role::Button, t!("card-action", action = label.as_str(), app = c.title.as_str()));
                (b.clicked(), b.rect)
            }
            Slot::Danger(label) => {
                let b = widgets::danger_button(ui, label).role(Role::Button, t!("card-action", action = label.as_str(), app = c.title.as_str()));
                (b.clicked(), b.rect)
            }
            Slot::Text(text) => (false, ui.add(egui::Label::new(small(text, weak)).truncate()).rect),
            Slot::Progress(label, frac) => {
                let r = ui
                    .vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.add(egui::Label::new(small(label, weak)).truncate());
                        widgets::progress_bar(ui, *frac, 6.0, label);
                    })
                    .response
                    .rect;
                (false, r)
            }
        });
        out.parts.push(part);
        if clicked {
            out.clicked = Some(k);
        }
    }
}

/// A filled accent button (the main thing to do).
fn primary(ui: &mut egui::Ui, text: &str) -> bool {
    widgets::primary_button(ui, text).clicked()
}

/// A settings card with a heading; `i` is its place on the page, for Retro's tags.
fn section(ui: &mut egui::Ui, title: &str, i: usize, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(6.0);
    heading(ui, title, i);
    ui.add_space(4.0);
    card(ui, add);
}

/// A card with no heading of its own, as on a Settings page.
fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let v = ui.visuals().clone();
    let fill = palette::mix(v.panel_fill, v.text_color(), if v.dark_mode { 0.05 } else { 0.035 });
    // Retro's hard shadows fall right and down, so the cards leave room for them.
    let retro = rivet_look::style::retro(ui.ctx());
    let room = if retro { 5.0 } else { 0.0 };
    card_frame(&v, fill, retro).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
        ui.set_width(ui.available_width() - room);
        add(ui);
    });
    ui.add_space(10.0);
}

/// A group's heading: in Retro, a tag; `i` is its place on the page, so tags one after
/// another lean different ways.
fn heading(ui: &mut egui::Ui, title: &str, i: usize) {
    if rivet_look::style::retro(ui.ctx()) {
        let fill = rivet_look::style::drawn(ui.ctx()).bold(i);
        rivet_look::ink::tag_heading(ui, title, 12.5, fill, i);
        return;
    }
    let weak = ui.visuals().weak_text_color();
    ui.label(RichText::new(title).font(fonts::ui_font(13.0)).strong().color(weak));
}

/// A card: in Retro, a sticker with an outline and a hard shadow.
fn card_frame(v: &egui::Visuals, fill: Color32, retro: bool) -> egui::Frame {
    let frame = egui::Frame::NONE.fill(fill).corner_radius(r_md());
    if retro { rivet_look::ink::retro_frame(frame, v) } else { frame }
}

fn open_url(url: &str) {
    let _ = std::process::Command::new("xdg-open").arg(url).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().map(|mut c| std::thread::spawn(move || c.wait()));
}

impl eframe::App for ManagerApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(shot) = &self.shot {
            raw.focused = true;
            rivet_kit::scripted_click("RIVET_MANAGER", shot.frames(), raw);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let c = self.choice();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.look.style);
        self.look.frame(&ctx, &c, self.shot.is_none());
        if self.raise.swap(false, Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        self.reload_settings(&ctx);
        if self.shot.is_none() {
            ctx.request_repaint_after(std::time::Duration::from_secs(2));
        }
        self.poll();
        self.system.poll();
        match self.goto.load(Ordering::Relaxed) {
            0 => {}
            // The tray or a notification asked for the System view, once it's known to be there.
            n if self.system.shown() => {
                self.goto.store(0, Ordering::Relaxed);
                self.leave_intro();
                self.view = View::System;
                if n == 2 {
                    self.system.update();
                }
            }
            _ => {}
        }
        if self.view == View::System && !self.system.shown() {
            self.view = View::Apps;
        }
        if self.view == View::Doctor && self.loaded && self.doctor.is_none() && self.doctor_rx.is_none() {
            self.run_doctor();
        }
        self.shortcuts(&ctx);
        rivet_look::crash::show_unseen(&ctx, &crate::CRASH);
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m));
        if self.checked.is_some() && self.shot.is_none() {
            // "checked 3 minutes ago" keeps up.
            ctx.request_repaint_after(std::time::Duration::from_secs(30));
        }
        self.quick_actions(&ctx);
        self.build_dialogs(&ctx);
        self.close_dialogs(&ctx);
        let v = ctx.global_style().visuals.clone();
        if let Some(mut at) = self.intro {
            let frame = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin::same(18));
            let mut closed = false;
            egui::CentralPanel::default().frame(frame).show(ui, |ui| closed = intro::show(ui, &mut at, &mut self.textures).is_some());
            self.intro = (!closed).then_some(at);
            if closed && self.shot.is_none() {
                self.s.intro_seen = true;
                self.s.save();
            }
            if let Some(shot) = self.shot.as_mut() {
                shot.step(&ctx);
            }
            return;
        }
        let placement = self.appmenu.placement(false);
        toolbar::panel("manager-toolbar", v.panel_fill).show(ui, |ui| self.toolbar(ui, placement));
        let bar = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: toolbar::SIDE_PAD, right: toolbar::SIDE_PAD, top: 4, bottom: 5 });
        // The status bar speaks for the apps; the System view says its own.
        let status = self.view != View::System;
        if status {
            egui::Panel::bottom("manager-status").show_separator_line(false).frame(bar).show(ui, |ui| self.status_bar(ui));
        }
        let (outer, inner) = toolbar::inset(&v, toolbar::Around { left: false, right: false, bottom: status });
        let main = inner.inner_margin(egui::Margin { left: 18, right: 18, top: 14, bottom: 12 });
        egui::CentralPanel::default().frame(outer).show(ui, |ui| {
            main.show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                match self.view {
                    View::Apps if self.building.shown.is_some() => self.build_view(ui),
                    View::Apps => self.apps_view(ui),
                    View::Doctor => self.doctor_view(ui),
                    View::Cloud => self.cloud.show(ui),
                    View::System => self.system.show(ui),
                    View::Plugins => self.plugins.show(ui),
                    View::Settings => self.settings_view(ui),
                }
            })
        });
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cards that push every part as far as it goes: long names with tags, long descriptions,
    /// long status lines and versions, two long buttons, and each kind of action row.
    fn cards() -> Vec<CardView> {
        let card = |title: &str, tag: bool, blurb: &str, left: &str, version: Option<(&'static str, &str)>, slots: Vec<Slot>| CardView {
            title: title.into(),
            icon: None,
            faded: false,
            tag: tag.then_some(("Alpha", Color32::YELLOW)),
            blurb: blurb.into(),
            left: (left.into(), Color32::GRAY),
            news: false,
            announce: false,
            version: version.map(|(w, v)| (w, v.to_string(), v.to_string())),
            more: true,
            slots,
        };
        let long = "The rivet-build command: make, run, check, picture, bundle and release Rivetsoft apps, and then some more words.";
        vec![
            card("Rivet Calendar With A Long Name", true, long, "The login screen starts a different Rivet Calendar", Some(("Installed", "Dec 16, 2025 build")), vec![Slot::Button("Add to Login Screen".into(), true), Slot::Button("Switch to 0.6.0".into(), true)]),
            card("Rivet Files", false, "The file manager your friends will want", "", Some(("Installed", "0.5.1")), vec![Slot::Button("Open".into(), true), Slot::Button("Update to 0.6.0".into(), true)]),
            card("Rivet Fetch", false, long, "Dec 17 build is out", Some(("Installed", "Dec 16 build")), vec![Slot::Text("Run rivetfetch in a terminal".into()), Slot::Button("Update".into(), true)]),
            card("Rivet Notes", false, "Markdown notes", "Remove Rivet Notes? Its settings and your files stay.", Some(("Installed", "0.6.0")), vec![Slot::Button("Cancel".into(), true), Slot::Danger("Remove".into())]),
            card("Rivet Vice", true, long, "Released Dec 17 · 7.3 MB", Some(("Available", "0.6.0")), vec![Slot::Progress("Downloading 3.9 of 9.0 MB".into(), 0.4)]),
            card("Rivet Recap", false, "Record meetings", "Not released yet", None, vec![Slot::Text("Build it from source for now (see the README)".into())]),
            card("Rivet Manager", false, "Install and update Rivetsoft's apps", "", Some(("Installed", "0.6.0")), vec![]),
        ]
    }

    /// Draws the cards as the Apps view does in a window `width` wide, and gives what each drew.
    fn drawn(width: f32) -> Vec<CardOut> {
        let ctx = egui::Context::default();
        let cards = cards();
        let mut outs = Vec::new();
        // The second frame is the one checked: by then every size is known.
        for _ in 0..2 {
            outs.clear();
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(width, 3000.0))), ..Default::default() };
            let mut full = ctx.run_ui(input, |ui| {
                let (cols, card_w) = grid(ui.available_width());
                let lines = blurb_lines(ui, cards.iter().map(|c| c.blurb.clone()), card_w);
                for chunk in cards.chunks(cols) {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = CARD_SPACE;
                        for c in chunk {
                            outs.push(draw_card(ui, card_w, lines, c, Color32::RED, &mut |_| {}));
                        }
                    });
                }
            });
            full.textures_delta.clear();
        }
        outs
    }

    #[test]
    fn a_cards_parts_never_overlap_and_every_card_is_one_height() {
        for width in [360.0, 390.0, 480.0, 600.0, 819.0, 820.0, 1000.0, 1280.0, 1920.0] {
            let outs = drawn(width);
            let h = outs[0].card.height();
            for (n, out) in outs.iter().enumerate() {
                assert!((out.card.height() - h).abs() < 0.5, "at {width} px card {n} is {} tall, card 0 is {h}", out.card.height());
                assert!(out.card.right() <= width + 0.5, "at {width} px card {n} runs past the window");
                for (a, ra) in out.parts.iter().enumerate() {
                    assert!(out.card.expand(0.5).contains_rect(*ra), "at {width} px card {n}'s part {a} ({ra:?}) is outside it ({:?})", out.card);
                    for (b, rb) in out.parts.iter().enumerate().skip(a + 1) {
                        assert!(!ra.shrink(0.5).intersects(rb.shrink(0.5)), "at {width} px card {n}'s parts {a} ({ra:?}) and {b} ({rb:?}) overlap");
                    }
                }
            }
        }
    }

    #[test]
    fn a_wide_cards_buttons_keep_their_size_at_its_right() {
        for width in [1000.0, 1920.0, 2560.0] {
            let outs = drawn(width);
            for (n, out) in outs.iter().enumerate() {
                let row_top = out.card.bottom() - CARD_PAD - ACTION_H - 0.5;
                let row: Vec<&Rect> = out.parts.iter().filter(|r| r.top() >= row_top).collect();
                for r in &row {
                    if (r.height() - ACTION_H).abs() < 0.5 {
                        assert!(r.width() <= ACTION_MAX + 0.5, "at {width} px card {n}'s button ({r:?}) is wider than {ACTION_MAX}");
                    }
                }
                let has_button = row.iter().any(|r| (r.height() - ACTION_H).abs() < 0.5);
                if let Some(last) = row.iter().map(|r| r.right()).reduce(f32::max).filter(|_| has_button) {
                    assert!((out.card.right() - CARD_PAD - last).abs() < 1.0, "at {width} px card {n}'s actions end at {last}, not at its right");
                }
            }
        }
    }

    #[test]
    fn days_are_short_and_say_their_year_when_it_isnt_this_one() {
        assert_eq!(short_day_in("2026-12-17", 2026), "Dec 17");
        assert_eq!(short_day_in("2025-12-16", 2026), "Dec 16, 2025");
        assert_eq!(short_day_in("2026-01-02", 2026), "Jan 2");
        assert_eq!(short_day_in("someday", 2026), "someday");
        assert!(this_year() >= 2026);
        let edge = releases::Version::parse("0.6.1-edge.20261217.gc3aa573").unwrap();
        assert!(day_or_version(&edge).ends_with(" build"));
        assert_eq!(day_or_version(&releases::Version::parse("0.6.0").unwrap()), "0.6.0");
    }
}
