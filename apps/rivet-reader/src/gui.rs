//! Rivet Reader's window: a bar along the top, the pages, and a sidebar with the thumbnails or the
//! outline. Every document lives on rivet-doc's worker thread; the window asks it for pages at
//! the size they're shown, draws what has come back, and never waits for it.

use rivet_i18n::{fmt, t};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, Key, Modifiers, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_doc::dark::DarkLook;
use rivet_doc::worker::{DocId, Job, Reply, Request, Worker};
use rivet_doc::{Area, Info, Kind, Link, OpenError, OutlineItem, PageText, Target};
use rivet_kit::mem::ByteCache;
use rivet_look::a11y::{self, Access, Role};
use rivet_look::chooser::{Ask, Chooser, Filter};
use rivet_look::dialog::{self, Answer, Question};
use rivet_look::fonts::ui_font;
use rivet_look::glyphs::Glyph;
use rivet_look::icons::IconTheme;
use rivet_look::keys::{Scope, take};
use rivet_look::live::LiveLook;
use rivet_look::quick::{QuickEvent, QuickPanel, QuickRow, QuickText, fuzzy_score};
use rivet_look::search::SearchBox;
use rivet_look::status::{Line, Lines};
use rivet_look::theme::{r_md, r_xs, retro_ink, retro_line};
use rivet_look::{empty, list, palette, sidebar, toolbar, widgets};
use rivet_menu::{AppMenu, Menus, Placement};

use crate::keys;
use crate::places::{self, Place};
use crate::prefs::{Page, Prefs};
use crate::settings::{DarkPages, Settings, Side};
use crate::view::{self, GAP, MARGIN, Zoom};

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-reader", retro: include_str!("../data/rivet-reader.svg"), modern: include_str!("../data/rivet-reader-modern.svg") };

/// A page drawn bigger than this (its longest side, in pixels) is drawn at this size, and the
/// part on screen is drawn again sharp on top of it.
const CAP: f32 = 2600.0;
const THUMB_BOX: Vec2 = Vec2::new(116.0, 150.0);
const ZOOMS: [f32; 9] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0, 8.0];

struct Doc {
    id: DocId,
    path: PathBuf,
    kind: Kind,
    sizes: Vec<[f32; 2]>,
    outline: Vec<OutlineItem>,
    info: Info,
    /// Each page's text and links, once read.
    texts: HashMap<usize, (Option<PageText>, Vec<Link>)>,
    asked_text: HashSet<usize>,
}

impl Doc {
    fn name(&self) -> String {
        self.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    }

    fn size(&self, page: usize) -> [f32; 2] {
        self.sizes.get(page).copied().unwrap_or([612.0, 792.0])
    }
}

/// A drawing asked of the worker and not yet back: page, width, height, part, thumbnail.
type Asked = (usize, u32, u32, Option<[u32; 4]>, bool);

struct Tex {
    tex: egui::TextureHandle,
    w: u32,
    h: u32,
}

/// The part of a page on screen drawn sharp, when the page is drawn bigger than [CAP].
struct Detail {
    tex: egui::TextureHandle,
    full: [u32; 2],
    clip: [u32; 4],
}

#[derive(Default)]
struct Find {
    open: bool,
    focus: bool,
    query: String,
    match_case: bool,
    /// What the search under way was started with.
    sent: (String, bool),
    serial: u64,
    changed: Option<Instant>,
    /// Every match found so far, in the order found (from the page the search started on).
    hits: Vec<(usize, Vec<Area>)>,
    current: Option<usize>,
    searched: usize,
    done: bool,
}

/// Text selected on a page: characters from `anchor` to `head`, either way round.
#[derive(Clone, Copy, PartialEq)]
struct Selection {
    page: usize,
    anchor: usize,
    head: usize,
}

impl Selection {
    fn range(&self) -> (usize, usize) {
        (self.anchor.min(self.head), self.anchor.max(self.head) + 1)
    }
}

/// What other threads report back.
enum Msg {
    Printed(Result<bool, String>),
    CanPrint(bool),
}

struct Password {
    path: PathBuf,
    text: String,
    wrong: bool,
}

/// Why the last document didn't open: a title and one line under it.
struct Failed {
    title: String,
    line: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cmd {
    Open,
    First,
    Last,
    Page(usize),
    FitWidth,
    FitPage,
    ActualSize,
    ZoomIn,
    ZoomOut,
    RotateRight,
    RotateLeft,
    Continuous,
    DarkPages,
    StatusBar,
    Sidebar,
    Find,
    Print,
    Properties,
    Back,
    FindNext,
    FindPrevious,
    SelectAll,
    FullScreen,
    MenuBar,
    QuickActions,
    Preferences,
    Keyboard,
    About,
    Quit,
}

/// The command each key's action runs: a key, the menus and Quick Actions all reach
/// [DocsApp::run].
const BINDINGS: &[(rivet_look::keys::Action, Cmd)] = &[
    (keys::OPEN, Cmd::Open),
    (keys::PRINT, Cmd::Print),
    (keys::PROPERTIES, Cmd::Properties),
    (keys::QUIT, Cmd::Quit),
    (keys::SELECT_ALL, Cmd::SelectAll),
    (keys::FIND, Cmd::Find),
    (keys::FIND_NEXT, Cmd::FindNext),
    (keys::FIND_PREVIOUS, Cmd::FindPrevious),
    (keys::PREFERENCES, Cmd::Preferences),
    (keys::SIDEBAR, Cmd::Sidebar),
    (keys::SINGLE_PAGE, Cmd::Continuous),
    (keys::STATUS_BAR, Cmd::StatusBar),
    (keys::DARK_PAGES, Cmd::DarkPages),
    (keys::FIT_WIDTH, Cmd::FitWidth),
    (keys::ACTUAL_SIZE, Cmd::ActualSize),
    (keys::FIT_PAGE, Cmd::FitPage),
    (keys::ZOOM_IN, Cmd::ZoomIn),
    (keys::ZOOM_OUT, Cmd::ZoomOut),
    (keys::ROTATE_RIGHT, Cmd::RotateRight),
    (keys::ROTATE_LEFT, Cmd::RotateLeft),
    (keys::FULL_SCREEN, Cmd::FullScreen),
    (keys::MENU_BAR, Cmd::MenuBar),
    (keys::FIRST, Cmd::First),
    (keys::LAST, Cmd::Last),
    (keys::BACK, Cmd::Back),
    (keys::QUICK_ACTIONS, Cmd::QuickActions),
    (keys::KEYBOARD_SHORTCUTS, Cmd::Keyboard),
    (keys::ABOUT, Cmd::About),
];

fn cmd_of(id: &str) -> Option<Cmd> {
    BINDINGS.iter().find(|(a, _)| a.id == id).map(|(_, c)| *c)
}

fn action_of(cmd: Cmd) -> Option<&'static rivet_look::keys::Action> {
    BINDINGS.iter().find(|(_, c)| *c == cmd).map(|(a, _)| a)
}

pub struct DocsApp {
    ctx: egui::Context,
    pub(crate) look: LiveLook,
    pub(crate) prefs: Prefs,
    pub(crate) icons: IconTheme,
    appmenu: AppMenu,
    shot: Option<rivet_kit::Shot>,
    worker: Worker,
    next_id: DocId,
    doc: Option<Doc>,
    /// A document being opened.
    opening: Option<(DocId, PathBuf)>,
    /// A comic book that unpacks to more than the limit, waiting on the person's answer.
    past_limit: Option<PathBuf>,
    /// Why the last one didn't open.
    failed: Option<Failed>,
    password: Option<Password>,
    pub(crate) settings: Settings,
    zoom: Zoom,
    scale: f32,
    scale_changed: Instant,
    rot: u8,
    continuous: bool,
    sidebar: Side,
    dark_pages: Option<DarkLook>,
    scroll: Vec2,
    view: Vec2,
    current: usize,
    /// A page to go to (and how far down it, in points) once the pages are laid out.
    jump: Option<(usize, Option<f32>)>,
    history: Vec<(usize, f32)>,
    pages: ByteCache<usize, Tex>,
    thumbs: ByteCache<usize, Tex>,
    details: HashMap<usize, Detail>,
    asked: HashSet<Asked>,
    showing: HashSet<usize>,
    find: Find,
    /// The window fills the screen (F11).
    fullscreen: bool,
    selection: Option<Selection>,
    selecting: bool,
    hover_link: Option<String>,
    page_field: String,
    page_field_on: bool,
    /// How wide the toolbar's right-hand buttons were last frame, so the name stops short of them.
    bar_right: f32,
    outline_open: HashSet<Vec<usize>>,
    thumb_follow: bool,
    quick: Option<QuickPanel>,
    properties: bool,
    /// What just happened, as a toast.
    lines: Lines,
    /// Wayland drops are being taken.
    drops: bool,
    can_print: bool,
    printing: bool,
    chooser: Chooser<()>,
    /// When the place in the file last changed, to remember it a moment later.
    moved: Option<Instant>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    /// Checks: frames drawn since every page asked for came back.
    settled: u32,
    /// Wheel turned at the end of a single page, towards turning it.
    wheel: f32,
    /// Where a zoom should hold still (in the view), when it isn't the middle.
    zoom_anchor: Option<Vec2>,
    /// The page the thumbnails last followed.
    thumbs_at: usize,
    title: String,
    /// Checks: frames drawn in all, so a page that never comes doesn't hold the picture forever.
    frames: u32,
}

impl DocsApp {
    pub fn new(cc: &eframe::CreationContext, start: Option<PathBuf>, screenshot: Option<PathBuf>) -> DocsApp {
        let ctx = cc.egui_ctx.clone();
        let live = screenshot.is_none();
        // Documents are read in a helper process, so one that breaks its reader costs only
        // itself. Checks draw in this one, where what they draw is the same every time.
        let worker = if live { Worker::start_apart(move || ctx.request_repaint()) } else { Worker::start(move || ctx.request_repaint()) };
        let (tx, rx) = channel();
        let settings = if live { Settings::load() } else { Settings::default() };
        let mut app = DocsApp {
            ctx: cc.egui_ctx.clone(),
            look: LiveLook::new(),
            prefs: Prefs::new(),
            icons: IconTheme::new(&rivet_look::icons::detect_system_theme()),
            appmenu: if live { AppMenu::start() } else { AppMenu::inert() },
            shot: screenshot.map(rivet_kit::Shot::new),
            worker,
            next_id: 1,
            doc: None,
            opening: None,
            past_limit: None,
            failed: None,
            password: None,
            zoom: Zoom::Width,
            scale: 1.0,
            scale_changed: Instant::now(),
            rot: 0,
            continuous: settings.continuous,
            sidebar: settings.sidebar,
            settings,
            dark_pages: None,
            scroll: Vec2::ZERO,
            view: Vec2::new(800.0, 600.0),
            current: 0,
            jump: None,
            history: Vec::new(),
            pages: ByteCache::new(192 << 20),
            thumbs: ByteCache::new(24 << 20),
            details: HashMap::new(),
            asked: HashSet::new(),
            showing: HashSet::new(),
            find: Find::default(),
            fullscreen: false,
            selection: None,
            selecting: false,
            hover_link: None,
            page_field: String::new(),
            page_field_on: false,
            bar_right: 0.0,
            outline_open: HashSet::new(),
            thumb_follow: true,
            quick: None,
            properties: false,
            lines: Lines::new(),
            drops: false,
            can_print: false,
            printing: false,
            chooser: Chooser::default(),
            moved: None,
            tx,
            rx,
            settled: 0,
            wheel: 0.0,
            zoom_anchor: None,
            thumbs_at: usize::MAX,
            title: String::new(),
            frames: 0,
        };
        if app.live() {
            let tx = app.tx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(Msg::CanPrint(rivet_xdg::portal::can_print()));
            });
        }
        if let Some(p) = start {
            app.open(p, None);
        }
        app.scene();
        app
    }

    pub(crate) fn live(&self) -> bool {
        self.shot.is_none()
    }

    /// Checks: RIVET_READER_* set the scene once the document is open (see `opened`).
    fn scene(&mut self) {
        if self.live() {
            return;
        }
        let env = |k: &str| std::env::var(format!("RIVET_READER_{k}")).ok().filter(|v| !v.is_empty());
        // SIDEBAR: pages, outline or hidden. VIEW: single or continuous. ROTATE: quarter turns.
        match env("SIDEBAR").as_deref() {
            Some("outline") => self.sidebar = Side::Outline,
            Some("hidden") => self.sidebar = Side::Hidden,
            Some("pages") => self.sidebar = Side::Pages,
            _ => {}
        }
        if env("VIEW").as_deref() == Some("single") {
            self.continuous = false;
        }
        // DARK: on or off (else the desktop's choice).
        match env("DARK").as_deref() {
            Some("on") => self.settings.dark_pages = DarkPages::On,
            Some("off") => self.settings.dark_pages = DarkPages::Off,
            _ => {}
        }
        // FIND: a phrase, searched with the bar open. PROPERTIES: the Properties window open.
        // QUICK: Quick Actions open, with this typed.
        if let Some(q) = env("FIND") {
            self.find.open = true;
            self.find.query = q;
            self.find.changed = Some(Instant::now() - Duration::from_secs(1));
        }
        self.properties = env("PROPERTIES").is_some();
        if let Some(q) = env("QUICK") {
            self.quick = Some(QuickPanel { query: if q == "1" { String::new() } else { q }, sel: 0, focus: true });
        }
        // RIVET_THEME: light or dark. PREFS: Preferences open on a page (general, appearance,
        // keyboard, about). MENUBAR: the menu bar shown. PASSWORD: asked for a locked file's
        // password. DROP: files held over the window.
        if let Ok(t) = std::env::var("RIVET_THEME") {
            self.settings.look.for_shot(&t);
        }
        if let Some(p) = env("PREFS") {
            self.open_prefs(Page::from_name(&p));
        }
        self.settings.show_menubar = env("MENUBAR").is_some();
        if env("PASSWORD").is_some() {
            self.password = Some(Password { path: PathBuf::from("/home/sam/Documents/Lease.pdf"), text: String::new(), wrong: false });
        }
        if env("DROP").is_some() {
            rivet_kit::wldrop::set_preview(true);
        }
    }

    // ---- opening

    fn open(&mut self, path: PathBuf, password: Option<String>) {
        self.open_with(path, password, false);
    }

    /// Stop opening the document that is on its way, and leave the window empty.
    fn stop_opening(&mut self) {
        if let Some((id, _)) = self.opening.take() {
            self.worker.send(Request::Close { doc: id });
        }
    }

    /// `past_limit`: the person was asked about a comic book that unpacks to a great deal.
    fn open_with(&mut self, path: PathBuf, password: Option<String>, past_limit: bool) {
        self.remember();
        let id = self.next_id;
        self.next_id += 1;
        if let Some(d) = self.doc.take() {
            self.worker.send(Request::Close { doc: d.id });
        }
        // One still on its way is given up: its unpacking stops, and it is closed if it opens.
        self.stop_opening();
        self.clear_pictures();
        self.failed = None;
        self.find = Find { open: self.find.open, ..Find::default() };
        self.selection = None;
        self.history.clear();
        self.opening = Some((id, path.clone()));
        self.worker.send(Request::Open { doc: id, path, password, past_limit });
    }

    fn clear_pictures(&mut self) {
        self.pages.clear();
        self.thumbs.clear();
        self.details.clear();
        self.asked.clear();
        self.showing.clear();
    }

    fn opened(&mut self, id: DocId, result: Result<rivet_doc::worker::Opened, OpenError>) {
        let Some((want, path)) = self.opening.take() else { return };
        if want != id {
            self.opening = Some((want, path));
            return;
        }
        let o = match result {
            Ok(o) => o,
            Err(OpenError::NeedsPassword { wrong }) => {
                self.password = Some(Password { path, text: String::new(), wrong });
                return;
            }
            Err(OpenError::TooBig) => {
                self.past_limit = Some(path);
                return;
            }
            Err(OpenError::NoPdfium(_)) => {
                self.failed = Some(Failed { title: t!("no-pdfium-title").into(), line: t!("no-pdfium-line").into() });
                return;
            }
            Err(OpenError::Failed(why)) => {
                self.failed = Some(Failed { title: t!("failed-title", name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()), line: why });
                return;
            }
        };
        let place = if self.live() { places::find(&path) } else { None };
        // Comics and pictures fit the page; documents fit the width.
        self.zoom = if o.kind == Kind::Pdf { Zoom::Width } else { Zoom::Page };
        self.rot = 0;
        self.current = 0;
        self.scroll = Vec2::ZERO;
        if o.kind != Kind::Pdf && self.live() {
            self.continuous = o.kind == Kind::Comic && self.settings.continuous;
        }
        let mut page = 0;
        if let Some(p) = place {
            page = p.page.min(o.sizes.len().saturating_sub(1));
            if let Some(z) = Zoom::parse(&p.zoom) {
                self.zoom = z;
            }
            self.continuous = p.continuous;
            self.rot = p.rotation;
            if let Some(s) = Side::parse(&p.sidebar) {
                self.sidebar = s;
            }
        }
        if !self.live() {
            if let Some(p) = std::env::var("RIVET_READER_PAGE").ok().and_then(|v| v.parse::<usize>().ok()) {
                page = p.saturating_sub(1);
            }
            if let Some(z) = std::env::var("RIVET_READER_ZOOM").ok().and_then(|v| Zoom::parse(&v)) {
                self.zoom = z;
            }
            if let Some(r) = std::env::var("RIVET_READER_ROTATE").ok().and_then(|v| v.parse::<u8>().ok()) {
                self.rot = r % 4;
            }
        }
        // A document with no outline opens on its pages.
        if self.sidebar == Side::Outline && o.outline.is_empty() {
            self.sidebar = Side::Pages;
        }
        if o.outline.len() == 1 {
            self.outline_open.insert(vec![0]);
        }
        self.current = page;
        self.jump = Some((page, None));
        self.doc = Some(Doc { id, path, kind: o.kind, sizes: o.sizes, outline: o.outline, info: o.info, texts: HashMap::new(), asked_text: HashSet::new() });
        if !self.find.query.trim().is_empty() {
            self.find.changed = Some(Instant::now() - Duration::from_secs(1));
        }
        if !self.live()
            && let Some(sel) = std::env::var("RIVET_READER_SELECT").ok()
        {
            // SELECT: "PAGE:FROM-TO", characters on a page (counted from 1 and 0).
            if let Some((p, r)) = sel.split_once(':')
                && let Some((a, b)) = r.split_once('-')
                && let (Ok(p), Ok(a), Ok(b)) = (p.parse::<usize>(), a.parse::<usize>(), b.parse::<usize>())
            {
                self.selection = Some(Selection { page: p.saturating_sub(1), anchor: a, head: b.saturating_sub(1) });
            }
        }
    }

    /// Remember where the file was left.
    fn remember(&mut self) {
        let Some(d) = &self.doc else { return };
        if !self.live() {
            return;
        }
        let (size, modified) = places::stamp(&d.path);
        places::remember(Place { path: d.path.clone(), size, modified, page: self.current, zoom: self.zoom.text(), continuous: self.continuous, rotation: self.rot, sidebar: self.sidebar.name().into(), opened: 0 });
        self.moved = None;
    }

    fn pick(&mut self) {
        if !self.live() {
            return;
        }
        let start = self.doc.as_ref().and_then(|d| d.path.parent().map(PathBuf::from)).or_else(|| std::env::var_os("HOME").map(PathBuf::from));
        let pictures = Filter::new(t!("picker-pictures")).exts(&["png", "jpg", "jpeg", "webp", "gif", "bmp"]);
        self.chooser.ask((), Ask::open(t!("picker-open")).filter(Filter::documents()).filter(pictures).filter(Filter::all()).in_folder(start.as_deref()));
    }

    fn print(&mut self) {
        let Some(d) = &self.doc else { return };
        if d.kind != Kind::Pdf || self.printing || !self.can_print || !self.live() {
            return;
        }
        self.printing = true;
        let (path, title) = (d.path.clone(), d.name());
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Printed(rivet_xdg::portal::print_pdf(&path, &title)));
        });
    }

    fn say(&mut self, line: Line) {
        self.lines.say(&self.ctx, line);
    }

    // ---- what comes back

    fn poll(&mut self, ctx: &egui::Context) {
        while let Some(reply) = self.worker.try_recv() {
            match reply {
                Reply::Opened { doc, result } => self.opened(doc, result),
                Reply::Lost { doc, why } => {
                    if let Some(d) = self.doc.take_if(|d| d.id == doc) {
                        self.clear_pictures();
                        self.failed = Some(Failed { title: t!("failed-title", name = d.name()), line: why });
                    }
                }
                Reply::Rendered { job, bitmap } => {
                    let key = (job.page, job.width, job.height, job.clip, job.thumb);
                    self.asked.remove(&key);
                    let Some(d) = &self.doc else { continue };
                    if d.id != job.doc || job.dark != self.dark_pages {
                        continue;
                    }
                    let Ok(b) = bitmap else { continue };
                    let bytes = b.rgba.len();
                    let img = egui::ColorImage::from_rgba_unmultiplied([b.width as usize, b.height as usize], &b.rgba);
                    let tex = ctx.load_texture(format!("docs-{}-{}", job.page, if job.thumb { "t" } else { "p" }), img, egui::TextureOptions::LINEAR);
                    if job.thumb {
                        self.thumbs.insert(job.page, Tex { tex, w: job.width, h: job.height }, bytes);
                    } else if let Some(clip) = job.clip {
                        self.details.insert(job.page, Detail { tex, full: [job.width, job.height], clip });
                    } else {
                        self.pages.insert(job.page, Tex { tex, w: job.width, h: job.height }, bytes);
                    }
                }
                Reply::Text { doc, page, text, links } => {
                    if let Some(d) = self.doc.as_mut().filter(|d| d.id == doc) {
                        d.texts.insert(page, (text, links));
                    }
                }
                Reply::Found { doc, serial, page, hits, searched, done } => {
                    if self.doc.as_ref().is_none_or(|d| d.id != doc) || serial != self.find.serial {
                        continue;
                    }
                    self.find.searched = searched;
                    self.find.done = done;
                    let first = self.find.hits.is_empty();
                    self.find.hits.extend(hits.into_iter().map(|h| (page, h)));
                    if first && !self.find.hits.is_empty() {
                        self.go_to_hit(0);
                    }
                }
            }
        }
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::Printed(r) => {
                    self.printing = false;
                    match r {
                        Ok(true) => self.say(Line::done(t!("said-printed"))),
                        Ok(false) => {}
                        Err(e) => self.say(Line::problem(t!("error-print"), e, "")),
                    }
                }
                Msg::CanPrint(yes) => self.can_print = yes,
            }
        }
        if self.opening.is_some() || self.printing || (self.find.open && !self.find.done && !self.find.sent.0.is_empty()) {
            ctx.request_repaint_after(Duration::from_millis(150));
        }
        // Start the search a moment after the typing stops.
        if let Some(at) = self.find.changed
            && at.elapsed() > Duration::from_millis(250)
            && let Some(d) = &self.doc
        {
            self.find.changed = None;
            let sent = (self.find.query.trim().to_string(), self.find.match_case);
            if sent != self.find.sent {
                self.find.serial += 1;
                self.find.hits.clear();
                self.find.current = None;
                self.find.searched = 0;
                self.find.done = sent.0.is_empty();
                self.worker.send(Request::Find { doc: d.id, query: sent.0.clone(), match_case: sent.1, from: self.current, serial: self.find.serial });
                self.find.sent = sent;
            }
        } else if self.find.changed.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        if let Some(at) = self.moved
            && at.elapsed() > Duration::from_secs(1)
        {
            self.remember();
        } else if self.moved.is_some() {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }

    // ---- moving about

    fn go(&mut self, page: usize, y: Option<f32>) {
        let Some(d) = &self.doc else { return };
        let page = page.min(d.sizes.len().saturating_sub(1));
        self.jump = Some((page, y));
        self.current = page;
        self.thumb_follow = true;
        self.moved = Some(Instant::now());
    }

    /// Go somewhere a link or the outline points, keeping where we were for Back.
    fn follow(&mut self, page: usize, y: Option<f32>) {
        let here = self.scroll.y;
        self.history.push((self.current, here));
        self.go(page, y);
    }

    fn go_to_hit(&mut self, i: usize) {
        let Some((page, areas)) = self.find.hits.get(i).cloned() else { return };
        self.find.current = Some(i);
        let top = areas.first().map_or(0.0, |a| a[1]);
        // Keep the match a little way down from the top, where the eye is.
        let above = (self.view.y * 0.3) / self.scale.max(0.01);
        self.go(page, Some((top - above).max(0.0)));
    }

    fn set_zoom(&mut self, z: Zoom) {
        self.zoom = z;
        self.moved = Some(Instant::now());
    }

    fn zoom_step(&mut self, up: bool) {
        let s = self.scale;
        let next = if up { ZOOMS.iter().copied().find(|z| *z > s * 1.01) } else { ZOOMS.iter().rev().copied().find(|z| *z < s * 0.99) };
        // The page view keeps the spot in the middle of the view where it is.
        self.set_zoom(Zoom::Scale(next.unwrap_or(s)));
    }

    fn run(&mut self, c: Cmd) {
        let n = self.doc.as_ref().map_or(0, |d| d.sizes.len());
        match c {
            Cmd::Open => self.pick(),
            Cmd::First => self.go(0, None),
            Cmd::Last => self.go(n.saturating_sub(1), None),
            Cmd::Page(p) => self.follow(p, None),
            Cmd::FitWidth => self.set_zoom(Zoom::Width),
            Cmd::FitPage => self.set_zoom(Zoom::Page),
            Cmd::ActualSize => self.set_zoom(Zoom::Scale(1.0)),
            Cmd::ZoomIn => self.zoom_step(true),
            Cmd::ZoomOut => self.zoom_step(false),
            Cmd::RotateRight | Cmd::RotateLeft => {
                self.rot = (self.rot + if matches!(c, Cmd::RotateRight) { 1 } else { 3 }) % 4;
                self.details.clear();
                let p = self.current;
                self.go(p, None);
            }
            Cmd::Continuous => self.set_continuous(!self.continuous),
            Cmd::DarkPages => {
                let dark_now = self.dark_pages.is_some();
                self.settings.dark_pages = if dark_now { DarkPages::Off } else { DarkPages::On };
                self.save_settings();
            }
            Cmd::StatusBar => {
                self.settings.show_statusbar = !self.settings.show_statusbar;
                self.save_settings();
            }
            Cmd::Sidebar => {
                self.sidebar = if self.sidebar == Side::Hidden { if self.settings.sidebar == Side::Hidden { Side::Pages } else { self.settings.sidebar } } else { Side::Hidden };
                self.moved = Some(Instant::now());
            }
            Cmd::Find => {
                self.find.open = true;
                self.find.focus = true;
            }
            Cmd::Print => self.print(),
            Cmd::Properties => self.properties = self.doc.is_some(),
            Cmd::Back => {
                if let Some((page, y)) = self.history.pop() {
                    self.current = page;
                    self.scroll.y = y;
                    self.jump = None;
                }
            }
            Cmd::FindNext | Cmd::FindPrevious if self.find.hits.is_empty() => self.run(Cmd::Find),
            Cmd::FindNext => self.find_step(true),
            Cmd::FindPrevious => self.find_step(false),
            Cmd::SelectAll => {
                if let Some(n) = self.doc.as_ref().and_then(|d| d.texts.get(&self.current)).and_then(|t| t.0.as_ref()).map(|t| t.chars.len()).filter(|n| *n > 0) {
                    self.selection = Some(Selection { page: self.current, anchor: 0, head: n - 1 });
                }
            }
            Cmd::FullScreen => {
                self.fullscreen = !self.fullscreen;
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.fullscreen));
            }
            Cmd::MenuBar => self.toggle_menubar(),
            Cmd::QuickActions => self.quick = Some(QuickPanel { query: String::new(), sel: 0, focus: true }),
            Cmd::Preferences => self.open_prefs(Page::General),
            Cmd::Keyboard => self.open_prefs(Page::Keyboard),
            Cmd::About => self.open_prefs(Page::About),
            Cmd::Quit => self.ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    /// The next match, or the one before, round the document.
    fn find_step(&mut self, forward: bool) {
        let n = self.find.hits.len();
        if n == 0 {
            return;
        }
        let i = self.find.current.map_or(0, |c| if forward { (c + 1) % n } else { (c + n - 1) % n });
        self.go_to_hit(i);
    }

    /// The key a command has now, for menus and tooltips.
    fn key_of(&self, cmd: Cmd) -> String {
        action_of(cmd).map(|a| self.settings.keys.shown(a)).unwrap_or_default()
    }

    /// A tooltip's words, with the command's key now after them when it has one.
    fn tip(&self, text: &str, cmd: Cmd) -> String {
        rivet_look::keys::with_keys(text, &self.key_of(cmd))
    }

    /// A menu row that runs a command, with its key now beside it.
    fn item(&mut self, m: &mut Menus, cmd: Cmd, enabled: bool) {
        if let Some(a) = action_of(cmd)
            && m.action(&self.settings.keys, a, enabled)
        {
            self.run(cmd);
        }
    }

    /// A menu row with a check box in front.
    fn check(&mut self, m: &mut Menus, cmd: Cmd, on: bool) -> bool {
        action_of(cmd).is_some_and(|a| m.action_check(&self.settings.keys, a, on))
    }

    pub(crate) fn set_continuous(&mut self, on: bool) {
        self.continuous = on;
        self.settings.continuous = on;
        self.save_settings();
        let p = self.current;
        self.go(p, None);
    }

    pub(crate) fn save_settings(&mut self) {
        if self.live() {
            self.settings.save();
        }
    }

    fn toggle_menubar(&mut self) {
        self.settings.show_menubar = !self.settings.show_menubar;
        self.save_settings();
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        // While a panel, a dialog or Preferences has the keyboard, only Preferences, the menu
        // bar, full screen and Quit work.
        let busy = self.quick.is_some() || self.password.is_some() || self.past_limit.is_some() || self.properties || self.prefs.open;
        if !busy && self.find.open && self.find.query.is_empty() && ctx.input_mut(|i| take(i, Modifiers::NONE, Key::Escape)) {
            // Esc in an empty find box closes it; with something typed, the box clears it first.
            self.find.open = false;
        }
        let typing = ctx.egui_wants_keyboard_input();
        let hits = self.settings.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => !busy && !typing,
            Scope::Text => false,
        });
        for c in hits.into_iter().filter_map(cmd_of) {
            if !busy || matches!(c, Cmd::Preferences | Cmd::MenuBar | Cmd::FullScreen | Cmd::Quit) {
                self.run(c);
            }
        }
        if busy || typing {
            return;
        }
        let copy = ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy)));
        if copy && let Some(text) = self.selected_text() {
            ctx.copy_text(text);
        }
        let esc = ctx.input_mut(|i| take(i, Modifiers::NONE, Key::Escape));
        if esc {
            if self.find.open {
                self.find.open = false;
            } else {
                self.selection = None;
            }
        }
    }

    fn selected_text(&self) -> Option<String> {
        let s = self.selection?;
        let (a, b) = s.range();
        let t = self.doc.as_ref()?.texts.get(&s.page)?.0.as_ref()?;
        Some(t.slice(a, b)).filter(|t| !t.is_empty())
    }
}

// ---- drawing

/// A toolbar button showing one of Rivet's glyphs; `on` draws the selected tile under it.
fn tool(ui: &mut egui::Ui, g: Glyph, tip: &str, enabled: bool, on: bool) -> egui::Response {
    toolbar::icon_button(ui, g, "", tip, enabled, on, true, toolbar::BUTTON)
}

/// A toolbar button with words, which stays down while `on`.
fn toggle(ui: &mut egui::Ui, label: &str, tip: &str, on: bool) -> egui::Response {
    toolbar::icon_button(ui, toolbar::Icon::None, label, tip, true, on, true, Vec2::new(0.0, toolbar::BUTTON.y))
}

/// A rendered page (or the part `sub` of it, as fractions of the page before rotation) drawn
/// over the page's place on screen, turned as the page is.
fn paint_page(p: &egui::Painter, tex: &egui::TextureHandle, r: Rect, rot: u8, sub: [f32; 4]) {
    let mut mesh = egui::Mesh::with_texture(tex.id());
    let corners = [[sub[0], sub[1]], [sub[2], sub[1]], [sub[2], sub[3]], [sub[0], sub[3]]];
    let uvs = [Pos2::new(0.0, 0.0), Pos2::new(1.0, 0.0), Pos2::new(1.0, 1.0), Pos2::new(0.0, 1.0)];
    for (c, uv) in corners.into_iter().zip(uvs) {
        let [u, v] = view::to_shown(rot, c);
        mesh.vertices.push(egui::epaint::Vertex { pos: Pos2::new(r.left() + u * r.width(), r.top() + v * r.height()), uv, color: Color32::WHITE });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(mesh));
}

fn rgb(c: Color32) -> [u8; 3] {
    [c.r(), c.g(), c.b()]
}

/// A row of the outline, as shown.
struct OutlineRow {
    path: Vec<usize>,
    depth: usize,
    title: String,
    page: Option<usize>,
    parent: bool,
}

fn outline_rows(items: &[OutlineItem], at: &mut Vec<usize>, open: Option<&HashSet<Vec<usize>>>, out: &mut Vec<OutlineRow>) {
    for (i, it) in items.iter().enumerate() {
        at.push(i);
        out.push(OutlineRow { path: at.clone(), depth: at.len() - 1, title: it.title.clone(), page: it.page, parent: !it.children.is_empty() });
        if open.is_none_or(|o| o.contains(at)) {
            outline_rows(&it.children, at, open, out);
        }
        at.pop();
    }
}

impl DocsApp {
    /// The toolbar: the sidebar and Open, the document's name; then turning, the page views,
    /// Find, and the menu.
    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let hamburger = self.appmenu.placement(self.settings.show_menubar) == Placement::Hamburger;
        let doc = self.doc.as_ref().map(|d| (d.info.title.clone().filter(|t| t.len() < 80).unwrap_or_else(|| d.name()), d.path.display().to_string(), d.kind));
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = toolbar::SPACING;
            if doc.is_some() && tool(ui, Glyph::Sidebar, &self.tip(t!("tip-sidebar"), Cmd::Sidebar), true, false).clicked() {
                self.run(Cmd::Sidebar);
            }
            if tool(ui, Glyph::Open, &self.tip(t!("tip-open"), Cmd::Open), !self.chooser.busy(), false).clicked() {
                self.pick();
            }
            if let Some((name, path, _)) = &doc {
                ui.add_space(toolbar::GROUP_GAP);
                let room = ui.available_width() - self.bar_right - toolbar::GROUP_GAP;
                if room >= 24.0 {
                    ui.scope(|ui| {
                        ui.set_max_width(room);
                        ui.add(egui::Label::new(egui::RichText::new(name).strong().size(14.0 * rivet_look::fonts::scale())).truncate()).on_hover_text(path);
                    });
                }
            }
            let right = ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = toolbar::SPACING;
                if hamburger {
                    rivet_menu::hamburger(ui, t!("menu-button"), |m| self.menus(m, &ctx));
                }
                if let Some((_, _, kind)) = doc {
                    if tool(ui, Glyph::Find, &self.tip(t!("tip-find"), Cmd::Find), true, self.find.open).clicked() {
                        if self.find.open {
                            self.find.open = false;
                        } else {
                            self.run(Cmd::Find);
                        }
                    }
                    if kind == Kind::Pdf && tool(ui, Glyph::DarkPage, t!("tip-dark-pages"), true, self.dark_pages.is_some()).clicked() {
                        self.run(Cmd::DarkPages);
                    }
                    if tool(ui, Glyph::SinglePage, t!("tip-single-page"), true, !self.continuous).clicked() {
                        self.run(Cmd::Continuous);
                    }
                    if tool(ui, Glyph::RotateRight, &self.tip(t!("tip-rotate"), Cmd::RotateRight), true, false).clicked() {
                        self.run(Cmd::RotateRight);
                    }
                }
                ui.min_rect().width()
            });
            if (right.inner - self.bar_right).abs() > 0.5 {
                self.bar_right = right.inner;
                ctx.request_repaint();
            }
        });
    }

    /// The bar along the bottom: the page you're on, what just happened, and the zoom.
    fn bottom_bar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let v = ui.visuals().clone();
        let n = self.doc.as_ref().map_or(0, |d| d.sizes.len());
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = toolbar::SPACING;
            if !self.page_field_on {
                self.page_field = (self.current + 1).to_string();
            }
            let field = ui.add(egui::TextEdit::singleline(&mut self.page_field).desired_width(38.0).align(Align2::CENTER_CENTER)).accessible_name(t!("page-field"));
            self.page_field_on = field.has_focus();
            if field.lost_focus()
                && ui.input(|i| i.key_pressed(Key::Enter))
                && let Ok(p) = self.page_field.trim().parse::<usize>()
            {
                self.follow(p.clamp(1, n.max(1)) - 1, None);
            }
            ui.label(egui::RichText::new(t!("page-of", total = n)).color(v.weak_text_color()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = toolbar::SPACING;
                if tool(ui, Glyph::ZoomIn, &self.tip(t!("tip-zoom-in"), Cmd::ZoomIn), true, false).clicked() {
                    self.run(Cmd::ZoomIn);
                }
                let label = match self.zoom {
                    Zoom::Width => t!("zoom-fit-width").to_string(),
                    Zoom::Page => t!("zoom-fit-page").to_string(),
                    Zoom::Scale(s) => t!("zoom-percent", percent = (s * 100.0).round() as i64),
                };
                let chevron = self.icons.symbol(&ctx, &["pan-down-symbolic", "go-down-symbolic"], 12.0);
                toolbar::choice_button(ui, &label, chevron.as_ref(), t!("menu-zoom"), |ui| self.zoom_items(&mut Menus::popup(ui)));
                if tool(ui, Glyph::ZoomOut, &self.tip(t!("tip-zoom-out"), Cmd::ZoomOut), true, false).clicked() {
                    self.run(Cmd::ZoomOut);
                }
                ui.add_space(toolbar::GROUP_GAP);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add_space(toolbar::GROUP_GAP);
                    self.lines.bar(ui);
                });
            });
        });
    }

    /// The zoom's choices: the menus' View > Zoom and the toolbar's zoom button.
    fn zoom_items(&mut self, m: &mut Menus) {
        if m.radio(t!("zoom-fit-width"), &self.key_of(Cmd::FitWidth), self.zoom == Zoom::Width) {
            self.run(Cmd::FitWidth);
        }
        if m.radio(t!("zoom-fit-page"), &self.key_of(Cmd::FitPage), self.zoom == Zoom::Page) {
            self.run(Cmd::FitPage);
        }
        m.separator();
        for s in ZOOMS {
            if m.radio(&t!("zoom-percent", percent = (s * 100.0).round() as i64), &if s == 1.0 { self.key_of(Cmd::ActualSize) } else { String::new() }, self.zoom == Zoom::Scale(s)) {
                self.set_zoom(Zoom::Scale(s));
            }
        }
        m.separator();
        self.item(m, Cmd::ZoomIn, true);
        self.item(m, Cmd::ZoomOut, true);
    }

    /// The app's menus, written once: the menu bar, the toolbar's menu button, or the panel's
    /// App Menu.
    fn menus(&mut self, m: &mut Menus, ctx: &egui::Context) {
        let has = self.doc.is_some();
        let pdf = self.doc.as_ref().is_some_and(|d| d.kind == Kind::Pdf);
        m.menu(t!("menu-file"), |m| {
            let busy = self.chooser.busy();
            self.item(m, Cmd::Open, !busy);
            let print = pdf && self.can_print && !self.printing;
            self.item(m, Cmd::Print, print);
            m.separator();
            self.item(m, Cmd::Properties, has);
            m.separator();
            self.item(m, Cmd::Quit, true);
        });
        m.menu(t!("menu-edit"), |m| {
            if m.item(t!("menu-copy"), "Ctrl+C", self.selection.is_some())
                && let Some(text) = self.selected_text()
            {
                ctx.copy_text(text);
            }
            self.item(m, Cmd::SelectAll, has);
            m.separator();
            self.item(m, Cmd::Find, has);
            let hits = !self.find.hits.is_empty();
            self.item(m, Cmd::FindNext, hits);
            self.item(m, Cmd::FindPrevious, hits);
            m.separator();
            self.item(m, Cmd::Preferences, true);
        });
        m.menu(t!("menu-view"), |m| {
            let side = self.sidebar != Side::Hidden;
            if self.check(m, Cmd::Sidebar, side) && has {
                self.run(Cmd::Sidebar);
            }
            let single = !self.continuous;
            if self.check(m, Cmd::Continuous, single) {
                self.run(Cmd::Continuous);
            }
            let status = self.settings.show_statusbar;
            if self.check(m, Cmd::StatusBar, status) {
                self.run(Cmd::StatusBar);
            }
            m.menu(t!("menu-dark-pages"), |m| {
                for (label, what) in [(t!("dark-with-desktop"), DarkPages::Auto), (t!("dark-always"), DarkPages::On), (t!("dark-never"), DarkPages::Off)] {
                    if m.radio(label, "", self.settings.dark_pages == what) {
                        self.settings.dark_pages = what;
                        self.save_settings();
                    }
                }
            });
            m.separator();
            m.menu(t!("menu-zoom"), |m| self.zoom_items(m));
            self.item(m, Cmd::RotateRight, has);
            self.item(m, Cmd::RotateLeft, has);
            let full = self.fullscreen;
            if self.check(m, Cmd::FullScreen, full) {
                self.run(Cmd::FullScreen);
            }
            m.separator();
            self.item(m, Cmd::QuickActions, true);
            // On a panel's App Menu the window has no bar to show.
            let bar = self.settings.show_menubar;
            if !m.recording() && self.check(m, Cmd::MenuBar, bar) {
                self.toggle_menubar();
            }
        });
        m.menu(t!("menu-go"), |m| {
            self.item(m, Cmd::First, has);
            self.item(m, Cmd::Last, has);
            let back = !self.history.is_empty();
            self.item(m, Cmd::Back, back);
        });
        m.menu(t!("menu-help"), |m| {
            self.item(m, Cmd::Keyboard, true);
            self.item(m, Cmd::About, true);
        });
    }

    fn find_bar(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = toolbar::SPACING;
            let focus = std::mem::take(&mut self.find.focus);
            let out = SearchBox::new(&mut self.find.query, "docs-find", t!("find-hint")).width(280.0).focus(focus).show(ui);
            if out.changed {
                self.find.changed = Some(Instant::now());
            }
            let edit = out.response;
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
            let back = ui.input(|i| i.modifiers.shift);
            if enter {
                edit.request_focus();
            }
            let n = self.find.hits.len();
            let tip = |text: &str, fixed: &str, k: String| if k.is_empty() { rivet_look::keys::with_keys(text, fixed) } else { rivet_look::keys::with_keys(text, &format!("{fixed}, {k}")) };
            if tool(ui, Glyph::Up, &tip(t!("find-previous"), "Shift+Enter", self.key_of(Cmd::FindPrevious)), n > 0, false).clicked() || (enter && back) {
                self.find_step(false);
            }
            if tool(ui, Glyph::Down, &tip(t!("find-next"), "Enter", self.key_of(Cmd::FindNext)), n > 0, false).clicked() || (enter && !back) {
                self.find_step(true);
            }
            if toggle(ui, t!("find-match-case"), t!("find-match-case-tip"), self.find.match_case).clicked() {
                self.find.match_case = !self.find.match_case;
                self.find.changed = Some(Instant::now() - Duration::from_secs(1));
            }
            let total = self.doc.as_ref().map_or(0, |d| d.sizes.len());
            let says = if self.find.sent.0.is_empty() {
                String::new()
            } else if n == 0 && self.find.done {
                t!("find-not-found").to_string()
            } else if n == 0 {
                t!("find-searching", page = self.find.searched.max(1), total = total)
            } else {
                match (self.find.current, self.find.done) {
                    (Some(c), true) => t!("find-at", at = c + 1, count = n),
                    (Some(c), false) => t!("find-at-searching", at = c + 1, count = n),
                    (None, true) => t!("find-count", count = n),
                    (None, false) => t!("find-count-searching", count = n),
                }
            };
            ui.label(egui::RichText::new(says).color(v.weak_text_color()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if tool(ui, Glyph::Close, t!("find-close"), true, false).clicked() {
                    self.find.open = false;
                }
            });
        });
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let has_outline = self.doc.as_ref().is_some_and(|d| !d.outline.is_empty());
        if has_outline {
            let mut side = if self.sidebar == Side::Outline { Side::Outline } else { Side::Pages };
            if widgets::segmented(ui, &mut side, &[(Side::Pages, t!("side-pages")), (Side::Outline, t!("side-outline"))]).changed() {
                self.sidebar = side;
                self.settings.sidebar = side;
                self.thumbs_at = usize::MAX;
                self.save_settings();
            }
        } else {
            sidebar::heading(ui, t!("side-pages"));
        }
        ui.add_space(6.0);
        if self.sidebar == Side::Outline && has_outline {
            self.outline(ui);
        } else {
            self.thumbnails(ui);
        }
    }

    fn thumbnails(&mut self, ui: &mut egui::Ui) {
        let Some(d) = &self.doc else { return };
        let v = ui.visuals().clone();
        let (n, id, rot, kind) = (d.sizes.len(), d.id, self.rot, d.kind);
        let sizes = d.sizes.clone();
        let row_h = THUMB_BOX.y + 30.0;
        let ppp = ui.ctx().pixels_per_point();
        let mut area = egui::ScrollArea::vertical().id_salt("docs-thumbs").auto_shrink([false, false]);
        let hovered = ui.rect_contains_pointer(ui.available_rect_before_wrap());
        if self.thumbs_at != self.current && (!hovered || self.thumb_follow) {
            self.thumbs_at = self.current;
            area = area.vertical_scroll_offset((self.current as f32 * row_h - (ui.available_height() - row_h) / 2.0).max(0.0));
        }
        let paper = if self.dark_pages.is_some() { v.extreme_bg_color } else { Color32::WHITE };
        let retro = rivet_look::style::retro(ui.ctx());
        let mut go = None;
        let mut wanted = Vec::new();
        ui.scope_builder(a11y::area(Role::ListBox, t!("side-pages")), |ui| {
            area.show_rows(ui, row_h, n, |ui, range| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for p in range {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::CLICK);
                    let resp = resp.role(Role::ListBoxOption, t!("page-number", page = p + 1)).selected(p == self.current);
                    let size = sizes[p];
                    let [w, h] = view::turned(size, rot);
                    let fit = (THUMB_BOX.x / w.max(1.0)).min(THUMB_BOX.y / h.max(1.0));
                    let tr = Rect::from_center_size(Pos2::new(r.center().x, r.top() + 6.0 + THUMB_BOX.y / 2.0), Vec2::new(w * fit, h * fit));
                    let on = p == self.current;
                    // The current page sits on the selected tile, as a selected row does.
                    let cell = Rect::from_center_size(Pos2::new(r.center().x, r.center().y), Vec2::new(THUMB_BOX.x + 20.0, row_h - 4.0));
                    let ink = list::paint(ui.painter(), cell, &v, v.panel_fill, on, resp.hovered(), None);
                    let painter = ui.painter();
                    painter.rect_filled(tr, r_xs(), paper);
                    let (uw, uh) = ((size[0] * fit * ppp).round().max(1.0) as u32, (size[1] * fit * ppp).round().max(1.0) as u32);
                    match self.thumbs.get(&p) {
                        Some(t) => {
                            paint_page(painter, &t.tex, tr, rot, [0.0, 0.0, 1.0, 1.0]);
                            if (t.w, t.h) != (uw, uh) {
                                wanted.push((p, uw, uh));
                            }
                        }
                        None => wanted.push((p, uw, uh)),
                    }
                    let edge = if retro { Stroke::new(1.5, retro_line(&v)) } else { Stroke::new(1.0, palette::mix(v.panel_fill, v.text_color(), 0.15)) };
                    painter.rect_stroke(tr, r_xs(), edge, egui::StrokeKind::Outside);
                    painter.text(Pos2::new(r.center().x, tr.bottom() + 12.0), Align2::CENTER_CENTER, (p + 1).to_string(), ui_font(12.0), if on { ink.text } else { ink.weak });
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        go = Some(p);
                    }
                }
            });
        });
        let dark = if kind == Kind::Pdf { self.dark_pages } else { None };
        for (p, w, h) in wanted {
            let key = (p, w, h, None, true);
            if self.asked.insert(key) {
                self.worker.send(Request::Render(Job { doc: id, page: p, width: w, height: h, clip: None, dark, thumb: true }));
            }
        }
        if let Some(p) = go {
            self.thumbs_at = p;
            self.go(p, None);
            self.thumb_follow = false;
        }
    }

    fn outline(&mut self, ui: &mut egui::Ui) {
        let Some(d) = &self.doc else { return };
        let v = ui.visuals().clone();
        let mut rows = Vec::new();
        outline_rows(&d.outline, &mut Vec::new(), Some(&self.outline_open), &mut rows);
        // The section the current page is in: the last entry starting on or before it.
        let mut all = Vec::new();
        outline_rows(&d.outline, &mut Vec::new(), None, &mut all);
        let here = all.iter().filter(|r| r.page.is_some_and(|p| p <= self.current)).max_by_key(|r| r.page).map(|r| r.path.clone());
        let mut toggle = None;
        let mut go = None;
        ui.scope_builder(a11y::area(Role::Tree, t!("side-outline")), |ui| {
            egui::ScrollArea::vertical().id_salt("docs-outline").auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for row in &rows {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), list::ROW), Sense::click());
                    let resp = resp.role(Role::TreeItem, &row.title);
                    let resp = if row.parent { resp.expanded(self.outline_open.contains(&row.path)) } else { resp };
                    // The current section, or the entry it is folded away under.
                    let on = here.as_ref().is_some_and(|h| *h == row.path || (h.starts_with(&row.path) && !self.outline_open.contains(&row.path)));
                    let ink = list::paint(ui.painter(), r, &v, v.panel_fill, on, resp.hovered(), None);
                    let x = r.left() + 6.0 + row.depth as f32 * list::INDENT;
                    if row.parent {
                        list::paint_disclosure(ui.painter(), Pos2::new(x + 5.0, r.center().y), self.outline_open.contains(&row.path), ink.weak);
                    }
                    // A long title ends in an ellipsis, with the whole of it on hover.
                    let room = r.right() - (x + 16.0) - 4.0;
                    let g = widgets::one_line(ui.painter(), &row.title, ui_font(13.0), ink.text, room);
                    let text_at = Pos2::new(x + 16.0, r.center().y - g.size().y / 2.0);
                    let cut = g.elided;
                    ui.painter().galley(text_at, g, ink.text);
                    let resp = if cut { resp.on_hover_text(&row.title) } else { resp };
                    if resp.clicked() {
                        let by_keyboard = resp.interact_pointer_pos().is_none();
                        let on_arrow = resp.interact_pointer_pos().is_some_and(|p| p.x < x + 14.0);
                        if row.parent && (on_arrow || row.page.is_none() || by_keyboard) {
                            toggle = Some(row.path.clone());
                        }
                        if !(row.parent && on_arrow)
                            && let Some(p) = row.page
                        {
                            go = Some(p);
                        }
                    }
                    if resp.double_clicked() && row.parent {
                        toggle = Some(row.path.clone());
                    }
                }
            });
        });
        if let Some(t) = toggle
            && !self.outline_open.remove(&t)
        {
            self.outline_open.insert(t);
        }
        if let Some(p) = go {
            self.follow(p, None);
        }
    }
}

impl DocsApp {
    fn pages_view(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let rect = ui.available_rect_before_wrap();
        let resp = ui.interact(rect, egui::Id::unique("docs-pages"), Sense::CLICK | Sense::DRAG).role(Role::Document, self.doc.as_ref().map_or(t!("pages-name").to_string(), |d| d.name()));
        let v = ui.visuals().clone();
        let Some(d) = &self.doc else {
            if let Some((_, p)) = &self.opening {
                let title = t!("opening", name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
                let stop = empty::page(ui, None, &title, "", t!("opening-stop"));
                widgets::paint_spinner(ui, Pos2::new(rect.center().x, rect.top() + rect.height() * empty::TOP - 24.0), true);
                if stop {
                    self.stop_opening();
                }
                return;
            }
            let ctx = ui.ctx().clone();
            let icon = self.icons.symbol(&ctx, &["x-office-document-symbolic", "text-x-generic-symbolic"], empty::ICON);
            let (title, line) = match &self.failed {
                Some(f) => (f.title.clone(), f.line.clone()),
                None => (t!("empty-title").to_string(), t!("empty-line").to_string()),
            };
            if empty::page(ui, icon.as_ref(), &title, &line, t!("empty-open")) {
                self.pick();
            }
            return;
        };
        let (id, kind, sizes) = (d.id, d.kind, d.sizes.clone());
        if sizes.is_empty() {
            return;
        }
        let retro = rivet_look::style::retro(ui.ctx());
        let ppp = ui.ctx().pixels_per_point();
        let view = rect.size();
        self.view = view;
        let rot = self.rot;

        // The zoom, held still at the middle of the view (or under the pointer).
        let single = |c: usize, continuous: bool| (!continuous).then_some(c);
        let old = view::layout(&sizes, rot, self.scale, single(self.current, self.continuous), view);
        let scale = view::scale_for(self.zoom, &sizes, rot, view, self.current);
        if (scale - self.scale).abs() > 1e-4 {
            let at = self.zoom_anchor.take().unwrap_or(view / 2.0);
            let spot = self.scroll + at;
            let p = old.page_at(spot.y);
            let r = old.rects[p];
            let frac = (spot - r.min.to_vec2()) / r.size().max(Vec2::splat(1.0));
            self.scale = scale;
            self.scale_changed = Instant::now();
            let new = view::layout(&sizes, rot, scale, single(self.current, self.continuous), view);
            let nr = new.rects[p];
            if !nr.is_negative() {
                self.scroll = nr.min.to_vec2() + frac * nr.size() - at;
            }
        }
        self.zoom_anchor = None;
        let lay = view::layout(&sizes, rot, self.scale, single(self.current, self.continuous), view);
        if let Some((p, y)) = self.jump.take()
            && let Some(r) = lay.rects.get(p).filter(|r| !r.is_negative())
        {
            let down = if rot == 0 { y.unwrap_or(0.0) * self.scale } else { 0.0 };
            // The page's top edge just below the bar, with no sliver of the page before it.
            self.scroll.y = r.top() - if p == 0 { MARGIN } else { GAP / 2.0 } + down;
            self.scroll.x = (lay.size.x - view.x) / 2.0;
        }

        // Scrolling, zooming and the keys.
        let (wheel, pinch) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta()));
        let over = resp.contains_pointer();
        if over && pinch != 1.0 {
            self.zoom_anchor = resp.hover_pos().map(|p| p - rect.min);
            self.set_zoom(Zoom::Scale((self.scale * pinch).clamp(view::MIN_SCALE, view::MAX_SCALE)));
        } else if over {
            self.scroll -= wheel;
            if !self.continuous && lay.size.y <= view.y + 1.0 && wheel.y != 0.0 {
                self.wheel += wheel.y;
            }
        }
        let typing = ui.ctx().egui_wants_keyboard_input();
        let n = sizes.len();
        if !typing && self.quick.is_none() && self.password.is_none() {
            let (down, up, pg_down, pg_up, left, right) = ui.input_mut(|i| {
                let k = |i: &mut egui::InputState, key| take(i, Modifiers::NONE, key);
                (k(i, Key::ArrowDown), k(i, Key::ArrowUp), k(i, Key::PageDown) || k(i, Key::Space), k(i, Key::PageUp) || take(i, Modifiers::SHIFT, Key::Space), k(i, Key::ArrowLeft), k(i, Key::ArrowRight))
            });
            let bottom = (lay.size.y - view.y).max(0.0);
            if down {
                self.scroll.y += 48.0;
            }
            if up {
                self.scroll.y -= 48.0;
            }
            if self.continuous {
                if pg_down {
                    self.scroll.y += view.y * 0.9;
                }
                if pg_up {
                    self.scroll.y -= view.y * 0.9;
                }
                if lay.size.x <= view.x + 1.0 {
                    if right {
                        self.go(self.current + 1, None);
                    }
                    if left && self.current > 0 {
                        self.go(self.current - 1, None);
                    }
                } else {
                    self.scroll.x += if right { 48.0 } else { 0.0 } - if left { 48.0 } else { 0.0 };
                }
            } else {
                // One page at a time: Page Down scrolls to the end of the page, then turns it.
                let next = right || (pg_down && self.scroll.y >= bottom - 1.0) || self.wheel < -60.0;
                let prev = left || (pg_up && self.scroll.y <= 1.0) || self.wheel > 60.0;
                if next && self.current + 1 < n {
                    self.wheel = 0.0;
                    self.go(self.current + 1, None);
                } else if prev && self.current > 0 {
                    self.wheel = 0.0;
                    self.go(self.current - 1, None);
                } else if pg_down {
                    self.scroll.y += view.y * 0.9;
                } else if pg_up {
                    self.scroll.y -= view.y * 0.9;
                }
                if next || prev {
                    self.wheel = 0.0;
                }
            }
        }
        // Dragging moves the page round, where there is no text to select.
        let on_text = kind == Kind::Pdf;
        if resp.dragged_by(egui::PointerButton::Middle) || (!on_text && resp.dragged_by(egui::PointerButton::Primary)) {
            self.scroll -= resp.drag_delta();
        }
        self.scroll.x = self.scroll.x.clamp(0.0, (lay.size.x - view.x).max(0.0));
        self.scroll.y = self.scroll.y.clamp(0.0, (lay.size.y - view.y).max(0.0));
        if self.continuous {
            let now = lay.page_at(self.scroll.y + view.y * 0.3);
            if now != self.current {
                self.current = now;
                self.moved = Some(Instant::now());
            }
        }

        // The pages.
        let painter = ui.painter_at(rect);
        let origin = rect.min.to_vec2() - self.scroll;
        let shown = lay.pages_in(self.scroll.y, self.scroll.y + view.y);
        // Sharp parts are kept only for the pages on screen and the ones beside them.
        self.details.retain(|p, _| shown.iter().any(|s| s.abs_diff(*p) <= 1));
        let paper = if self.dark_pages.is_some() { v.extreme_bg_color } else { Color32::WHITE };
        let dark = if kind == Kind::Pdf { self.dark_pages } else { None };
        let settled = self.scale_changed.elapsed() > Duration::from_millis(200);
        let mut renders = Vec::new();
        let mut texts = Vec::new();
        let pointer = resp.hover_pos();
        let mut under: Option<(usize, Rect)> = None;
        for &p in &shown {
            let r = lay.rects[p].translate(origin);
            if pointer.is_some_and(|q| r.contains(q)) {
                under = Some((p, r));
            }
            let size = sizes[p];
            if retro {
                // Retro: each page sits on a hard shadow, outlined in ink.
                painter.rect_filled(r.translate(Vec2::splat(4.0)), egui::CornerRadius::ZERO, retro_ink(&v));
                painter.rect_filled(r.expand(1.5), egui::CornerRadius::ZERO, retro_line(&v));
            } else {
                painter.rect_filled(r.expand(1.0), egui::CornerRadius::ZERO, palette::mix(v.panel_fill, Color32::BLACK, 0.25));
            }
            painter.rect_filled(r, egui::CornerRadius::ZERO, paper);
            let (fw, fh) = (size[0] * self.scale * ppp, size[1] * self.scale * ppp);
            let k = (CAP / fw.max(fh)).min(1.0);
            let (bw, bh) = ((fw * k).round().max(1.0) as u32, (fh * k).round().max(1.0) as u32);
            let have = self.pages.get(&p).map(|t| {
                paint_page(&painter, &t.tex, r, rot, [0.0, 0.0, 1.0, 1.0]);
                (t.w, t.h)
            });
            if have != Some((bw, bh)) && (settled || have.is_none()) {
                renders.push(Job { doc: id, page: p, width: bw, height: bh, clip: None, dark, thumb: false });
            }
            if k < 1.0 {
                // Too big to draw whole: the part on screen again, sharp.
                let full = [fw.round() as u32, fh.round() as u32];
                let seen = r.intersect(rect);
                let a = view::screen_to_page(r, size, rot, seen.min);
                let b = view::screen_to_page(r, size, rot, seen.max);
                let fx = |x: f32| (x / size[0].max(1.0)).clamp(0.0, 1.0);
                let fy = |y: f32| (y / size[1].max(1.0)).clamp(0.0, 1.0);
                let need = [(fx(a[0].min(b[0])) * fw) as u32, (fy(a[1].min(b[1])) * fh) as u32, (fx(a[0].max(b[0])) * fw).ceil() as u32, (fy(a[1].max(b[1])) * fh).ceil() as u32];
                let fresh = self.details.get(&p).filter(|dt| dt.full == full);
                if let Some(dt) = fresh {
                    let c = dt.clip;
                    paint_page(&painter, &dt.tex, r, rot, [c[0] as f32 / fw, c[1] as f32 / fh, c[2] as f32 / fw, c[3] as f32 / fh]);
                }
                let covers = fresh.is_some_and(|dt| dt.clip[0] <= need[0] && dt.clip[1] <= need[1] && dt.clip[2] >= need[2] && dt.clip[3] >= need[3]);
                if !covers && settled {
                    // Some room round it, so a little scrolling needs nothing new.
                    let (mw, mh) = ((need[2] - need[0]) / 3 + 64, (need[3] - need[1]) / 3 + 64);
                    let clip = [need[0].saturating_sub(mw), need[1].saturating_sub(mh), (need[2] + mw).min(full[0]), (need[3] + mh).min(full[1])];
                    if !self.asked.iter().any(|a| a.0 == p && a.3.is_some() && a.1 == full[0]) {
                        renders.push(Job { doc: id, page: p, width: full[0], height: full[1], clip: Some(clip), dark, thumb: false });
                    }
                }
            }
            if kind == Kind::Pdf && !self.doc.as_ref().is_some_and(|d| d.asked_text.contains(&p)) {
                texts.push(p);
            }
            // Search matches, then the selection.
            let doc = self.doc.as_ref().expect("open");
            let others = rivet_look::theme::status(ui.ctx()).warning.gamma_multiply(0.45);
            for (i, (hp, areas)) in self.find.hits.iter().enumerate() {
                if *hp != p {
                    continue;
                }
                let current = self.find.current == Some(i);
                for a in areas {
                    let s = view::area_to_screen(r, size, rot, *a).expand(1.0);
                    painter.rect_filled(s, r_xs(), if current { accent.gamma_multiply(0.55) } else { others });
                    if current {
                        painter.rect_stroke(s, r_xs(), Stroke::new(1.5, accent), egui::StrokeKind::Outside);
                    }
                }
            }
            if let Some(sel) = self.selection.filter(|s| s.page == p)
                && let Some((Some(t), _)) = doc.texts.get(&p)
            {
                let (a, b) = sel.range();
                for area in t.areas(a, b) {
                    painter.rect_filled(view::area_to_screen(r, size, rot, area), 0.0, accent.gamma_multiply(0.35));
                }
            }
        }

        // Links and selecting text, on the page under the pointer.
        self.hover_link = None;
        let mut follow: Option<Target> = None;
        if let Some((p, r)) = under
            && let Some(q) = pointer
        {
            let size = sizes[p];
            let at = view::screen_to_page(r, size, rot, q);
            let doc = self.doc.as_ref().expect("open");
            let (text, links) = match doc.texts.get(&p) {
                Some((t, l)) => (t.as_ref(), l.as_slice()),
                None => (None, &[][..]),
            };
            let link = links.iter().find(|l| at[0] >= l.area[0] && at[0] <= l.area[2] && at[1] >= l.area[1] && at[1] <= l.area[3]).cloned();
            if let Some(l) = &link {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                self.hover_link = Some(match &l.to {
                    Target::Url(u) => u.clone(),
                    Target::Page(n, _) => t!("page-number", page = n + 1),
                });
            } else if let Some(t) = text
                && t.boxes.iter().any(|b| at[0] >= b[0] && at[0] <= b[2] && at[1] >= b[1] && at[1] <= b[3])
            {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
            }
            if let Some(t) = text {
                if resp.drag_started_by(egui::PointerButton::Primary) && link.is_none() {
                    if let Some(i) = t.nearest(at[0], at[1]) {
                        self.selection = Some(Selection { page: p, anchor: i, head: i });
                        self.selecting = true;
                    }
                } else if self.selecting
                    && resp.dragged_by(egui::PointerButton::Primary)
                    && let (Some(sel), Some(i)) = (self.selection.as_mut(), t.nearest(at[0], at[1]))
                    && sel.page == p
                {
                    sel.head = i;
                }
                if resp.triple_clicked() {
                    if let Some(i) = t.nearest(at[0], at[1]) {
                        let (a, b) = t.line(i);
                        self.selection = Some(Selection { page: p, anchor: a, head: b.saturating_sub(1).max(a) });
                    }
                } else if resp.double_clicked()
                    && let Some(i) = t.nearest(at[0], at[1])
                {
                    let (a, b) = t.word(i);
                    self.selection = Some(Selection { page: p, anchor: a, head: b.saturating_sub(1).max(a) });
                }
            }
            if resp.clicked() {
                match link {
                    Some(l) => follow = Some(l.to),
                    None => self.selection = None,
                }
            }
        }
        if resp.drag_stopped() {
            self.selecting = false;
        }
        // While selecting, the view scrolls when the pointer goes past its top or bottom.
        if self.selecting
            && let Some(q) = resp.interact_pointer_pos()
        {
            if q.y > rect.bottom() - 20.0 {
                self.scroll.y += 12.0;
            } else if q.y < rect.top() + 20.0 {
                self.scroll.y -= 12.0;
            }
        }
        match follow {
            Some(Target::Page(p, y)) => self.follow(p, y),
            Some(Target::Url(u)) => {
                if self.live()
                    && let Err(e) = rivet_xdg::launch::open_url(&u)
                {
                    self.say(Line::problem(t!("error-link"), e.to_string(), ""));
                }
            }
            None => {}
        }

        // The scroll bar.
        if lay.size.y > view.y + 1.0 {
            let track = Rect::from_min_max(Pos2::new(rect.right() - 10.0, rect.top() + 4.0), Pos2::new(rect.right() - 3.0, rect.bottom() - 4.0));
            let h = (view.y / lay.size.y * track.height()).max(28.0);
            let room = (track.height() - h).max(1.0);
            let max = lay.size.y - view.y;
            let top = track.top() + self.scroll.y / max * room;
            let thumb = Rect::from_min_size(Pos2::new(track.left(), top), Vec2::new(track.width(), h));
            let bar = ui.interact(track.expand2(Vec2::new(3.0, 0.0)), egui::Id::unique("docs-scroll"), Sense::CLICK | Sense::DRAG).role(Role::ScrollBar, t!("scroll-name"));
            if bar.dragged() {
                self.scroll.y = (self.scroll.y + bar.drag_delta().y / room * max).clamp(0.0, max);
            } else if bar.clicked()
                && let Some(q) = bar.interact_pointer_pos()
            {
                self.scroll.y = ((q.y - track.top() - h / 2.0) / room * max).clamp(0.0, max);
            }
            let strong = bar.hovered() || bar.dragged();
            painter.rect_filled(thumb, r_xs(), palette::mix(v.panel_fill, v.text_color(), if strong { 0.45 } else { 0.25 }));
        }

        // Where the link under the pointer goes, along the bottom.
        if let Some(text) = self.hover_link.clone() {
            let ctx = ui.ctx().clone();
            egui::Area::new(egui::Id::unique("docs-link")).order(rivet_look::windows::OVER_CONTENT).interactable(false).fixed_pos(Pos2::new(rect.left() + 10.0, rect.bottom() - 10.0)).pivot(Align2::LEFT_BOTTOM).show(&ctx, |ui| {
                let frame = egui::Frame::popup(ui.style()).inner_margin(egui::Margin::symmetric(8, 4));
                rivet_look::ink::framed(frame, &v).show(ui, |ui| {
                    ui.set_max_width((view.x - 40.0).max(100.0));
                    ui.add(egui::Label::new(egui::RichText::new(text).size(12.5 * rivet_look::fonts::scale())).truncate());
                });
            });
        }

        // Ask for what is missing, and say which pages are on screen.
        let near: HashSet<usize> = shown.iter().flat_map(|p| [p.saturating_sub(1), *p, (*p + 1).min(n.saturating_sub(1))]).collect();
        if near != self.showing {
            self.asked.retain(|a| a.4 || near.contains(&a.0));
            self.showing = near.clone();
            self.worker.send(Request::Showing { doc: id, pages: near });
        }
        for job in renders {
            let key = (job.page, job.width, job.height, job.clip, job.thumb);
            if self.asked.insert(key) {
                self.worker.send(Request::Render(job));
            }
        }
        if let Some(d) = self.doc.as_mut() {
            for p in texts {
                d.asked_text.insert(p);
                self.worker.send(Request::Text { doc: id, page: p });
            }
        }
    }

    fn password_window(&mut self, ctx: &egui::Context) {
        let Some(mut pw) = self.password.take() else { return };
        let name = pw.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let title = t!("password-title", name = name.as_str());
        let line = if pw.wrong { t!("password-wrong") } else { t!("password-line") };
        let answer = dialog::ask_secret(ctx, "docs-password", &Question::new(&title, t!("password-open")).line(line), &mut pw.text, t!("password-field"));
        if answer == Some(Answer::Yes) && !pw.text.is_empty() {
            self.open(pw.path, Some(pw.text));
        } else if answer != Some(Answer::No) {
            self.password = Some(pw);
        }
    }

    /// The question asked when a comic book unpacks to more than the limit: open it, or not.
    fn past_limit_window(&mut self, ctx: &egui::Context) {
        let Some(path) = self.past_limit.take() else { return };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let (title, line, yes) = rivet_doc::past_limit_question(&name);
        match dialog::confirm(ctx, "docs-past-limit", &Question::new(&title, &yes).line(&line)) {
            Some(Answer::Yes) => self.open_with(path, None, true),
            Some(Answer::No) => {}
            None => self.past_limit = Some(path),
        }
    }

    fn properties_window(&mut self, ctx: &egui::Context) {
        if !self.properties {
            return;
        }
        let Some(d) = &self.doc else {
            self.properties = false;
            return;
        };
        let mut rows: Vec<(&str, String)> = vec![(t!("props-file"), d.name()), (t!("props-folder"), d.path.parent().map(|p| p.display().to_string()).unwrap_or_default())];
        for (label, value) in [(t!("props-doc-title"), &d.info.title), (t!("props-author"), &d.info.author), (t!("props-subject"), &d.info.subject), (t!("props-made-with"), &d.info.producer)] {
            if let Some(v) = value {
                rows.push((label, v.clone()));
            }
        }
        if let Some(v) = &d.info.version {
            rows.push((t!("props-pdf-version"), v.clone()));
        }
        rows.push((t!("props-pages"), fmt::integer(d.sizes.len() as i64)));
        if d.kind == Kind::Pdf {
            let [w, h] = d.size(self.current);
            rows.push((t!("props-page-size"), t!("props-page-size-value", width = fmt::decimal((w / 72.0 * 25.4) as f64, 0), height = fmt::decimal((h / 72.0 * 25.4) as f64, 0), width_in = fmt::decimal((w / 72.0) as f64, 1), height_in = fmt::decimal((h / 72.0) as f64, 1))));
        }
        if let Ok(m) = std::fs::metadata(&d.path) {
            rows.push((t!("props-file-size"), fmt::size(m.len())));
        }
        let close = dialog::info(ctx, "docs-properties", t!("props-title"), |ui| {
            egui::Grid::new("docs-props").num_columns(2).spacing([16.0, 6.0]).show(ui, |ui| {
                for (k, v) in &rows {
                    ui.label(egui::RichText::new(*k).color(ui.visuals().weak_text_color()));
                    ui.add(egui::Label::new(v.as_str()).wrap());
                    ui.end_row();
                }
            });
        });
        if close {
            self.properties = false;
        }
    }

    fn quick_panel(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.quick.take() else { return };
        let q = panel.query.trim().to_string();
        let n = self.doc.as_ref().map_or(0, |d| d.sizes.len());
        let mut cmds: Vec<(String, String, String, Cmd)> = Vec::new();
        if let Ok(p) = q.parse::<usize>()
            && (1..=n).contains(&p)
        {
            cmds.push((rivet_look::keys::group_words("Go").into(), t!("quick-go-to-page", page = p), String::new(), Cmd::Page(p - 1)));
        }
        let mut list: Vec<(&str, Cmd)> = vec![("File", Cmd::Open)];
        if n > 0 {
            list.extend([
                ("Go", Cmd::First),
                ("Go", Cmd::Last),
                ("Go", Cmd::Back),
                ("Zoom", Cmd::FitWidth),
                ("Zoom", Cmd::FitPage),
                ("Zoom", Cmd::ActualSize),
                ("Zoom", Cmd::ZoomIn),
                ("Zoom", Cmd::ZoomOut),
                ("View", Cmd::RotateRight),
                ("View", Cmd::RotateLeft),
                ("View", Cmd::Continuous),
                ("View", Cmd::Sidebar),
                ("View", Cmd::StatusBar),
                ("Find", Cmd::Find),
                ("Find", Cmd::FindNext),
                ("Find", Cmd::FindPrevious),
                ("Edit", Cmd::SelectAll),
                ("File", Cmd::Properties),
            ]);
            if self.doc.as_ref().is_some_and(|d| d.kind == Kind::Pdf) {
                list.push(("View", Cmd::DarkPages));
                if self.can_print {
                    list.push(("File", Cmd::Print));
                }
            }
        }
        list.extend([("View", Cmd::FullScreen), ("View", Cmd::MenuBar), ("Window", Cmd::Preferences), ("Window", Cmd::Keyboard), ("Window", Cmd::About), ("File", Cmd::Quit)]);
        cmds.extend(list.into_iter().filter_map(|(g, c)| action_of(c).map(|a| (rivet_look::keys::group_words(g).to_string(), a.words().to_string(), self.settings.keys.shown(a), c))));
        let mut ranked: Vec<(i32, QuickRow, Cmd)> = cmds
            .into_iter()
            .filter_map(|(g, l, k, c)| {
                let state = match c {
                    Cmd::Continuous => Some(!self.continuous),
                    Cmd::DarkPages => Some(self.dark_pages.is_some()),
                    Cmd::StatusBar => Some(self.settings.show_statusbar),
                    Cmd::FullScreen => Some(self.fullscreen),
                    Cmd::MenuBar => Some(self.settings.show_menubar),
                    _ => None,
                };
                let s = fuzzy_score(&l, &q).or_else(|| fuzzy_score(&format!("{g} {l}"), &q).map(|v| v - 200))?;
                Some((s, QuickRow::Command { group: g, label: l, keys: k, state }, c))
            })
            .collect();
        // The outline's entries, by name.
        if let Some(d) = &self.doc {
            let mut all = Vec::new();
            outline_rows(&d.outline, &mut Vec::new(), None, &mut all);
            for r in all {
                if let (Some(p), Some(s)) = (r.page, fuzzy_score(&r.title, &q)) {
                    ranked.push((s - 50, QuickRow::Item { icon: None, name: r.title, sub: t!("page-number", page = p + 1) }, Cmd::Page(p)));
                }
            }
        }
        if !q.is_empty() {
            ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
        }
        ranked.truncate(200);
        let rows: Vec<QuickRow> = ranked
            .iter()
            .map(|r| match &r.1 {
                QuickRow::Command { group, label, keys, state } => QuickRow::Command { group: group.clone(), label: label.clone(), keys: keys.clone(), state: *state },
                QuickRow::Item { name, sub, .. } => QuickRow::Item { icon: None, name: name.clone(), sub: sub.clone() },
            })
            .collect();
        let text = QuickText { hint: t!("quick-hint"), empty: t!("quick-empty"), legend: t!("quick-legend"), none: "" };
        match panel.show(ctx, "docs-quick", &rows, &text, None) {
            Some(QuickEvent::Pick(i)) => {
                if let Some((_, _, c)) = ranked.get(i) {
                    self.run(*c);
                }
            }
            Some(QuickEvent::Close) => {}
            None => self.quick = Some(panel),
        }
    }
}

impl Drop for DocsApp {
    fn drop(&mut self) {
        self.remember();
    }
}

impl eframe::App for DocsApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(shot) = &self.shot {
            raw.focused = true;
            rivet_kit::scripted_click("RIVET_READER", shot.frames(), raw);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if !self.drops && self.live() {
            self.drops = true;
            rivet_kit::wldrop::start_for(frame, &ctx);
        }
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.settings.look.style);
        let choice = self.settings.look.choice();
        self.look.frame(&ctx, &choice, self.live());
        rivet_look::crash::show_unseen(&ctx, rivet_app::crash());
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        self.chooser.watch(frame);
        if let Some(((), paths)) = self.chooser.show(&ctx)
            && let Some(p) = paths.into_iter().next()
        {
            self.open(p, None);
        }
        let v = ctx.global_style().visuals.clone();
        let accent = self.look.accent(&choice);
        // Dark pages: when asked for (or the desktop is dark), for documents.
        let want = match self.settings.dark_pages {
            DarkPages::Auto => v.dark_mode,
            DarkPages::On => true,
            DarkPages::Off => false,
        };
        let look = (want && self.doc.as_ref().is_some_and(|d| d.kind == Kind::Pdf)).then(|| DarkLook { paper: rgb(v.extreme_bg_color), ink: rgb(v.text_color()) });
        if look != self.dark_pages {
            self.dark_pages = look;
            self.clear_pictures();
        }
        self.poll(&ctx);
        self.shortcuts(&ctx);
        let title = self.doc.as_ref().map_or("Rivet Reader".to_string(), |d| t!("window-title", name = d.name()));
        if self.live() && title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
        if appmenu.placement(self.settings.show_menubar) == Placement::Bar {
            egui::Panel::top("docs-menubar").show_separator_line(false).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(toolbar::SIDE_PAD, 2))).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut Menus::draw(ui), &ctx));
            });
        }
        toolbar::panel("docs-top", v.panel_fill).show(ui, |ui| self.top_bar(ui));
        if self.find.open && self.doc.is_some() {
            let find = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin { left: toolbar::SIDE_PAD, right: toolbar::SIDE_PAD, top: 0, bottom: 8 });
            egui::Panel::top("docs-find").show_separator_line(false).resizable(false).exact_size(toolbar::BUTTON.y + 8.0).frame(find).show(ui, |ui| self.find_bar(ui));
        }
        let status_bar = self.settings.show_statusbar && self.doc.is_some();
        if status_bar {
            egui::Panel::bottom("docs-status").show_separator_line(false).frame(rivet_look::status::frame(&v)).show(ui, |ui| self.bottom_bar(ui));
        }
        if self.doc.is_some() && self.sidebar != Side::Hidden {
            let side = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: 10, right: 10, top: 4, bottom: 8 });
            egui::Panel::left("docs-side").show_separator_line(false).resizable(false).exact_size(sidebar::NAV_WIDTH).frame(side).show(ui, |ui| self.sidebar(ui));
        }
        let middle = egui::Frame::new().fill(palette::mix(v.panel_fill, v.extreme_bg_color, 0.5)).corner_radius(r_md());
        // Retro: the pages sit in the Retro box, clear of the window's edges so the shadow shows.
        let middle = if rivet_look::style::retro(&ctx) { rivet_look::ink::retro_frame(middle, &v).outer_margin(egui::Margin { left: 0, top: 0, right: 6, bottom: 6 }) } else { middle };
        let area = egui::CentralPanel::default().frame(middle).show(ui, |ui| self.pages_view(ui, accent)).response.rect;
        let dropped = rivet_kit::wldrop::show(&ctx, area, t!("drop-to-open"), "");
        if let Some(p) = dropped.into_iter().find(|p| rivet_doc::can_open(p)) {
            self.open(p, None);
        }
        if !status_bar {
            self.lines.toast(&ctx, "reader");
        }
        self.password_window(&ctx);
        self.past_limit_window(&ctx);
        self.properties_window(&ctx);
        self.prefs_window(&ctx);
        self.quick_panel(&ctx);
        if self.shot.is_some() {
            // Checks: the picture is taken once every page asked for has been drawn.
            let busy = self.opening.is_some() || !self.asked.is_empty() || (self.find.open && !self.find.sent.0.is_empty() && !self.find.done) || self.find.changed.is_some();
            self.settled = if busy { 0 } else { self.settled + 1 };
            self.frames += 1;
            if self.settled > 3 || self.frames > 3000 || self.shot.as_ref().is_some_and(|s| s.frames() > 0) {
                if let Some(shot) = self.shot.as_mut() {
                    shot.step(&ctx);
                }
            } else {
                ctx.request_repaint();
            }
        }
    }
}
