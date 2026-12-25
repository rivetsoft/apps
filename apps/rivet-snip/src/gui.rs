//! Rivet Snip's window: the picture in the middle, the tools above it, and the colour and
//! thickness below. Marks are drawn with the pointer; the finished picture is made off this
//! thread and goes to the clipboard or a file.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui::{self, Align, Align2, Color32, Key, Layout, Modifiers, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use rivet_i18n::t;
use rivet_look::a11y::{self, Access, Role};
use rivet_look::chooser::{Ask, Chooser, Filter};
use rivet_look::dialog::{self, Answer, Question};
use rivet_look::glyphs::Glyph;
use rivet_look::icons::IconTheme;
use rivet_look::keys::Scope;
use rivet_look::live::{Choice, LiveLook};
use rivet_look::status::{self, Line};
use rivet_look::theme::{r_button, r_md, retro_ink, retro_line};
use rivet_look::{fonts, palette, toolbar, widgets};
use rivet_menu::{AppMenu, Menus, Placement};

use crate::capture;
use crate::doc::{Doc, Kind, Mark, held};
use crate::keys;
use crate::paint::{self, Patches, View};
use crate::prefs::{Page, Prefs};
use crate::settings::{self, Settings};

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-snip", retro: include_str!("../data/rivet-snip.svg"), modern: include_str!("../data/rivet-snip-modern.svg") };

/// The colours to draw with. They are the picture's, not the theme's: a mark looks the same
/// on every desktop.
const COLORS: [(Color32, &str); 8] = [
    (Color32::from_rgb(0xe5, 0x48, 0x4d), "Red"),    // check-app: allow (a mark's color is the picture's, not the theme's)
    (Color32::from_rgb(0xf7, 0x6b, 0x15), "Orange"), // check-app: allow (a mark's color is the picture's, not the theme's)
    (Color32::from_rgb(0xff, 0xd6, 0x0a), "Yellow"), // check-app: allow (a mark's color is the picture's, not the theme's)
    (Color32::from_rgb(0x30, 0xa4, 0x6c), "Green"),  // check-app: allow (a mark's color is the picture's, not the theme's)
    (Color32::from_rgb(0x3e, 0x8e, 0xf7), "Blue"),   // check-app: allow (a mark's color is the picture's, not the theme's)
    (Color32::from_rgb(0xd5, 0x3f, 0x8c), "Pink"),   // check-app: allow (a mark's color is the picture's, not the theme's)
    (Color32::from_rgb(0xff, 0xff, 0xff), "White"),  // check-app: allow (a mark's color is the picture's, not the theme's)
    (Color32::from_rgb(0x16, 0x16, 0x1a), "Black"),  // check-app: allow (a mark's color is the picture's, not the theme's)
];

/// Line thicknesses, in pixels of a picture about 1600 across (bigger pictures scale them up).
const WIDTHS: [(f32, &str); 3] = [(3.0, "Thin"), (5.0, "Medium"), (9.0, "Thick")]; // check-app: allow (its words are width-NAME in locales)

/// A color's or thickness's name from `COLORS` or `WIDTHS`, in the person's language.
fn words(name: &str) -> &'static str {
    match name {
        "Red" => t!("color-red"),
        "Orange" => t!("color-orange"),
        "Yellow" => t!("color-yellow"),
        "Green" => t!("color-green"),
        "Blue" => t!("color-blue"),
        "Pink" => t!("color-pink"),
        "White" => t!("color-white"),
        "Black" => t!("color-black"),
        "Thin" => t!("width-thin"),
        "Medium" => t!("width-medium"),
        _ => t!("width-thick"),
    }
}

/// What the picture is opened with.
#[derive(Default)]
pub struct Start {
    /// The picture, or why there isn't one. None: open with nothing yet.
    pub picture: Option<Result<egui::ColorImage, String>>,
    /// The file it came from.
    pub source: Option<PathBuf>,
    /// Save writes over `source`.
    pub replace: bool,
    /// Start with the crop tool (a picture of the whole screen).
    pub crop_first: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tool {
    Select,
    Crop,
    Draw(Kind),
}

impl Tool {
    const ALL: [Tool; 11] = [Tool::Select, Tool::Crop, Tool::Draw(Kind::Arrow), Tool::Draw(Kind::Line), Tool::Draw(Kind::Rect), Tool::Draw(Kind::Ellipse), Tool::Draw(Kind::Pen), Tool::Draw(Kind::Marker), Tool::Draw(Kind::Text), Tool::Draw(Kind::Step), Tool::Draw(Kind::Blur)];

    fn name(self) -> &'static str {
        match self {
            Tool::Select => "Select",
            Tool::Crop => "Crop",
            Tool::Draw(Kind::Arrow) => "Arrow",
            Tool::Draw(Kind::Line) => "Line",
            Tool::Draw(Kind::Rect) => "Box",
            Tool::Draw(Kind::Ellipse) => "Oval",
            Tool::Draw(Kind::Pen) => "Pen",
            Tool::Draw(Kind::Marker) => "Highlighter",
            Tool::Draw(Kind::Text) => "Text",
            Tool::Draw(Kind::Step) => "Number",
            Tool::Draw(Kind::Blur) => "Blur",
        }
    }

    /// The action that picks it.
    fn action(self) -> rivet_look::keys::Action {
        match self {
            Tool::Select => keys::TOOL_SELECT,
            Tool::Crop => keys::TOOL_CROP,
            Tool::Draw(Kind::Arrow) => keys::TOOL_ARROW,
            Tool::Draw(Kind::Line) => keys::TOOL_LINE,
            Tool::Draw(Kind::Rect) => keys::TOOL_BOX,
            Tool::Draw(Kind::Ellipse) => keys::TOOL_OVAL,
            Tool::Draw(Kind::Pen) => keys::TOOL_PEN,
            Tool::Draw(Kind::Marker) => keys::TOOL_HIGHLIGHTER,
            Tool::Draw(Kind::Text) => keys::TOOL_TEXT,
            Tool::Draw(Kind::Step) => keys::TOOL_NUMBER,
            Tool::Draw(Kind::Blur) => keys::TOOL_BLUR,
        }
    }

    /// What it does, for its tooltip; `remove` is the key that removes a mark.
    fn tip(self, remove: &str) -> String {
        match self {
            Tool::Select if remove.is_empty() => t!("tip-select").into(),
            Tool::Select => t!("tip-select-remove", keys = remove),
            Tool::Crop => t!("tip-crop").into(),
            Tool::Draw(Kind::Blur) => t!("tip-blur").into(),
            Tool::Draw(Kind::Text) => t!("tip-text").into(),
            Tool::Draw(Kind::Step) => t!("tip-number").into(),
            Tool::Draw(Kind::Pen | Kind::Marker) => String::new(),
            Tool::Draw(_) => t!("tip-shape").into(),
        }
    }

    fn from_name(s: &str) -> Option<Tool> {
        Tool::ALL.into_iter().find(|t| t.name().eq_ignore_ascii_case(s))
    }
}

/// What a key, a menu row or Quick Actions can ask for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cmd {
    TakeScreenshot,
    Record,
    Open,
    Copy,
    Save,
    SaveAs,
    CloseAfterCopying,
    Quit,
    Undo,
    Redo,
    RemoveMark,
    UndoCrop,
    Preferences,
    ZoomFit,
    ActualSize,
    MenuBar,
    Tool(Tool),
    QuickActions,
    KeyboardShortcuts,
    About,
}

/// Each action and the command it runs, but the tools' (`Tool::action`).
const BINDINGS: &[(rivet_look::keys::Action, Cmd)] = &[
    (keys::TAKE_SCREENSHOT, Cmd::TakeScreenshot),
    (keys::RECORD, Cmd::Record),
    (keys::OPEN, Cmd::Open),
    (keys::COPY, Cmd::Copy),
    (keys::SAVE, Cmd::Save),
    (keys::SAVE_AS, Cmd::SaveAs),
    (keys::CLOSE_AFTER_COPYING, Cmd::CloseAfterCopying),
    (keys::QUIT, Cmd::Quit),
    (keys::UNDO, Cmd::Undo),
    (keys::REDO, Cmd::Redo),
    (keys::REMOVE_MARK, Cmd::RemoveMark),
    (keys::UNDO_CROP, Cmd::UndoCrop),
    (keys::PREFERENCES, Cmd::Preferences),
    (keys::ZOOM_FIT, Cmd::ZoomFit),
    (keys::ACTUAL_SIZE, Cmd::ActualSize),
    (keys::MENU_BAR, Cmd::MenuBar),
    (keys::QUICK_ACTIONS, Cmd::QuickActions),
    (keys::KEYBOARD_SHORTCUTS, Cmd::KeyboardShortcuts),
    (keys::ABOUT, Cmd::About),
];

fn cmd_of(id: &str) -> Option<Cmd> {
    BINDINGS.iter().find(|(a, _)| a.id == id).map(|(_, c)| *c).or_else(|| Tool::ALL.into_iter().find(|t| t.action().id == id).map(Cmd::Tool))
}

/// What the pointer is in the middle of.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Drag {
    None,
    /// Drawing the last mark.
    Draw,
    /// Moving mark `i`; `moved` once it has gone anywhere (the change is recorded then).
    Move {
        i: usize,
        last: Pos2,
        moved: bool,
    },
    Crop {
        from: Pos2,
        to: Pos2,
    },
    Pan,
}

/// A question that must be answered before going on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Prompt {
    Close,
    Open,
}

/// One piece of the picture, small enough for a texture.
struct Tile {
    piece: crate::tiles::Piece,
    tex: egui::TextureHandle,
}

/// What the file picker was asked for.
enum Want {
    Save,
    Open,
}

/// Work done off the frame, and what it came back with.
enum Done {
    /// The picture is on the clipboard (or, when `wl-copy` couldn't take it, is here for the
    /// window's own clipboard).
    Copied {
        image: Option<egui::ColorImage>,
        edits: u64,
    },
    Saved {
        file: PathBuf,
        edits: u64,
    },
    Opened {
        image: egui::ColorImage,
        file: PathBuf,
    },
    Failed(String),
}

pub struct SnipApp {
    pub(crate) s: Settings,
    pub(crate) look: LiveLook,
    shot: Option<rivet_kit::Shot>,
    base: Option<Arc<egui::ColorImage>>,
    /// The picture, in pieces small enough to draw. Built on the first frame, once the
    /// graphics card has reported how large a texture may be (before that, egui says 2048).
    tiles: Vec<Tile>,
    /// The limit the pieces were built for. A larger limit later rebuilds them as fewer pieces.
    tiled_limit: usize,
    doc: Option<Doc>,
    source: Option<PathBuf>,
    replace: bool,
    /// Where Save last wrote: the next Save writes there again.
    saved_to: Option<PathBuf>,
    /// The picture as last copied or saved (`Doc::edits`): the same number means nothing is unsaved.
    kept: u64,
    tool: Tool,
    drag: Drag,
    selected: Option<usize>,
    /// The text mark being typed into, and whether it was made just now.
    typing: Option<(usize, bool)>,
    /// None: the picture fits the window.
    zoom: Option<f32>,
    pan: Vec2,
    patches: Patches,
    prompt: Option<Prompt>,
    /// Quick Actions (Ctrl+Shift+P), while it's open.
    quick: Option<rivet_look::quick::QuickPanel>,
    /// The line in the bottom bar: what was just done, or what went wrong, and when it was said.
    line: Option<(Line, f64)>,
    /// Why there is no picture, on the empty window.
    trouble: Option<String>,
    busy: bool,
    /// How wide Undo, Redo, Copy, Save and More were last drawn: the tools share their row
    /// only when both fit.
    actions_w: f32,
    chooser: Chooser<Want>,
    tx: Sender<Done>,
    rx: Receiver<Done>,
    allow_close: bool,
    pub(crate) icons: IconTheme,
    pub(crate) prefs: Prefs,
    appmenu: AppMenu,
    /// Drops are taken (started once the window exists).
    drops: bool,
    checking: bool,
}

impl SnipApp {
    pub fn new(cc: &eframe::CreationContext, mut start: Start, screenshot: Option<PathBuf>) -> SnipApp {
        let mut s = Settings::load();
        let checking = screenshot.is_some();
        if checking {
            settings::NO_SAVE.store(true, Ordering::Relaxed);
            let look = s.look;
            s = Settings::default();
            s.look = look;
            // Checks draw a made-up desktop, never the person's own screen.
            // Test hook: RIVET_SNIP_EMPTY shows the window with no picture.
            if std::env::var_os("RIVET_SNIP_EMPTY").is_none() && start.picture.is_none() {
                start.picture = Some(Ok(demo::picture()));
            }
        }
        if let Ok(theme) = std::env::var("RIVET_SNIP_THEME") {
            s.look.for_shot(&theme);
        }
        let (tx, rx) = channel();
        let mut app = SnipApp {
            s,
            look: LiveLook::new(),
            shot: screenshot.map(rivet_kit::Shot::new),
            base: None,
            tiles: Vec::new(),
            tiled_limit: 0,
            doc: None,
            source: None,
            replace: start.replace,
            saved_to: None,
            kept: 0,
            tool: if start.crop_first { Tool::Crop } else { Tool::Draw(Kind::Arrow) },
            drag: Drag::None,
            selected: None,
            typing: None,
            zoom: None,
            pan: Vec2::ZERO,
            patches: Patches::default(),
            prompt: None,
            quick: None,
            line: None,
            trouble: None,
            busy: false,
            actions_w: 0.0,
            chooser: Chooser::default(),
            tx,
            rx,
            allow_close: false,
            icons: IconTheme::new(""),
            prefs: Prefs::new(),
            appmenu: if checking { AppMenu::inert() } else { AppMenu::start() },
            drops: false,
            checking,
        };
        // Test hook: RIVET_SNIP_PREFS=appearance, keyboard or about opens Preferences on that page.
        if checking && let Ok(p) = std::env::var("RIVET_SNIP_PREFS") {
            app.open_prefs(Page::from_name(&p));
        }
        match start.picture {
            Some(Ok(img)) => app.set_picture(&cc.egui_ctx, img, start.source),
            Some(Err(e)) => app.trouble = Some(e),
            None => {}
        }
        let choice = app.choice();
        let mut crop_drag = None;
        if checking && let Some(doc) = app.doc.as_mut() {
            // Test hook: RIVET_SNIP_PLAIN leaves the sample picture without its sample marks.
            if std::env::var_os("RIVET_SNIP_PLAIN").is_none() {
                doc.marks = demo::marks();
            }
            // Test hook: RIVET_SNIP_CROP=X0,Y0,X1,Y1 keeps that part of the sample picture.
            if let Some(v) = std::env::var("RIVET_SNIP_CROP").ok().and_then(|v| v.split(',').map(|n| n.trim().parse::<f32>().ok()).collect::<Option<Vec<f32>>>()).filter(|v| v.len() == 4) {
                doc.set_crop(Rect::from_min_max(Pos2::new(v[0], v[1]), Pos2::new(v[2], v[3])));
            }
            // Test hook: RIVET_SNIP_TOOL=NAME picks a tool, RIVET_SNIP_SELECT=N selects mark N,
            // RIVET_SNIP_PROMPT shows the question asked before closing.
            if let Some(t) = std::env::var("RIVET_SNIP_TOOL").ok().and_then(|t| Tool::from_name(&t)) {
                app.tool = t;
            }
            app.selected = std::env::var("RIVET_SNIP_SELECT").ok().and_then(|v| v.parse().ok()).filter(|i| *i < doc.marks.len());
            if app.selected.is_some() {
                app.tool = Tool::Select;
            }
            // Test hook: RIVET_SNIP_CROPPING shows the size label drawn while a crop is dragged.
            if std::env::var_os("RIVET_SNIP_CROPPING").is_some() {
                let full = doc.full();
                crop_drag = Some((full.min + egui::Vec2::new(full.width() * 0.18, full.height() * 0.22), full.min + egui::Vec2::new(full.width() * 0.72, full.height() * 0.68)));
            }
            if std::env::var_os("RIVET_SNIP_PROMPT").is_some() {
                app.prompt = Some(Prompt::Close);
            }
            // Test hook: RIVET_SNIP_EXPORT=FILE also writes the finished picture there, as
            // Save would.
            if let (Some(file), Some(base)) = (std::env::var_os("RIVET_SNIP_EXPORT"), app.base.clone()) {
                let out = crate::export::render(&base, doc, &choice);
                if let Err(e) = rivet_kit::save_png(Path::new(&file), &out) {
                    eprintln!("rivet-snip: {e}");
                }
            }
        }
        if let Some((from, to)) = crop_drag {
            app.drag = Drag::Crop { from, to };
        }
        app
    }

    fn choice(&self) -> Choice {
        self.s.look.choice()
    }

    fn accent(&self) -> Color32 {
        self.look.accent(&self.choice())
    }

    fn say(&mut self, ctx: &egui::Context, text: impl Into<String>, bad: bool) {
        let line = if bad { Line::problem(text, "", "") } else { Line::done(text) };
        self.line = Some((line, ctx.input(|i| i.time)));
    }

    /// Start on a picture: the one handed over, opened, pasted or dropped in. Any size is
    /// kept; the window draws it in pieces, and Copy and Save use every pixel.
    fn set_picture(&mut self, _ctx: &egui::Context, img: egui::ColorImage, source: Option<PathBuf>) {
        self.doc = Some(Doc::new(img.size));
        self.tiles.clear();
        self.tiled_limit = 0;
        self.base = Some(Arc::new(img));
        if source.is_none() {
            self.replace = false;
        }
        self.source = source;
        (self.saved_to, self.kept, self.selected, self.typing, self.zoom, self.pan, self.drag, self.trouble) = (None, 0, None, None, None, Vec2::ZERO, Drag::None, None);
        self.patches = Patches::default();
    }

    /// The pieces the window draws. Built once the graphics card has said how large a texture
    /// may be, and again if that limit turns out larger than the one they were built for.
    fn ensure_tiles(&mut self, ctx: &egui::Context) {
        let Some(base) = &self.base else {
            self.tiles.clear();
            self.tiled_limit = 0;
            return;
        };
        let limit = ctx.input(|i| i.max_texture_side).max(64);
        if !self.tiles.is_empty() && self.tiled_limit >= limit {
            return;
        }
        let mut tiles = Vec::new();
        for piece in crate::tiles::pieces(base.size, limit) {
            let img = rivet_kit::scale::crop(base, piece.tex);
            let tex = ctx.load_texture("rivet-snip-picture", img, egui::TextureOptions::LINEAR);
            tiles.push(Tile { piece, tex });
        }
        self.tiles = tiles;
        self.tiled_limit = limit;
    }

    /// Marks made on a big picture are drawn thicker, so they look the same once it is
    /// scaled down to be looked at.
    fn scale(&self) -> f32 {
        self.doc.as_ref().map(|d| (d.size[0].max(d.size[1]) as f32 / 1600.0).clamp(1.0, 4.0)).unwrap_or(1.0)
    }

    /// Marks have been made since the picture was last copied or saved.
    fn unsaved(&self) -> bool {
        self.doc.as_ref().is_some_and(|d| d.edits != self.kept)
    }

    // ---------------------------------------------------------------- copy, save, open

    fn copy(&mut self) {
        self.stop_typing();
        let (Some(base), Some(doc), false) = (self.base.clone(), self.doc.clone(), self.busy) else { return };
        if self.shot.is_some() {
            return;
        }
        self.busy = true;
        let (tx, choice) = (self.tx.clone(), self.choice());
        std::thread::spawn(move || {
            let out = crate::export::render(&base, &doc, &choice);
            let done = match rivet_kit::png_bytes(&out) {
                Ok(png) if capture::copy_png(&png) => Done::Copied { image: None, edits: doc.edits },
                _ => Done::Copied { image: Some(out), edits: doc.edits },
            };
            let _ = tx.send(done);
        });
    }

    /// Where Save writes when no file has been chosen.
    fn save_target(&self) -> PathBuf {
        if let Some(f) = &self.saved_to {
            return f.clone();
        }
        match &self.source {
            Some(f) if self.replace => f.clone(),
            // The original is left as it was: the marked-up picture goes beside it.
            Some(f) => {
                let stem = f.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| t!("file-picture").into());
                capture::free(f.with_file_name(format!("{}.png", t!("file-marked", name = stem))))
            }
            None => capture::free(capture::folder(&self.s.save_dir).join(capture::name_now())),
        }
    }

    /// Save to `file` (or where it goes by itself), or with `ask` ask where first.
    fn save(&mut self, file: Option<PathBuf>, ask: bool) {
        self.stop_typing();
        let (Some(base), Some(doc), false) = (self.base.clone(), self.doc.clone(), self.busy || self.chooser.busy()) else { return };
        if self.shot.is_some() {
            return;
        }
        let target = file.unwrap_or_else(|| self.save_target());
        if ask {
            let name = target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(capture::name_now);
            let png = Filter::new(t!("filter-png")).exts(&["png"]).mimes(&["image/png"]);
            self.chooser.ask(Want::Save, Ask::save(t!("picker-save"), &name).filter(png).in_folder(target.parent()));
            return;
        }
        self.busy = true;
        let (tx, choice) = (self.tx.clone(), self.choice());
        std::thread::spawn(move || {
            let out = crate::export::render(&base, &doc, &choice);
            if let Some(d) = target.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let done = match rivet_kit::png_bytes(&out).and_then(|png| std::fs::write(&target, png).map_err(|e| e.to_string())) {
                Ok(()) => Done::Saved { file: target, edits: doc.edits },
                Err(e) => Done::Failed(t!("cant-save-file", path = target.display().to_string(), error = e)),
            };
            let _ = tx.send(done);
        });
    }

    fn open(&mut self) {
        if self.busy || self.chooser.busy() || self.shot.is_some() {
            return;
        }
        if self.unsaved() && self.prompt != Some(Prompt::Open) {
            self.prompt = Some(Prompt::Open);
            return;
        }
        self.prompt = None;
        let from = self.source.as_ref().and_then(|f| f.parent().map(Path::to_path_buf)).unwrap_or_else(|| capture::folder(&self.s.save_dir));
        self.chooser.ask(Want::Open, Ask::open(t!("picker-open")).filter(Filter::pictures()).filter(Filter::all()).in_folder(Some(&from)));
    }

    /// What the file picker answered.
    fn chosen(&mut self, want: Want, paths: Vec<PathBuf>) {
        let Some(file) = paths.into_iter().next() else { return };
        match want {
            Want::Save => {
                // The file is a PNG whatever it was called, so it says so.
                let file = if file.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) { file } else { PathBuf::from(format!("{}.png", file.display())) };
                self.save(Some(file), false);
            }
            Want::Open => {
                self.busy = true;
                let tx = self.tx.clone();
                std::thread::spawn(move || {
                    let done = match capture::open(&file) {
                        Ok(image) => Done::Opened { image, file },
                        Err(e) => Done::Failed(format!("{e}.")),
                    };
                    let _ = tx.send(done);
                });
            }
        }
    }

    /// Take a new screenshot: this window closes first so it isn't in the picture, and a new
    /// Rivet Snip opens with what was taken.
    fn take_another(&mut self, ctx: &egui::Context) {
        if self.shot.is_some() {
            return;
        }
        let Ok(exe) = std::env::current_exe() else { return };
        match std::process::Command::new(exe).args(["capture", "--delay", "0.6"]).stdin(std::process::Stdio::null()).spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || child.wait());
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Err(e) => self.say(ctx, t!("cant-take-screenshot", error = e.to_string()), true),
        }
    }

    /// The window that asks what to record, as a program of its own.
    fn record(&mut self, ctx: &egui::Context) {
        if self.shot.is_some() {
            return;
        }
        let Ok(exe) = std::env::current_exe() else { return };
        match std::process::Command::new(exe).arg("record").stdin(std::process::Stdio::null()).spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || child.wait());
            }
            Err(e) => self.say(ctx, e.to_string(), true),
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(done) = self.rx.try_recv() {
            self.busy = false;
            match done {
                Done::Copied { image, edits } => {
                    if let Some(img) = image {
                        ctx.copy_image(img);
                    }
                    self.kept = edits;
                    self.say(ctx, t!("said-copied"), false);
                    if self.s.close_after_copy {
                        self.allow_close = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                Done::Saved { file, edits } => {
                    self.kept = edits;
                    self.say(ctx, t!("said-saved", path = rivet_xdg::text::tidy_path(&file)), false);
                    self.saved_to = Some(file);
                }
                Done::Opened { image, file } => self.set_picture(ctx, image, Some(file)),
                Done::Failed(e) => self.say(ctx, e, true),
            }
        }
    }

    // ---------------------------------------------------------------- editing

    fn stop_typing(&mut self) {
        let Some((i, new)) = self.typing.take() else { return };
        let Some(doc) = self.doc.as_mut() else { return };
        if doc.marks.get(i).is_some_and(|m| m.text.trim().is_empty()) {
            if new {
                // Nothing was typed: as if the click never happened.
                doc.forget();
            } else {
                doc.marks.remove(i);
            }
            self.selected = None;
        }
    }

    fn remove_selected(&mut self) {
        if let (Some(i), Some(doc)) = (self.selected.take(), self.doc.as_mut())
            && i < doc.marks.len()
        {
            doc.checkpoint();
            doc.marks.remove(i);
        }
    }

    fn undo(&mut self, redo: bool) {
        self.stop_typing();
        if let Some(doc) = self.doc.as_mut() {
            if redo {
                doc.redo()
            } else {
                doc.undo()
            }
            self.selected = None;
            (self.zoom, self.pan) = (None, Vec2::ZERO);
        }
    }

    fn reset_crop(&mut self) {
        if let Some(doc) = self.doc.as_mut()
            && doc.set_crop(doc.full())
        {
            (self.zoom, self.pan) = (None, Vec2::ZERO);
        }
    }

    /// The keys typed into a text mark. They are taken, so no shortcut sees them.
    fn type_text(&mut self, ctx: &egui::Context) {
        let Some((i, _)) = self.typing else { return };
        let mut stop = false;
        let events = ctx.input_mut(|inp| std::mem::take(&mut inp.events));
        if let Some(m) = self.doc.as_mut().and_then(|d| d.marks.get_mut(i)) {
            for e in events {
                match e {
                    egui::Event::Text(t) | egui::Event::Paste(t) => m.text.push_str(&t.replace('\r', "")),
                    egui::Event::Key { key: Key::Enter, pressed: true, modifiers, .. } if modifiers.shift => m.text.push('\n'),
                    egui::Event::Key { key: Key::Enter | Key::Escape, pressed: true, .. } => stop = true,
                    egui::Event::Key { key: Key::Backspace, pressed: true, .. } => {
                        m.text.pop();
                    }
                    // The pointer still reaches the picture: a click elsewhere ends the typing.
                    e @ (egui::Event::PointerMoved(_) | egui::Event::PointerButton { .. } | egui::Event::MouseWheel { .. } | egui::Event::PointerGone | egui::Event::MouseMoved(_) | egui::Event::Zoom(_)) => ctx.input_mut(|inp| inp.events.push(e)),
                    _ => {}
                }
            }
        }
        if stop {
            self.stop_typing();
        }
    }

    /// The keys, while no text mark, question or Quick Actions has them; the tools' letters
    /// and Delete only while no text field has the keyboard.
    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.typing.is_some() || self.prompt.is_some() || self.quick.is_some() || rivet_look::crash::showing(ctx, &crate::CRASH) {
            return;
        }
        if self.appmenu.keys(ctx) {
            return;
        }
        let typing = ctx.egui_wants_keyboard_input();
        let mut cmds: Vec<Cmd> = self
            .s
            .keys
            .take(ctx, |s| match s {
                Scope::Window => true,
                Scope::Browse => !typing,
                Scope::Text => false,
            })
            .into_iter()
            .filter_map(cmd_of)
            .collect();
        // Ctrl+C reaches egui as a Copy event, not a key.
        let copy_on_ctrl_c = rivet_look::keys::Chord::parse("Ctrl+C").is_ok_and(|c| self.s.keys.keys(&keys::COPY).contains(&c));
        if !typing
            && ctx.input_mut(|i| {
                let n = i.events.len();
                i.events.retain(|e| !matches!(e, egui::Event::Copy));
                n != i.events.len()
            })
            && copy_on_ctrl_c
            && !cmds.contains(&Cmd::Copy)
        {
            cmds.push(Cmd::Copy);
        }
        for c in cmds {
            self.run(ctx, c);
        }
        if !typing && ctx.input_mut(|i| rivet_look::keys::take(i, Modifiers::NONE, Key::Escape)) {
            self.selected = None;
            if matches!(self.drag, Drag::Crop { .. }) {
                self.drag = Drag::None;
            }
        }
        // A picture pasted or dropped in is opened, unless that would lose marks never copied
        // or saved.
        if !self.unsaved() {
            let pasted = ctx.input_mut(|i| {
                let at = i.events.iter().position(|e| matches!(e, egui::Event::PasteImage(_)))?;
                match i.events.remove(at) {
                    egui::Event::PasteImage(img) => Some(img),
                    _ => None,
                }
            });
            if let Some(img) = pasted {
                self.set_picture(ctx, (*img).clone(), None);
            }
        }
    }

    /// Does what a key, a menu row or Quick Actions asked.
    fn run(&mut self, ctx: &egui::Context, cmd: Cmd) {
        let has = self.doc.is_some();
        match cmd {
            Cmd::TakeScreenshot if !self.unsaved() => self.take_another(ctx),
            Cmd::Record => self.record(ctx),
            Cmd::Open => self.open(),
            Cmd::Copy => self.copy(),
            Cmd::Save => self.save(None, false),
            Cmd::SaveAs => self.save(None, true),
            Cmd::CloseAfterCopying => {
                self.s.close_after_copy = !self.s.close_after_copy;
                self.s.save();
            }
            Cmd::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Cmd::Undo => self.undo(false),
            Cmd::Redo => self.undo(true),
            Cmd::RemoveMark => self.remove_selected(),
            Cmd::UndoCrop => self.reset_crop(),
            Cmd::Preferences => self.open_prefs(Page::Appearance),
            Cmd::ZoomFit if has => (self.zoom, self.pan) = (None, Vec2::ZERO),
            Cmd::ActualSize if has => (self.zoom, self.pan) = (Some(1.0), Vec2::ZERO),
            Cmd::MenuBar => self.toggle_menubar(),
            Cmd::Tool(t) => {
                self.stop_typing();
                self.tool = t;
                if t != Tool::Select {
                    self.selected = None;
                }
            }
            Cmd::QuickActions => self.quick = Some(rivet_look::quick::QuickPanel::new()),
            Cmd::KeyboardShortcuts => self.open_prefs(Page::Keyboard),
            Cmd::About => self.open_prefs(Page::About),
            Cmd::TakeScreenshot | Cmd::ZoomFit | Cmd::ActualSize => {}
        }
    }

    /// Quick Actions, while it's open: every action, run by its name.
    fn quick_actions(&mut self, ctx: &egui::Context) {
        let Some(mut panel) = self.quick.take() else { return };
        let (bar, close, tool) = (self.s.show_menubar, self.s.close_after_copy, self.tool);
        let state = |a: &rivet_look::keys::Action| match cmd_of(a.id) {
            Some(Cmd::MenuBar) => Some(bar),
            Some(Cmd::CloseAfterCopying) => Some(close),
            Some(Cmd::Tool(t)) => Some(t == tool),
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

    /// A tooltip's words, with the action's key after them when it has one.
    fn tip(&self, text: &str, a: &rivet_look::keys::Action) -> String {
        match self.s.keys.shown(a) {
            k if k.is_empty() => text.to_string(),
            k => format!("{text} ({k})"),
        }
    }

    /// A menu row for an action, with the key it has now.
    fn item(&mut self, m: &mut Menus, ctx: &egui::Context, a: &rivet_look::keys::Action, enabled: bool) {
        let Some(cmd) = cmd_of(a.id) else { return };
        if m.action(&self.s.keys, a, enabled) {
            self.run(ctx, cmd);
        }
    }

    /// A picture dropped in is opened, unless that would lose marks never copied or saved.
    fn dropped(&mut self, ctx: &egui::Context, files: Vec<PathBuf>) {
        let Some(file) = files.into_iter().next() else { return };
        if self.unsaved() {
            self.say(ctx, t!("said-drop-first"), true);
            return;
        }
        match capture::open(&file) {
            Ok(img) => self.set_picture(ctx, img, Some(file)),
            Err(e) if self.doc.is_none() => self.trouble = Some(format!("{e}.")),
            Err(e) => self.say(ctx, format!("{e}."), true),
        }
    }

    fn toggle_menubar(&mut self) {
        self.s.show_menubar = !self.s.show_menubar;
        self.s.save();
    }

    /// The menus, written once: drawn as the menu bar, under the toolbar's menu button, or shown
    /// on Rivet Shell's panel.
    fn menus(&mut self, m: &mut Menus, ctx: &egui::Context) {
        let has = self.doc.is_some();
        let (can_undo, can_redo) = self.doc.as_ref().map(|d| (d.can_undo(), d.can_redo())).unwrap_or_default();
        m.menu(t!("menu-file"), |m| {
            self.item(m, ctx, &keys::TAKE_SCREENSHOT, !self.unsaved());
            self.item(m, ctx, &keys::RECORD, true);
            self.item(m, ctx, &keys::OPEN, true);
            m.separator();
            self.item(m, ctx, &keys::COPY, has && !self.busy);
            self.item(m, ctx, &keys::SAVE, has && !self.busy);
            self.item(m, ctx, &keys::SAVE_AS, has && !self.busy);
            m.separator();
            if m.action_check(&self.s.keys, &keys::CLOSE_AFTER_COPYING, self.s.close_after_copy) {
                self.run(ctx, Cmd::CloseAfterCopying);
            }
            m.separator();
            self.item(m, ctx, &keys::QUIT, true);
        });
        m.menu(t!("menu-edit"), |m| {
            self.item(m, ctx, &keys::UNDO, can_undo);
            self.item(m, ctx, &keys::REDO, can_redo);
            self.item(m, ctx, &keys::REMOVE_MARK, self.selected.is_some());
            self.item(m, ctx, &keys::UNDO_CROP, self.doc.as_ref().is_some_and(|d| d.is_cropped()));
            m.separator();
            self.item(m, ctx, &keys::PREFERENCES, true);
        });
        m.menu(t!("menu-view"), |m| {
            self.item(m, ctx, &keys::ZOOM_FIT, has);
            self.item(m, ctx, &keys::ACTUAL_SIZE, has);
            if !m.recording() {
                m.separator();
                if m.action_check(&self.s.keys, &keys::MENU_BAR, self.s.show_menubar) {
                    self.toggle_menubar();
                }
            }
        });
        m.menu(t!("menu-help"), |m| {
            self.item(m, ctx, &keys::QUICK_ACTIONS, true);
            self.item(m, ctx, &keys::KEYBOARD_SHORTCUTS, true);
            self.item(m, ctx, &keys::ABOUT, true);
        });
    }

    // ---------------------------------------------------------------- the bars

    /// The tools, then Undo, Redo, Copy, Save and More at the right. In a window too narrow
    /// for one row, the actions move to a row of their own under the tools, and the tools
    /// wrap onto as many rows as they need.
    /// Whether the tools and the actions fit on one row of `width`.
    fn one_row(&self, width: f32) -> bool {
        let seps = Tool::ALL.iter().filter(|t| matches!(t, Tool::Crop | Tool::Draw(Kind::Marker))).count() as f32;
        let tools_w = Tool::ALL.len() as f32 * (toolbar::BUTTON.x + 3.0) - 3.0 + seps * 13.0;
        self.actions_w == 0.0 || tools_w + 12.0 + self.actions_w <= width
    }

    fn top_bar(&mut self, ui: &mut egui::Ui, hamburger: bool) {
        if self.one_row(ui.available_width()) {
            ui.horizontal_centered(|ui| {
                self.tool_buttons(ui);
                self.actions(ui, hamburger);
            });
        } else {
            ui.horizontal_wrapped(|ui| self.tool_buttons(ui));
            ui.add_space(4.0);
            ui.horizontal(|ui| self.actions(ui, hamburger));
        }
    }

    fn tool_buttons(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let has = self.doc.is_some();
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            for t in Tool::ALL {
                let on = self.tool == t && has;
                let named = self.tip(t.action().words(), &t.action());
                let what = t.tip(&self.s.keys.shown(&keys::REMOVE_MARK));
                let tip = if what.is_empty() { named } else { t!("tip-tool", tool = named, what = what) };
                let resp = toolbar::icon_button(ui, toolbar::Icon::None, "", &tip, has, on, true, toolbar::BUTTON);
                let resp = resp.role(Role::Button, t.action().words()).toggled(on);
                let col = if !has {
                    v.text_color().gamma_multiply(v.disabled_alpha())
                } else if on {
                    v.strong_text_color()
                } else {
                    v.text_color()
                };
                tool_glyph(ui.painter(), Rect::from_center_size(resp.rect.center(), Vec2::splat(16.0)), t, col);
                if resp.clicked() && has {
                    self.stop_typing();
                    self.tool = t;
                    if t != Tool::Select {
                        self.selected = None;
                    }
                }
                if matches!(t, Tool::Crop | Tool::Draw(Kind::Marker)) {
                    ui.add(egui::Separator::default().spacing(10.0).shrink(7.0));
                }
            }
        });
    }

    fn actions(&mut self, ui: &mut egui::Ui, hamburger: bool) {
        let has = self.doc.is_some();
        let ctx = ui.ctx().clone();
        let drawn = ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if hamburger {
                rivet_menu::hamburger(ui, t!("menu-button"), |m| self.menus(m, &ctx));
                ui.add_space(toolbar::GROUP_GAP);
            }
            let busy = self.busy;
            if ui.add_enabled(has && !busy, egui::Button::new(t!("toolbar-save")).corner_radius(r_button())).on_hover_text(self.s.keys.shown(&keys::SAVE)).clicked() {
                self.save(None, false);
            }
            if ui.add_enabled_ui(has && !busy, |ui| widgets::primary_button(ui, t!("toolbar-copy"))).inner.on_hover_text(self.s.keys.shown(&keys::COPY)).clicked() {
                self.copy();
            }
            if busy {
                widgets::spinner(ui);
            }
            ui.add_space(6.0);
            let (can_undo, can_redo) = self.doc.as_ref().map(|d| (d.can_undo(), d.can_redo())).unwrap_or_default();
            ui.spacing_mut().item_spacing.x = 3.0;
            for (redo, can, tip) in [(true, can_redo, self.tip(keys::REDO.words(), &keys::REDO)), (false, can_undo, self.tip(keys::UNDO.words(), &keys::UNDO))] {
                let g = if redo { Glyph::Redo } else { Glyph::Undo };
                if toolbar::icon_button(ui, g, "", &tip, can, false, true, toolbar::BUTTON).clicked() {
                    self.undo(redo);
                }
            }
            ui.min_rect().width()
        });
        if (drawn.inner - self.actions_w).abs() > 0.5 {
            self.actions_w = drawn.inner;
            ui.ctx().request_repaint();
        }
    }

    fn bottom_bar(&mut self, ui: &mut egui::Ui) {
        let v = ui.visuals().clone();
        let now = ui.input(|i| i.time);
        if let Some((line, at)) = &self.line
            && let Some(lasts) = line.lasts()
        {
            if now - at >= lasts {
                self.line = None;
            } else {
                ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64((lasts - (now - at)).max(0.05)));
            }
        }
        let retro = rivet_look::style::retro(ui.ctx());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.scope_builder(a11y::area(Role::RadioGroup, t!("colors")), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (i, (c, name)) in COLORS.iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                    let on = self.s.color == i;
                    let resp = resp.role(Role::RadioButton, words(name)).selected(on);
                    if on {
                        ui.painter().circle_stroke(r.center(), 10.0, Stroke::new(1.6, v.strong_text_color()));
                    }
                    ui.painter().circle_filled(r.center(), if on { 6.5 } else { 7.5 }, *c);
                    // White and black need an edge to show against a light or dark window; in Retro
                    // every color has an ink one.
                    let edge = if retro { Stroke::new(1.5, retro_line(&v)) } else { Stroke::new(1.0, palette::mix(*c, v.text_color(), 0.25)) };
                    ui.painter().circle_stroke(r.center(), if on { 6.5 } else { 7.5 }, edge);
                    if resp.tip(words(name)).clicked() {
                        self.s.color = i;
                        self.s.save();
                        // The colour of a selected mark changes with it.
                        if let (Some(sel), Some(doc)) = (self.selected, self.doc.as_mut())
                            && doc.marks.get(sel).is_some_and(|m| m.color != *c && m.kind != Kind::Blur)
                        {
                            doc.checkpoint();
                            doc.marks[sel].color = *c;
                        }
                    }
                }
            });
            ui.add_space(10.0);
            let scale = self.scale();
            ui.scope_builder(a11y::area(Role::RadioGroup, t!("widths")), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (i, (w, name)) in WIDTHS.iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(28.0, 22.0), Sense::click());
                    let on = self.s.width == i;
                    let resp = resp.role(Role::RadioButton, words(name)).selected(on);
                    let fg = if on { rivet_look::theme::paint_selected(ui.painter(), r, r_button(), &v, v.panel_fill, false) } else { v.text_color() };
                    ui.painter().line_segment([r.left_center() + Vec2::new(6.0, 0.0), r.right_center() - Vec2::new(6.0, 0.0)], Stroke::new(w * 0.6, fg));
                    if resp.tip(words(name)).clicked() {
                        self.s.width = i;
                        self.s.save();
                        if let (Some(sel), Some(doc)) = (self.selected, self.doc.as_mut())
                            && doc.marks.get(sel).is_some_and(|m| m.width != w * scale && m.kind != Kind::Blur)
                        {
                            doc.checkpoint();
                            doc.marks[sel].width = w * scale;
                        }
                    }
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // The size is left out where it would run into the line thicknesses.
                if let Some(d) = &self.doc {
                    let zoom = self.zoom.map(|z| format!("{:.0}%", z * 100.0)).unwrap_or_else(|| t!("zoom-fit").into());
                    let size = RichText::new(format!("{} × {}  ·  {zoom}", d.crop.width() as usize, d.crop.height() as usize)).font(fonts::ui_font(12.0)).color(v.weak_text_color());
                    let w = ui.painter().layout_no_wrap(size.text().to_string(), fonts::ui_font(12.0), v.weak_text_color()).size().x;
                    if w + 16.0 <= ui.available_width() {
                        ui.label(size);
                        ui.add_space(10.0);
                    }
                }
                if let Some((line, _)) = &self.line {
                    let click = ui.with_layout(Layout::left_to_right(Align::Center), |ui| status::bar(ui, std::slice::from_ref(line))).inner;
                    if click.is_some() {
                        self.line = None;
                    }
                }
            });
        });
    }

    // ---------------------------------------------------------------- the picture

    fn empty(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let icon = self.icons.symbol(&ctx, &["applets-screenshooter-symbolic", "camera-photo-symbolic", "image-x-generic-symbolic"], rivet_look::empty::ICON);
        let line = self.trouble.clone().unwrap_or_else(|| t!("empty-line").into());
        if rivet_look::empty::page(ui, icon.as_ref(), t!("empty-title"), &line, keys::TAKE_SCREENSHOT.words()) {
            self.take_another(&ctx);
        }
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.ensure_tiles(&ctx);
        let Some(base) = self.base.clone() else {
            self.empty(ui);
            return;
        };
        if self.tiles.is_empty() {
            self.empty(ui);
            return;
        }
        let v = ui.visuals().clone();
        let accent = self.accent();
        let area = ui.available_rect_before_wrap();
        let resp = ui.allocate_rect(area, Sense::CLICK | Sense::DRAG).role(Role::Canvas, t!("canvas"));
        let Some(doc) = self.doc.as_mut() else { return };
        let crop = doc.crop;
        let margin = 18.0;
        // A small picture is shown at its own size, not blown up to fill the window.
        let fit = ((area.width() - margin * 2.0) / crop.width()).min((area.height() - margin * 2.0) / crop.height()).clamp(0.02, 1.0);
        let mut zoom = self.zoom.unwrap_or(fit);
        let pointer = ctx.input(|i| i.pointer.hover_pos()).filter(|p| area.contains(*p));

        // Zooming keeps the point under the pointer where it is.
        let (pinch, scroll) = ctx.input(|i| (i.zoom_delta(), i.smooth_scroll_delta));
        if let (Some(at), true) = (pointer, pinch != 1.0) {
            let old = View { origin: area.center() - crop.size() * zoom / 2.0 + self.pan - crop.min.to_vec2() * zoom, zoom };
            let q = old.to_picture(at) - crop.min;
            zoom = (zoom * pinch).clamp(0.05, 16.0);
            self.pan = at - area.center() + crop.size() * zoom / 2.0 - q * zoom;
            self.zoom = Some(zoom);
        } else if pointer.is_some() && scroll != Vec2::ZERO {
            self.pan += scroll;
        }
        // The picture can be pushed around only as far as it overflows the window.
        let shown = crop.size() * zoom;
        let slack = ((shown - area.size() + Vec2::splat(margin * 2.0)) / 2.0).max(Vec2::ZERO);
        self.pan = self.pan.clamp(-slack, slack);
        let view = View { origin: area.center() - shown / 2.0 + self.pan - crop.min.to_vec2() * zoom, zoom };
        let frame = view.rect(crop);

        // ---- the pointer
        let at = pointer.map(|p| view.to_picture(p));
        let pressed = resp.hovered() && ctx.input(|i| i.pointer.primary_pressed());
        let origin = ctx.input(|i| i.pointer.press_origin()).map(|p| view.to_picture(p));
        let shift = ctx.input(|i| i.modifiers.shift);
        let slack_px = 6.0 / zoom;
        let sizes: Vec<Vec2> = doc.marks.iter().map(|m| if m.kind == Kind::Text { paint::text_size(&ctx, m) } else { Vec2::ZERO }).collect();
        let hit = |doc: &Doc, p: Pos2| (0..doc.marks.len()).rev().find(|&i| doc.marks[i].hit(p, slack_px, sizes[i]));
        let (color, width) = (COLORS[self.s.color.min(COLORS.len() - 1)].0, WIDTHS[self.s.width.min(WIDTHS.len() - 1)].0 * (doc.size[0].max(doc.size[1]) as f32 / 1600.0).clamp(1.0, 4.0));
        let mut end_typing = false;

        if resp.dragged_by(egui::PointerButton::Middle) {
            self.drag = Drag::Pan;
            self.pan += resp.drag_delta();
        } else if self.drag == Drag::Pan {
            self.drag = Drag::None;
        }

        if let (true, Some(p)) = (pressed, at) {
            // A press anywhere ends the typing in hand, then does what the tool does.
            end_typing = self.typing.is_some();
            match self.tool {
                Tool::Select => {
                    self.selected = hit(doc, p);
                    if let Some(i) = self.selected {
                        self.drag = Drag::Move { i, last: p, moved: false };
                    }
                }
                Tool::Crop => {}
                Tool::Draw(Kind::Text) => {
                    // On text that is there: go on typing in it.
                    let old = hit(doc, p).filter(|&i| doc.marks[i].kind == Kind::Text);
                    if end_typing && old.is_some_and(|i| self.typing.is_some_and(|(t, _)| t == i)) {
                        end_typing = false;
                    } else if let Some(i) = old {
                        doc.checkpoint();
                        self.typing = Some((i, false));
                        end_typing = false;
                        self.pending_stop(i);
                    } else if !end_typing {
                        doc.checkpoint();
                        // The click is the middle of the first line's height, where a caret would sit.
                        let mut m = Mark::new(Kind::Text, p, color, width);
                        m.a.y -= m.text_size() * 0.6;
                        doc.marks.push(m);
                        self.typing = Some((doc.marks.len() - 1, true));
                    }
                }
                Tool::Draw(Kind::Step) => {
                    doc.checkpoint();
                    let mut m = Mark::new(Kind::Step, p, color, width);
                    m.n = doc.next_step();
                    doc.marks.push(m);
                }
                Tool::Draw(_) => {}
            }
        }
        if end_typing {
            self.stop_typing();
        }
        let Some(doc) = self.doc.as_mut() else { return };

        if resp.drag_started_by(egui::PointerButton::Primary)
            && let Some(from) = origin
        {
            match self.tool {
                Tool::Crop => self.drag = Drag::Crop { from, to: from },
                Tool::Draw(kind) if !matches!(kind, Kind::Text | Kind::Step) => {
                    doc.checkpoint();
                    doc.marks.push(Mark::new(kind, from, color, width));
                    self.drag = Drag::Draw;
                    self.selected = None;
                }
                _ => {}
            }
        }
        if resp.dragged_by(egui::PointerButton::Primary)
            && let Some(p) = ctx.input(|i| i.pointer.interact_pos()).map(|p| view.to_picture(p))
        {
            match &mut self.drag {
                Drag::Draw => {
                    if let Some(m) = doc.marks.last_mut() {
                        if matches!(m.kind, Kind::Pen | Kind::Marker) {
                            // A point for each pixel moved is plenty, however fast the frames come.
                            if m.pts.last().is_none_or(|q| q.distance(p) >= 1.0) {
                                m.pts.push(p);
                            }
                        } else {
                            m.b = if shift { held(m.kind, m.a, p) } else { p };
                        }
                    }
                }
                Drag::Move { i, last, moved } => {
                    let d = p - *last;
                    if d != Vec2::ZERO && *i < doc.marks.len() {
                        if !*moved {
                            doc.checkpoint();
                            *moved = true;
                        }
                        doc.marks[*i].shift(d);
                        *last = p;
                    }
                }
                Drag::Crop { to, .. } => *to = p.clamp(crop.min, crop.max),
                _ => {}
            }
        }
        if resp.drag_stopped() {
            match self.drag {
                Drag::Draw => {
                    if doc.marks.last().is_some_and(|m| m.is_slip()) {
                        doc.forget();
                    }
                }
                Drag::Crop { from, to } if doc.set_crop(Rect::from_two_pos(from.clamp(crop.min, crop.max), to)) => {
                    (self.zoom, self.pan) = (None, Vec2::ZERO);
                    let (w, h) = (doc.crop.width() as usize, doc.crop.height() as usize);
                    self.line = Some((Line::done(t!("said-cropped", width = w, height = h)), ctx.input(|i| i.time)));
                }
                _ => {}
            }
            self.drag = Drag::None;
        }
        // Double-click text with the Select tool to change it.
        if self.tool == Tool::Select
            && resp.double_clicked()
            && let Some(i) = at.and_then(|p| hit(doc, p)).filter(|&i| doc.marks[i].kind == Kind::Text)
        {
            doc.checkpoint();
            self.typing = Some((i, false));
        }

        let icon = match self.tool {
            _ if self.drag == Drag::Pan => egui::CursorIcon::Grabbing,
            Tool::Select if at.is_some_and(|p| hit(doc, p).is_some()) => egui::CursorIcon::Move,
            Tool::Select => egui::CursorIcon::Default,
            Tool::Draw(Kind::Text) => egui::CursorIcon::Text,
            _ => egui::CursorIcon::Crosshair,
        };
        if resp.hovered() {
            ctx.set_cursor_icon(icon);
        }

        // ---- drawing
        let p = ui.painter_at(area);
        let retro = rivet_look::style::retro(&ctx);
        if retro {
            // Retro: the picture sits on the page like a print, outlined in ink with a hard shadow.
            p.rect_filled(frame.expand(1.5).translate(Vec2::splat(4.0)), 0.0, retro_ink(&v)); // check-app: allow (the picture's edge is square)
            p.rect_filled(frame.expand(1.5), 0.0, retro_line(&v)); // check-app: allow (the picture's edge is square)
        } else {
            p.rect_filled(frame.expand(1.0), 0.0, palette::mix(v.panel_fill, v.text_color(), 0.22)); // check-app: allow (the picture's edge is square)
        }
        // Clipped to the frame, so the overlap that hides a join does not cover the border.
        let picture = p.with_clip_rect(frame);
        for tile in &self.tiles {
            if let Some((screen, uv)) = crate::tiles::place(tile.piece, crop, view) {
                picture.image(tile.tex.id(), screen.expand(0.5), uv, Color32::WHITE);
            }
        }
        let inside = ui.painter_at(area.intersect(frame));
        self.patches.keep(&doc.marks, &base);
        for m in &doc.marks {
            paint::mark(&inside, &view, m, &base, &mut self.patches);
        }
        if let Some(i) = self.selected.filter(|i| *i < doc.marks.len()) {
            let size = if doc.marks[i].kind == Kind::Text { paint::text_size(&ctx, &doc.marks[i]) } else { Vec2::ZERO };
            let r = view.rect(doc.marks[i].bounds(size)).expand(4.0);
            p.rect_stroke(r, r_button(), Stroke::new(1.5, accent), egui::StrokeKind::Outside);
        }
        if let Some((i, _)) = self.typing
            && let Some(m) = doc.marks.get(i)
        {
            let galley = p.layout_no_wrap(m.text.clone(), egui::FontId::proportional(m.text_size() * zoom), m.color); // check-app: allow (a text mark is sized in the picture's pixels, not the interface's)
            let caret = galley.pos_from_cursor(galley.end()).translate(view.to_screen(m.a).to_vec2());
            let r = Rect::from_min_size(view.to_screen(m.a), galley.size().max(Vec2::new(8.0, m.text_size() * zoom))).expand(4.0);
            p.rect_stroke(r, r_button(), Stroke::new(1.0, accent), egui::StrokeKind::Outside);
            // The caret blinks, so it reads as a place to type and not as a mark.
            if ctx.input(|i| i.time).fract() < 0.6 || self.shot.is_some() {
                p.line_segment([caret.left_top(), caret.left_bottom()], Stroke::new((1.5 * zoom).max(1.5), m.color));
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        if let Drag::Crop { from, to } = self.drag {
            let keep = view.rect(Rect::from_two_pos(from, to));
            let dim = Color32::from_black_alpha(140);
            for part in [
                Rect::from_min_max(frame.min, Pos2::new(frame.max.x, keep.min.y)),
                Rect::from_min_max(Pos2::new(frame.min.x, keep.max.y), frame.max),
                Rect::from_min_max(Pos2::new(frame.min.x, keep.min.y), Pos2::new(keep.min.x, keep.max.y)),
                Rect::from_min_max(Pos2::new(keep.max.x, keep.min.y), Pos2::new(frame.max.x, keep.max.y)),
            ] {
                inside.rect_filled(part, 0.0, dim); // check-app: allow (the dimmed part meets the picture's square edge)
            }
            p.rect_stroke(keep, 0.0, Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Outside); // check-app: allow (the crop is square, as the picture will be)
            let r = Rect::from_two_pos(from, to);
            let label = format!("{} × {}", (r.max.x.ceil() - r.min.x.floor()) as usize, (r.max.y.ceil() - r.min.y.floor()) as usize);
            let at = Pos2::new(keep.center().x, (keep.max.y + 8.0).min(area.max.y - 22.0));
            let ink = if retro { v.text_color() } else { Color32::WHITE };
            let g = p.layout_no_wrap(label, fonts::ui_font(12.0), ink);
            let pill = Rect::from_center_size(at + Vec2::new(0.0, g.size().y / 2.0), g.size() + Vec2::new(14.0, 6.0));
            if retro {
                // Retro: a solid tag with an ink outline and a hard shadow, never see-through.
                p.rect_filled(pill.translate(Vec2::splat(3.0)), r_button(), retro_ink(&v));
                p.rect(pill, r_button(), v.panel_fill, Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Inside);
            } else {
                p.rect_filled(pill, r_md(), Color32::from_black_alpha(200));
            }
            p.galley(pill.center() - g.size() / 2.0, g, ink);
        }
    }

    /// Typing moved to another text mark: the one left behind is finished first.
    fn pending_stop(&mut self, now: usize) {
        if let Some(doc) = self.doc.as_mut() {
            // Empty text marks other than the one in hand are removed, lowest places last so
            // the place being typed in stays right.
            let empties: Vec<usize> = doc.marks.iter().enumerate().filter(|(i, m)| *i != now && m.kind == Kind::Text && m.text.trim().is_empty()).map(|(i, _)| i).collect();
            for i in empties.into_iter().rev() {
                doc.marks.remove(i);
                if let Some((t, _)) = self.typing.as_mut()
                    && *t > i
                {
                    *t -= 1;
                }
            }
        }
    }

    fn prompts(&mut self, ctx: &egui::Context) {
        let Some(p) = self.prompt else { return };
        let (title, yes) = match p {
            Prompt::Close => (t!("ask-close"), t!("ask-close-button")),
            Prompt::Open => (t!("ask-open"), t!("ask-open-button")),
        };
        let q = Question::danger(title, yes).line(t!("ask-line")).no(t!("ask-keep"));
        let answer = dialog::confirm(ctx, "rivet-snip-prompt", &q).map(|a| a == Answer::Yes);
        match (answer, p) {
            (Some(true), Prompt::Close) => {
                self.prompt = None;
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            (Some(true), Prompt::Open) => self.open(),
            (Some(false), _) => self.prompt = None,
            (None, _) => {}
        }
    }
}

/// A tool's picture on its button. The markup tools have no glyph in `rivet_look::glyphs` yet.
fn tool_glyph(p: &egui::Painter, r: Rect, t: Tool, col: Color32) /* check-app: allow (no shared glyphs for markup tools yet) */
{
    let s = Stroke::new(1.6, col);
    let at = |x: f32, y: f32| r.min + Vec2::new(r.width() * x, r.height() * y);
    match t {
        Tool::Select => {
            p.add(egui::epaint::PathShape::convex_polygon(vec![at(0.12, 0.02), at(0.12, 0.88), at(0.36, 0.66), at(0.76, 0.66)], col, Stroke::NONE));
            p.line_segment([at(0.36, 0.62), at(0.56, 1.0)], Stroke::new(2.2, col));
        }
        Tool::Crop => {
            p.add(egui::epaint::PathShape::line(vec![at(0.22, 0.0), at(0.22, 0.78), at(1.0, 0.78)], s));
            p.add(egui::epaint::PathShape::line(vec![at(0.0, 0.22), at(0.78, 0.22), at(0.78, 1.0)], s));
        }
        Tool::Draw(Kind::Arrow) => {
            p.line_segment([at(0.08, 0.92), at(0.9, 0.1)], s);
            p.add(egui::epaint::PathShape::line(vec![at(0.42, 0.08), at(0.92, 0.08), at(0.92, 0.58)], s));
        }
        Tool::Draw(Kind::Line) => {
            p.line_segment([at(0.08, 0.92), at(0.92, 0.08)], s);
        }
        Tool::Draw(Kind::Rect) => {
            p.rect_stroke(Rect::from_min_max(at(0.04, 0.14), at(0.96, 0.86)), 2.0, s, egui::StrokeKind::Middle);
        }
        Tool::Draw(Kind::Ellipse) => {
            p.add(egui::epaint::EllipseShape::stroke(r.center(), Vec2::new(r.width() * 0.48, r.height() * 0.38), s));
        }
        Tool::Draw(Kind::Pen) => {
            let pts = (0..=16).map(|i| {
                let t = i as f32 / 16.0;
                at(0.04 + t * 0.92, 0.5 - (t * std::f32::consts::TAU).sin() * 0.34)
            });
            p.add(egui::epaint::PathShape::line(pts.collect(), s));
        }
        Tool::Draw(Kind::Marker) => {
            p.line_segment([at(0.06, 0.56), at(0.94, 0.56)], Stroke::new(r.height() * 0.5, col.gamma_multiply(0.45)));
            p.line_segment([at(0.06, 0.84), at(0.94, 0.84)], s);
        }
        Tool::Draw(Kind::Text) => {
            p.line_segment([at(0.1, 0.08), at(0.9, 0.08)], Stroke::new(2.0, col));
            p.line_segment([at(0.5, 0.08), at(0.5, 0.96)], Stroke::new(2.0, col));
            p.line_segment([at(0.34, 0.96), at(0.66, 0.96)], s);
        }
        Tool::Draw(Kind::Step) => {
            p.circle_stroke(r.center(), r.width() * 0.5, s);
            p.text(r.center(), Align2::CENTER_CENTER, "1", fonts::ui_font(11.0), col);
        }
        Tool::Draw(Kind::Blur) => {
            let n = 3;
            for y in 0..n {
                for x in 0..n {
                    let c = Rect::from_min_max(at(x as f32 / n as f32, y as f32 / n as f32), at((x + 1) as f32 / n as f32, (y + 1) as f32 / n as f32)).shrink(0.6);
                    p.rect_filled(c, 1.0, col.gamma_multiply(if (x + y) % 2 == 0 { 0.9 } else { 0.35 })); // check-app: allow (part of the tool's own glyph)
                }
            }
        }
    }
}

/// A made-up desktop and a few marks on it, for screenshot runs.
pub(crate) mod demo {
    use super::*;

    pub fn picture() -> egui::ColorImage {
        let (w, h) = (1280usize, 800usize);
        let mut px = vec![Color32::BLACK; w * h];
        let mut fill = |x0: usize, y0: usize, x1: usize, y1: usize, c: Color32| {
            for y in y0..y1.min(h) {
                px[y * w + x0..y * w + x1.min(w)].fill(c);
            }
        };
        // A wallpaper that goes from dusk blue to pink.
        for y in 0..h {
            let t = y as f32 / h as f32;
            fill(0, y, w, y + 1, palette::mix(Color32::from_rgb(0x2b, 0x2f, 0x5c), Color32::from_rgb(0xc8, 0x5a, 0x8e), t)); // check-app: allow (the sample picture's own colors)
        }
        // A panel along the top.
        fill(0, 0, w, 34, Color32::from_rgb(0x1c, 0x1d, 0x26)); // check-app: allow (the sample picture's own colors)
        for i in 0..4 {
            fill(16 + i * 30, 12, 34 + i * 30, 22, Color32::from_rgb(0x6c, 0x70, 0x86)); // check-app: allow (the sample picture's own colors)
        }
        fill(w - 110, 12, w - 20, 22, Color32::from_rgb(0x9a, 0x9e, 0xb4)); // check-app: allow (the sample picture's own colors)
        // A window: a title bar, a sidebar and some lines of text.
        fill(170, 110, 1110, 700, Color32::from_rgb(0x24, 0x26, 0x31)); // check-app: allow (the sample picture's own colors)
        fill(170, 110, 1110, 150, Color32::from_rgb(0x2e, 0x31, 0x3f)); // check-app: allow (the sample picture's own colors)
        fill(190, 124, 330, 136, Color32::from_rgb(0xa9, 0xad, 0xc1)); // check-app: allow (the sample picture's own colors)
        fill(170, 150, 390, 700, Color32::from_rgb(0x20, 0x22, 0x2c)); // check-app: allow (the sample picture's own colors)
        for i in 0..7 {
            fill(194, 178 + i * 38, 194 + 110 + (i * 37 % 60), 190 + i * 38, Color32::from_rgb(0x6c, 0x70, 0x86)); // check-app: allow (the sample picture's own colors)
        }
        for i in 0..9 {
            fill(430, 190 + i * 44, 430 + 380 + (i * 131 % 240), 204 + i * 44, Color32::from_rgb(0x83, 0x88, 0xa0)); // check-app: allow (the sample picture's own colors)
        }
        fill(430, 620, 560, 660, Color32::from_rgb(0xd5, 0x3f, 0x8c)); // check-app: allow (the sample picture's own colors)
        fill(576, 620, 700, 660, Color32::from_rgb(0x3a, 0x3d, 0x4d)); // check-app: allow (the sample picture's own colors)
        egui::ColorImage::new([w, h], px)
    }

    pub fn marks() -> Vec<Mark> {
        fn mark(kind: Kind, a: (f32, f32), b: (f32, f32), color: usize, width: f32) -> Mark {
            let mut m = Mark::new(kind, Pos2::new(a.0, a.1), COLORS[color].0, width);
            m.b = Pos2::new(b.0, b.1);
            m
        }
        let mut text = mark(Kind::Text, (912.0, 528.0), (0.0, 0.0), 0, 5.0);
        text.text = t!("sample-text").into();
        let mut marker = mark(Kind::Marker, (430.0, 373.0), (0.0, 0.0), 2, 5.0);
        marker.pts = vec![Pos2::new(430.0, 373.0), Pos2::new(940.0, 373.0)];
        let mut out = vec![mark(Kind::Blur, (186.0, 250.0), (378.0, 420.0), 0, 5.0), mark(Kind::Rect, (418.0, 608.0), (712.0, 672.0), 0, 5.0), mark(Kind::Arrow, (900.0, 560.0), (724.0, 636.0), 0, 5.0), text, marker, mark(Kind::Ellipse, (1150.0, 2.0), (1272.0, 32.0), 3, 3.0)];
        for (n, y) in [(1, 184.0), (2, 222.0)] {
            let mut s = mark(Kind::Step, (360.0, y), (0.0, 0.0), 4, 5.0);
            s.n = n;
            out.push(s);
        }
        out
    }
}

impl eframe::App for SnipApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(shot) = &self.shot {
            raw.focused = true;
            rivet_kit::scripted_click("RIVET_SNIP", shot.frames(), raw);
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
            self.chosen(want, paths);
        }
        // Closing with marks that were never copied or saved asks first.
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && self.unsaved() && self.shot.is_none() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.stop_typing();
            self.prompt = Some(Prompt::Close);
        }
        self.type_text(&ctx);
        self.shortcuts(&ctx);
        let v = ctx.global_style().visuals.clone();
        let placement = self.appmenu.placement(self.s.show_menubar);
        if placement == Placement::Bar {
            let bar = egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(6, 2));
            egui::Panel::top("snip-menubar").show_separator_line(false).frame(bar).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut Menus::draw(ui), &ctx));
            });
        }
        let hamburger = placement == Placement::Hamburger;
        // One toolbar row when the tools and the actions fit; in a narrow window the tools wrap
        // and the actions take a row of their own, so the bar grows.
        if self.one_row(ui.available_width() - 2.0 * toolbar::SIDE_PAD as f32) {
            toolbar::panel("snip-top", v.panel_fill).show(ui, |ui| self.top_bar(ui, hamburger));
        } else {
            egui::Panel::top("snip-top-wrapped").show_separator_line(false).frame(toolbar::frame(v.panel_fill)).show(ui, |ui| self.top_bar(ui, hamburger));
        }
        let bar = egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin { left: 12, right: 12, top: 6, bottom: 8 });
        egui::Panel::bottom("snip-bottom").show_separator_line(false).frame(bar).show(ui, |ui| self.bottom_bar(ui));
        let middle = egui::Frame::new().fill(palette::mix(v.panel_fill, v.extreme_bg_color, 0.6));
        let canvas = egui::CentralPanel::default().frame(middle).show(ui, |ui| self.canvas(ui)).response.rect;
        let files = rivet_kit::wldrop::show(&ctx, canvas, t!("drop-open"), "");
        if !files.is_empty() {
            self.dropped(&ctx, files);
        }
        self.prompts(&ctx);
        self.prefs_window(&ctx);
        self.quick_actions(&ctx);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }
}
