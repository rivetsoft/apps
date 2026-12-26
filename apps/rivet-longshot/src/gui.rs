//! Rivet Long Shot's window: the picture in the middle, the tools above it, a strip of the folder's
//! pictures below it, and the details at the side. Reading pictures, listing the folder,
//! saving and moving to the trash all run on threads and report back, so a frame never waits.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui::{self, Align, Align2, Color32, Key, Layout, Modifiers, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use rivet_look::a11y::{self, Access, Role};
use rivet_look::chooser::{Ask, Chooser, Filter};
use rivet_look::dialog::{self, Question};
use rivet_look::glyphs::{self, Glyph};
use rivet_look::icons::IconTheme;
use rivet_look::keys::Scope;
use rivet_look::live::{Choice, LiveLook};
use rivet_look::status::{self, Line};
use rivet_look::theme::{r_button, r_lg, r_sm, retro_ink, retro_line};
use rivet_look::{fonts, palette, toolbar};
use rivet_media::stage::{Shown, Stage, Zoom};
use rivet_media::thumbs::Thumbnailer;
use rivet_menu::{AppMenu, Menus, Placement};
use rivet_xdg::launch::{self, DesktopApp};
use rivet_xdg::mime::MimeDb;

use crate::folder::{self, Item, Order};
use crate::keys;
use crate::loader::{Loader, Ready};
use crate::prefs::{Page, Prefs};
use crate::save::{self, How};
use crate::settings::Settings;
use rivet_i18n::{fmt, t};

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-longshot", retro: include_str!("../data/rivet-longshot.svg"), modern: include_str!("../data/rivet-longshot-modern.svg") };

/// What the window opens on.
#[derive(Default)]
pub struct Start {
    pub path: Option<PathBuf>,
    pub order: Order,
    pub slideshow: bool,
}

enum Msg {
    Mime(Arc<MimeDb>),
    Listed { items: Vec<Item>, focus: Option<PathBuf> },
    Apps(Vec<DesktopApp>),
    Saved(PathBuf, Result<(), String>),
    Trashed(Item, usize, Result<PathBuf, String>),
    Restored(Item, usize, Result<(), String>),
    Said(String, bool),
}

/// What waits on the answer to "Save the turned picture?".
#[derive(Clone, Copy, PartialEq, Eq)]
enum Then {
    Go(usize),
    Open,
    OpenFolder,
}

/// What the file picker was asked for.
enum Want {
    Picture,
    Folder,
    /// Where to save a copy of this picture.
    Copy(PathBuf),
}

struct Slideshow {
    next_at: f64,
    paused: bool,
}

pub struct ViewApp {
    pub(crate) look: LiveLook,
    pub(crate) s: Settings,
    shot: Option<rivet_kit::Shot>,
    order: Order,
    items: Vec<Item>,
    idx: usize,
    mime: Option<Arc<MimeDb>>,
    apps: Vec<DesktopApp>,
    loader: Loader,
    stage: Stage,
    thumbs: Thumbnailer,
    /// When the picture shown was first drawn, for its animation.
    anim_start: f64,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    slideshow: Option<Slideshow>,
    fullscreen: bool,
    /// What just happened, floating over the bottom of the window.
    lines: status::Lines,
    /// The picture last moved to the trash, which the line's Undo puts back.
    trashed: Option<(Item, usize, PathBuf)>,
    ask: Option<Then>,
    saving: bool,
    chooser: Chooser<Want>,
    /// Rivet Shell answers in this session (for Set as Wallpaper).
    shell: bool,
    title: String,
    pub(crate) icons: IconTheme,
    pub(crate) prefs: Prefs,
    /// Quick Actions (Ctrl+Shift+P).
    actions: Option<rivet_look::quick::QuickPanel>,
    appmenu: AppMenu,
    /// Drops are taken (started once the window exists).
    drops: bool,
    checking: bool,
    /// How wide the top bar's buttons on the right were last frame, so the picture's name and
    /// count leave them room.
    bar_right: f32,
}

/// A time on this computer's clock, the person's way: "Nov 27, 2026, 1:05 PM".
fn local_time(t: std::time::SystemTime) -> String {
    let t: chrono::DateTime<chrono::Local> = t.into();
    t!("details-changed-value", date = fmt::date(&t), time = fmt::time(&t))
}

/// Rivet Shell's socket in this session, as the shell itself names it.
fn shell_running() -> bool {
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let display = std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "wayland-0".into());
    std::os::unix::net::UnixStream::connect(dir.join(format!("rivet-shell-{}.sock", display.replace('/', "_")))).is_ok()
}

fn env_on(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| !v.is_empty() && v != "0")
}

impl ViewApp {
    pub fn new(cc: &eframe::CreationContext, start: Start, screenshot: Option<PathBuf>) -> ViewApp {
        let (tx, rx) = channel();
        let checking = screenshot.is_some();
        let mut s = if checking { Settings::default() } else { Settings::load() };
        let ctx = cc.egui_ctx.clone();
        let mut app = ViewApp {
            look: LiveLook::new(),
            shot: screenshot.map(rivet_kit::Shot::new),
            order: start.order,
            items: Vec::new(),
            idx: 0,
            mime: None,
            apps: Vec::new(),
            loader: Loader::new(&ctx),
            stage: Stage::default(),
            thumbs: Thumbnailer::new(ctx.clone()),
            anim_start: 0.0,
            tx,
            rx,
            slideshow: None,
            fullscreen: false,
            lines: status::Lines::new(),
            trashed: None,
            ask: None,
            saving: false,
            chooser: Chooser::default(),
            shell: !checking && shell_running(),
            title: String::new(),
            icons: IconTheme::new(""),
            prefs: Prefs::new(),
            actions: None,
            appmenu: if checking { AppMenu::inert() } else { AppMenu::start() },
            drops: false,
            checking,
            bar_right: 0.0,
            s: Settings::default(),
        };
        let mut path = start.path;
        if checking {
            // Screenshot runs: the made-up pictures, and the scene the variables ask for.
            s.details = env_on("RIVET_LONGSHOT_DETAILS");
            s.strip = !env_on("RIVET_LONGSHOT_NO_STRIP");
            // Test hook: RIVET_LONGSHOT_THEME=light or dark.
            if let Ok(theme) = std::env::var("RIVET_LONGSHOT_THEME") {
                s.look.for_shot(&theme);
            }
            // Test hook: RIVET_LONGSHOT_PREFS=appearance, keyboard or about opens Preferences.
            if let Ok(p) = std::env::var("RIVET_LONGSHOT_PREFS") {
                app.open_prefs(Page::from_name(&p));
            }
            app.shell = true;
            if path.is_none() && !env_on("RIVET_LONGSHOT_EMPTY") {
                let dir = rivet_xdg::places::home().join("Pictures/Coast trip");
                match crate::demo::make(&dir) {
                    Ok(made) => {
                        let pick = std::env::var("RIVET_LONGSHOT_PICK").ok().and_then(|n| n.parse::<usize>().ok()).unwrap_or(1);
                        path = made.get(pick.min(made.len().saturating_sub(1))).cloned();
                    }
                    Err(e) => eprintln!("rivet-longshot: {}", t!("error-samples", error = e.to_string())),
                }
            }
        }
        app.s = s;
        // The desktop's file types (for the details and the thumbnails), then the folder.
        {
            let tx = app.tx.clone();
            let ctx = ctx.clone();
            let (path, order) = (path.clone(), app.order);
            std::thread::spawn(move || {
                let db = Arc::new(MimeDb::load());
                let _ = tx.send(Msg::Mime(db.clone()));
                if let Some(p) = path {
                    let (dir, focus) = if p.is_dir() { (p.clone(), None) } else { (p.parent().map(PathBuf::from).unwrap_or_default(), Some(p.clone())) };
                    let items = folder::list(&dir, focus.as_deref(), order, &db);
                    let _ = tx.send(Msg::Listed { items, focus });
                }
                ctx.request_repaint();
            });
        }
        if !checking {
            let tx = app.tx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(Msg::Apps(launch::all_apps()));
            });
        }
        if let Some(p) = path.filter(|p| p.is_file()) {
            app.items = vec![Item::of(&p, None)];
        }
        if start.slideshow || (checking && env_on("RIVET_LONGSHOT_SLIDESHOW")) {
            app.start_slideshow(&ctx);
        }
        if checking {
            match std::env::var("RIVET_LONGSHOT_ZOOM").as_deref() {
                Ok("100") => app.stage.actual_size(),
                Ok(z) => {
                    if let Ok(f) = z.parse::<f32>() {
                        app.stage.zoom = Zoom::Scale(f);
                    }
                }
                Err(_) => {}
            }
            if env_on("RIVET_LONGSHOT_TURN") {
                app.stage.turn_right();
            }
            // Test hook: RIVET_LONGSHOT_ASK shows the question asked before leaving a turned picture.
            if env_on("RIVET_LONGSHOT_ASK") {
                app.stage.turn_right();
                app.ask = Some(Then::Go(0));
            }
        }
        app
    }

    fn choice(&self) -> Choice {
        self.s.look.choice()
    }

    fn current(&self) -> Option<&Item> {
        self.items.get(self.idx)
    }

    fn say(&mut self, ctx: &egui::Context, text: impl Into<String>, bad: bool) {
        self.lines.say(ctx, if bad { Line::problem(text, "", "") } else { Line::done(text) });
    }

    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Mime(db) => {
                    for it in &mut self.items {
                        if let Some(m) = db.guess_by_name(&it.path) {
                            it.mime = m;
                        }
                    }
                    self.mime = Some(db);
                }
                Msg::Listed { items, focus } => {
                    let keep = focus.or_else(|| self.current().map(|i| i.path.clone()));
                    let mut items = items;
                    let at = keep.as_ref().and_then(|k| items.iter().position(|i| &i.path == k));
                    let idx = match (at, keep) {
                        (Some(i), _) => i,
                        // Opened by a name that doesn't look like a picture: show it all the same.
                        (None, Some(k)) if k.is_file() => {
                            items.insert(0, Item::of(&k, self.mime.as_deref()));
                            0
                        }
                        _ => 0,
                    };
                    let changed = self.current().map(|i| i.path.clone()) != items.get(idx).map(|i| i.path.clone());
                    self.items = items;
                    self.idx = idx;
                    if changed {
                        self.stage.reset();
                        self.anim_start = ctx.input(|i| i.time);
                    }
                }
                Msg::Apps(apps) => self.apps = apps,
                Msg::Saved(path, r) => {
                    self.saving = false;
                    match r {
                        Ok(()) => {
                            self.loader.forget(&path);
                            if let Some(it) = self.items.iter_mut().find(|i| i.path == path) {
                                *it = Item::of(&path, self.mime.as_deref());
                            }
                            if self.current().is_some_and(|i| i.path == path) {
                                self.stage.reset();
                            }
                            self.say(ctx, t!("said-saved-turned"), false);
                        }
                        Err(e) => self.say(ctx, e, true),
                    }
                }
                Msg::Trashed(item, at, r) => match r {
                    Ok(trashed) => {
                        if let Some(i) = self.items.iter().position(|i| i.path == item.path) {
                            self.items.remove(i);
                            if self.idx >= self.items.len() {
                                self.idx = self.items.len().saturating_sub(1);
                            }
                            self.stage.reset();
                            self.anim_start = ctx.input(|i| i.time);
                        }
                        self.loader.forget(&item.path);
                        self.lines.say(ctx, Line::undo(t!("said-trashed", name = item.name.as_str())));
                        self.trashed = Some((item, at, trashed));
                    }
                    Err(e) => self.say(ctx, e, true),
                },
                Msg::Restored(item, at, r) => match r {
                    Ok(()) => {
                        let at = at.min(self.items.len());
                        self.items.insert(at, item);
                        self.idx = at;
                        self.stage.reset();
                        self.lines.clear("");
                    }
                    Err(e) => self.say(ctx, e, true),
                },
                Msg::Said(text, bad) => self.say(ctx, text, bad),
            }
        }
    }

    /// Open a picture (or a folder's first) and list the rest of its folder.
    fn open(&mut self, ctx: &egui::Context, p: PathBuf) {
        let (dir, focus) = if p.is_dir() { (p.clone(), None) } else { (p.parent().map(PathBuf::from).unwrap_or_default(), Some(p.clone())) };
        if let Some(f) = &focus {
            self.items = vec![Item::of(f, self.mime.as_deref())];
            self.idx = 0;
        }
        self.stage.reset();
        self.anim_start = ctx.input(|i| i.time);
        let (tx, order, db, c) = (self.tx.clone(), self.order, self.mime.clone(), ctx.clone());
        std::thread::spawn(move || {
            let db = db.unwrap_or_else(|| Arc::new(MimeDb::load()));
            let items = folder::list(&dir, focus.as_deref(), order, &db);
            let _ = tx.send(Msg::Listed { items, focus });
            c.request_repaint();
        });
    }

    /// Ask for a picture, or with `folder` a folder, to open.
    fn pick(&mut self, folder: bool) {
        if self.turn_pending() {
            self.ask = Some(if folder { Then::OpenFolder } else { Then::Open });
            return;
        }
        let start = self.current().and_then(|i| i.path.parent().map(PathBuf::from));
        let (want, ask) = if folder {
            (Want::Folder, Ask::folder(t!("picker-open-folder")))
        } else {
            let pictures = Filter::new(t!("picker-pictures")).exts(rivet_media::picture::EXTENSIONS).mimes(rivet_media::picture::MIME_TYPES);
            (Want::Picture, Ask::open(t!("picker-open-picture")).filter(pictures).filter(Filter::all()))
        };
        self.chooser.ask(want, ask.in_folder(start.as_deref()));
    }

    /// Ask where to save a copy of the picture shown.
    fn ask_copy(&mut self) {
        let Some(item) = self.current().cloned() else { return };
        let mut ask = Ask::save(t!("picker-save-copy"), &item.name).in_folder(item.path.parent());
        if let Some(ext) = item.path.extension().and_then(|e| e.to_str()) {
            ask = ask.filter(Filter::new(&t!("picker-kind-pictures", kind = ext.to_uppercase())).exts(&[ext])).filter(Filter::all());
        }
        self.chooser.ask(Want::Copy(item.path), ask);
    }

    /// What the file picker answered.
    fn chosen(&mut self, ctx: &egui::Context, want: Want, paths: Vec<PathBuf>) {
        let Some(path) = paths.into_iter().next() else { return };
        match want {
            Want::Picture | Want::Folder => self.open(ctx, path),
            Want::Copy(from) => {
                if path == from {
                    return;
                }
                let (tx, c) = (self.tx.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    let _ = tx.send(match std::fs::copy(&from, &path) {
                        Ok(_) => Msg::Said(t!("said-copy-saved", name = name.as_str()), false),
                        Err(e) => Msg::Said(t!("error-copy-save", name = name.as_str(), error = e.to_string()), true),
                    });
                    c.request_repaint();
                });
            }
        }
    }

    /// The picture shown, when it's been read.
    fn ready(&mut self) -> Option<Arc<Ready>> {
        let p = self.current()?.path.clone();
        self.loader.get(&p)
    }

    /// How saving the turn would go, when the picture is turned.
    fn how_to_save(&mut self) -> Option<How> {
        if self.stage.orient.is_none() {
            return None;
        }
        let animated = self.ready().is_some_and(|r| r.animated());
        Some(save::how(&self.current()?.path, animated))
    }

    /// Turned in a way that could be saved, and not saved yet.
    fn turn_pending(&mut self) -> bool {
        self.how_to_save().is_some_and(|h| h != How::No)
    }

    fn go(&mut self, ctx: &egui::Context, to: usize) {
        if to >= self.items.len() || to == self.idx {
            return;
        }
        if self.turn_pending() {
            self.ask = Some(Then::Go(to));
            return;
        }
        self.idx = to;
        self.stage.reset();
        self.anim_start = ctx.input(|i| i.time);
    }

    fn step(&mut self, ctx: &egui::Context, by: isize) {
        let n = self.items.len() as isize;
        if n == 0 {
            return;
        }
        let to = self.idx as isize + by;
        if (0..n).contains(&to) {
            self.go(ctx, to as usize);
        }
    }

    fn save_turn(&mut self, ctx: &egui::Context) {
        let (Some(item), Some(ready)) = (self.current().cloned(), self.ready()) else { return };
        if self.saving {
            return;
        }
        self.saving = true;
        let (tx, c, turn, had, animated) = (self.tx.clone(), ctx.clone(), self.stage.orient, ready.orient, ready.animated());
        std::thread::spawn(move || {
            let r = save::save(&item.path, had, turn, animated);
            let _ = tx.send(Msg::Saved(item.path, r));
            c.request_repaint();
        });
    }

    fn trash(&mut self, ctx: &egui::Context) {
        let Some(item) = self.current().cloned() else { return };
        let (tx, c, at) = (self.tx.clone(), ctx.clone(), self.idx);
        std::thread::spawn(move || {
            let r = rivet_xdg::trash::trash(&item.path).map_err(|e| t!("error-trash", name = item.name.as_str(), error = e.to_string()));
            let _ = tx.send(Msg::Trashed(item, at, r));
            c.request_repaint();
        });
    }

    /// Take a picture back out of the trash, to where it was.
    fn restore(&mut self, ctx: &egui::Context, item: Item, at: usize, trashed: PathBuf) {
        let (tx, c) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let r = if item.path.exists() {
                Err(t!("error-restore-taken", name = item.name.as_str()))
            } else {
                std::fs::rename(&trashed, &item.path).map_err(|e| t!("error-restore", name = item.name.as_str(), error = e.to_string())).map(|()| {
                    if let (Some(files), Some(name)) = (trashed.parent(), trashed.file_name()) {
                        let info = files.with_file_name("info").join(format!("{}.trashinfo", name.to_string_lossy()));
                        let _ = std::fs::remove_file(info);
                    }
                })
            };
            let _ = tx.send(Msg::Restored(item, at, r));
            c.request_repaint();
        });
    }

    /// Put the picture on the clipboard: the file itself for the kinds every app reads, else
    /// the picture as a PNG.
    fn copy(&mut self, ctx: &egui::Context) {
        let Some(item) = self.current().cloned() else { return };
        let (tx, c) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let r = copy_picture(&item, &c);
            let _ = tx.send(match r {
                Ok(()) => Msg::Said(t!("said-copied", name = item.name.as_str()), false),
                Err(e) => Msg::Said(e, true),
            });
            c.request_repaint();
        });
    }

    fn set_wallpaper(&mut self, ctx: &egui::Context) {
        let Some(item) = self.current().cloned() else { return };
        let shell = launch::rivet_program("rivet-shell").unwrap_or_else(|| PathBuf::from("rivet-shell"));
        let args = ["msg".to_string(), "wallpaper".into(), item.path.to_string_lossy().to_string()];
        match launch::spawn(&shell, &args) {
            Ok(()) => self.say(ctx, t!("said-wallpaper", name = item.name.as_str()), false),
            Err(_) => self.say(ctx, t!("error-wallpaper"), true),
        }
    }

    fn start_slideshow(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        self.slideshow = Some(Slideshow { next_at: now + self.s.slideshow_seconds as f64, paused: false });
        self.stage.fit();
        if self.shot.is_none() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
        }
    }

    fn stop_slideshow(&mut self, ctx: &egui::Context) {
        if self.slideshow.take().is_some() && !self.fullscreen {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
        }
    }

    fn toggle_fullscreen(&mut self, ctx: &egui::Context) {
        self.fullscreen = !self.fullscreen;
        if self.slideshow.is_none() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.ask.is_some() || rivet_look::crash::showing(ctx, &crate::CRASH) || self.chooser.busy() {
            return;
        }
        if self.appmenu.keys(ctx) {
            return;
        }
        // Keys typed into a field (a menu's) are the field's.
        let typing = ctx.memory(|m| m.focused().is_some());
        let take = |m: Modifiers, k: Key| !typing && ctx.input_mut(|i| rivet_look::keys::take(i, m, k));
        if self.slideshow.is_some() && take(Modifiers::NONE, Key::Escape) {
            self.stop_slideshow(ctx);
            return;
        }
        if let Some(sl) = &mut self.slideshow
            && take(Modifiers::NONE, Key::Space)
        {
            sl.paused = !sl.paused;
            sl.next_at = ctx.input(|i| i.time) + self.s.slideshow_seconds as f64;
        }
        if self.fullscreen && take(Modifiers::NONE, Key::Escape) {
            self.toggle_fullscreen(ctx);
        }
        let hits = self.s.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => !typing,
            Scope::Text => false,
        });
        for id in hits {
            self.act(ctx, id);
        }
        // Ctrl+C comes as a Copy event, not as the key.
        if !typing && ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))) {
            self.copy(ctx);
        }
    }

    /// Do what an action does: from a key, a menu, a toolbar button or Quick Actions.
    fn act(&mut self, ctx: &egui::Context, id: &str) {
        let has = self.current().is_some();
        match id {
            "open" => self.pick(false),
            "open_folder" => self.pick(true),
            "save" if self.turn_pending() => self.save_turn(ctx),
            "save_as" if has => self.ask_copy(),
            "set_wallpaper" if has && self.shell => self.set_wallpaper(ctx),
            "trash" if has => self.trash(ctx),
            "close_window" | "quit" => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            "turn_left" if has => self.stage.turn_left(),
            "turn_right" if has => self.stage.turn_right(),
            "flip_across" if has => self.stage.flip_across(),
            "flip_down" if has => self.stage.flip_down(),
            "preferences" => self.open_prefs(Page::Appearance),
            "previous" => self.step(ctx, -1),
            "next" => self.step(ctx, 1),
            "first" => self.go(ctx, 0),
            "last" => self.go(ctx, self.items.len().saturating_sub(1)),
            "zoom_in" => self.stage.zoom_by(1.25),
            "zoom_out" => self.stage.zoom_by(0.8),
            "fit" => self.stage.fit(),
            "actual_size" => self.stage.actual_size(),
            "details" => self.toggle_details(),
            "strip" => {
                self.s.strip = !self.s.strip;
                self.s.save();
            }
            "full_screen" => self.toggle_fullscreen(ctx),
            "slideshow" if self.slideshow.is_some() => self.stop_slideshow(ctx),
            "slideshow" if has => self.start_slideshow(ctx),
            "menu_bar" => self.toggle_menubar(),
            "quick_actions" => self.actions = Some(rivet_look::quick::QuickPanel::new()),
            "keyboard_shortcuts" => self.open_prefs(Page::Keyboard),
            "about" => self.open_prefs(Page::About),
            _ => {}
        }
    }

    /// Quick Actions: every action, with its keys now.
    fn actions_panel(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.actions.take() else { return };
        let (details, strip, bar) = (self.s.details, self.s.strip, self.s.show_menubar);
        let state = |a: &rivet_look::keys::Action| match a.id {
            "details" => Some(details),
            "strip" => Some(strip),
            "menu_bar" => Some(bar),
            _ => None,
        };
        let leave_out: &[&str] = if self.shell { &["quick_actions"] } else { &["quick_actions", "set_wallpaper"] };
        match rivet_look::keys::quick_actions(ctx, &mut panel, &self.s.keys, leave_out, state) {
            Some(rivet_look::keys::Quick::Run(id)) => self.act(ctx, id),
            Some(rivet_look::keys::Quick::Close) => {}
            None => self.actions = Some(panel),
        }
    }

    /// The flip button's tip: H flips across, V top to bottom, with the keys they have now.
    fn flip_tip(&self) -> String {
        let (h, v) = (self.s.keys.shown(&keys::FLIP_ACROSS), self.s.keys.shown(&keys::FLIP_DOWN));
        match (h.is_empty(), v.is_empty()) {
            (false, false) => t!("tip-flip-keys", across = h, down = v),
            (false, true) => t!("tip-flip-key", across = h),
            _ => t!("tip-flip").to_string(),
        }
    }

    /// The zoom level's tip, with the keys that fit the window and show the actual size now.
    fn zoom_tip(&self) -> String {
        let (fit, one) = (self.s.keys.shown(&keys::FIT), self.s.keys.shown(&keys::ACTUAL_SIZE));
        match (fit.is_empty(), one.is_empty()) {
            (false, false) => t!("tip-zoom-keys", fit = fit, actual = one),
            (false, true) => t!("tip-zoom-fit-key", fit = fit),
            (true, false) => t!("tip-zoom-actual-key", actual = one),
            (true, true) => t!("tip-zoom").to_string(),
        }
    }

    /// A tooltip's words, with the action's key now after them when it has one.
    fn tip(&self, text: &str, a: &rivet_look::keys::Action) -> String {
        match self.s.keys.shown(a) {
            k if k.is_empty() => text.to_string(),
            k => t!("tip-with-keys", tip = text, keys = k),
        }
    }

    // ------------------------------------------------------------------ the bars

    fn tool_button(ui: &mut egui::Ui, g: Glyph, tip: &str, enabled: bool, on: bool) -> bool {
        toolbar::icon_button(ui, g, "", tip, enabled, on, true, toolbar::BUTTON).clicked()
    }

    fn divider(ui: &mut egui::Ui) {
        ui.add(egui::Separator::default().spacing(8.0).shrink(7.0));
    }

    fn toggle_details(&mut self) {
        self.s.details = !self.s.details;
        self.s.save();
    }

    fn toggle_menubar(&mut self) {
        self.s.show_menubar = !self.s.show_menubar;
        self.s.save();
    }

    fn top_bar(&mut self, ui: &mut egui::Ui, hamburger: bool) {
        let ctx = ui.ctx().clone();
        let has = self.current().is_some();
        let (n, idx) = (self.items.len(), self.idx);
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            if Self::tool_button(ui, Glyph::Open, &self.tip(t!("tip-open"), &keys::OPEN), true, false) {
                self.pick(false);
            }
            Self::divider(ui);
            if Self::tool_button(ui, Glyph::Back, &self.tip(t!("tip-previous"), &keys::PREVIOUS), idx > 0, false) {
                self.step(&ctx, -1);
            }
            if Self::tool_button(ui, Glyph::Forward, &self.tip(t!("tip-next"), &keys::NEXT), idx + 1 < n, false) {
                self.step(&ctx, 1);
            }
            ui.add_space(8.0);
            if let Some(item) = self.current().cloned() {
                let v = ui.visuals().clone();
                let count = t!("count", place = idx + 1, total = n);
                let font = egui::TextStyle::Body.resolve(ui.style());
                let count_w = ui.painter().layout_no_wrap(count.clone(), font, v.weak_text_color()).size().x;
                let room = ui.available_width() - self.bar_right - toolbar::GROUP_GAP;
                if room >= count_w {
                    let name_w = room - count_w - 4.0 - ui.spacing().item_spacing.x;
                    if name_w >= 24.0 {
                        ui.scope(|ui| {
                            ui.set_max_width(name_w);
                            ui.add(egui::Label::new(RichText::new(&item.name).strong().color(v.strong_text_color())).truncate());
                        });
                        ui.add_space(4.0);
                    }
                    ui.label(RichText::new(count).color(v.weak_text_color()));
                }
            }
            let right = ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                if hamburger {
                    rivet_menu::hamburger(ui, t!("menu-button"), |m| self.menus(m, &ctx));
                    ui.add_space(toolbar::GROUP_GAP);
                }
                if Self::tool_button(ui, Glyph::Info, &self.tip(t!("tip-details"), &keys::DETAILS), has, false) {
                    self.toggle_details();
                }
                if Self::tool_button(ui, Glyph::Play, &self.tip(t!("tip-slideshow"), &keys::SLIDESHOW), has, false) {
                    self.start_slideshow(&ctx);
                }
                Self::divider(ui);
                if Self::tool_button(ui, Glyph::Flip, &self.flip_tip(), has, false) {
                    self.stage.flip_across();
                }
                if Self::tool_button(ui, Glyph::RotateRight, &self.tip(t!("tip-turn-right"), &keys::TURN_RIGHT), has, false) {
                    self.stage.turn_right();
                }
                if Self::tool_button(ui, Glyph::RotateLeft, &self.tip(t!("tip-turn-left"), &keys::TURN_LEFT), has, false) {
                    self.stage.turn_left();
                }
                Self::divider(ui);
                if Self::tool_button(ui, Glyph::ZoomIn, &self.tip(t!("tip-zoom-in"), &keys::ZOOM_IN), has, false) {
                    self.stage.zoom_by(1.25);
                }
                let pct = match (self.stage.zoom, self.stage.shown_scale()) {
                    (Zoom::Fit, _) => t!("zoom-fit").to_string(),
                    (_, Some(s)) => t!("zoom-percent", percent = (s * 100.0).round() as i64),
                    _ => t!("zoom-fit").to_string(),
                };
                let zoom_name = t!("zoom-name", level = pct.as_str());
                let b = egui::Button::new(pct).frame(false).min_size(Vec2::new(52.0, 28.0));
                if ui.add_enabled(has, b).accessible_name(zoom_name).on_hover_text(self.zoom_tip()).clicked() {
                    if self.stage.zoom == Zoom::Fit {
                        self.stage.actual_size();
                    } else {
                        self.stage.fit();
                    }
                }
                if Self::tool_button(ui, Glyph::ZoomOut, &self.tip(t!("tip-zoom-out"), &keys::ZOOM_OUT), has, false) {
                    self.stage.zoom_by(0.8);
                }
                ui.min_rect().width()
            });
            if (right.inner - self.bar_right).abs() > 0.5 {
                self.bar_right = right.inner;
                ctx.request_repaint();
            }
        });
    }

    /// The menus, written once: drawn as the menu bar, under the toolbar's menu button, or shown
    /// on Rivet Shell's panel.
    fn menus(&mut self, m: &mut Menus, ctx: &egui::Context) {
        let has = self.current().is_some();
        let (n, idx) = (self.items.len(), self.idx);
        let run = |this: &mut ViewApp, m: &mut Menus, a: &rivet_look::keys::Action, on: bool| {
            if m.action(&this.s.keys, a, on) {
                this.act(ctx, a.id);
            }
        };
        let check = |this: &mut ViewApp, m: &mut Menus, a: &rivet_look::keys::Action, on: bool| {
            if m.action_check(&this.s.keys, a, on) {
                this.act(ctx, a.id);
            }
        };
        m.menu(t!("menu-file"), |m| {
            run(self, m, &keys::OPEN, true);
            run(self, m, &keys::OPEN_FOLDER, true);
            if let Some(cur) = self.current().cloned() {
                let choices: Vec<DesktopApp> = launch::apps_for(&self.apps, &cur.mime).into_iter().filter(|a| a.id != "rivet-longshot.desktop").cloned().collect();
                if !choices.is_empty() {
                    m.menu(t!("menu-open-with"), |m| {
                        for a in &choices {
                            if m.item(&a.name, "", true)
                                && let Err(e) = launch::launch_app(a, std::slice::from_ref(&cur.path))
                            {
                                self.say(ctx, e, true);
                            }
                        }
                    });
                }
            }
            m.separator();
            let pending = self.turn_pending();
            run(self, m, &keys::SAVE, pending);
            run(self, m, &keys::SAVE_COPY, has);
            if m.item(t!("menu-copy"), "Ctrl+C", has) {
                self.copy(ctx);
            }
            if self.shell {
                run(self, m, &keys::WALLPAPER, has);
            }
            run(self, m, &keys::TRASH, has);
            m.separator();
            run(self, m, &keys::CLOSE_WINDOW, true);
            run(self, m, &keys::QUIT, true);
        });
        m.menu(t!("menu-edit"), |m| {
            run(self, m, &keys::TURN_LEFT, has);
            run(self, m, &keys::TURN_RIGHT, has);
            run(self, m, &keys::FLIP_ACROSS, has);
            run(self, m, &keys::FLIP_DOWN, has);
            m.separator();
            run(self, m, &keys::PREFERENCES, true);
        });
        m.menu(t!("menu-view"), |m| {
            run(self, m, &keys::PREVIOUS, idx > 0);
            run(self, m, &keys::NEXT, idx + 1 < n);
            run(self, m, &keys::FIRST, idx > 0);
            run(self, m, &keys::LAST, idx + 1 < n);
            m.separator();
            run(self, m, &keys::ZOOM_IN, has);
            run(self, m, &keys::ZOOM_OUT, has);
            run(self, m, &keys::FIT, has);
            run(self, m, &keys::ACTUAL_SIZE, has);
            m.separator();
            let (details, strip) = (self.s.details, self.s.strip);
            check(self, m, &keys::DETAILS, details);
            check(self, m, &keys::STRIP, strip);
            run(self, m, &keys::FULL_SCREEN, has);
            run(self, m, &keys::SLIDESHOW, has);
            m.menu(t!("menu-slideshow-speed"), |m| {
                for secs in [3, 5, 10, 20] {
                    if m.radio(&t!("menu-every-seconds", seconds = secs), "", self.s.slideshow_seconds == secs) {
                        self.s.slideshow_seconds = secs;
                        self.s.save();
                    }
                }
            });
            if !m.recording() {
                m.separator();
                let bar = self.s.show_menubar;
                check(self, m, &keys::MENU_BAR, bar);
            }
            m.separator();
            run(self, m, &keys::QUICK_ACTIONS, true);
        });
        m.menu(t!("menu-help"), |m| {
            run(self, m, &keys::KEYBOARD_SHORTCUTS, true);
            run(self, m, &keys::ABOUT, true);
        });
    }

    /// The folder's pictures along the bottom, the one shown in the middle.
    fn strip(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let (cell, gap) = (Vec2::new(76.0, 56.0), 6.0);
        let (area, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), cell.y), Sense::hover());
        let fit = (((area.width() + gap) / (cell.x + gap)) as usize).max(1);
        let n = self.items.len();
        let first = if n <= fit { 0 } else { self.idx.saturating_sub(fit / 2).min(n - fit) };
        let shown = fit.min(n);
        let total = shown as f32 * (cell.x + gap) - gap;
        let mut x = area.center().x - total / 2.0;
        let px = (cell.y * ctx.pixels_per_point() * 1.4) as u32;
        let mut go = None;
        let retro = rivet_look::style::retro(&ctx);
        ui.scope_builder(a11y::area(Role::ListBox, t!("strip-name")), |ui| {
            for i in first..first + shown {
                let it = &self.items[i];
                let r = Rect::from_min_size(Pos2::new(x, area.top()), cell);
                x += cell.x + gap;
                let resp = ui.interact(r, ui.scope_id().with(("strip", i)), Sense::CLICK).role(Role::ListBoxOption, &it.name).selected(i == self.idx);
                // Retro: the one shown has a hard shadow; every one has square corners and an ink outline.
                let corner = if retro { r_button() } else { r_sm() };
                if i == self.idx {
                    rivet_look::theme::paint_selected(ui.painter(), r.expand(4.0), corner, &v, v.panel_fill, false);
                }
                ui.painter().rect_filled(r, corner, palette::mix(v.panel_fill, v.extreme_bg_color, 0.6));
                if let Some(t) = self.thumbs.get(&it.path, it.size, &it.mime, it.modified, px) {
                    let size = t.size_vec2();
                    let scale = (cell.x / size.x).max(cell.y / size.y);
                    let uv_w = (cell.x / (size.x * scale)).min(1.0);
                    let uv_h = (cell.y / (size.y * scale)).min(1.0);
                    let uv = Rect::from_center_size(Pos2::new(0.5, 0.5), Vec2::new(uv_w, uv_h));
                    egui::Image::from_texture(&t).uv(uv).corner_radius(corner).paint_at(ui, r);
                } else {
                    glyphs::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(18.0)), Glyph::Picture, v.weak_text_color());
                }
                if i != self.idx && resp.hovered() {
                    ui.painter().rect_stroke(r, corner, Stroke::new(1.0, v.text_color().gamma_multiply(0.5)), egui::StrokeKind::Inside);
                } else if i != self.idx {
                    ui.painter().rect_filled(r, corner, Color32::from_black_alpha(60));
                }
                if retro {
                    ui.painter().rect_stroke(r, corner, Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Inside);
                }
                if resp.on_hover_text(&it.name).clicked() {
                    go = Some(i);
                }
            }
        });
        if let Some(i) = go {
            self.go(&ctx, i);
        }
    }

    /// The details panel's width: its longest label beside room for a date or a lens on one line,
    /// and never narrower than a sidebar. Longer values, such as a deep folder, still wrap.
    fn details_width(&mut self, ctx: &egui::Context) -> f32 {
        const VALUE: f32 = 180.0;
        // The panel's and the card's margins, the grid's gap and Retro's shadow.
        (self.details_label_width(ctx) + VALUE + 24.0 + 24.0 + 12.0 + 5.0).clamp(rivet_look::sidebar::TREE_WIDTH, 400.0)
    }

    /// The widest label the details show for this picture, so both cards line up their values.
    fn details_label_width(&mut self, ctx: &egui::Context) -> f32 {
        let font = egui::TextStyle::Body.resolve(&ctx.global_style());
        let mut labels: Vec<String> = [t!("details-size"), t!("details-kind"), t!("details-color"), t!("details-frames"), t!("details-file-size"), t!("details-changed"), t!("details-folder")].iter().map(|l| l.to_string()).collect();
        if let Some(r) = self.ready() {
            labels.extend(r.exif.iter().map(|(k, _)| k.clone()));
        }
        labels.into_iter().map(|l| ctx.fonts_mut(|f| f.layout_no_wrap(l, font.clone(), Color32::WHITE).size().x)).fold(0.0, f32::max)
    }

    fn details(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let Some(item) = self.current().cloned() else { return };
        let ready = self.ready();
        let card = palette::mix(v.panel_fill, v.extreme_bg_color, 0.5);
        let retro = rivet_look::style::retro(ui.ctx());
        let label_w = self.details_label_width(ui.ctx());
        // Retro's rows sit a little closer, as its taller cards and tags take the room.
        let row_gap = if retro { 5.0 } else { 7.0 };
        let section = |ui: &mut egui::Ui, title: &str, i: usize, rows: &[(String, String)]| {
            ui.add_space(10.0);
            // Retro: the heading is a tag, and the card a sticker with room left for its shadow.
            if retro {
                rivet_look::ink::tag_heading(ui, title, 13.0, rivet_look::style::drawn(ui.ctx()).bold(i), i);
            } else {
                ui.label(RichText::new(title.to_uppercase()).small().strong().color(v.weak_text_color()));
            }
            ui.add_space(4.0);
            let frame = rivet_look::ink::framed(egui::Frame::new().fill(card).corner_radius(rivet_look::theme::r_md()), &v);
            frame.inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                ui.set_width(ui.available_width() - if retro { 5.0 } else { 0.0 });
                egui::Grid::new(title).num_columns(2).min_col_width(label_w).spacing(Vec2::new(12.0, row_gap)).show(ui, |ui| {
                    for (k, val) in rows {
                        ui.label(RichText::new(k).color(v.weak_text_color()));
                        ui.add(egui::Label::new(RichText::new(val).color(v.strong_text_color())).wrap());
                        ui.end_row();
                    }
                });
            });
        };
        ui.add_space(4.0);
        ui.add(egui::Label::new(RichText::new(&item.name).size(fonts::ui_font(16.0).size).strong().color(v.strong_text_color())).wrap());
        let kind = self.mime.as_ref().map(|db| db.describe(&item.mime)).unwrap_or_default();
        ui.label(RichText::new(t!("details-kind-size", kind = kind, size = fmt::size(item.size))).color(v.weak_text_color()));
        let mut rows: Vec<(String, String)> = Vec::new();
        if let Some(r) = &ready {
            rows.push((t!("details-size").into(), t!("details-pixels", width = r.width, height = r.height)));
            rows.push((t!("details-kind").into(), r.format.clone()));
            if let Some(c) = &r.color {
                rows.push((t!("details-color").into(), c.clone()));
            }
            if r.animated() {
                rows.push((t!("details-frames").into(), t!("details-frames-value", frames = r.frames.len(), seconds = fmt::decimal(r.length().as_secs_f64(), 1))));
            }
        }
        rows.push((t!("details-file-size").into(), fmt::size(item.size)));
        if let Some(m) = item.modified {
            rows.push((t!("details-changed").into(), local_time(m)));
        }
        if let Some(d) = item.path.parent() {
            rows.push((t!("details-folder").into(), rivet_xdg::text::tidy_path(d)));
        }
        section(ui, t!("details-picture"), 0, &rows);
        if let Some(r) = &ready
            && !r.exif.is_empty()
        {
            section(ui, t!("details-camera"), 1, &r.exif);
        }
    }

    // ------------------------------------------------------------------ the picture

    fn picture(&mut self, ui: &mut egui::Ui, chrome: bool) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let area = ui.max_rect();
        let now = ctx.input(|i| i.time);
        let bg = if chrome { palette::mix(v.panel_fill, v.extreme_bg_color, 0.6) } else { palette::mix(v.extreme_bg_color, Color32::BLACK, 0.6) };
        // Retro: the picture's area is a box with square corners and an ink outline, inside a
        // margin wide enough for its hard shadow.
        let retro = rivet_look::style::retro(&ctx);
        let area = if retro && chrome { Rect::from_min_max(area.min, area.max - Vec2::splat(5.0)) } else { area };
        if retro && chrome {
            ui.painter().rect_filled(area.translate(Vec2::splat(5.0)), r_button(), retro_ink(&v));
            ui.painter().rect_filled(area, r_button(), bg);
            ui.painter().rect_stroke(area, r_button(), Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Inside);
        } else {
            ui.painter().rect_filled(area, if chrome { r_lg() } else { 0 }, bg);
        }
        let Some(item) = self.current().cloned() else {
            self.empty(ui, area);
            return;
        };
        let stage_area = if chrome { area.shrink(12.0) } else { area };
        if let Some(ready) = self.ready() {
            let (frame, wait) = ready.frame_at(now - self.anim_start);
            if ready.animated() {
                ctx.request_repaint_after(wait);
            }
            let tex = ready.frames[frame].0.clone();
            ui.scope_builder(a11y::area(Role::Image, &item.name), |ui| {
                let _ = self.stage.show(ui, stage_area, Shown { texture: &tex, size: [ready.width, ready.height], alpha: ready.alpha, vector: ready.vector }).role(Role::Image, &item.name);
            });
            if let Some(n) = &ready.note
                && chrome
            {
                ui.painter().text(Pos2::new(area.center().x, area.bottom() - 14.0), Align2::CENTER_BOTTOM, n, fonts::ui_font(12.0), v.weak_text_color());
            }
        } else if let Some(err) = self.loader.error(&item.path) {
            let err = err.to_string();
            ui.painter().text(area.center() - Vec2::new(0.0, 12.0), Align2::CENTER_CENTER, t!("picture-cant-show", name = item.name.as_str()), fonts::ui_font(15.0), v.strong_text_color());
            ui.painter().text(area.center() + Vec2::new(0.0, 14.0), Align2::CENTER_CENTER, err, fonts::ui_font(13.0), v.weak_text_color());
        } else {
            rivet_look::widgets::paint_spinner(ui, area.center(), true);
        }
        self.arrows(ui, area);
        self.turn_bar(ui, area);
        if let Some(sl) = &self.slideshow
            && sl.paused
        {
            let at = Pos2::new(area.center().x, area.top() + 20.0);
            egui::Area::new(ui.scope_id().with("paused")).fixed_pos(at).pivot(Align2::CENTER_TOP).order(rivet_look::windows::OVER_CONTENT).show(&ctx, |ui| {
                dialog::frame(&ctx).inner_margin(egui::Margin::symmetric(16, 8)).show(ui, |ui| {
                    ui.label(RichText::new(t!("picture-paused")).color(v.strong_text_color()));
                });
            });
        }
    }

    fn empty(&mut self, ui: &mut egui::Ui, area: Rect) {
        let ctx = ui.ctx().clone();
        let icon = self.icons.symbol(&ctx, &["image-x-generic-symbolic", "folder-pictures-symbolic"], rivet_look::empty::ICON);
        let pressed = ui.scope_builder(egui::UiBuilder::new().max_rect(area).layout(Layout::top_down(Align::Center)), |ui| rivet_look::empty::page(ui, icon.as_ref(), t!("empty-title"), t!("empty-line"), t!("empty-open"))).inner;
        if pressed {
            self.pick(false);
        }
    }

    /// Round arrows at the sides, shown while the pointer is near them.
    fn arrows(&mut self, ui: &mut egui::Ui, area: Rect) {
        let ctx = ui.ctx().clone();
        let pointer = ctx.pointer_hover_pos();
        let mut go = None;
        let v = ui.visuals().clone();
        let retro = rivet_look::style::retro(&ctx);
        for (dir, x) in [(-1isize, area.left() + 40.0), (1, area.right() - 40.0)] {
            let target = self.idx as isize + dir;
            if target < 0 || target >= self.items.len() as isize {
                continue;
            }
            let r = Rect::from_center_size(Pos2::new(x, area.center().y), Vec2::splat(46.0));
            let near = pointer.is_some_and(|p| area.contains(p) && (p.x - x).abs() < 120.0);
            if !near {
                continue;
            }
            let resp = ui.interact(r, ui.scope_id().with(("arrow", dir)), Sense::CLICK).role(Role::Button, if dir < 0 { t!("arrow-previous") } else { t!("arrow-next") });
            if retro {
                // Retro: a solid round sticker with a hard shadow, in place of the see-through one.
                ui.painter().circle_filled(r.center() + Vec2::splat(3.0), 23.0, retro_ink(&v));
                ui.painter().circle_filled(r.center(), 23.0, if resp.hovered() { v.widgets.hovered.weak_bg_fill } else { v.window_fill });
                ui.painter().circle_stroke(r.center(), 22.25, Stroke::new(1.5, retro_line(&v)));
                glyphs::paint(ui.painter(), r.shrink(14.0), if dir < 0 { Glyph::Back } else { Glyph::Forward }, v.strong_text_color());
            } else {
                ui.painter().circle_filled(r.center(), 23.0, Color32::from_black_alpha(if resp.hovered() { 190 } else { 120 }));
                glyphs::paint(ui.painter(), r.shrink(14.0), if dir < 0 { Glyph::Back } else { Glyph::Forward }, Color32::from_gray(240)); // check-app: allow (light on the dark bubble over the picture, in every theme)
            }
            if resp.on_hover_text(if dir < 0 { t!("arrow-previous-tip") } else { t!("arrow-next-tip") }).clicked() {
                go = Some(target as usize);
            }
        }
        if let Some(i) = go {
            self.go(&ctx, i);
        }
    }

    /// While the picture is turned: save it that way, or turn it back.
    fn turn_bar(&mut self, ui: &mut egui::Ui, area: Rect) {
        let Some(how) = self.how_to_save() else { return };
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let text = if how == How::No { t!("turn-view-only") } else { t!("turn-ask") };
        // As wide as its words and buttons in the person's language, within the picture's area.
        let font = egui::TextStyle::Body.resolve(ui.style());
        let width_of = |s: &str| ui.painter().layout_no_wrap(s.to_string(), font.clone(), v.text_color()).size().x;
        let pad = ui.spacing().button_padding.x * 2.0 + ui.spacing().item_spacing.x;
        let buttons = width_of(t!("turn-back")) + pad + if how == How::No { 0.0 } else { width_of(t!("turn-save")) + pad };
        let w = (width_of(text) + buttons + 28.0 + 24.0).min(area.width() - 24.0);
        let r = Rect::from_center_size(Pos2::new(area.center().x, area.bottom() - 40.0), Vec2::new(w, 44.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(Layout::left_to_right(Align::Center)));
        dialog::frame(&ctx).inner_margin(egui::Margin::symmetric(14, 6)).show(&mut child, |ui| {
            ui.set_width(r.width() - 28.0);
            ui.set_height(r.height() - 12.0);
            ui.label(RichText::new(text).color(v.strong_text_color()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if how != How::No {
                    let b = rivet_look::widgets::primary(ui, egui::Button::new(RichText::new(t!("turn-save")).color(v.selection.stroke.color).strong())).corner_radius(r_button());
                    if ui.add_enabled(!self.saving, b).on_hover_text(self.s.keys.shown(&keys::SAVE)).clicked() {
                        self.save_turn(&ctx);
                    }
                }
                if ui.add(egui::Button::new(t!("turn-back")).corner_radius(r_button())).clicked() {
                    self.stage.orient = rivet_media::picture::Orient::NONE;
                    self.stage.fit();
                }
            });
        });
    }

    /// "Save the turned picture?", before moving on from one.
    fn ask_ui(&mut self, ctx: &egui::Context) {
        let Some(then) = self.ask else { return };
        let how = self.how_to_save();
        let exif = self.ready().is_some_and(|r| !r.exif.is_empty());
        let body = match how {
            Some(How::Note) => t!("ask-note-only").to_string(),
            Some(How::Rewrite(f)) => {
                let name = f.extensions_str().first().map(|e| e.to_uppercase()).unwrap_or_default();
                if exif { t!("ask-rewrite-camera", kind = name) } else { t!("ask-rewrite", kind = name) }
            }
            _ => {
                self.ask = None;
                return;
            }
        };
        let q = Question::new(t!("ask-title"), t!("ask-save")).line(&body);
        let answer = dialog::choose(ctx, "rivet-longshot-save", &q, t!("ask-leave")).map(|c| match c {
            dialog::Choice::Yes => Some(true),
            dialog::Choice::Lose => Some(false),
            dialog::Choice::Keep => None,
        });
        let Some(answer) = answer else { return };
        self.ask = None;
        match answer {
            None => {}
            Some(save) => {
                if save {
                    self.save_turn(ctx);
                }
                self.stage.orient = rivet_media::picture::Orient::NONE;
                match then {
                    Then::Go(i) => self.go(ctx, i),
                    Then::Open => self.pick(false),
                    Then::OpenFolder => self.pick(true),
                }
            }
        }
    }
}

/// Copy the picture to the clipboard, through wl-copy or xclip.
fn copy_picture(item: &Item, ctx: &egui::Context) -> Result<(), String> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let direct = matches!(item.mime.as_str(), "image/png" | "image/jpeg" | "image/gif" | "image/webp");
    let (bytes, mime) = if direct {
        (std::fs::read(&item.path).map_err(|e| t!("error-read", error = e.to_string()))?, item.mime.clone())
    } else {
        let p = rivet_media::picture::decode(&item.path, 8192)?;
        let f = p.frames.into_iter().next().ok_or_else(|| t!("error-read-plain").to_string())?;
        (rivet_kit::png_bytes(&f.image)?, "image/png".to_string())
    };
    let has = |bin: &str| std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(bin).is_file()));
    let cmd: Option<Vec<String>> = if std::env::var_os("WAYLAND_DISPLAY").is_some() && has("wl-copy") {
        Some(vec!["wl-copy".into(), "--type".into(), mime.clone()])
    } else if std::env::var_os("DISPLAY").is_some() && has("xclip") {
        Some(vec!["xclip".into(), "-selection".into(), "clipboard".into(), "-t".into(), mime.clone()])
    } else {
        None
    };
    let Some(cmd) = cmd else {
        // The window's own clipboard, which holds it while Rivet Long Shot is open.
        let img = image::load_from_memory(&bytes).map_err(|_| t!("error-copy").to_string())?.into_rgba8();
        ctx.copy_image(egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw()));
        return Ok(());
    };
    let mut child = Command::new(&cmd[0]).args(&cmd[1..]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|_| t!("error-copy").to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(&bytes).map_err(|_| t!("error-copy").to_string())?;
    }
    // wl-copy and xclip stay behind to offer it; they're waited for off to the side.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

impl eframe::App for ViewApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(shot) = &self.shot {
            raw.focused = true;
            rivet_kit::scripted_click("RIVET_LONGSHOT", shot.frames(), raw);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let c = self.choice();
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.s.look.style);
        self.look.frame(&ctx, &c, self.shot.is_none());
        if !self.checking {
            rivet_look::crash::show_unseen(&ctx, &crate::CRASH);
            if !self.drops {
                self.drops = true;
                rivet_kit::wldrop::start_for(frame, &ctx);
            }
        }
        let appmenu = self.appmenu.clone();
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        self.poll(&ctx);
        self.chooser.watch(frame);
        if let Some((want, paths)) = self.chooser.show(&ctx) {
            self.chosen(&ctx, want, paths);
        }
        self.loader.poll(&ctx);
        self.thumbs.poll(&ctx);
        if let Some(p) = rivet_kit::wldrop::show(&ctx, ctx.content_rect(), t!("drop-to-open"), "").into_iter().next() {
            self.open(&ctx, p);
        }
        // Read the picture shown first, then those either side, the way the next step goes.
        let max_side = ctx.input(|i| i.max_texture_side).min(16384) as u32;
        let n = self.items.len();
        let order = [0isize, 1, -1, 2, -2];
        let wanted: Vec<PathBuf> = order.iter().filter_map(|d| usize::try_from(self.idx as isize + d).ok()).filter(|&i| i < n).map(|i| self.items[i].path.clone()).collect();
        let refs: Vec<&Path> = wanted.iter().map(|p| p.as_path()).collect();
        self.loader.want(&refs, max_side);
        self.shortcuts(&ctx);
        self.actions_panel(&ctx);
        // The slideshow moves on, round to the start at the end.
        let now = ctx.input(|i| i.time);
        if let Some(sl) = &mut self.slideshow
            && !sl.paused
            && self.shot.is_none()
        {
            if now >= sl.next_at && n > 0 {
                sl.next_at = now + self.s.slideshow_seconds as f64;
                self.stage.reset();
                self.idx = (self.idx + 1) % n;
                self.anim_start = now;
            }
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((sl.next_at - now).max(0.05)));
        }
        let title = self.current().map(|i| t!("window-title", name = i.name.as_str())).unwrap_or_else(|| "Rivet Long Shot".into());
        if title != self.title && self.shot.is_none() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
        }
        self.title = title;

        let chrome = self.slideshow.is_none() && !self.fullscreen;
        let v = ctx.global_style().visuals.clone();
        if chrome {
            let bar = |top: i8, bottom: i8| egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: 12, right: 12, top, bottom });
            let placement = self.appmenu.placement(self.s.show_menubar);
            if placement == Placement::Bar {
                let menubar = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(6, 2));
                egui::Panel::top("view-menubar").show_separator_line(false).frame(menubar).show(ui, |ui| {
                    egui::MenuBar::new().ui(ui, |ui| self.menus(&mut Menus::draw(ui), &ctx));
                });
            }
            toolbar::panel("view-top", v.panel_fill).show(ui, |ui| self.top_bar(ui, placement == Placement::Hamburger));
            if self.s.strip && self.items.len() > 1 {
                egui::Panel::bottom("view-strip").show_separator_line(false).frame(bar(8, 10)).show(ui, |ui| self.strip(ui));
            }
            if self.s.details && self.current().is_some() {
                let width = self.details_width(&ctx);
                egui::Panel::right("view-details").show_separator_line(false).resizable(false).exact_size(width).frame(bar(0, 8)).show(ui, |ui| {
                    egui::ScrollArea::vertical().id_salt("details").show(ui, |ui| self.details(ui));
                });
            }
        }
        let middle = egui::Frame::new().fill(v.panel_fill).inner_margin(if chrome { egui::Margin { left: 8, right: 8, top: 0, bottom: 0 } } else { egui::Margin::ZERO });
        egui::CentralPanel::default().frame(middle).show(ui, |ui| self.picture(ui, chrome));
        if self.lines.toast(&ctx, "longshot-lines").is_some()
            && let Some((item, at, trashed)) = self.trashed.take()
        {
            self.restore(&ctx, item, at, trashed);
        }
        self.ask_ui(&ctx);
        self.prefs_window(&ctx);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}
