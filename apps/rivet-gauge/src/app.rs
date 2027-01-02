//! Rivet Gauge's window: the toolbar (the sidebar button, the page's title, the page's own
//! buttons, the menu button), the sidebar of pages (Processes, Resources, File Systems, Startup
//! Apps), and the page set into the chrome as in Rivet Files and Calendar. The readings come from
//! rivet_meter::Watch, on a thread of its own, at the rate Preferences sets; it reads the
//! processes only while their page shows, and graphics cards and temperatures only while
//! Resources does.
//!
//! Screenshot runs (--screenshot FILE.png) draw sample::reading() and never save. Their scene is
//! set with RIVET_GAUGE_THEME (light or dark), RIVET_GAUGE_STYLE (modern, retro, glass or
//! beige), RIVET_GAUGE_PREFS (a Preferences page: general, appearance, keyboard, about),
//! RIVET_GAUGE_SECTION (processes, resources, filesystems or startup), RIVET_GAUGE_TREE=1 (the
//! processes as a tree), RIVET_GAUGE_PICK (a process's pid to choose), RIVET_GAUGE_ASK (end,
//! force or tree: the question about the chosen process), RIVET_GAUGE_PROPS=1 (the chosen
//! process's properties) and RIVET_GAUGE_CLICK=X,Y.

use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use rivet_i18n::t;
use rivet_look::fonts::ui_font;
use rivet_look::icons::IconTheme;
use rivet_look::keys::{Action, Scope};
use rivet_look::live::LiveLook;
use rivet_look::sidebar;
use rivet_look::toolbar::{self, BUTTON, SPACING};
use rivet_menu::{AppMenu, Menus};
use rivet_meter::{History, Reading, Signal, Want, Watch};

use crate::keys;
use crate::prefs::{Page, Prefs};
use crate::settings::Settings;

/// How many readings the graphs keep.
pub const KEPT: usize = 60;

/// The niceness each priority sets, from the menu's top row down.
pub const PRIORITIES: [(i32, &str); 5] = [(-10, "priority-very-high"), (-5, "priority-high"), (0, "priority-normal"), (5, "priority-low"), (10, "priority-very-low")];

/// The pages in the sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Processes,
    Resources,
    FileSystems,
    Startup,
}

impl Section {
    pub const ALL: [Section; 4] = [Section::Processes, Section::Resources, Section::FileSystems, Section::Startup];

    pub fn label(self) -> &'static str {
        match self {
            Section::Processes => t!("section-processes"),
            Section::Resources => t!("section-resources"),
            Section::FileSystems => t!("section-file-systems"),
            Section::Startup => t!("section-startup"),
        }
    }

    /// Its name in RIVET_GAUGE_SECTION.
    fn name(self) -> &'static str {
        match self {
            Section::Processes => "processes",
            Section::Resources => "resources",
            Section::FileSystems => "filesystems",
            Section::Startup => "startup",
        }
    }

    fn icons(self) -> &'static [&'static str] {
        match self {
            Section::Processes => &["view-list-symbolic", "format-justify-left-symbolic"],
            Section::Resources => &["utilities-system-monitor-symbolic", "org.gnome.SystemMonitor-symbolic", "view-grid-symbolic"],
            Section::FileSystems => &["drive-harddisk-symbolic", "drive-multidisk-symbolic"],
            Section::Startup => &["system-run-symbolic", "media-playback-start-symbolic"],
        }
    }

    fn from_name(n: &str) -> Option<Section> {
        Section::ALL.into_iter().find(|s| s.name().eq_ignore_ascii_case(n))
    }
}

/// The graphs' last [KEPT] readings.
pub struct Graphs {
    pub cpu: History,
    /// Memory and swap in use, in percent.
    pub memory: History,
    pub swap: History,
    pub disk_in: History,
    pub disk_out: History,
    pub net_in: History,
    pub net_out: History,
    /// The first graphics card's share busy.
    pub gpu: History,
}

impl Graphs {
    pub fn new() -> Graphs {
        let h = || History::new(KEPT);
        Graphs { cpu: h(), memory: h(), swap: h(), disk_in: h(), disk_out: h(), net_in: h(), net_out: h(), gpu: h() }
    }

    fn push(&mut self, r: &Reading) {
        let share = |used: u64, total: u64| if total > 0 { 100.0 * used as f32 / total as f32 } else { 0.0 };
        self.cpu.push(r.cpu);
        let m = r.memory.unwrap_or_default();
        self.memory.push(share(m.used(), m.total));
        self.swap.push(share(m.swap_total.saturating_sub(m.swap_free), m.swap_total));
        self.disk_in.push(r.disk.inward as f32);
        self.disk_out.push(r.disk.outward as f32);
        self.net_in.push(r.net.inward as f32);
        self.net_out.push(r.net.outward as f32);
        if let Some(b) = r.gpus.first().and_then(|g| g.busy) {
            self.gpu.push(b);
        }
    }
}

/// The columns of the process list, and what it's sorted by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Col {
    Name,
    Cpu,
    Memory,
    Disk,
    Pid,
    User,
}

/// What a question asks: ending, force quitting or ending a whole tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    One(Signal),
    Tree,
}

/// A question waiting for an answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub pid: u32,
    pub name: String,
    pub ending: Ending,
}

/// What an action does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cmd {
    Quit,
    Find,
    Preferences,
    Show(Section),
    Tree,
    Everyone,
    Refresh,
    Sidebar,
    End(Ending),
    Send(Signal),
    Nice(i32),
    Properties,
    QuickActions,
    KeyboardShortcuts,
    About,
}

/// Each action and the command it runs.
const BINDINGS: &[(Action, Cmd)] = &[
    (keys::QUIT, Cmd::Quit),
    (keys::FIND, Cmd::Find),
    (keys::PREFERENCES, Cmd::Preferences),
    (keys::PROCESSES, Cmd::Show(Section::Processes)),
    (keys::RESOURCES, Cmd::Show(Section::Resources)),
    (keys::FILE_SYSTEMS, Cmd::Show(Section::FileSystems)),
    (keys::STARTUP, Cmd::Show(Section::Startup)),
    (keys::TREE, Cmd::Tree),
    (keys::EVERYONE, Cmd::Everyone),
    (keys::REFRESH, Cmd::Refresh),
    (keys::SIDEBAR, Cmd::Sidebar),
    (keys::END, Cmd::End(Ending::One(Signal::End))),
    (keys::FORCE_QUIT, Cmd::End(Ending::One(Signal::Kill))),
    (keys::END_TREE, Cmd::End(Ending::Tree)),
    (keys::PAUSE, Cmd::Send(Signal::Stop)),
    (keys::CONTINUE, Cmd::Send(Signal::Continue)),
    (keys::PROPERTIES, Cmd::Properties),
    (keys::QUICK_ACTIONS, Cmd::QuickActions),
    (keys::KEYBOARD_SHORTCUTS, Cmd::KeyboardShortcuts),
    (keys::ABOUT, Cmd::About),
];

fn cmd_of(id: &str) -> Option<Cmd> {
    BINDINGS.iter().find(|(a, _)| a.id == id).map(|(_, c)| *c)
}

pub struct App {
    pub look: LiveLook,
    pub icons: IconTheme,
    pub s: Settings,
    pub prefs: Prefs,
    shot: Option<rivet_kit::Shot>,
    appmenu: AppMenu,
    quick: Option<rivet_look::quick::QuickPanel>,
    watch: Option<Watch>,
    pub reading: Arc<Reading>,
    pub graphs: Graphs,
    pub section: Section,
    pub sort: rivet_look::list::Sort<Col>,
    pub query: String,
    pub find_focus: bool,
    /// The chosen process's pid.
    pub picked: Option<u32>,
    pub ask: Option<Ask>,
    /// The process whose properties are open, with its open files read once.
    pub props: Option<crate::props::Props>,
    pub lines: rivet_look::status::Lines,
    /// This user's id, for "my processes".
    pub me: u32,
    pub startup: crate::startup::Startup,
    /// The processor's name, read once.
    pub cpu_model: String,
}

impl App {
    pub fn new(cc: &eframe::CreationContext, shot: Option<rivet_kit::Shot>) -> App {
        let live = shot.is_none();
        let mut s = if live { Settings::load() } else { Settings::default() };
        let env = |k: &str| if live { None } else { std::env::var(format!("RIVET_GAUGE_{k}")).ok() };
        if let Some(t) = env("THEME") {
            s.look.for_shot(&t);
        }
        if let Some(style) = env("STYLE").and_then(|v| rivet_look::style::Style::parse(&v)) {
            s.look.style = Some(style);
        }
        if env("TREE").is_some() {
            s.tree = true;
        }
        let watch = live.then(|| {
            let ctx = cc.egui_ctx.clone();
            Watch::start(Duration::from_secs(s.every as u64), Want { tasks: true, ..Want::default() }, move || ctx.request_repaint())
        });
        let (reading, graphs) = if live { (Arc::new(Reading::default()), Graphs::new()) } else { (Arc::new(crate::sample::reading()), crate::sample::graphs()) };
        // SAFETY: getuid only reads.
        let me = if live { unsafe { libc::getuid() } } else { 1000 };
        let startup = if live { crate::startup::Startup::load() } else { crate::sample::startup() };
        let mut app = App {
            look: LiveLook::new(),
            icons: IconTheme::new("hicolor"),
            s,
            prefs: Prefs::new(),
            appmenu: if live { AppMenu::start() } else { AppMenu::inert() },
            quick: None,
            shot,
            watch,
            reading,
            graphs,
            section: Section::Processes,
            sort: rivet_look::list::Sort { key: Col::Cpu, descending: true },
            query: String::new(),
            find_focus: false,
            picked: None,
            ask: None,
            props: None,
            lines: rivet_look::status::Lines::new(),
            me,
            startup,
            cpu_model: if live { rivet_xdg::system::cpu_model().unwrap_or_default() } else { "AMD Ryzen 7 7840U".into() },
        };
        if let Some(p) = env("PREFS") {
            app.open_prefs(Page::from_name(&p));
        }
        if let Some(sec) = env("SECTION").and_then(|v| Section::from_name(&v)) {
            app.section = sec;
        }
        app.picked = env("PICK").and_then(|p| p.parse().ok());
        if let Some(ending) = env("ASK").and_then(|a| match a.as_str() {
            "end" => Some(Ending::One(Signal::End)),
            "force" => Some(Ending::One(Signal::Kill)),
            "tree" => Some(Ending::Tree),
            _ => None,
        }) {
            app.section = Section::Processes;
            app.ask = app.question(ending);
        }
        if env("PROPS").is_some() {
            app.open_props();
        }
        app
    }

    pub fn live(&self) -> bool {
        self.shot.is_none()
    }

    /// What the readings take in for the page showing, and the latest one, into the graphs.
    fn take_reading(&mut self) {
        let Some(w) = &self.watch else { return };
        w.set_every(Duration::from_secs(self.s.every as u64));
        let resources = self.section == Section::Resources;
        w.set_want(Want { tasks: self.section == Section::Processes || self.props.is_some(), disks: self.section == Section::FileSystems, sensors: resources, gpus: resources });
        if let Some(r) = w.latest()
            && !Arc::ptr_eq(&r, &self.reading)
        {
            self.graphs.push(&r);
            // A page that doesn't read the processes keeps the last list, for the sidebar.
            let r = if r.tasks.is_empty() && !self.reading.tasks.is_empty() {
                let mut kept = (*r).clone();
                kept.tasks = self.reading.tasks.clone();
                Arc::new(kept)
            } else {
                r
            };
            let r = if r.disks.is_empty() && !self.reading.disks.is_empty() {
                let mut kept = (*r).clone();
                kept.disks = self.reading.disks.clone();
                Arc::new(kept)
            } else {
                r
            };
            self.reading = r;
        }
    }

    fn toggle_sidebar(&mut self) {
        self.s.show_sidebar = !self.s.show_sidebar;
        self.s.save();
    }

    /// The chosen process, while it's still running.
    pub fn picked_task(&self) -> Option<&rivet_meter::Task> {
        let pid = self.picked?;
        self.reading.tasks.iter().find(|t| t.pid == pid)
    }

    fn question(&self, ending: Ending) -> Option<Ask> {
        let t = self.picked_task()?;
        Some(Ask { pid: t.pid, name: t.name.clone(), ending })
    }

    /// End the chosen process, asking first unless that's off.
    fn end_picked(&mut self, ctx: &egui::Context, ending: Ending) {
        let Some(ask) = self.question(ending) else { return };
        if self.s.ask_first {
            self.ask = Some(ask);
        } else {
            self.end(ctx, &ask);
        }
    }

    /// Why a signal didn't reach a process, in a person's words.
    fn why(e: &std::io::Error) -> String {
        match e.raw_os_error() {
            Some(libc::EPERM) | Some(libc::EACCES) => t!("why-another-user").into(),
            Some(libc::ESRCH) => t!("why-gone").into(),
            _ => e.to_string(),
        }
    }

    pub fn end(&mut self, ctx: &egui::Context, ask: &Ask) {
        if !self.live() {
            return;
        }
        let name = ask.name.as_str();
        let done = match ask.ending {
            Ending::One(signal) => rivet_meter::send(ask.pid, signal).map(|_| if signal == Signal::Kill { t!("done-force-quit", name = name) } else { t!("done-asked-to-end", name = name) }),
            Ending::Tree => rivet_meter::kill_tree(ask.pid, Signal::End).map(|n| t!("done-ended-tree", name = name, count = n)),
        };
        self.report(ctx, done, name);
    }

    fn report(&mut self, ctx: &egui::Context, done: std::io::Result<String>, name: &str) {
        match done {
            Ok(line) => self.lines.say(ctx, rivet_look::status::Line::done(line)),
            Err(e) => self.lines.say(ctx, rivet_look::status::Line::problem(t!("problem-couldnt-reach", name = name), App::why(&e), "")),
        }
        if let Some(w) = &self.watch {
            w.refresh();
        }
    }

    fn send_picked(&mut self, ctx: &egui::Context, signal: Signal) {
        let Some(t) = self.picked_task().cloned() else { return };
        if !self.live() {
            return;
        }
        let name = t.name.as_str();
        let done = rivet_meter::send(t.pid, signal).map(|_| if signal == Signal::Stop { t!("done-paused", name = name) } else { t!("done-continued", name = name) });
        self.report(ctx, done, name);
    }

    fn nice_picked(&mut self, ctx: &egui::Context, nice: i32) {
        let Some(t) = self.picked_task().cloned() else { return };
        if !self.live() {
            return;
        }
        let done = rivet_meter::renice(t.pid, nice).map(|_| t!("done-priority", name = t.name.as_str()).to_string());
        let done = done.map_err(|e| if e.raw_os_error() == Some(libc::EACCES) { std::io::Error::from_raw_os_error(libc::EACCES) } else { e });
        match done {
            Err(e) if e.raw_os_error() == Some(libc::EACCES) && t.uid == self.me => self.lines.say(ctx, rivet_look::status::Line::problem(t!("problem-couldnt-raise", name = t.name.as_str()), t!("why-raise"), "")),
            other => self.report(ctx, other, &t.name),
        }
    }

    fn open_props(&mut self) {
        if let Some(t) = self.picked_task().cloned() {
            self.props = Some(crate::props::Props::new(t, self.live()));
        }
    }

    fn run(&mut self, ctx: &egui::Context, cmd: Cmd) {
        match cmd {
            Cmd::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Cmd::Find => {
                self.section = Section::Processes;
                self.find_focus = true;
            }
            Cmd::Preferences => self.open_prefs(Page::General),
            Cmd::Show(s) => self.section = s,
            Cmd::Tree => {
                self.s.tree = !self.s.tree;
                self.s.save();
            }
            Cmd::Everyone => {
                self.s.everyone = !self.s.everyone;
                self.s.save();
            }
            Cmd::Refresh => {
                if let Some(w) = &self.watch {
                    w.refresh();
                }
                if self.live() {
                    self.startup = crate::startup::Startup::load();
                }
            }
            Cmd::Sidebar => self.toggle_sidebar(),
            Cmd::End(e) => self.end_picked(ctx, e),
            Cmd::Send(signal) => self.send_picked(ctx, signal),
            Cmd::Nice(n) => self.nice_picked(ctx, n),
            Cmd::Properties => self.open_props(),
            Cmd::QuickActions => self.quick = Some(rivet_look::quick::QuickPanel::new()),
            Cmd::KeyboardShortcuts => self.open_prefs(Page::Keyboard),
            Cmd::About => self.open_prefs(Page::About),
        }
    }

    /// The process rows, for the Process menu and the right-click menu.
    fn process_rows(&self, m: &mut Menus, ran: &mut Option<Cmd>) {
        let k = &self.s.keys;
        let picked = self.picked_task().map(|t| (t.state, t.nice));
        let on = picked.is_some();
        let stopped = picked.is_some_and(|p| p.0 == rivet_meter::State::Stopped);
        for (a, c) in [(&keys::END, Cmd::End(Ending::One(Signal::End))), (&keys::FORCE_QUIT, Cmd::End(Ending::One(Signal::Kill))), (&keys::END_TREE, Cmd::End(Ending::Tree))] {
            if m.action(k, a, on) {
                *ran = Some(c);
            }
        }
        m.separator();
        if m.action(k, &keys::PAUSE, on && !stopped) {
            *ran = Some(Cmd::Send(Signal::Stop));
        }
        if m.action(k, &keys::CONTINUE, stopped) {
            *ran = Some(Cmd::Send(Signal::Continue));
        }
        m.menu(t!("menu-priority"), |m| {
            for (nice, words) in PRIORITIES {
                if m.radio(crate::I18N.text(words), "", picked.is_some_and(|p| p.1 == nice)) && on {
                    *ran = Some(Cmd::Nice(nice));
                }
            }
        });
        m.separator();
        if m.action(k, &keys::PROPERTIES, on) {
            *ran = Some(Cmd::Properties);
        }
    }

    /// The right-click menu on a process's row.
    pub fn row_menu(&mut self, ctx: &egui::Context, resp: &egui::Response) {
        let mut ran = None;
        rivet_menu::context(resp, |m| self.process_rows(m, &mut ran));
        if let Some(c) = ran {
            self.run(ctx, c);
        }
    }

    /// The app's menus, written once: drawn under the toolbar's menu button, or shown on Rivet
    /// Shell's panel. Each row's words and keys come from its action in keys.rs.
    fn menus(&mut self, m: &mut Menus, ctx: &egui::Context) {
        let mut ran = None;
        let k = self.s.keys.clone();
        m.menu(t!("menu-file"), |m| {
            if m.action(&k, &keys::QUIT, true) {
                ran = Some(Cmd::Quit);
            }
        });
        m.menu(t!("menu-edit"), |m| {
            if m.action(&k, &keys::FIND, true) {
                ran = Some(Cmd::Find);
            }
            m.separator();
            if m.action(&k, &keys::PREFERENCES, true) {
                ran = Some(Cmd::Preferences);
            }
        });
        m.menu(t!("menu-view"), |m| {
            for (a, s) in [(&keys::PROCESSES, Section::Processes), (&keys::RESOURCES, Section::Resources), (&keys::FILE_SYSTEMS, Section::FileSystems), (&keys::STARTUP, Section::Startup)] {
                if m.action_check(&k, a, self.section == s) {
                    ran = Some(Cmd::Show(s));
                }
            }
            m.separator();
            if m.action_check(&k, &keys::TREE, self.s.tree) {
                ran = Some(Cmd::Tree);
            }
            if m.action_check(&k, &keys::EVERYONE, self.s.everyone) {
                ran = Some(Cmd::Everyone);
            }
            if m.action(&k, &keys::REFRESH, self.live()) {
                ran = Some(Cmd::Refresh);
            }
            m.separator();
            if m.action_check(&k, &keys::SIDEBAR, self.s.show_sidebar) {
                ran = Some(Cmd::Sidebar);
            }
        });
        m.menu(t!("menu-process"), |m| self.process_rows(m, &mut ran));
        m.menu(t!("menu-help"), |m| {
            for (a, c) in [(&keys::QUICK_ACTIONS, Cmd::QuickActions), (&keys::KEYBOARD_SHORTCUTS, Cmd::KeyboardShortcuts)] {
                if m.action(&k, a, true) {
                    ran = Some(c);
                }
            }
            m.separator();
            if m.action(&k, &keys::ABOUT, true) {
                ran = Some(Cmd::About);
            }
        });
        if let Some(c) = ran {
            self.run(ctx, c);
        }
    }

    /// The keys, through the one keymap: Window keys work anywhere, Browse keys only while no
    /// text field has the keyboard.
    fn keys(&mut self, ctx: &egui::Context) {
        if self.quick.is_some() || self.ask.is_some() {
            return;
        }
        let typing = ctx.egui_wants_keyboard_input();
        let hits = self.s.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => !typing,
            Scope::Text => false,
        });
        for cmd in hits.into_iter().filter_map(cmd_of) {
            self.run(ctx, cmd);
        }
        if self.section == Section::Processes && !typing && self.props.is_none() {
            let (up, down) = ctx.input_mut(|i| (i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp), i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)));
            if up || down {
                self.step_pick(if up { -1 } else { 1 });
            }
        }
    }

    /// Choose the process above or below the chosen one in the list as it's shown.
    fn step_pick(&mut self, by: i64) {
        let rows = crate::pages::shown(self);
        if rows.is_empty() {
            return;
        }
        let at = self.picked.and_then(|p| rows.iter().position(|(t, _)| t.pid == p));
        let next = match at {
            Some(i) => (i as i64 + by).clamp(0, rows.len() as i64 - 1) as usize,
            None => 0,
        };
        self.picked = Some(rows[next].0.pid);
    }

    /// Quick Actions, while it's open: every action, run by its name.
    fn quick_actions(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.quick.take() else { return };
        let (side, everyone, tree) = (self.s.show_sidebar, self.s.everyone, self.s.tree);
        let state = |a: &Action| match cmd_of(a.id) {
            Some(Cmd::Sidebar) => Some(side),
            Some(Cmd::Everyone) => Some(everyone),
            Some(Cmd::Tree) => Some(tree),
            _ => None,
        };
        match rivet_look::keys::quick_actions(ctx, &mut panel, &self.s.keys, &[keys::QUICK_ACTIONS.id], state) {
            Some(rivet_look::keys::Quick::Run(id)) => {
                if let Some(cmd) = cmd_of(id) {
                    self.run(ctx, cmd);
                }
            }
            Some(rivet_look::keys::Quick::Close) => {}
            None => self.quick = Some(panel),
        }
    }

    /// The question about ending a process, while one waits.
    fn ask_window(&mut self, ctx: &egui::Context) {
        let Some(ask) = self.ask.clone() else { return };
        let name = ask.name.as_str();
        let (title, yes, line) = match ask.ending {
            Ending::One(Signal::Kill) => (t!("ask-force-quit", name = name), t!("ask-force-quit-yes"), t!("ask-force-quit-line")),
            Ending::Tree => (t!("ask-end-tree", name = name), t!("ask-end-tree-yes"), t!("ask-end-tree-line")),
            Ending::One(_) => (t!("ask-end", name = name), t!("ask-end-yes"), t!("ask-end-line")),
        };
        let q = rivet_look::dialog::Question::danger(&title, yes).line(line);
        match rivet_look::dialog::confirm(ctx, ("gauge-ask", ask.pid), &q) {
            Some(rivet_look::dialog::Answer::Yes) => {
                self.ask = None;
                self.end(ctx, &ask);
            }
            Some(rivet_look::dialog::Answer::No) => self.ask = None,
            None => {}
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let side = self.icons.symbol(ctx, &["sidebar-show-symbolic", "view-left-pane-symbolic"], 16.0);
        let tree_icon = self.icons.symbol(ctx, &["view-list-tree-symbolic", "format-indent-more-symbolic"], 16.0);
        let info = self.icons.symbol(ctx, &["document-properties-symbolic", "dialog-information-symbolic"], 16.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = SPACING;
            let on = self.s.show_sidebar;
            let tip = |words: &str, a: &Action| {
                let k = self.s.keys.shown(a);
                if k.is_empty() { words.to_string() } else { format!("{words} ({k})") }
            };
            let side_tip = tip(if on { t!("tip-hide-sidebar") } else { t!("tip-show-sidebar") }, &keys::SIDEBAR);
            let end_tip = tip(t!("tip-end"), &keys::END);
            let tree_tip = tip(t!("tip-tree"), &keys::TREE);
            let props_tip = tip(t!("tip-properties"), &keys::PROPERTIES);
            if toolbar::icon_button(ui, side.as_ref(), "◧", &side_tip, true, false, true, BUTTON).clicked() {
                self.toggle_sidebar();
            }
            ui.add_space(8.0);
            ui.label(egui::RichText::new(self.section.label()).font(ui_font(20.0)).color(ui.visuals().strong_text_color()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // With the menus on Rivet Shell's panel, the window leaves its menu button out.
                if !self.appmenu.shown() {
                    toolbar::menu_button(ui, t!("tip-menu"), |ui| {
                        ui.set_min_width(220.0);
                        self.menus(&mut Menus::draw(ui), ctx);
                    });
                }
                if self.section == Section::Processes {
                    let picked = self.picked_task().is_some();
                    if ui.add_enabled(picked, egui::Button::new(t!("button-end-process")).min_size(egui::Vec2::new(96.0, BUTTON.y))).on_hover_text(end_tip).clicked() {
                        self.end_picked(ctx, Ending::One(Signal::End));
                    }
                    if toolbar::icon_button(ui, info.as_ref(), "i", &props_tip, picked, false, true, BUTTON).clicked() {
                        self.open_props();
                    }
                    if toolbar::icon_button(ui, tree_icon.as_ref(), "⋮", &tree_tip, true, self.s.tree, true, BUTTON).clicked() {
                        self.run(ctx, Cmd::Tree);
                    }
                }
            });
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        sidebar::heading(ui, t!("heading-this-computer"));
        for s in Section::ALL {
            let icon = self.icons.symbol(ctx, s.icons(), 16.0);
            let count = match s {
                Section::Processes if self.reading.tasks.is_empty() => String::new(),
                Section::Processes => crate::pages::filtered(self).len().to_string(),
                Section::Resources if self.graphs.cpu.is_empty() => String::new(),
                Section::Resources => crate::pages::percent(self.reading.cpu),
                Section::FileSystems if self.reading.disks.is_empty() => String::new(),
                Section::FileSystems => self.reading.disks.len().to_string(),
                Section::Startup => self.startup.entries.iter().filter(|e| e.on).count().to_string(),
            };
            if sidebar::row(ui, icon.as_ref(), s.label(), &count, s == self.section).clicked() {
                self.section = s;
            }
        }
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(shot) = &self.shot {
            rivet_kit::scripted_click("RIVET_GAUGE", shot.frames(), raw);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.look.style);
        self.look.frame(&ctx, &self.s.look.choice(), self.live());
        rivet_look::crash::show_unseen(&ctx, rivet_app::crash());
        self.take_reading();
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        self.keys(&ctx);
        let v = ctx.global_style().visuals.clone();
        toolbar::panel("gauge-toolbar", v.panel_fill).show(ui, |ui| self.toolbar(ui, &ctx));
        if self.s.show_sidebar {
            egui::Panel::left("gauge-sidebar").show_separator_line(false).resizable(false).exact_size(sidebar::NAV_WIDTH).frame(sidebar::frame(&v)).show(ui, |ui| self.sidebar(ui, &ctx));
        }
        let (outer, inner) = toolbar::inset(&v, toolbar::Around { left: self.s.show_sidebar, right: false, bottom: false });
        egui::CentralPanel::no_frame().frame(outer).show(ui, |ui| {
            inner.inner_margin(egui::Margin { left: 24, right: 24, top: 18, bottom: 16 }).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                match self.section {
                    Section::Processes => crate::pages::processes(self, ui, &ctx),
                    Section::Resources => crate::pages::resources(self, ui),
                    Section::FileSystems => crate::pages::file_systems(self, ui),
                    Section::Startup => crate::pages::startup(self, ui, &ctx),
                }
            });
        });
        self.lines.toast(&ctx, "gauge-lines");
        crate::props::window(self, &ctx);
        self.ask_window(&ctx);
        self.prefs_window(&ctx);
        self.quick_actions(&ctx);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_section_has_its_name() {
        for s in Section::ALL {
            assert_eq!(Section::from_name(s.name()), Some(s));
        }
    }

    #[test]
    fn graphs_take_memory_as_a_share() {
        let mut g = Graphs::new();
        g.push(&crate::sample::reading());
        let m = g.memory.last().unwrap();
        assert!((m - 58.75).abs() < 0.01, "{m}");
        assert_eq!(g.gpu.last(), Some(18.0));
    }
}
