//! The Rivet Manager window: every Rivet app as a card, with what's installed, what's out, and a
//! button to install, update or open it; a Doctor page with what the installed apps do without
//! here and how to install it; and a Settings page for the tray. It looks for new releases as soon
//! as it opens (showing the last answer until then), in the shared Rivet look.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::time::SystemTime;

use eframe::egui::accesskit::Role;
use eframe::egui::{
    self, Align, Color32, CornerRadius, Key, Layout, Modifiers, Rect, RichText, Sense, Stroke,
    Vec2,
};
use rivet_look::a11y::Access;
use rivet_look::icons::{self, IconTheme};
use rivet_look::live::{Choice, LiveLook};
use rivet_look::theme::{
    Mode, r_button, r_lg, r_md, retro_frame, retro_ink, retro_line, retro_strong, status,
};
use rivet_look::{fonts, palette, prefs};

use crate::catalog::Kind;
use crate::doctor::{self, Action, Fix, Item, Level, Report};
use crate::install::{self, Progress, Stage};
use crate::local::{self, Running};
use crate::releases::{self, Release};
use crate::session;
use crate::settings::{self, Channel, Settings};
use crate::state::{self, Row};

mod cloud;
mod intro;

pub const ICON_SVG: &str = include_str!("../data/rivet-manager.svg");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Apps,
    Doctor,
    Cloud,
    Settings,
}

/// The Settings view's pages, down its sidebar.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum SettingsPage {
    #[default]
    Updates,
    Style,
    Look,
    Apps,
    About,
}

impl SettingsPage {
    const ALL: [SettingsPage; 5] = [
        SettingsPage::Updates,
        SettingsPage::Style,
        SettingsPage::Look,
        SettingsPage::Apps,
        SettingsPage::About,
    ];

    fn label(self) -> &'static str {
        match self {
            SettingsPage::Updates => "Updates",
            SettingsPage::Style => "Style",
            SettingsPage::Look => "Look",
            SettingsPage::Apps => "Where apps go",
            SettingsPage::About => "About",
        }
    }

    /// What the page is for, under its title.
    fn about(self) -> &'static str {
        match self {
            SettingsPage::Updates => "Which versions you get, and when Manager looks for them",
            SettingsPage::Style => "Modern or Retro, for Rivet Manager's window",
            SettingsPage::Look => "Light or dark, and the desktop's colors",
            SettingsPage::Apps => "Where the apps you install are kept",
            SettingsPage::About => "",
        }
    }

    fn icons(self) -> &'static [&'static str] {
        match self {
            SettingsPage::Updates => &["software-update-available-symbolic", "view-refresh-symbolic"],
            SettingsPage::Style => &["applications-graphics-symbolic", "preferences-desktop-theme-symbolic"],
            SettingsPage::Look => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic"],
            SettingsPage::Apps => &["folder-symbolic", "inode-directory-symbolic"],
            SettingsPage::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }

    /// The page a name picks, for RIVET_MANAGER_SETTINGS: its label, or apps; Updates otherwise.
    fn from_name(n: &str) -> SettingsPage {
        match n.to_ascii_lowercase().as_str() {
            "apps" => SettingsPage::Apps,
            n => SettingsPage::ALL
                .into_iter()
                .find(|p| p.label().eq_ignore_ascii_case(n))
                .unwrap_or_default(),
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
    /// The introduction's step, while it shows.
    intro: Option<usize>,
}

impl ManagerApp {
    pub fn new(
        cc: &eframe::CreationContext,
        screenshot: Option<PathBuf>,
        raise: Arc<AtomicBool>,
    ) -> ManagerApp {
        let mut s = Settings::load();
        let demo = screenshot.is_some();
        if demo {
            settings::NO_SAVE.store(true, Ordering::Relaxed);
            s = Settings {
                theme: s.theme,
                accent: s.accent,
                follow_desktop_colors: s.follow_desktop_colors,
                ..Settings::default()
            };
        }
        match std::env::var("RIVET_MANAGER_THEME").as_deref() {
            Ok("light") => (s.theme, s.follow_desktop_colors) = (Mode::Light, false),
            Ok("dark") => (s.theme, s.follow_desktop_colors) = (Mode::Dark, false),
            _ => {}
        }
        let view = match std::env::var("RIVET_MANAGER_VIEW").as_deref() {
            Ok("settings") => View::Settings,
            Ok("doctor") => View::Doctor,
            Ok("cloud") => View::Cloud,
            _ => View::Apps,
        };
        let mut app = ManagerApp {
            s,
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
            error: None,
            jobs: HashMap::new(),
            notes: HashMap::new(),
            tasks: HashMap::new(),
            confirm_remove: None,
            view,
            // Checks: RIVET_MANAGER_SETTINGS names the Settings page shown.
            settings_page: std::env::var("RIVET_MANAGER_SETTINGS")
                .ok()
                .filter(|_| demo)
                .map(|n| SettingsPage::from_name(&n))
                .unwrap_or_default(),
            textures: HashMap::new(),
            raise,
            doctor: None,
            doctor_rx: None,
            cloud: if demo { cloud::CloudPage::sample() } else { cloud::CloudPage::new(&cc.egui_ctx) },
            // Checks: RIVET_MANAGER_INTRO names the step shown, from 1.
            intro: if demo { std::env::var("RIVET_MANAGER_INTRO").ok().and_then(|n| n.parse::<usize>().ok()).map(|n| n.saturating_sub(1)) } else { None },
        };
        if !demo && !app.s.intro_seen {
            app.intro = Some(0);
        }
        if demo {
            // Checks: the releases in data/, a few apps "installed", and one installing.
            let list =
                releases::parse(include_str!("../data/demo-releases.json")).unwrap_or_default();
            if std::env::var_os("RIVET_WELCOME_INSTALLED").is_none() {
                // SAFETY: set before any other thread reads the environment.
                unsafe {
                    std::env::set_var(
                        "RIVET_WELCOME_INSTALLED",
                        "files=0.6.0,notes=0.1.0,terminal=0.1.0,manager=0.1.0",
                    )
                };
            }
            // The Doctor page: Fedora, with everything there unless RIVET_DOCTOR_MISSING names
            // what's missing, and nothing on this computer looked at.
            for (k, v) in [("RIVET_DOCTOR_MISSING", ""), ("RIVET_DOCTOR_OS", "fedora")] {
                if std::env::var_os(k).is_none() {
                    // SAFETY: set before any other thread reads the environment.
                    unsafe { std::env::set_var(k, v) };
                }
            }
            app.rows = state::rows(&list, Channel::Stable);
            app.releases = list;
            app.loaded = true;
            app.checked = Some(SystemTime::now() - std::time::Duration::from_secs(180));
            if let Ok(id) = std::env::var("RIVET_MANAGER_JOB") {
                app.jobs.insert(
                    id,
                    Arc::new(std::sync::Mutex::new(Stage::Downloading {
                        got: 3_900_000,
                        total: 9_000_000,
                    })),
                );
            }
            return app;
        }
        if let Some((list, when)) = releases::load_cached() {
            app.checked = Some(when);
            app.releases = list;
        }
        app.refresh_rows();
        app.check();
        // The tray, when it's on (it quits at once if it's already running).
        if app.s.tray
            && let Some(exe) = local::this_exe()
        {
            let _ = std::process::Command::new(exe)
                .arg("--tray")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
                .map(|mut c| std::thread::spawn(move || c.wait()));
        }
        app
    }

    fn choice(&self) -> Choice {
        Choice {
            mode: self.s.theme,
            accent: self.s.accent,
            follow_desktop_colors: self.s.follow_desktop_colors,
            text_size: self.s.text_size,
        }
    }

    /// Look for releases (off this thread).
    fn check(&mut self) {
        if self.checking || self.shot.is_some() {
            return;
        }
        self.checking = true;
        let (tx, rx) = channel();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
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
        let (tx, rx) = channel();
        let (list, ctx, channel) = (self.releases.clone(), self.ctx.clone(), self.s.channel);
        std::thread::spawn(move || {
            let _ = tx.send(state::rows(&list, channel));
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
        let done: Vec<(String, Stage)> = self
            .jobs
            .iter()
            .filter_map(|(id, p)| {
                p.lock()
                    .ok()
                    .filter(|s| s.finished())
                    .map(|s| (id.clone(), s.clone()))
            })
            .collect();
        if !done.is_empty() && self.shot.is_none() {
            for (id, stage) in done {
                self.jobs.remove(&id);
                let title = self
                    .rows
                    .iter()
                    .find(|r| r.entry.id == id)
                    .map(|r| r.entry.title.clone())
                    .unwrap_or_default();
                match stage {
                    Stage::Done(v) => {
                        let restart =
                            if self.rows.iter().any(|r| r.entry.id == id && r.is_manager()) {
                                " (open it again to use the new version)"
                            } else {
                                ""
                            };
                        self.notes
                            .insert(id, (format!("{title} {v} is installed{restart}"), false));
                    }
                    Stage::Unlisted(_, e) => {
                        self.notes.insert(id, (format!("{e}."), true));
                    }
                    Stage::Failed(e) => {
                        self.notes
                            .insert(id, (format!("Couldn't install {title}: {e}"), true));
                    }
                    _ => {}
                }
            }
            self.refresh_rows();
        }
        let finished: Vec<(String, (String, bool))> = self
            .tasks
            .iter()
            .filter_map(|(id, rx)| rx.try_recv().ok().map(|n| (id.clone(), n)))
            .collect();
        if !finished.is_empty() {
            for (id, note) in finished {
                self.tasks.remove(&id);
                self.notes.insert(id, note);
            }
            self.refresh_rows();
        }
        if !self.jobs.is_empty() || !self.tasks.is_empty() {
            self.ctx
                .request_repaint_after(std::time::Duration::from_millis(150));
        }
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
        let Some((rel, _)) = row
            .update()
            .or_else(|| row.installable())
            .or_else(|| row.install_copy())
        else {
            return;
        };
        if self.shot.is_some() || self.jobs.contains_key(&row.entry.id) {
            return;
        }
        let ctx = self.ctx.clone();
        let id = row.entry.id.clone();
        let p = install::start(&row.entry, rel, move || ctx.request_repaint());
        self.notes.remove(&id);
        self.jobs.insert(id, p);
    }

    fn update_all(&mut self) {
        let ids: Vec<usize> = (0..self.rows.len())
            .filter(|i| self.rows[*i].update().is_some())
            .collect();
        for i in ids {
            self.start_install(i);
        }
    }

    fn act(&mut self, a: Act) {
        match a {
            Act::Install(i) => self.start_install(i),
            Act::Open(i) => {
                if let Some(r) = self.rows.get(i)
                    && let Some(inst) = &r.installed
                    && self.shot.is_none()
                    && let Err(e) = local::open(&r.entry, &inst.path)
                {
                    self.notes.insert(
                        r.entry.id.clone(),
                        (format!("Couldn't open {}: {e}", r.entry.title), true),
                    );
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
                        Ok(()) => (
                            format!("{title} is removed (its settings are still here)"),
                            false,
                        ),
                        Err(e) => (format!("Couldn't remove {title}: {e}"), true),
                    });
                } else if let Some(r) = self.rows.get(i).cloned()
                    && self.shot.is_none()
                {
                    match local::remove(&r.entry) {
                        Ok(()) => self.notes.insert(
                            r.entry.id.clone(),
                            (
                                format!(
                                    "{} is removed (its settings and your files are still here)",
                                    r.entry.title
                                ),
                                false,
                            ),
                        ),
                        Err(e) => self.notes.insert(
                            r.entry.id.clone(),
                            (format!("Couldn't remove {}: {e}", r.entry.title), true),
                        ),
                    };
                    self.refresh_rows();
                }
            }
            Act::RemoveBefore(i) => {
                if let Some(r) = self.rows.get(i).cloned()
                    && self.shot.is_none()
                {
                    let note = match local::remove_before(&r.entry) {
                        Ok(()) => ("Rivet Welcome is removed. Its settings are Rivet Manager's now.".to_string(), false),
                        Err(e) => (format!("Couldn't remove Rivet Welcome: {e}"), true),
                    };
                    self.notes.insert(r.entry.id.clone(), note);
                    self.refresh_rows();
                }
            }
            Act::AddToLogin(i) => {
                if let Some(r) = self.rows.get(i).cloned() {
                    let title = r.entry.title.clone();
                    self.task(r.entry.id.clone(), move || {
                        match install::list_on_login(&r.entry, &|_| {}) {
                            Ok(()) => (format!("{title} is on the login screen now"), false),
                            Err(e) => (format!("{e}."), true),
                        }
                    });
                }
            }
            Act::TakeOffLogin(i) => {
                if let Some(r) = self.rows.get(i).cloned() {
                    let title = r.entry.title.clone();
                    self.task(r.entry.id.clone(), move || {
                        match session::remove(session::Ask::Window) {
                            Ok(()) => (format!("{title} is off the login screen now"), false),
                            Err(e) => (
                                format!("The login screen still lists {title}: {}.", e.reason()),
                                true,
                            ),
                        }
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
                    (true, Some(v)) => rivet_install::pin::set(&r.entry.id, Some(&v)).map(|()| {
                        format!(
                            "{} stays at {} until you allow updates again",
                            r.entry.title,
                            v.label()
                        )
                    }),
                    (true, None) => Err("it doesn't say which version it is".into()),
                    (false, _) => rivet_install::pin::set(&r.entry.id, None)
                        .map(|()| format!("{} updates again", r.entry.title)),
                };
                let note = match note {
                    Ok(n) => (n, false),
                    Err(e) if keep => (
                        format!("Couldn't keep {} at this version: {e}", r.entry.title),
                        true,
                    ),
                    Err(e) => (
                        format!("Couldn't allow updates for {}: {e}", r.entry.title),
                        true,
                    ),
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

    fn app_texture(
        &mut self,
        ctx: &egui::Context,
        i: usize,
        px: f32,
    ) -> Option<egui::TextureHandle> {
        let row = self.rows.get(i)?;
        let key = row.entry.id.clone();
        if let Some(t) = self.textures.get(&key) {
            return Some(t.clone());
        }
        let size = (px * ctx.pixels_per_point()).round() as u32;
        let tex = match row.entry.icon {
            Some(svg) => icons::render_svg(svg.as_bytes(), size).map(|img| {
                ctx.load_texture(format!("app-{key}"), img, egui::TextureOptions::LINEAR)
            }),
            // An app found in the releases: its icon from the theme once it's installed.
            None => {
                let dist = row.entry.dist.clone();
                self.icons.texture(
                    ctx,
                    &[&dist, "application-x-executable", "applications-other"],
                    size,
                )
            }
        }?;
        self.textures.insert(key, tex.clone());
        Some(tex)
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let (check, close) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::COMMAND, Key::R),
                i.consume_key(Modifiers::COMMAND, Key::Q)
                    || i.consume_key(Modifiers::COMMAND, Key::W),
            )
        });
        if check {
            self.check();
        }
        if close {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    // ---------------------------------------------------------------- the top bar

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let n_updates = state::updates(&self.rows).len();
        let wide = ui.available_width() >= 760.0;
        ui.horizontal(|ui| {
            let px = 44.0;
            if let Some(tex) = self.textures.get("manager-logo").cloned().or_else(|| {
                let img = icons::render_svg(
                    ICON_SVG.as_bytes(),
                    (px * ui.ctx().pixels_per_point()) as u32,
                )?;
                let t = ui
                    .ctx()
                    .load_texture("manager-logo", img, egui::TextureOptions::LINEAR);
                self.textures.insert("manager-logo".into(), t.clone());
                Some(t)
            }) {
                ui.add(egui::Image::new(&tex).fit_to_exact_size(Vec2::splat(px)));
            }
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.add_space(2.0);
                ui.label(
                    RichText::new("Rivet Manager")
                        .font(fonts::ui_font(19.0))
                        .strong()
                        .color(v.strong_text_color()),
                );
                let line = if self.checking && self.checked.is_none() {
                    "Looking for the Rivet apps…".to_string()
                } else if let Some(e) = &self.error {
                    format!("Couldn't look for updates: {e}")
                } else {
                    let when = self
                        .checked
                        .map(|t| format!(" · checked {}", releases::ago(t)))
                        .unwrap_or_default();
                    match n_updates {
                        0 if self.rows.iter().any(|r| r.installed.is_some()) => {
                            format!("Everything is up to date{when}")
                        }
                        0 => format!("Pick the apps you'd like{when}"),
                        1 => format!("1 update is ready{when}"),
                        n => format!("{n} updates are ready{when}"),
                    }
                };
                let color = if self.error.is_some() {
                    status(ui.ctx()).danger
                } else {
                    v.weak_text_color()
                };
                ui.label(RichText::new(line).font(fonts::ui_font(12.5)).color(color))
                    .announce();
            });
            if wide {
                ui.add_space(18.0);
                self.switch(ui);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if self.view == View::Apps {
                    if n_updates > 0 && primary(ui, &format!("Update All ({n_updates})")) {
                        self.update_all();
                    }
                    let label = if self.checking {
                        "Checking…"
                    } else {
                        "Check for Updates"
                    };
                    if ui
                        .add_enabled(
                            !self.checking,
                            egui::Button::new(label).corner_radius(r_button()),
                        )
                        .on_hover_text("Ctrl+R")
                        .clicked()
                    {
                        self.check();
                    }
                    if self.checking {
                        ui.add(egui::Spinner::new().size(16.0));
                    }
                }
                if self.view == View::Doctor {
                    let busy = self.doctor_rx.is_some();
                    if ui
                        .add_enabled(
                            !busy && self.loaded,
                            egui::Button::new("Check Again").corner_radius(r_button()),
                        )
                        .clicked()
                    {
                        self.run_doctor();
                    }
                    if busy {
                        ui.add(egui::Spinner::new().size(16.0));
                    }
                }
            });
        });
        if !wide {
            ui.add_space(10.0);
            self.switch(ui);
        }
    }

    /// Apps | Doctor | Rivet Cloud | Settings.
    fn switch(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let retro = rivet_look::style::retro(ui.ctx());
        // Retro: square corners, an outline on the bar and the full ink on the view chosen.
        let (ink, chosen) = if retro {
            (
                Stroke::new(1.5, retro_line(&v)),
                Stroke::new(1.5, retro_strong(&v)),
            )
        } else {
            (Stroke::NONE, Stroke::NONE)
        };
        egui::Frame::NONE
            .fill(palette::mix(v.panel_fill, v.text_color(), 0.06))
            .corner_radius(if retro { r_button() } else { r_md() })
            .stroke(ink)
            .inner_margin(egui::Margin::same(3))
            .show(ui, |ui| {
                ui.scope_builder(rivet_look::a11y::area(Role::TabList, "View"), |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (view, label) in [
                            (View::Apps, "Apps"),
                            (View::Doctor, "Doctor"),
                            (View::Cloud, "Rivet Cloud"),
                            (View::Settings, "Settings"),
                        ] {
                            let on = self.view == view;
                            let text = RichText::new(label).color(if on {
                                v.selection.stroke.color
                            } else {
                                v.text_color()
                            });
                            let b = egui::Button::new(text)
                                .fill(if on {
                                    v.selection.bg_fill
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .stroke(if on { chosen } else { Stroke::NONE })
                                .corner_radius(r_button())
                                .min_size(Vec2::new(72.0, 26.0));
                            let resp = ui.add(b).role(Role::Tab, label).selected(on);
                            if resp.clicked() {
                                self.view = view;
                            }
                        }
                    })
                });
            });
    }

    // ---------------------------------------------------------------- the apps

    fn apps_view(&mut self, ui: &mut egui::Ui) {
        if !self.loaded {
            ui.add_space(40.0);
            ui.vertical_centered(|ui| {
                ui.add(egui::Spinner::new().size(22.0));
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Looking at what's installed…")
                        .color(ui.visuals().weak_text_color()),
                );
            });
            return;
        }
        let mut groups: [(&str, Vec<usize>); 5] = [
            ("Desktop", vec![]),
            ("Updates", vec![]),
            ("Installed", vec![]),
            ("Get more apps", vec![]),
            ("Coming soon", vec![]),
        ];
        for (i, r) in self.rows.iter().enumerate() {
            // Rivet Shell and the compositor it runs on are a pair, kept together above the
            // apps whatever their state.
            let g = if matches!(r.entry.kind, Kind::Shell | Kind::Compositor) {
                0
            } else if r.update().is_some()
                || (self.jobs.contains_key(&r.entry.id) && r.installed.is_some())
            {
                1
            } else if r.installed.is_some() {
                2
            } else if r.latest.is_some() {
                3
            } else {
                4
            };
            groups[g].1.push(i);
        }
        let mut acts = Vec::new();
        let retro = rivet_look::style::retro(ui.ctx());
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Retro's hard shadows fall right and down, so the cards leave room for them.
                let width = ui.available_width() - if retro { 5.0 } else { 0.0 };
                let mut shown = 0;
                let cols = if width >= 860.0 { 2 } else { 1 };
                let gap = 12.0;
                let card_w = ((width - gap * (cols as f32 - 1.0)) / cols as f32).floor();
                for (title, ids) in &groups {
                    if ids.is_empty() {
                        continue;
                    }
                    ui.add_space(6.0);
                    heading(ui, title, shown);
                    shown += 1;
                    ui.add_space(4.0);
                    for chunk in ids.chunks(cols) {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for &i in chunk {
                                if let Some(a) = self.card(ui, i, card_w) {
                                    acts.push(a);
                                }
                            }
                        });
                        ui.add_space(gap - ui.spacing().item_spacing.y);
                    }
                    ui.add_space(8.0);
                }
            });
        for a in acts {
            self.act(a);
        }
    }

    fn card(&mut self, ui: &mut egui::Ui, i: usize, width: f32) -> Option<Act> {
        let ctx = ui.ctx().clone();
        let tex = self.app_texture(&ctx, i, 48.0);
        let row = self.rows.get(i)?.clone();
        let v = ui.visuals().clone();
        let mut act = None;
        let fill = palette::mix(
            v.panel_fill,
            v.text_color(),
            if v.dark_mode { 0.05 } else { 0.035 },
        );
        card_frame(&v, fill, rivet_look::style::retro(&ctx))
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(width - 28.0);
                ui.vertical(|ui| self.card_body(ui, i, &row, tex.as_ref(), &mut act));
            });
        act
    }

    fn card_body(
        &mut self,
        ui: &mut egui::Ui,
        i: usize,
        row: &Row,
        tex: Option<&egui::TextureHandle>,
        act: &mut Option<Act>,
    ) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let st = status(&ctx);
        let accent = self.look.accent(&self.choice());
        let job = self
            .jobs
            .get(&row.entry.id)
            .and_then(|p| p.lock().ok().map(|s| s.clone()));
        let note = self.notes.get(&row.entry.id).cloned();
        let confirming = self.confirm_remove.as_deref() == Some(row.entry.id.as_str());
        let busy = self.tasks.contains_key(&row.entry.id);
        let soon = row.installed.is_none() && row.latest.is_none();
        {
            ui.horizontal_top(|ui| {
                let icon = 48.0;
                let (r, icon_resp) = ui.allocate_exact_size(Vec2::splat(icon), Sense::hover());
                icon_resp.role(Role::Image, format!("{} icon", row.entry.title));
                if let Some(t) = tex {
                    let tint = if soon {
                        Color32::from_white_alpha(150)
                    } else {
                        Color32::WHITE
                    };
                    ui.painter().image(
                        t.id(),
                        r,
                        Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        tint,
                    );
                }
                ui.add_space(4.0);
                let buttons_w = if soon { 0.0 } else { 196.0 };
                let text_w = (ui.available_width() - buttons_w).max(120.0);
                ui.vertical(|ui| {
                    ui.set_width(text_w);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&row.entry.title)
                                .font(fonts::ui_font(15.0))
                                .strong()
                                .color(v.strong_text_color()),
                        );
                        let (pill, color) = match &row.latest {
                            Some((_, v)) if v.edge().is_some() => ("Edge", st.danger),
                            Some((r, _)) if r.prerelease => ("Alpha", st.warning),
                            Some(_) => ("Stable", st.success),
                            None => ("Not released yet", v.weak_text_color()),
                        };
                        if row.entry.kind == Kind::Command {
                            tag(ui, "Terminal", st.info);
                        }
                        tag(ui, pill, color);
                        if row.pinned.is_some() {
                            tag(ui, "Kept", v.weak_text_color());
                        }
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(&row.entry.blurb)
                                .font(fonts::ui_font(12.5))
                                .color(v.text_color()),
                        )
                        .wrap(),
                    );
                    ui.add_space(2.0);
                    let weak = |t: String| {
                        RichText::new(t)
                            .font(fonts::ui_font(12.0))
                            .color(v.weak_text_color())
                    };
                    match (&row.installed, &row.latest) {
                        (Some(inst), latest) => {
                            let have = inst
                                .version
                                .as_ref()
                                .map(|v| v.label())
                                .unwrap_or_else(|| "Installed".into());
                            if inst.running != Running::No {
                                let from = match inst.running {
                                    Running::AppImage => "an AppImage".to_string(),
                                    _ => inst
                                        .path
                                        .parent()
                                        .map(|d| d.display().to_string())
                                        .unwrap_or_default(),
                                };
                                let out = match latest {
                                    Some((_, l))
                                        if inst.version.as_ref().is_some_and(|v| v < l) =>
                                    {
                                        format!(" · {} is out", l.label())
                                    }
                                    _ => String::new(),
                                };
                                ui.label(weak(format!("{have} · running from {from}{out}")));
                            } else if !inst.ours {
                                let line = match inst.source() {
                                    local::Source::Elsewhere => {
                                        format!("{have} · {}, left as it is", inst.origin())
                                    }
                                    _ => format!("{have} · {}, updated there", inst.origin()),
                                };
                                ui.label(weak(line));
                            } else if row.pinned.is_some() {
                                let line = match row.available() {
                                    Some((_, new)) => format!(
                                        "{have} · kept at this version · {} is out",
                                        new.label()
                                    ),
                                    None => format!("{have} · kept at this version"),
                                };
                                ui.label(weak(line));
                            } else if let Some((_, new)) = row.update() {
                                let line = if row.leaves_edge() {
                                    format!("{have} installed · {new} replaces it")
                                } else {
                                    format!("{have} installed · {} is out", new.label())
                                };
                                ui.label(
                                    RichText::new(line).font(fonts::ui_font(12.0)).color(accent),
                                );
                            } else if let Some((_, l)) = latest
                                && inst.version.as_ref().is_some_and(|v| v > l)
                            {
                                ui.label(weak(format!(
                                    "{have} · newer than the latest release ({})",
                                    l.label()
                                )));
                            } else {
                                ui.label(weak(format!("{have} · up to date")));
                            }
                        }
                        (None, Some((r, ver))) => {
                            let size = crate::catalog::archive(&row.entry, r)
                                .map(|(a, _)| install::size(a.size))
                                .unwrap_or_default();
                            let line = if ver.edge().is_some() {
                                format!("{} · {size}", ver.label())
                            } else {
                                format!("{ver} · released {} · {size}", releases::day(&r.published))
                            };
                            ui.label(weak(line));
                        }
                        (None, None) => {
                            ui.label(weak("Build it from source for now (see the README)".into()));
                        }
                    }
                    if row.entry.kind == Kind::Shell && row.installed.is_some() {
                        ui.label(weak(
                            "Start it from your compositor; Open shows its settings".into(),
                        ));
                    }
                    if row.entry.kind == Kind::Command && row.installed.is_some() {
                        ui.label(weak(format!("Run {} in a terminal", row.entry.bin)));
                    }
                    if row.installed.is_some() && row.session.is_some_and(|s| s.shown()) {
                        ui.label(weak(format!(
                            "Choose {} on the login screen to use it",
                            row.entry.title
                        )));
                    }
                });
                if soon {
                    return;
                }
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if job.is_some() || busy {
                        ui.add_enabled(false, egui::Button::new("Working…").corner_radius(r_button()));
                        return;
                    }
                    let ours = row.installed.as_ref().is_some_and(|i| i.ours);
                    // The "more" menu: release notes, removing.
                    if row.latest.is_some() || ours || row.is_manager() {
                        ui.menu_button(RichText::new("…").strong(), |ui| {
                            // An older Rivet Welcome still here beside Rivet Manager.
                            if row.is_manager()
                                && local::leftover_before(&row.entry).is_some()
                                && ui.button("Remove Rivet Welcome").clicked()
                            {
                                *act = Some(Act::RemoveBefore(i));
                                ui.close();
                            }
                            if row.latest.is_some() && ui.button("What's New").clicked() {
                                *act = Some(Act::Notes(i));
                                ui.close();
                            }
                            if row.install_copy().is_some()
                                && ui.button("Install on This Computer").clicked()
                            {
                                *act = Some(Act::Install(i));
                                ui.close();
                            }
                            let known = row.installed.as_ref().is_some_and(|i| i.version.is_some());
                            if ours && row.pinned.is_some() && ui.button("Allow Updates").clicked()
                            {
                                *act = Some(Act::LetUpdate(i));
                                ui.close();
                            } else if ours
                                && known
                                && row.pinned.is_none()
                                && ui.button("Keep This Version").clicked()
                            {
                                *act = Some(Act::Keep(i));
                                ui.close();
                            }
                            if ours && !row.is_manager() && ui.button("Remove…").clicked() {
                                *act = Some(Act::AskRemove(i));
                                ui.close();
                            }
                        });
                    }
                    if let Some((_, new)) = row.update() {
                        let verb = if row.leaves_edge() {
                            "Switch to"
                        } else {
                            "Update to"
                        };
                        if primary(ui, &format!("{verb} {}", new.short())) {
                            *act = Some(Act::Install(i));
                        }
                    } else if row.installed.is_none()
                        && row.latest.is_some()
                        && primary(ui, "Install")
                    {
                        *act = Some(Act::Install(i));
                    }
                    if row.installed.is_some()
                        && !row.is_manager()
                        && !matches!(row.entry.kind, Kind::Command | Kind::Compositor)
                    {
                        let label = if row.entry.kind == Kind::Shell {
                            "Settings"
                        } else {
                            "Open"
                        };
                        if ui
                            .add(egui::Button::new(label).corner_radius(r_button()))
                            .clicked()
                        {
                            *act = Some(Act::Open(i));
                        }
                    }
                });
            });
            if let Some(stage) = &job {
                ui.add_space(8.0);
                bar(
                    ui,
                    stage.fraction(),
                    accent,
                    &format!("{} progress", row.entry.title),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(stage.label())
                        .font(fonts::ui_font(12.0))
                        .color(v.weak_text_color()),
                );
            }
            // A compositor the login screen doesn't list yet, or still lists once it's gone.
            let login = match (&row.installed, row.session) {
                (Some(inst), Some(s)) if inst.ours && !s.shown() => Some((
                    format!(
                        "{} is installed, but it won't show at login yet.",
                        row.entry.title
                    ),
                    "Add to Login Screen",
                    Act::AddToLogin(i),
                )),
                (Some(inst), Some(session::Status::Bypassed)) if inst.ours => Some((
                    format!(
                        "The login screen starts another copy of {}, not this one.",
                        row.entry.title
                    ),
                    "Use the Installed One",
                    Act::AddToLogin(i),
                )),
                (None, Some(s)) if s.ours() => Some((
                    format!("The login screen still lists {}.", row.entry.title),
                    "Take Off Login Screen",
                    Act::TakeOffLogin(i),
                )),
                _ => None,
            };
            if let Some((text, button, a)) = login
                && job.is_none()
            {
                ui.add_space(8.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(text)
                            .font(fonts::ui_font(12.5))
                            .color(st.warning),
                    )
                    .wrap(),
                );
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let b = ui.add_enabled(
                            !busy,
                            egui::Button::new(if busy { "Working…" } else { button })
                                .corner_radius(r_button()),
                        );
                        if b.clicked() {
                            *act = Some(a);
                        }
                    });
                });
            }
            if confirming {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!(
                            "Remove {}? Its settings and your files stay.",
                            row.entry.title
                        ))
                        .font(fonts::ui_font(12.5)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let b = egui::Button::new(
                            RichText::new("Remove")
                                .color(rivet_look::theme::StatusColors::on(st.danger)),
                        )
                        .fill(st.danger)
                        .corner_radius(r_button());
                        if ui.add(b).clicked() {
                            *act = Some(Act::Remove(i));
                        }
                        if ui
                            .add(egui::Button::new("Cancel").corner_radius(r_button()))
                            .clicked()
                        {
                            *act = Some(Act::CancelRemove);
                        }
                    });
                });
            }
            if let Some((text, bad)) = &note {
                ui.add_space(6.0);
                let c = if *bad { st.danger } else { st.success };
                ui.add(
                    egui::Label::new(RichText::new(text).font(fonts::ui_font(12.0)).color(c))
                        .wrap(),
                )
                .announce();
            }
        }
    }

    // ---------------------------------------------------------------- settings

    // ---------------------------------------------------------------- the doctor

    /// Look at what the installed apps do without, off this thread (a screenshot run waits).
    fn run_doctor(&mut self) {
        let apps: Vec<_> = self
            .rows
            .iter()
            .filter_map(|r| Some((r.entry.clone(), r.installed.clone()?)))
            .collect();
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
                ui.add(egui::Spinner::new().size(22.0));
                ui.add_space(8.0);
                ui.label(RichText::new("Looking at what the apps use…").color(v.weak_text_color()));
            });
            return;
        };
        let mut todo: Option<Action> = None;
        let busy = |id: &str| self.jobs.contains_key(id) || self.tasks.contains_key(id);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let w = ui.available_width().min(680.0);
                let pad = ((ui.available_width() - w) / 2.0).max(0.0);
                ui.horizontal_top(|ui| {
                    ui.add_space(pad);
                    ui.vertical(|ui| {
                        ui.set_width(w);
                        doctor_summary(ui, &report);
                        for (n, g) in report
                            .groups
                            .iter()
                            .filter(|g| !g.items.is_empty())
                            .enumerate()
                        {
                            let mut items: Vec<&Item> = g.items.iter().collect();
                            items.sort_by_key(|i| std::cmp::Reverse(i.level));
                            section(ui, &g.title, n, |ui| {
                                for (k, item) in items.into_iter().enumerate() {
                                    if k > 0 {
                                        ui.add_space(if item.level == Level::Here {
                                            4.0
                                        } else {
                                            10.0
                                        });
                                    }
                                    let owner = match &item.fix {
                                        Fix::Action(
                                            Action::Reinstall(id)
                                            | Action::LoginScreen(id)
                                            | Action::LoginProgram(id),
                                        ) => id.as_str(),
                                        Fix::Action(Action::FilePicker(_)) => "files",
                                        _ => g.app.as_str(),
                                    };
                                    let note = matches!(item.fix, Fix::Action(_))
                                        .then(|| self.notes.get(owner))
                                        .flatten();
                                    if let Some(a) = doctor_item(
                                        ui,
                                        item,
                                        busy(owner),
                                        note,
                                    ) {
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
            Some(Action::Reinstall(id)) => {
                if let Some(r) = row(&id).map(|i| self.rows[i].clone())
                    && let Some((rel, _)) = r.latest.as_ref()
                    && self.shot.is_none()
                    && !self.jobs.contains_key(&id)
                {
                    let ctx = self.ctx.clone();
                    let p = install::start(&r.entry, rel, move || ctx.request_repaint());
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
                if ok { ("Other apps open and save files with Rivet Files again".into(), false) } else { ("Rivet Files couldn't set up the file picker. Try it in Rivet Files' Preferences, under System.".into(), true) }
            }),
            None => {}
        }
    }

    fn settings_view(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let before = self.s.clone();
        let ctx = ui.ctx().clone();
        let px = (16.0 * ctx.pixels_per_point()).round() as u32;
        let icons: Vec<Option<egui::TextureHandle>> = SettingsPage::ALL
            .iter()
            .map(|p| self.icons.texture(&ctx, p.icons(), px))
            .collect();
        let tabs: Vec<prefs::Tab> = SettingsPage::ALL
            .iter()
            .zip(&icons)
            .map(|(p, icon)| {
                prefs::Tab::new(p.label(), icon.as_ref())
                    .about(p.about())
                    .apart(*p == SettingsPage::About)
            })
            .collect();
        let page = self.settings_page;
        let current = SettingsPage::ALL.iter().position(|p| *p == page).unwrap_or(0);
        let id = egui::Id::unique("manager-settings");
        let corner = CornerRadius::same(r_lg());
        let picked = prefs::layout(ui, id, &tabs, current, true, corner, |ui| {
            let weak = |t: &str| RichText::new(t).font(fonts::ui_font(12.0)).color(v.weak_text_color());
            match page {
                SettingsPage::Updates => card(ui, |ui| {
                    ui.checkbox(&mut self.s.tray, "Keep Rivet Manager in the tray");
                    ui.indent("tray-note", |ui| {
                        ui.visuals_mut().indent_has_left_vline = false;
                        ui.label(weak("It starts when you sign in, looks for new versions, and shows a dot when there are some. Click it to open this window."))
                    });
                    ui.add_space(6.0);
                    ui.add_enabled(self.s.tray, egui::Checkbox::new(&mut self.s.notify, "Send a notification when updates are ready"));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Versions");
                        for (c, label) in [(Channel::Stable, "Stable"), (Channel::Pre, "Alpha"), (Channel::Edge, "Edge")] {
                            ui.selectable_value(&mut self.s.channel, c, label);
                        }
                    });
                    ui.indent("channel-note", |ui| {
                        ui.visuals_mut().indent_has_left_vline = false;
                        ui.label(weak(match self.s.channel {
                            Channel::Stable => "Apps with no stable version yet get their alpha versions.",
                            Channel::Pre => "Alpha versions of every app, as soon as they're out.",
                            Channel::Edge => "A build of each app's newest code, made every night. It is early and can break.",
                        }))
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.add_enabled_ui(self.s.tray, |ui| {
                            let check_label = ui.label("Look for updates");
                            let name = |h: u32| match h {
                                0 => "only when I sign in".to_string(),
                                24 => "every day".to_string(),
                                h => format!("every {h} hours"),
                            };
                            let combo = egui::ComboBox::from_id_salt("check-hours").selected_text(name(self.s.check_hours)).show_ui(ui, |ui| {
                                for h in [0, 3, 6, 12, 24] {
                                    ui.selectable_value(&mut self.s.check_hours, h, name(h));
                                }
                            });
                            combo.response.labelled_by(check_label.id);
                        });
                    });
                }),
                SettingsPage::Style => card(ui, |ui| {
                    rivet_look::style::choice(ui, &mut self.s.style);
                }),
                SettingsPage::Look => card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Light or dark");
                        for (m, label) in [(Mode::System, "Like the Desktop"), (Mode::Light, "Light"), (Mode::Dark, "Dark")] {
                            ui.selectable_value(&mut self.s.theme, m, label);
                        }
                    });
                    ui.checkbox(&mut self.s.follow_desktop_colors, "Use the desktop's colors");
                }),
                SettingsPage::Apps => card(ui, |ui| {
                    let home = rivet_xdg::places::home();
                    let bin = local::bin_home();
                    let shown = bin.strip_prefix(&home).map(|p| format!("~/{}", p.display())).unwrap_or_else(|_| bin.display().to_string());
                    ui.label(format!("Programs go in {shown}, and each app is added to your app launcher. Nothing needs your password."));
                    if !local::bin_home_on_path() && self.shot.is_none() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!("{shown} isn't on your PATH: the apps open from the launcher, but not by name in a terminal.")).font(fonts::ui_font(12.0)).color(status(ui.ctx()).warning));
                    }
                    ui.add_space(4.0);
                    ui.label(weak("Apps installed some other way (a distribution package, AUR, Flatpak) are shown but left to that."));
                }),
                SettingsPage::About => card(ui, |ui| {
                    ui.label(format!("Rivet Manager {}", env!("CARGO_PKG_VERSION")));
                    if ui.add(egui::Button::new("Show the Introduction").corner_radius(r_button())).clicked() {
                        self.intro = Some(0);
                    }
                    ui.label(weak(&format!("Releases come from github.com/{}, checked against their SHA-256 sums.", releases::repo())));
                    ui.add_space(6.0);
                    if ui.add(egui::Button::new("Open the Releases Page").corner_radius(r_button())).clicked() {
                        open_url(&format!("https://github.com/{}/releases", releases::repo()));
                    }
                }),
            }
        });
        if let Some(i) = picked {
            self.settings_page = SettingsPage::ALL[i];
        }
        if self.s != before {
            self.s.save();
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
                    let _ = std::process::Command::new(exe)
                        .arg("--tray")
                        .stdin(std::process::Stdio::null())
                        .spawn()
                        .map(|mut c| std::thread::spawn(move || c.wait()));
                }
            }
        }
    }
}

/// The Doctor page's top card: how many pieces are missing, and one command for all of them.
fn doctor_summary(ui: &mut egui::Ui, r: &Report) {
    let v = ui.visuals().clone();
    let (missing, problems) = (r.count(Level::Missing), r.count(Level::Problem));
    let plural = |n: usize, one: &str, many: &str| {
        if n == 1 {
            format!("1 {one}")
        } else {
            format!("{n} {many}")
        }
    };
    let headline = match (missing, problems) {
        (0, 0) => "Everything the installed apps use is here".to_string(),
        (m, 0) => format!("{} missing", plural(m, "piece", "pieces")),
        (0, p) => format!("{} to fix", plural(p, "thing", "things")),
        (m, p) => format!(
            "{} missing, {} to fix",
            plural(m, "piece", "pieces"),
            plural(p, "thing", "things")
        ),
    };
    let line = if missing > 0 {
        "The apps work without them. Installing one adds what it lists below."
    } else if problems > 0 {
        "Each one below says what to do."
    } else {
        "Installing more apps adds what they use to this page."
    };
    let retro = rivet_look::style::retro(ui.ctx());
    let fill = palette::mix(
        v.panel_fill,
        v.text_color(),
        if v.dark_mode { 0.05 } else { 0.035 },
    );
    ui.add_space(6.0);
    card_frame(&v, fill, retro).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
        ui.set_width(ui.available_width() - if retro { 5.0 } else { 0.0 });
        ui.label(RichText::new(headline).font(fonts::ui_font(16.0)).strong().color(v.strong_text_color())).announce();
        ui.label(RichText::new(line).font(fonts::ui_font(12.5)).color(v.weak_text_color()));
        if let Some(all) = r.install_all() {
            ui.add_space(8.0);
            ui.label(RichText::new("All of them in one command").font(fonts::ui_font(12.5)));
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
                    ui.label(RichText::new("Rivet doesn't know this system's package manager, so each piece is named for you to install.").font(fonts::ui_font(12.0)).color(v.weak_text_color()));
                }
            }
        }
    });
    ui.add_space(10.0);
}

/// One piece: a dot for how it is, what it is and what it adds, and what to do when it's missing.
/// Returns the action asked for.
fn doctor_item(
    ui: &mut egui::Ui,
    item: &Item,
    busy: bool,
    note: Option<&(String, bool)>,
) -> Option<Action> {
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
        ui.painter()
            .circle_filled(egui::pos2(r.center().x, r.top() + 9.0), 4.0, dot);
        if rivet_look::style::retro(ui.ctx()) {
            ui.painter().circle_stroke(
                egui::pos2(r.center().x, r.top() + 9.0),
                4.0,
                Stroke::new(1.2, retro_line(&v)),
            );
        }
        ui.add_space(4.0);
        ui.vertical(|ui| {
            if item.level == Level::Here {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&item.what).font(fonts::ui_font(13.0)));
                    ui.label(
                        RichText::new(&item.about)
                            .font(fonts::ui_font(12.5))
                            .color(v.weak_text_color()),
                    );
                });
                return;
            }
            ui.label(
                RichText::new(&item.what)
                    .font(fonts::ui_font(13.5))
                    .strong()
                    .color(v.strong_text_color()),
            );
            ui.label(RichText::new(&item.about).font(fonts::ui_font(12.5)));
            ui.add_space(4.0);
            match &item.fix {
                Fix::None => {}
                Fix::Command { command, .. } => command_line(ui, command),
                Fix::Say(s) => {
                    ui.label(
                        RichText::new(s)
                            .font(fonts::ui_font(12.5))
                            .color(v.weak_text_color()),
                    );
                }
                Fix::Action(a) => {
                    let label = match a {
                        Action::Reinstall(_) => "Install Again",
                        Action::LoginScreen(_) => "Add to Login Screen",
                        Action::LoginProgram(_) => "Use the Installed One",
                        Action::FilePicker(_) => "Set Up Again",
                    };
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(!busy, egui::Button::new(label).corner_radius(r_button()))
                            .clicked()
                        {
                            asked = Some(a.clone());
                        }
                        if busy {
                            ui.add(egui::Spinner::new().size(14.0));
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
        egui::Frame::NONE
            .fill(palette::mix(
                v.panel_fill,
                v.text_color(),
                if v.dark_mode { 0.10 } else { 0.07 },
            ))
            .corner_radius(r_button())
            .stroke(if retro {
                Stroke::new(1.2, retro_frame(&v))
            } else {
                Stroke::NONE
            })
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.set_max_width((ui.available_width() - button_w - 24.0).max(120.0));
                ui.add(
                    egui::Label::new(
                        RichText::new(command)
                            .font(egui::FontId::monospace(12.5))
                            .color(v.strong_text_color()),
                    )
                    .wrap(),
                );
            });
        let b = egui::Button::new(rivet_look::clip::copy_label(ui.ctx(), command))
            .corner_radius(r_button())
            .min_size(Vec2::new(button_w, 26.0));
        if ui
            .add(b)
            .on_hover_text("Paste it into a terminal: it asks for your password there")
            .clicked()
        {
            rivet_look::clip::copy(ui.ctx(), command);
        }
    });
}

/// A filled accent button (the main thing to do).
fn primary(ui: &mut egui::Ui, text: &str) -> bool {
    let v = ui.visuals().clone();
    ui.add(
        egui::Button::new(RichText::new(text).color(v.selection.stroke.color))
            .fill(v.selection.bg_fill)
            .corner_radius(r_button()),
    )
    .clicked()
}

/// A small coloured label ("Alpha", "Stable").
fn tag(ui: &mut egui::Ui, text: &str, color: Color32) {
    let v = ui.visuals();
    let bg = palette::mix(v.panel_fill, color, if v.dark_mode { 0.28 } else { 0.18 });
    let fg = palette::mix(
        color,
        v.strong_text_color(),
        if v.dark_mode { 0.35 } else { 0.25 },
    );
    // Retro: outlined, like a sticker.
    let line = if rivet_look::style::retro(ui.ctx()) {
        Stroke::new(1.5, retro_frame(v))
    } else {
        Stroke::NONE
    };
    egui::Frame::NONE
        .fill(bg)
        .corner_radius(r_button())
        .stroke(line)
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(text).font(fonts::ui_font(11.0)).color(fg));
        });
}

/// A thin progress bar.
fn bar(ui: &mut egui::Ui, f: f32, accent: Color32, name: &str) {
    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 6.0), Sense::hover());
    let resp = resp.role(Role::ProgressIndicator, name);
    ui.ctx().accesskit_node_builder(resp.id, |n| {
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(100.0);
        n.set_numeric_value((f.clamp(0.0, 1.0) * 100.0).round() as f64);
    });
    let v = ui.visuals();
    ui.painter()
        .rect_filled(r, 3.0, palette::mix(v.panel_fill, v.text_color(), 0.12));
    let mut done = r;
    done.set_width((r.width() * f.clamp(0.0, 1.0)).max(6.0));
    ui.painter().rect_filled(done, 3.0, accent);
    // Retro: the bar is outlined.
    if rivet_look::style::retro(ui.ctx()) {
        let line = Stroke::new(1.5, retro_frame(v));
        ui.painter()
            .rect_stroke(r, 3.0, line, egui::StrokeKind::Outside);
    }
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
    let fill = palette::mix(
        v.panel_fill,
        v.text_color(),
        if v.dark_mode { 0.05 } else { 0.035 },
    );
    // Retro's hard shadows fall right and down, so the cards leave room for them.
    let retro = rivet_look::style::retro(ui.ctx());
    let room = if retro { 5.0 } else { 0.0 };
    card_frame(&v, fill, retro)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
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
    ui.label(
        RichText::new(title)
            .font(fonts::ui_font(13.0))
            .strong()
            .color(weak),
    );
}

/// A card: in Retro, a sticker with an outline and a hard shadow.
fn card_frame(v: &egui::Visuals, fill: Color32, retro: bool) -> egui::Frame {
    let frame = egui::Frame::NONE.fill(fill).corner_radius(r_md());
    if !retro {
        return frame;
    }
    frame
        .corner_radius(r_button())
        .stroke(Stroke::new(1.5, retro_frame(v)))
        .shadow(egui::Shadow {
            offset: [4, 4],
            blur: 0,
            spread: 0,
            color: retro_ink(v),
        })
}

fn open_url(url: &str) {
    let _ = std::process::Command::new("xdg-open")
        .arg(url)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|mut c| std::thread::spawn(move || c.wait()));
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
        self.look.set_style(self.s.style);
        self.look.frame(&ctx, &c, self.shot.is_none());
        if self.raise.swap(false, Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        self.poll();
        if self.view == View::Doctor
            && self.loaded
            && self.doctor.is_none()
            && self.doctor_rx.is_none()
        {
            self.run_doctor();
        }
        self.shortcuts(&ctx);
        if self.checked.is_some() && self.shot.is_none() {
            // "checked 3 minutes ago" keeps up.
            ctx.request_repaint_after(std::time::Duration::from_secs(30));
        }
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
        let top = egui::Frame::new()
            .fill(v.panel_fill)
            .inner_margin(egui::Margin {
                left: 18,
                right: 18,
                top: 14,
                bottom: 10,
            });
        egui::Panel::top("manager-top")
            .show_separator_line(false)
            .frame(top)
            .show(ui, |ui| self.top_bar(ui));
        let main = egui::Frame::new()
            .fill(v.panel_fill)
            .inner_margin(egui::Margin {
                left: 18,
                right: 18,
                top: 4,
                bottom: 12,
            });
        egui::CentralPanel::default()
            .frame(main)
            .show(ui, |ui| match self.view {
                View::Apps => self.apps_view(ui),
                View::Doctor => self.doctor_view(ui),
                View::Cloud => self.cloud.show(ui),
                View::Settings => self.settings_view(ui),
            });
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}
