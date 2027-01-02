//! Rivet Disk Jockey's window: the drives in the sidebar, the chosen drive's partitions on the page,
//! and Write Image, which puts an image on a USB stick.
//!
//! Screenshot runs (`--screenshot FILE.png`) draw sample drives, do nothing to any drive and never
//! save. Their scene is set with RIVET_DISKJOCKEY_THEME (light or dark), RIVET_DISKJOCKEY_PREFS (a
//! Preferences page: general, appearance, ai tools, keyboard, about), RIVET_DISKJOCKEY_DRIVE (a
//! drive's place, from 0), RIVET_DISKJOCKEY_PAGE=write, RIVET_DISKJOCKEY_SCENE (confirm, writing,
//! done, format or rename) and RIVET_DISKJOCKEY_CLICK=X,Y.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::time::Duration;

use eframe::egui;
use rivet_i18n::fmt::size;
use rivet_i18n::t;
use rivet_look::chooser::Chooser;
use rivet_look::dialog::{self, Answer, Question};
use rivet_look::fonts::ui_font;
use rivet_look::icons::IconTheme;
use rivet_look::keys::{Action, Scope};
use rivet_look::live::LiveLook;
use rivet_look::sidebar;
use rivet_look::status::{Line, Lines};
use rivet_look::toolbar::{self, BUTTON, SPACING};
use rivet_menu::{AppMenu, Menus};
use rivet_xdg::portal::{Ask, Filter};

use crate::disks::{self, Disk, Health, Refusal, Volume};
use crate::keys;
use crate::ops::{self, FILESYSTEMS, Fail};
use crate::prefs::{Page, Prefs};
use crate::settings::Settings;
use crate::writer::{self, Job, Phase, Progress};

/// How often the drives are read again.
const EVERY: Duration = Duration::from_secs(2);

/// What the watching thread reads.
#[derive(Clone, Default, PartialEq)]
struct Found {
    disks: Vec<Disk>,
    /// UDisks answered, so drives can be changed.
    full: bool,
    formats: Vec<&'static str>,
    checks: Vec<&'static str>,
}

fn watch(ctx: egui::Context) -> (Receiver<Found>, Sender<()>) {
    let (tx, rx) = mpsc::channel();
    let (again, wake) = mpsc::channel::<()>();
    std::thread::spawn(move || {
        let (mut formats, mut checks, mut last) = (Vec::new(), Vec::new(), None);
        loop {
            let (disks, full) = disks::list();
            if full && formats.is_empty() {
                (formats, checks) = (ops::formats(), ops::checks());
            }
            let found = Found { disks, full, formats: formats.clone(), checks: checks.clone() };
            if last.as_ref() != Some(&found) {
                if tx.send(found.clone()).is_err() {
                    return;
                }
                ctx.request_repaint();
                last = Some(found);
            }
            if wake.recv_timeout(EVERY) == Err(mpsc::RecvTimeoutError::Disconnected) {
                return;
            }
        }
    });
    (rx, again)
}

/// The page: a drive, by its device, or writing an image.
#[derive(Clone, PartialEq)]
enum Show {
    Drive(PathBuf),
    Write,
}

/// A question that's open.
enum Dialog {
    Write(Disk),
    /// A partition of the disk, or the whole of it.
    Format {
        disk: Disk,
        volume: Option<String>,
        fs: &'static str,
        label: String,
    },
    Rename {
        volume: String,
        label: String,
        max: usize,
    },
    Stop {
        close: bool,
    },
}

enum Told {
    Progress(Progress),
    Done(Result<u64, Fail>),
}

/// An image being written.
struct Writing {
    rx: Receiver<Told>,
    cancel: Arc<AtomicBool>,
    progress: Progress,
    image: String,
    disk: Disk,
    verify: bool,
}

/// How writing ended.
struct Ended {
    image: String,
    disk: Disk,
    verified: bool,
    result: Result<u64, Fail>,
}

/// A change to a drive that's under way, and the words for how it ends.
struct Busy {
    rx: Receiver<Result<String, Fail>>,
}

/// What an action does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cmd {
    Open,
    Reload,
    Quit,
    Preferences,
    Sidebar,
    QuickActions,
    KeyboardShortcuts,
    About,
}

/// Each action and the command it runs.
const BINDINGS: &[(Action, Cmd)] =
    &[(keys::OPEN, Cmd::Open), (keys::RELOAD, Cmd::Reload), (keys::QUIT, Cmd::Quit), (keys::PREFERENCES, Cmd::Preferences), (keys::SIDEBAR, Cmd::Sidebar), (keys::QUICK_ACTIONS, Cmd::QuickActions), (keys::KEYBOARD_SHORTCUTS, Cmd::KeyboardShortcuts), (keys::ABOUT, Cmd::About)];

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
    chooser: Chooser<()>,
    found: Found,
    watch: Option<(Receiver<Found>, Sender<()>)>,
    /// Whether the drives have been read once.
    read: bool,
    show: Show,
    /// A device named on the command line, to show once it's listed.
    wanted: Option<PathBuf>,
    loops: bool,
    image: Option<PathBuf>,
    image_size: u64,
    sha256: String,
    target: Option<PathBuf>,
    dialog: Option<Dialog>,
    writing: Option<Writing>,
    ended: Option<Ended>,
    busy: Option<Busy>,
    lines: Lines,
    /// The window may close: nothing is being written, or the person said to stop.
    leaving: bool,
}

/// What went wrong, in words.
pub fn why(fail: &Fail) -> String {
    match fail {
        Fail::Refused(r) => refusal(*r).to_string(),
        Fail::Gone => t!("fail-gone").into(),
        Fail::Dismissed => t!("fail-dismissed").into(),
        Fail::NotAllowed => t!("fail-not-allowed").into(),
        Fail::Busy => t!("fail-busy").into(),
        Fail::Checksum => t!("fail-checksum").into(),
        Fail::Differs => t!("fail-differs").into(),
        Fail::TooBig => t!("fail-too-big").into(),
        Fail::Cancelled => t!("fail-cancelled").into(),
        Fail::Corrupt => t!("fail-corrupt").into(),
        Fail::Packed => t!("fail-packed").into(),
        Fail::ImageOnTarget => t!("fail-image-on-target").into(),
        Fail::Io => t!("fail-io").into(),
        Fail::Changed => t!("fail-changed").into(),
        Fail::Other(said) => said.clone(),
    }
}

fn refusal(r: Refusal) -> &'static str {
    match r {
        Refusal::System => t!("refusal-system"),
        Refusal::Internal => t!("refusal-internal"),
        Refusal::Optical => t!("refusal-optical"),
        Refusal::ReadOnly => t!("refusal-read-only"),
        Refusal::Empty => t!("refusal-empty"),
        Refusal::InUse => t!("refusal-in-use"),
    }
}

/// The drive's name, or its device's when it has none.
fn title(d: &Disk) -> String {
    if d.name.is_empty() { d.device.display().to_string() } else { d.name.clone() }
}

fn volume_title(v: &Volume) -> String {
    match (v.label.is_empty(), v.number) {
        (false, _) => v.label.clone(),
        (true, 0) => t!("volume-whole").into(),
        (true, n) => t!("volume-numbered", n = n),
    }
}

fn fs_name(fs: &str) -> String {
    match fs {
        "" => t!("fs-none").into(),
        "vfat" => "FAT32".into(),
        "exfat" => "exFAT".into(),
        "ntfs" => "NTFS".into(),
        "swap" => t!("fs-swap").into(),
        "crypto_LUKS" => t!("fs-encrypted").into(),
        other => other.into(),
    }
}

fn connection(d: &Disk) -> String {
    match d.bus.as_str() {
        "usb" => "USB".into(),
        "sdio" => t!("bus-card").into(),
        "sata" | "ata" => "SATA".into(),
        "nvme" => "NVMe".into(),
        "loop" => t!("bus-file").into(),
        _ => t!("bus-internal").into(),
    }
}

fn health_words(h: &Health) -> String {
    let mut words = vec![if h.failing { t!("health-failing").to_string() } else { t!("health-good").to_string() }];
    if let Some(c) = h.celsius {
        words.push(t!("health-celsius", n = c));
    }
    if let Some(hours) = h.hours {
        words.push(t!("health-hours", count = hours));
    }
    if let Some(n) = h.bad_sectors.filter(|n| *n > 0) {
        words.push(t!("health-bad-sectors", count = n));
    }
    words.join(" · ")
}

fn disk_icon(d: &Disk) -> &'static [&'static str] {
    if d.optical {
        &["media-optical-symbolic", "drive-optical-symbolic"]
    } else if d.portable() || d.is_loop() {
        &["drive-removable-media-symbolic", "media-removable-symbolic"]
    } else {
        &["drive-harddisk-symbolic"]
    }
}

/// Made-up drives for screenshots.
fn sample() -> Found {
    let volume = |device: &str, number, gb: f64, fs: &str, label: &str, at: &str, used_gb: f64| Volume {
        object: device.into(),
        device: device.into(),
        number,
        size: (gb * 1e9) as u64,
        fs: fs.into(),
        label: label.into(),
        mounts: if at.is_empty() { Vec::new() } else { vec![at.into()] },
        used: (!at.is_empty()).then_some((used_gb * 1e9) as u64),
        ..Volume::default()
    };
    let system = Disk {
        object: "a".into(),
        device: "/dev/nvme0n1".into(),
        name: "Samsung SSD 990 PRO".into(),
        size: 1_000_204_886_016,
        bus: "nvme".into(),
        table: "gpt".into(),
        health: Some(Health { celsius: Some(38), hours: Some(2140), ..Health::default() }),
        volumes: vec![volume("/dev/nvme0n1p1", 1, 1.1, "vfat", "", "/boot", 0.2), volume("/dev/nvme0n1p2", 2, 999.0, "btrfs", "Linux", "/", 412.0)],
        system: true,
        ..Disk::default()
    };
    let stick = Disk {
        object: "b".into(),
        drive: "b".into(),
        device: "/dev/sda".into(),
        name: "SanDisk Ultra".into(),
        size: 32_015_679_488,
        bus: "usb".into(),
        removable: true,
        ejectable: true,
        can_power_off: true,
        table: "dos".into(),
        volumes: vec![volume("/dev/sda1", 1, 32.0, "exfat", "Photos", "/run/media/sam/Photos", 11.4)],
        ..Disk::default()
    };
    let backup = Disk {
        object: "c".into(),
        drive: "c".into(),
        device: "/dev/sdb".into(),
        name: "WD Elements".into(),
        size: 4_000_752_599_040,
        bus: "usb".into(),
        can_power_off: true,
        table: "gpt".into(),
        health: Some(Health { celsius: Some(31), hours: Some(5310), ..Health::default() }),
        volumes: vec![volume("/dev/sdb1", 1, 4000.0, "ext4", "Backups", "", 0.0)],
        ..Disk::default()
    };
    Found { disks: vec![system, stick, backup], full: true, formats: FILESYSTEMS.iter().map(|f| f.0).collect(), checks: FILESYSTEMS.iter().map(|f| f.0).collect() }
}

impl App {
    pub fn new(cc: &eframe::CreationContext, shot: Option<rivet_kit::Shot>, open: Option<PathBuf>) -> App {
        let mut app = App::with(&cc.egui_ctx, shot);
        match open {
            Some(p) if p.starts_with("/dev") => app.wanted = Some(p),
            Some(p) => app.open_image(p),
            None => {}
        }
        app
    }

    fn with(ctx: &egui::Context, shot: Option<rivet_kit::Shot>) -> App {
        let live = shot.is_none();
        let mut s = if live { Settings::load() } else { Settings::default() };
        let env = |k: &str| if live { None } else { std::env::var(format!("RIVET_DISKJOCKEY_{k}")).ok() };
        if let Some(t) = env("THEME") {
            s.look.for_shot(&t);
        }
        let mut app = App {
            look: LiveLook::new(),
            icons: IconTheme::new("hicolor"),
            s,
            prefs: Prefs::new(),
            appmenu: if live { AppMenu::start() } else { AppMenu::inert() },
            quick: None,
            shot,
            chooser: Chooser::default(),
            found: if live { Found::default() } else { sample() },
            watch: live.then(|| watch(ctx.clone())),
            read: !live,
            show: Show::Write,
            wanted: None,
            loops: live && disks::loops(),
            image: None,
            image_size: 0,
            sha256: String::new(),
            target: None,
            dialog: None,
            writing: None,
            ended: None,
            busy: None,
            lines: Lines::new(),
            leaving: false,
        };
        if !live {
            let drive = env("DRIVE").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1);
            app.show = Show::Drive(app.found.disks[drive.min(2)].device.clone());
            app.scene(env("PAGE").as_deref(), env("SCENE").as_deref());
        }
        if let Some(p) = env("PREFS") {
            app.open_prefs(Page::from_name(&p));
        }
        app
    }

    /// Sets up what a screenshot shows.
    fn scene(&mut self, page: Option<&str>, scene: Option<&str>) {
        let stick = self.found.disks[1].clone();
        if page == Some("write") || matches!(scene, Some("confirm" | "writing" | "done")) {
            self.show = Show::Write;
            self.image = Some("/home/sam/Downloads/debian-13.2.0-amd64-netinst.iso".into());
            self.image_size = 823_132_160;
            self.target = Some(stick.device.clone());
        }
        let image = "debian-13.2.0-amd64-netinst.iso".to_string();
        match scene {
            Some("confirm") => self.dialog = Some(Dialog::Write(stick)),
            Some("writing") => {
                let progress = Progress { phase: Phase::Writing, fraction: 0.62, bytes: 510_000_000, speed: 38_400_000.0 };
                self.writing = Some(Writing { rx: mpsc::channel().1, cancel: Arc::default(), progress, image, disk: stick, verify: true });
            }
            Some("done") => self.ended = Some(Ended { image, disk: stick, verified: true, result: Ok(823_132_160) }),
            Some("format") => self.dialog = Some(Dialog::Format { disk: stick, volume: None, fs: "exfat", label: "Photos".into() }),
            Some("rename") => self.dialog = Some(Dialog::Rename { volume: "/dev/sda1".into(), label: "Photos".into(), max: 15 }),
            _ => {}
        }
    }

    fn live(&self) -> bool {
        self.shot.is_none()
    }

    fn disk(&self, device: &Path) -> Option<&Disk> {
        self.found.disks.iter().find(|d| d.device == device)
    }

    fn open_image(&mut self, path: PathBuf) {
        self.image_size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or_default();
        self.image = Some(path);
        self.ended = None;
        self.show = Show::Write;
    }

    fn choose_image(&mut self) {
        let images = Filter::new(t!("picker-images")).exts(&["iso", "img", "xz", "zst", "gz", "raw"]);
        self.chooser.ask((), Ask::open(t!("picker-title")).filter(images).filter(Filter::all()));
    }

    /// Takes in what the threads have said.
    fn hear(&mut self, ctx: &egui::Context) {
        if let Some((rx, _)) = &self.watch {
            while let Ok(found) = rx.try_recv() {
                self.found = found;
                self.read = true;
                if let Some(want) = self.wanted.take() {
                    let real = std::fs::canonicalize(&want).unwrap_or(want);
                    let holds = |d: &&Disk| d.device == real || d.volumes.iter().any(|v| v.device == real);
                    if let Some(d) = self.found.disks.iter().find(holds) {
                        self.show = Show::Drive(d.device.clone());
                    }
                }
                if let Show::Drive(device) = &self.show
                    && self.disk(device).is_none()
                {
                    self.show = Show::Write;
                }
                // Starting out: the first drive, unless an image was named.
                if self.image.is_none()
                    && self.target.is_none()
                    && self.writing.is_none()
                    && self.ended.is_none()
                    && self.show == Show::Write
                    && let Some(d) = self.found.disks.first()
                {
                    self.show = Show::Drive(d.device.clone());
                }
            }
        }
        let mut done = None;
        if let Some(w) = &mut self.writing {
            loop {
                match w.rx.try_recv() {
                    Ok(Told::Progress(p)) => w.progress = p,
                    Ok(Told::Done(r)) => done = Some(r),
                    Err(TryRecvError::Disconnected) if done.is_none() && self.watch.is_some() => done = Some(Err(Fail::Other(t!("fail-stopped").into()))),
                    Err(_) => break,
                }
                if done.is_some() {
                    break;
                }
            }
        }
        if let Some(result) = done
            && let Some(w) = self.writing.take()
        {
            self.ended = Some(Ended { image: w.image, disk: w.disk, verified: w.verify, result });
            self.refresh();
        }
        let answer = self.busy.as_ref().and_then(|b| match b.rx.try_recv() {
            Err(TryRecvError::Empty) => None,
            Ok(r) => Some(r),
            Err(TryRecvError::Disconnected) => Some(Err(Fail::Other(t!("fail-stopped").into()))),
        });
        if let Some(result) = answer {
            self.busy = None;
            match result {
                Ok(words) => self.lines.say(ctx, Line::done(words)),
                Err(Fail::Dismissed) => self.lines.clear(""),
                Err(e) => self.lines.say(ctx, Line::problem(why(&e), "", "")),
            }
            self.refresh();
        }
    }

    fn refresh(&self) {
        if let Some((_, again)) = &self.watch {
            let _ = again.send(());
        }
    }

    fn idle(&self) -> bool {
        self.busy.is_none() && self.writing.is_none()
    }

    /// Runs a change to a drive off the window's thread, one at a time.
    fn work(&mut self, ctx: &egui::Context, doing: String, job: impl FnOnce() -> Result<String, Fail> + Send + 'static) {
        if !self.live() || !self.idle() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let repaint = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(job());
            repaint.request_repaint();
        });
        self.lines.say(ctx, Line::working(doing));
        self.busy = Some(Busy { rx });
    }

    fn start_writing(&mut self, ctx: &egui::Context, disk: Disk) {
        let Some(path) = self.image.clone() else { return };
        if !self.live() || !self.idle() {
            return;
        }
        let job = Job { image: path.clone(), sha256: self.sha256.trim().to_string(), verify: self.s.verify };
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let (stop, chosen, loops, repaint) = (cancel.clone(), disk.clone(), self.loops, ctx.clone());
        std::thread::spawn(move || {
            let mut report = |p| {
                let _ = tx.send(Told::Progress(p));
                repaint.request_repaint();
            };
            let result = writer::flash(&job, &chosen, loops, &stop, &mut report);
            let _ = tx.send(Told::Done(result));
            repaint.request_repaint();
        });
        let image = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.ended = None;
        self.writing = Some(Writing { rx, cancel, progress: Progress::default(), image, disk, verify: self.s.verify });
    }

    fn run(&mut self, ctx: &egui::Context, cmd: Cmd) {
        match cmd {
            Cmd::Open => {
                if self.writing.is_none() {
                    self.show = Show::Write;
                    self.choose_image();
                }
            }
            Cmd::Reload => self.refresh(),
            Cmd::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Cmd::Preferences => self.open_prefs(Page::General),
            Cmd::Sidebar => {
                self.s.show_sidebar = !self.s.show_sidebar;
                self.s.save();
            }
            Cmd::QuickActions => self.quick = Some(rivet_look::quick::QuickPanel::new()),
            Cmd::KeyboardShortcuts => self.open_prefs(Page::Keyboard),
            Cmd::About => self.open_prefs(Page::About),
        }
    }

    /// The app's menus, written once: drawn under the toolbar's menu button, or shown on Rivet
    /// Shell's panel. Each row's words and keys come from its action in keys.rs.
    fn menus(&mut self, m: &mut Menus, ctx: &egui::Context) {
        let mut ran = None;
        let k = self.s.keys.clone();
        m.menu(t!("menu-file"), |m| {
            if m.action(&k, &keys::OPEN, self.writing.is_none()) {
                ran = Some(Cmd::Open);
            }
            m.separator();
            if m.action(&k, &keys::QUIT, true) {
                ran = Some(Cmd::Quit);
            }
        });
        m.menu(t!("menu-edit"), |m| {
            if m.action(&k, &keys::PREFERENCES, true) {
                ran = Some(Cmd::Preferences);
            }
        });
        m.menu(t!("menu-view"), |m| {
            if m.action(&k, &keys::RELOAD, true) {
                ran = Some(Cmd::Reload);
            }
            if m.action_check(&k, &keys::SIDEBAR, self.s.show_sidebar) {
                ran = Some(Cmd::Sidebar);
            }
        });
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
        if self.quick.is_some() || self.dialog.is_some() {
            return;
        }
        let typing = ctx.memory(|m| m.focused().is_some());
        let hits = self.s.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => !typing,
            Scope::Text => false,
        });
        for cmd in hits.into_iter().filter_map(cmd_of) {
            self.run(ctx, cmd);
        }
    }

    /// Quick Actions, while it's open: every action, run by its name.
    fn quick_actions(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.quick.take() else { return };
        let side = self.s.show_sidebar;
        let state = |a: &Action| (cmd_of(a.id) == Some(Cmd::Sidebar)).then_some(side);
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

    fn toolbar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let side = self.icons.symbol(ctx, &["sidebar-show-symbolic", "view-left-pane-symbolic"], 16.0);
        let reload = self.icons.symbol(ctx, &["view-refresh-symbolic"], 16.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = SPACING;
            let on = self.s.show_sidebar;
            let tip = |words: &str, a: &Action| {
                let k = self.s.keys.shown(a);
                if k.is_empty() { words.to_string() } else { format!("{words} ({k})") }
            };
            let side_tip = tip(if on { t!("tip-hide-sidebar") } else { t!("tip-show-sidebar") }, &keys::SIDEBAR);
            let reload_tip = tip(t!("tip-reload"), &keys::RELOAD);
            if toolbar::icon_button(ui, side.as_ref(), "◧", &side_tip, true, false, true, BUTTON).clicked() {
                self.run(ctx, Cmd::Sidebar);
            }
            if toolbar::icon_button(ui, reload.as_ref(), "⟳", &reload_tip, true, false, true, BUTTON).clicked() {
                self.refresh();
            }
            ui.add_space(8.0);
            let heading = match &self.show {
                Show::Drive(d) => self.disk(d).map(title).unwrap_or_default(),
                Show::Write => t!("write-title").to_string(),
            };
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // With the menus on Rivet Shell's panel, the window leaves its menu button out.
                if !self.appmenu.shown() {
                    toolbar::menu_button(ui, t!("tip-menu"), |ui| {
                        ui.set_min_width(220.0);
                        self.menus(&mut Menus::draw(ui), ctx);
                    });
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(heading).font(ui_font(20.0)).color(ui.visuals().strong_text_color())).truncate());
                });
            });
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        sidebar::heading(ui, t!("sidebar-drives"));
        self.disk_rows(ui, ctx, false);
        sidebar::heading(ui, t!("sidebar-images"));
        self.disk_rows(ui, ctx, true);
        let icon = self.icons.symbol(ctx, &["media-flash-symbolic", "document-save-symbolic"], 16.0);
        if sidebar::row(ui, icon.as_ref(), t!("write-title"), "", self.show == Show::Write).clicked() {
            self.show = Show::Write;
        }
    }

    /// The sidebar's rows for the attached images, or for the drives.
    fn disk_rows(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, images: bool) {
        for d in self.found.disks.iter().filter(|d| d.is_loop() == images) {
            let icon = self.icons.symbol(ctx, disk_icon(d), 16.0);
            let chosen = self.show == Show::Drive(d.device.clone());
            if sidebar::row(ui, icon.as_ref(), &title(d), &size(d.size), chosen).on_hover_text(title(d)).clicked() {
                self.show = Show::Drive(d.device.clone());
            }
        }
    }

    fn page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if !self.read {
            rivet_look::widgets::page_spinner(ui);
            return;
        }
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| match self.show.clone() {
            Show::Drive(device) => match self.disk(&device).cloned() {
                Some(d) => self.drive_page(ui, ctx, &d),
                None => sidebar::empty(ui, t!("empty-drives"), t!("empty-drives-hint")),
            },
            Show::Write => self.write_page(ui, ctx),
        });
    }

    fn drive_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, d: &Disk) {
        let refused = d.refusal(self.loops);
        let free = self.idle() && self.found.full;
        rivet_look::prefs::card(ui, t!("card-drive"), |ui| {
            rivet_look::prefs::grid(ui, "drive", |ui| {
                let row = |ui: &mut egui::Ui, name: &str, value: String| {
                    ui.label(name);
                    ui.add(egui::Label::new(value).wrap());
                    ui.end_row();
                };
                row(ui, t!("drive-model"), title(d));
                row(ui, t!("drive-size"), size(d.size));
                row(ui, t!("drive-connection"), connection(d));
                row(ui, t!("drive-device"), d.device.display().to_string());
                if !d.table.is_empty() {
                    row(ui, t!("drive-table"), if d.table == "dos" { "MBR".into() } else { d.table.to_uppercase() });
                }
                if let Some(h) = &d.health {
                    ui.label(t!("drive-health"));
                    let color = if h.failing { rivet_look::theme::status(ctx).danger } else { ui.visuals().text_color() };
                    ui.add(egui::Label::new(egui::RichText::new(health_words(h)).color(color)).wrap());
                    ui.end_row();
                }
            });
            ui.add_space(10.0);
            if !self.found.full {
                ui.weak(t!("needs-udisks"));
                return;
            }
            if d.system {
                ui.weak(refusal(Refusal::System));
                return;
            }
            ui.horizontal_wrapped(|ui| {
                if !d.drive.is_empty() && d.ejectable && ui.add_enabled(free, egui::Button::new(t!("button-eject"))).clicked() {
                    let disk = d.clone();
                    self.work(ctx, t!("doing-eject", name = title(d)), move || ops::eject(&disk).map(|()| t!("done-eject", name = title(&disk))));
                }
                if !d.drive.is_empty() && d.can_power_off && ui.add_enabled(free, egui::Button::new(t!("button-power-off"))).clicked() {
                    let disk = d.clone();
                    self.work(ctx, t!("doing-power-off", name = title(d)), move || ops::power_off(&disk).map(|()| t!("done-eject", name = title(&disk))));
                }
                if refused.is_none() {
                    if ui.add_enabled(free, egui::Button::new(t!("button-write-here"))).clicked() {
                        self.target = Some(d.device.clone());
                        self.ended = None;
                        self.show = Show::Write;
                    }
                    if ui.add_enabled(free && !self.found.formats.is_empty(), egui::Button::new(t!("button-format-drive"))).clicked() {
                        self.ask_format(d, None, "");
                    }
                }
            });
        });
        for v in &d.volumes {
            rivet_look::prefs::card(ui, &volume_title(v), |ui| self.volume(ui, ctx, d, v, refused.is_none()));
        }
    }

    fn volume(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, d: &Disk, v: &Volume, erasable: bool) {
        ui.label(format!("{} · {} · {}", fs_name(&v.fs), size(v.size), v.device.display()));
        if let Some(used) = v.used {
            ui.add_space(6.0);
            let words = t!("volume-used", used = size(used), size = size(v.size));
            rivet_look::widgets::progress_bar(ui, used as f32 / v.size.max(1) as f32, 8.0, &words);
            ui.weak(words);
        }
        match v.mounts.first() {
            Some(at) => ui.weak(t!("volume-mounted", path = at.display().to_string())),
            None if v.swap => ui.weak(t!("volume-swap")),
            None => ui.weak(t!("volume-unmounted")),
        };
        if d.system || !self.found.full {
            return;
        }
        let free = self.idle();
        let known = FILESYSTEMS.iter().find(|f| f.0 == v.fs);
        // A filesystem, as opposed to swap, an encrypted volume or nothing.
        let holds_files = !v.held && !v.swap && !v.fs.is_empty() && !v.fs.starts_with("crypto") && !v.fs.ends_with("_member") && v.fs != "swap";
        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            let name = volume_title(v);
            if holds_files && v.mounts.is_empty() {
                if ui.add_enabled(free, egui::Button::new(t!("button-mount"))).clicked() {
                    let object = v.object.clone();
                    self.work(ctx, t!("doing-mount", name = name.as_str()), move || ops::mount(&object).map(|at| t!("done-mount", path = at)));
                }
            } else if holds_files && ui.add_enabled(free, egui::Button::new(t!("button-unmount"))).clicked() {
                let (object, times, name) = (v.object.clone(), v.mounts.len(), name.clone());
                self.work(ctx, t!("doing-unmount", name = name.as_str()), move || (0..times).try_for_each(|_| ops::unmount(&object)).map(|()| t!("done-unmount", name = name)));
            }
            if holds_files
                && let Some(&(_, _, max)) = known
                && ui.add_enabled(free, egui::Button::new(t!("button-rename"))).clicked()
            {
                self.dialog = Some(Dialog::Rename { volume: v.object.clone(), label: v.label.clone(), max });
            }
            if holds_files && v.mounts.is_empty() && self.found.checks.contains(&v.fs.as_str()) && ui.add_enabled(free, egui::Button::new(t!("button-check"))).clicked() {
                let (object, name) = (v.object.clone(), name.clone());
                self.work(ctx, t!("doing-check", name = name.as_str()), move || match ops::check(&object)? {
                    true => Ok(t!("done-check", name = name)),
                    false => Err(Fail::Other(t!("fail-check", name = name))),
                });
            }
            // A filesystem on the whole device is formatted with the drive's button.
            if erasable && v.number > 0 && ui.add_enabled(free && !self.found.formats.is_empty(), egui::Button::new(t!("button-format"))).clicked() {
                self.ask_format(d, Some(v.object.clone()), &v.label);
            }
        });
    }

    fn ask_format(&mut self, d: &Disk, volume: Option<String>, label: &str) {
        let fs = self.found.formats.first().copied().unwrap_or("exfat");
        self.dialog = Some(Dialog::Format { disk: d.clone(), volume, fs, label: label.to_string() });
    }

    fn write_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if self.writing.is_some() {
            self.writing_card(ui);
            return;
        }
        if self.ended.is_some() {
            self.ended_card(ui, ctx);
            return;
        }
        rivet_look::prefs::card(ui, t!("card-image"), |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(t!("button-choose-image")).clicked() {
                    self.choose_image();
                }
                if let Some(p) = &self.image {
                    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    ui.add(egui::Label::new(format!("{name} · {}", size(self.image_size))).wrap());
                }
            });
            ui.add_space(10.0);
            ui.label(t!("write-sha256"));
            ui.add(egui::TextEdit::singleline(&mut self.sha256).desired_width(f32::INFINITY).font(egui::TextStyle::Monospace).hint_text(t!("write-sha256-hint")));
            if !self.sha256_fits() {
                ui.colored_label(rivet_look::theme::status(ctx).danger, t!("write-sha256-wrong"));
            }
        });
        let targets: Vec<Disk> = self.found.disks.iter().filter(|d| d.refusal(self.loops).is_none()).cloned().collect();
        // A choice that was unplugged is no choice.
        if self.target.as_ref().is_some_and(|t| !targets.iter().any(|d| &d.device == t)) {
            self.target = None;
        }
        rivet_look::prefs::card(ui, t!("card-target"), |ui| {
            if targets.is_empty() {
                ui.weak(if self.found.full { t!("write-no-drive") } else { t!("needs-udisks") });
            }
            for d in &targets {
                let words = format!("{} · {} · {}", title(d), size(d.size), d.device.display());
                ui.radio_value(&mut self.target, Some(d.device.clone()), words);
            }
        });
        if ui.checkbox(&mut self.s.verify, t!("write-verify")).changed() && self.live() {
            self.s.save();
        }
        ui.add_space(12.0);
        let chosen = targets.iter().find(|d| Some(&d.device) == self.target.as_ref());
        let ready = self.image.is_some() && self.sha256_fits() && self.idle() && self.found.full;
        let button = egui::Button::new(t!("button-write")).min_size(egui::vec2(120.0, BUTTON.y));
        let button = rivet_look::widgets::with_role(ui, button, rivet_look::glow::Role::Primary);
        if ui.add_enabled(ready && chosen.is_some(), button).clicked()
            && let Some(d) = chosen
        {
            self.dialog = Some(Dialog::Write(d.clone()));
        }
    }

    fn sha256_fits(&self) -> bool {
        let sum = self.sha256.trim();
        sum.is_empty() || writer::is_sha256(sum)
    }

    fn writing_card(&mut self, ui: &mut egui::Ui) {
        let Some(w) = &self.writing else { return };
        let p = w.progress;
        let phase = match p.phase {
            Phase::Checking => t!("phase-checking", image = w.image.as_str()),
            Phase::Writing => t!("phase-writing", image = w.image.as_str(), drive = title(&w.disk)),
            Phase::Verifying => t!("phase-verifying", drive = title(&w.disk)),
        };
        let stopping = w.cancel.load(Ordering::Relaxed);
        rivet_look::prefs::card(ui, t!("write-title"), |ui| {
            ui.add(egui::Label::new(egui::RichText::new(&phase).strong()).wrap());
            ui.add_space(10.0);
            rivet_look::widgets::progress_bar(ui, p.fraction, 10.0, &phase);
            ui.add_space(6.0);
            ui.weak(t!("write-progress", percent = (p.fraction * 100.0) as u32, done = size(p.bytes), speed = size(p.speed as u64)));
            ui.add_space(12.0);
            if ui.add_enabled(!stopping, egui::Button::new(t!("button-stop"))).clicked() {
                self.dialog = Some(Dialog::Stop { close: false });
            }
        });
    }

    fn ended_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let Some(e) = &self.ended else { return };
        let (headline, detail) = match &e.result {
            Ok(_) if e.verified => (t!("ended-done", drive = title(&e.disk)), t!("ended-done-verified", image = e.image.as_str())),
            Ok(_) => (t!("ended-done", drive = title(&e.disk)), t!("ended-done-written", image = e.image.as_str())),
            Err(f) => (t!("ended-failed", image = e.image.as_str()), why(f)),
        };
        let (ok, disk) = (e.result.is_ok(), e.disk.clone());
        rivet_look::prefs::card(ui, t!("write-title"), |ui| {
            let color = if ok { rivet_look::theme::status(ctx).success } else { rivet_look::theme::status(ctx).danger };
            ui.add(egui::Label::new(egui::RichText::new(headline).strong().color(color)).wrap());
            ui.add_space(6.0);
            ui.add(egui::Label::new(detail).wrap());
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                // The disk as it is now: the image gave it new partitions.
                let now = self.disk(&disk.device).filter(|d| d.object == disk.object && d.serial == disk.serial).cloned();
                if ok
                    && let Some(d) = now.filter(|d| d.ejectable || d.can_power_off)
                    && ui.add_enabled(self.idle(), egui::Button::new(t!("button-eject"))).clicked()
                {
                    let name = title(&d);
                    self.work(ctx, t!("doing-eject", name = name.as_str()), move || if d.ejectable { ops::eject(&d) } else { ops::power_off(&d) }.map(|()| t!("done-eject", name = name)));
                }
                if ui.button(t!("button-write-another")).clicked() {
                    self.ended = None;
                }
            });
        });
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(mut open) = self.dialog.take() else { return };
        let answer = match &mut open {
            Dialog::Write(d) => {
                let image = self.image.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let heading = t!("confirm-write-title", drive = title(d), size = size(d.size));
                let line = t!("confirm-write-line", image = image);
                dialog::confirm(ctx, "write", &Question::danger(&heading, t!("button-write-confirm")).line(&line).no(dialog::cancel()))
            }
            Dialog::Format { disk, volume, fs, label } => {
                let heading = match volume.as_ref().and_then(|o| disk.volumes.iter().find(|v| &v.object == o)) {
                    Some(v) => t!("confirm-format-volume", volume = volume_title(v), drive = title(disk), size = size(disk.size)),
                    None => t!("confirm-format-drive", drive = title(disk), size = size(disk.size)),
                };
                let formats = self.found.formats.clone();
                let q = Question::danger(&heading, t!("button-format-confirm")).line(t!("confirm-format-line")).no(dialog::cancel());
                dialog::confirm_with(ctx, "format", &q, |ui| {
                    ui.add_space(12.0);
                    let choices: Vec<(&str, &str)> = FILESYSTEMS.iter().filter(|f| formats.contains(&f.0)).map(|f| (f.0, f.1)).collect();
                    rivet_look::widgets::segmented(ui, fs, &choices);
                    ui.add_space(10.0);
                    ui.label(t!("field-name"));
                    let max = FILESYSTEMS.iter().find(|f| f.0 == *fs).map_or(11, |f| f.2);
                    ui.add(egui::TextEdit::singleline(label).char_limit(max).desired_width(f32::INFINITY));
                })
            }
            Dialog::Rename { label, max, .. } => {
                let q = Question::new(t!("rename-title"), t!("button-rename-confirm"));
                let max = *max;
                dialog::form(ctx, "rename", &q, true, |ui| {
                    ui.add_space(12.0);
                    ui.label(t!("field-name"));
                    let field = ui.add(egui::TextEdit::singleline(label).char_limit(max).desired_width(f32::INFINITY));
                    field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
                })
            }
            Dialog::Stop { .. } => dialog::confirm(ctx, "stop", &Question::danger(t!("confirm-stop-title"), t!("button-stop-confirm")).line(t!("confirm-stop-line")).no(t!("button-keep-writing"))),
        };
        match answer {
            None => self.dialog = Some(open),
            Some(Answer::No) => {}
            Some(Answer::Yes) => self.yes(ctx, open),
        }
    }

    fn yes(&mut self, ctx: &egui::Context, open: Dialog) {
        match open {
            Dialog::Write(d) => self.start_writing(ctx, d),
            Dialog::Format { disk, volume, fs, label } => {
                let name = title(&disk);
                let loops = self.loops;
                self.work(ctx, t!("doing-format", name = name.as_str()), move || {
                    match volume {
                        Some(v) => ops::format_volume(&disk, &v, fs, label.trim(), loops),
                        None => ops::format_disk(&disk, fs, label.trim(), loops),
                    }
                    .map(|()| t!("done-format", name = name))
                });
            }
            Dialog::Rename { volume, label, .. } => {
                self.work(ctx, t!("doing-rename").to_string(), move || ops::set_label(&volume, label.trim()).map(|()| t!("done-rename").to_string()));
            }
            Dialog::Stop { close } => {
                if let Some(w) = &self.writing {
                    w.cancel.store(true, Ordering::Relaxed);
                }
                self.leaving = close;
            }
        }
    }

    /// Closing while an image is being written asks first, and waits for the writing to stop.
    fn closing(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && self.writing.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if !self.leaving {
                self.dialog = Some(Dialog::Stop { close: true });
            }
        }
        if self.leaving && self.writing.is_none() {
            self.leaving = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(shot) = &self.shot {
            rivet_kit::scripted_click("RIVET_DISKJOCKEY", shot.frames(), raw);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.look.style);
        self.look.frame(&ctx, &self.s.look.choice(), self.live());
        rivet_look::crash::show_unseen(&ctx, rivet_app::crash());
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        self.hear(&ctx);
        self.closing(&ctx);
        self.keys(&ctx);
        self.chooser.watch(frame);
        if let Some(((), paths)) = self.chooser.show(&ctx)
            && let Some(p) = paths.into_iter().next()
        {
            self.open_image(p);
        }
        let v = ctx.global_style().visuals.clone();
        toolbar::panel("diskjockey-toolbar", v.panel_fill).show(ui, |ui| self.toolbar(ui, &ctx));
        if self.s.show_sidebar {
            egui::Panel::left("diskjockey-sidebar").show_separator_line(false).resizable(false).exact_size(sidebar::NAV_WIDTH).frame(sidebar::frame(&v)).show(ui, |ui| self.sidebar(ui, &ctx));
        }
        let (outer, inner) = toolbar::inset(&v, toolbar::Around { left: self.s.show_sidebar, right: false, bottom: false });
        egui::CentralPanel::no_frame().frame(outer).show(ui, |ui| {
            inner.inner_margin(egui::Margin { left: 24, right: 24, top: 18, bottom: 16 }).show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                self.page(ui, &ctx);
            });
        });
        self.lines.toast(&ctx, "diskjockey-status");
        self.dialogs(&ctx);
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
    use std::process::Command;
    use std::time::Instant;

    /// Runs frames' worth of listening until `done`, as the window would.
    fn until(app: &mut App, ctx: &egui::Context, what: &str, done: impl Fn(&App) -> bool) {
        let started = Instant::now();
        while !done(app) {
            assert!(started.elapsed() < Duration::from_secs(120), "waited too long for {what}");
            std::thread::sleep(Duration::from_millis(50));
            app.hear(ctx);
        }
    }

    /// The loop device as the app lists it now.
    fn now(app: &mut App, ctx: &egui::Context, device: &Path, what: &str, fits: impl Fn(&Disk) -> bool) -> Disk {
        app.refresh();
        until(app, ctx, what, |a| a.disk(device).is_some_and(&fits));
        app.disk(device).cloned().unwrap()
    }

    fn write(app: &mut App, ctx: &egui::Context, disk: &Disk, image: &Path, sha256: &str) -> Result<u64, Fail> {
        app.open_image(image.to_path_buf());
        app.sha256 = sha256.into();
        app.target = Some(disk.device.clone());
        app.yes(ctx, Dialog::Write(disk.clone()));
        until(app, ctx, "writing", |a| a.writing.is_none() && a.ended.is_some());
        app.ended.take().unwrap().result
    }

    fn sum(path: &Path) -> String {
        let out = Command::new("sha256sum").arg(path).output().unwrap();
        String::from_utf8_lossy(&out.stdout)[..64].to_string()
    }

    fn run(cmd: &str, args: &[&std::ffi::OsStr]) {
        assert!(Command::new(cmd).args(args).status().unwrap().success(), "{cmd}");
    }

    fn start_of(path: &Path, len: usize) -> Vec<u8> {
        use std::io::Read;
        let mut bytes = vec![0; len];
        std::fs::File::open(path).unwrap().read_exact(&mut bytes).unwrap();
        bytes
    }

    /// Writes, verifies, formats and mounts a real loop device through UDisks. Run it as root
    /// with utilities/lib/diskjockey-loop-test.sh, which makes the device and takes it away.
    #[test]
    #[ignore = "needs root and a loop device"]
    fn end_to_end_on_a_loop_device() {
        let device = PathBuf::from(std::env::var("RIVET_DISKJOCKEY_E2E_DEVICE").unwrap());
        let dir = PathBuf::from(std::env::var("RIVET_DISKJOCKEY_E2E_DIR").unwrap());
        // Nothing but a loop device over a file in the test's own folder is ever touched.
        let name = device.file_name().unwrap().to_str().unwrap().to_string();
        assert!(name.starts_with("loop"), "{name} isn't a loop device");
        let backing = dir.join("drive.bin");
        assert_eq!(std::fs::read_to_string(format!("/sys/class/block/{name}/loop/backing_file")).unwrap().trim(), backing.to_str().unwrap());

        let ctx = egui::Context::default();
        let mut app = App::with(&ctx, None);
        app.loops = false;
        let disk = now(&mut app, &ctx, &device, "the device", |_| true);
        assert_eq!(disk.refusal(false), Some(Refusal::Internal));

        // An ext4 filesystem with a file on it, as an image, plain and packed.
        let tree = dir.join("tree");
        std::fs::create_dir_all(&tree).unwrap();
        let noise: Vec<u8> = (0..20_000_000u32).map(|i| (i.wrapping_mul(2654435761) >> 11) as u8).collect();
        std::fs::write(tree.join("noise"), &noise).unwrap();
        let image = dir.join("a.img");
        std::fs::File::create(&image).unwrap().set_len(64 << 20).unwrap();
        run("mkfs.ext4", &["-q".as_ref(), "-L".as_ref(), "IMAGE".as_ref(), "-d".as_ref(), tree.as_os_str(), image.as_os_str()]);
        run("xz", &["-k".as_ref(), "-T0".as_ref(), "-1".as_ref(), image.as_os_str()]);
        run("zstd", &["-q".as_ref(), "-k".as_ref(), image.as_os_str()]);
        let bytes = std::fs::read(&image).unwrap();

        // Refused while loop devices aren't offered, whatever the window says.
        assert_eq!(write(&mut app, &ctx, &disk, &image, ""), Err(Fail::Refused(Refusal::Internal)));
        app.loops = true;

        for packed in ["a.img", "a.img.xz", "a.img.zst"] {
            std::fs::write(&backing, vec![0u8; 96 << 20]).unwrap();
            let disk = now(&mut app, &ctx, &device, "the device", |_| true);
            let file = dir.join(packed);
            assert_eq!(write(&mut app, &ctx, &disk, &file, &sum(&file)), Ok(64 << 20), "{packed}");
            assert_eq!(start_of(&backing, bytes.len()), bytes, "{packed}");
            println!("{packed}: written and verified");
        }

        // What was written mounts, and writing again unmounts it first.
        let disk = now(&mut app, &ctx, &device, "the new filesystem", |d| d.volumes.first().is_some_and(|v| v.label == "IMAGE"));
        let at = PathBuf::from(ops::mount(&disk.volumes[0].object).unwrap());
        assert_eq!(std::fs::read(at.join("noise")).unwrap(), noise);
        let disk = now(&mut app, &ctx, &device, "the mount", |d| d.mounted().count() == 1);
        assert!(disk.volumes[0].used.unwrap() > 20_000_000);
        // An image on the drive itself is refused.
        std::fs::write(at.join("own.img"), b"own").unwrap();
        assert_eq!(write(&mut app, &ctx, &disk, &at.join("own.img"), ""), Err(Fail::ImageOnTarget));
        assert_eq!(write(&mut app, &ctx, &disk, &image, ""), Ok(64 << 20));
        assert!(!at.join("noise").exists());
        println!("mounted, read, refused its own image, unmounted and rewritten");

        let before = start_of(&backing, 1 << 20);
        let disk = now(&mut app, &ctx, &device, "the device", |_| true);
        assert_eq!(write(&mut app, &ctx, &disk, &image, &"0".repeat(64)), Err(Fail::Checksum));
        assert_eq!(start_of(&backing, 1 << 20), before);
        let big = dir.join("big.img");
        std::fs::File::create(&big).unwrap().set_len(200 << 20).unwrap();
        assert_eq!(write(&mut app, &ctx, &disk, &big, ""), Err(Fail::TooBig));
        println!("a wrong checksum and a too-big image wrote nothing");

        for (fs, label) in [("exfat", "Holiday"), ("vfat", "HOLIDAY"), ("ext4", "Holiday")] {
            let disk = now(&mut app, &ctx, &device, "the device", |_| true);
            app.yes(&ctx, Dialog::Format { disk, volume: None, fs, label: label.into() });
            until(&mut app, &ctx, "formatting", |a| a.busy.is_none());
            let disk = now(&mut app, &ctx, &device, fs, |d| d.table == "dos" && d.volumes.first().is_some_and(|v| v.fs == fs && v.number == 1));
            let volume = disk.volumes[0].object.clone();
            assert_eq!(disk.volumes[0].label, label);
            ops::set_label(&volume, "Renamed").unwrap();
            assert!(ops::check(&volume).unwrap(), "{fs}");
            ops::mount(&volume).unwrap();
            let disk = now(&mut app, &ctx, &device, "the new name", |d| d.mounted().count() == 1 && d.volumes[0].label.eq_ignore_ascii_case("renamed"));
            // Formatting one partition unmounts it first.
            app.yes(&ctx, Dialog::Format { disk, volume: Some(volume.clone()), fs, label: "Again".into() });
            until(&mut app, &ctx, "formatting", |a| a.busy.is_none());
            now(&mut app, &ctx, &device, "the partition", |d| d.mounted().count() == 0 && d.volumes.first().is_some_and(|v| v.label.eq_ignore_ascii_case("again")));
            println!("{fs}: formatted, renamed, checked, mounted and formatted again");
        }
    }

    #[test]
    fn the_sample_offers_only_the_usb_drives() {
        let targets: Vec<_> = sample().disks.iter().filter(|d| d.refusal(false).is_none()).map(|d| d.name.clone()).collect();
        assert_eq!(targets, ["SanDisk Ultra", "WD Elements"]);
    }
}
