//! Rivet Cinema's window. A video fills it, with the controls over the bottom that hide while it
//! plays; an audio file gets the cover, its details and the queue. mpv plays on its own
//! threads, and everything slow (reading folders, covers, seek previews, the portal) runs on
//! threads that report back, so a frame only reads what they said.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, Sender, channel};

use eframe::egui::{self, Align2, Color32, CursorIcon, Key, Modifiers, Pos2, Rect, Sense, Vec2, ViewportCommand};
use rivet_look::a11y::{self, Access, Role};
use rivet_look::chooser::{self, Chooser, Filter};
use rivet_look::fonts::ui_font;
use rivet_look::glyphs::{self as shapes, Glyph};
use rivet_look::icons::IconTheme;
use rivet_look::keys::Scope;
use rivet_look::live::LiveLook;
use rivet_look::status::{Line, Lines};
use rivet_look::theme::{r_button, r_lg, r_md, r_sm, r_xs, retro_ink, retro_line};
use rivet_look::{empty, list, palette, sidebar, widgets};
use rivet_media::mpv::{self, Display, Event, Node, Player, ProcAddress, Track};
use rivet_media::preview::duration_text;
use rivet_menu::{AppMenu, Menus, Placement};
use rivet_xdg::mime::MimeDb;
use rivet_xdg::portal::IdleInhibit;

use crate::glyphs;
use crate::keys;
use crate::mpris::{Cmd, Mpris, Now, Status};
use crate::prefs::{Page, Prefs};
use crate::previews::Previews;
use crate::queue::{self, Queue, Repeat};
use crate::resume::{self, Positions};
use crate::settings::Settings;
use crate::video::Screen;
use rivet_i18n::{fmt, t};

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-cinema", retro: include_str!("../data/rivet-cinema.svg"), modern: include_str!("../data/rivet-cinema-modern.svg") };

const SPEEDS: [f64; 10] = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 3.0, 4.0];
/// Seconds without the pointer moving before a video's controls hide.
const HIDE_AFTER: f64 = 2.0;
const VIDEO_SIZE: [f32; 2] = [1100.0, 680.0];
const AUDIO_SIZE: [f32; 2] = [440.0, 660.0];

/// The desktop's file types, read once, on whichever thread first needs them.
fn mime_db() -> &'static MimeDb {
    static DB: OnceLock<MimeDb> = OnceLock::new();
    DB.get_or_init(MimeDb::load)
}

/// What a thread reports back.
enum Msg {
    /// The files to play among what was opened, and whether to play the first now.
    Expanded(Vec<PathBuf>, bool),
    Inhibit(Option<IdleInhibit>),
    /// A cover for a file in the queue, as a picture file (for the desktop's player controls).
    Art(PathBuf, Option<PathBuf>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    File,
    Folder,
    Subtitles,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Empty,
    Video,
    Audio,
}

/// What mpv last said about the file playing.
#[derive(Clone, Default)]
struct State {
    pos: f64,
    length: f64,
    paused: bool,
    volume: f64,
    muted: bool,
    speed: f64,
    tracks: Vec<Track>,
    meta: Vec<(String, String)>,
    size: (i64, i64),
    sub_delay: f64,
    buffering: bool,
    /// Chapter starts and names.
    chapters: Vec<(f64, String)>,
    loaded: bool,
}

impl State {
    fn meta(&self, key: &str) -> Option<&str> {
        self.meta.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()).filter(|v| !v.is_empty())
    }
}

pub struct PlayApp {
    ctx: egui::Context,
    pub(crate) look: LiveLook,
    shot: Option<rivet_kit::Shot>,
    pub(crate) settings: Settings,
    pub(crate) prefs: Prefs,
    /// Quick Actions (Ctrl+Shift+P).
    actions: Option<rivet_look::quick::QuickPanel>,
    appmenu: AppMenu,
    queue: Queue,
    positions: Positions,
    pub(crate) player: Option<Player>,
    /// Why nothing can play (libmpv missing, or mpv wouldn't start).
    missing: Option<String>,
    screen: Screen,
    proc: Option<ProcAddress>,
    display: Display,
    st: State,
    /// The resume key of the file playing.
    key: Option<String>,
    /// The queue played to its end; Play starts the last file again.
    ended: bool,
    /// The file playing has no picture of its own (a cover at most).
    audio_mode: bool,
    /// The window size last set for a mode, so it is set once per change.
    sized_for: Option<bool>,
    show_queue: bool,
    /// The icon theme, for Preferences' pages and the empty window.
    pub(crate) icons: IconTheme,
    show_info: bool,
    on_top: bool,
    /// When the pointer last moved or a key was pressed (egui's clock).
    active_at: f64,
    over_controls: bool,
    /// How far above the window's bottom the playing controls reach this frame (0: hidden), so
    /// a toast floats over them.
    controls_reach: f32,
    /// What just happened, as a toast.
    lines: Lines,
    /// Wayland drops are being taken.
    drops: bool,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    cmds: Receiver<Cmd>,
    mpris: Option<Mpris>,
    seeked: bool,
    inhibit: Option<IdleInhibit>,
    inhibit_wanted: bool,
    previews: Previews,
    /// The picture-cover file for the desktop, per file.
    art: Option<(PathBuf, PathBuf)>,
    chooser: Chooser<Ask>,
    title: String,
    saved_at: f64,
    /// Dragging a row of the queue: from where.
    drag_row: Option<usize>,
    /// Dragging along the seek bar: the last place sought.
    seek_drag: Option<f64>,
    /// Screenshots: a still frame for the picture, a cover, and a place hovered on the seek bar.
    still: Option<egui::TextureHandle>,
    cover: Option<egui::TextureHandle>,
    hover_at: Option<f64>,
    /// Files from the command line, opened once mpv has somewhere to draw (`Screen::prepare`).
    waiting: Vec<PathBuf>,
}

fn name_of(p: &Path) -> String {
    p.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Seconds with their sign, as the subtitle delay shows: "+0.3", "-1.0".
fn signed(d: f64) -> String {
    if d >= 0.0 { format!("+{}", fmt::decimal(d, 1)) } else { fmt::decimal(d, 1) }
}

fn speed_text(s: f64) -> String {
    let places = if (s - s.round()).abs() < 0.001 {
        0
    } else if (s * 10.0 - (s * 10.0).round()).abs() < 0.001 {
        1
    } else {
        2
    };
    t!("speed", speed = fmt::decimal(s, places))
}

/// Seconds since 1970, for when a position was saved.
fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// A language code as its name, for the common ones; else the code as it is.
fn language(code: &str) -> String {
    let name = match code.to_lowercase().as_str() {
        "en" | "eng" => t!("lang-en"),
        "fr" | "fre" | "fra" => t!("lang-fr"),
        "de" | "ger" | "deu" => t!("lang-de"),
        "es" | "spa" => t!("lang-es"),
        "it" | "ita" => t!("lang-it"),
        "pt" | "por" => t!("lang-pt"),
        "nl" | "dut" | "nld" => t!("lang-nl"),
        "sv" | "swe" => t!("lang-sv"),
        "pl" | "pol" => t!("lang-pl"),
        "ru" | "rus" => t!("lang-ru"),
        "ja" | "jpn" => t!("lang-ja"),
        "zh" | "chi" | "zho" => t!("lang-zh"),
        "ko" | "kor" => t!("lang-ko"),
        "ar" | "ara" => t!("lang-ar"),
        "hi" | "hin" => t!("lang-hi"),
        _ => return code.to_string(),
    };
    name.to_string()
}

/// A track as a menu shows it: "Commentary (English)", "English", or "Track 2".
fn track_label(t: &Track) -> String {
    let lang = t.lang.as_deref().map(language);
    let s = match (&t.title, &lang) {
        (Some(title), Some(l)) if !title.contains(l.as_str()) => t!("track-titled", title = title.as_str(), language = l.as_str()),
        (Some(title), _) => title.clone(),
        (None, Some(l)) => l.clone(),
        (None, None) => t!("track-number", id = t.id),
    };
    if t.forced { t!("track-forced", track = s) } else { s }
}

/// A cover picture for a music file: one beside it, else the one inside it (written out for
/// the desktop to read). Slow: run on a thread.
fn find_cover(file: &Path, key: &str) -> Option<PathBuf> {
    let dir = file.parent()?;
    for name in ["cover", "Cover", "folder", "Folder", "front", "Front", "album", "AlbumArt"] {
        for ext in ["jpg", "jpeg", "png", "webp"] {
            let p = dir.join(format!("{name}.{ext}"));
            if p.is_file() {
                return Some(p);
            }
        }
    }
    let out = rivet_xdg::places::cache_home().join("rivet-cinema/art").join(format!("{key}.png"));
    if out.is_file() {
        return Some(out);
    }
    let img = rivet_media::preview::frame_at(file, 0.0, 512)?;
    std::fs::create_dir_all(out.parent()?).ok()?;
    rivet_kit::save_png(&out, &img).ok()?;
    Some(out)
}

/// mpv's options, from the settings.
fn options(s: &Settings) -> Vec<(&'static str, String)> {
    vec![
        ("vo", "libmpv".into()),
        ("hwdec", if s.hardware { "auto-safe" } else { "no" }.into()),
        ("config", "no".into()),
        ("terminal", "no".into()),
        ("input-default-bindings", "no".into()),
        ("input-vo-keyboard", "no".into()),
        ("osc", "no".into()),
        ("osd-level", "0".into()),
        ("ytdl", "no".into()),
        ("idle", "yes".into()),
        ("keep-open", "no".into()),
        ("audio-client-name", "rivet-cinema".into()),
        ("audio-fallback-to-null", "yes".into()),
        ("title", "Rivet Cinema".into()),
        ("sub-auto", "fuzzy".into()),
        ("cover-art-auto", "exact".into()),
        ("volume", format!("{}", s.volume.round())),
        ("mute", if s.muted { "yes" } else { "no" }.into()),
        ("alang", s.audio_lang.clone()),
        ("slang", s.sub_lang.clone()),
        ("sub-scale", format!("{}", s.sub_scale)),
        ("loop-file", if s.repeat == Repeat::One { "inf" } else { "no" }.into()),
    ]
}

impl PlayApp {
    pub fn new(cc: &eframe::CreationContext, files: Vec<PathBuf>, screenshot: Option<PathBuf>) -> PlayApp {
        use raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
        let display = match cc.display_handle().map(|h| h.as_raw()) {
            Ok(RawDisplayHandle::Wayland(h)) => Display::Wayland(h.display.as_ptr()),
            Ok(RawDisplayHandle::Xlib(h)) => h.display.map_or(Display::Unknown, |d| Display::X11(d.as_ptr())),
            _ => Display::Unknown,
        };
        let (tx, rx) = channel();
        let (cmd_tx, cmds) = channel();
        let shot = screenshot.map(rivet_kit::Shot::new);
        let live = shot.is_none();
        let settings = if live { Settings::load() } else { Settings::default() };
        let mut queue = Queue::default();
        queue.repeat = settings.repeat;
        let mut app = PlayApp {
            ctx: cc.egui_ctx.clone(),
            look: LiveLook::new(),
            shot,
            queue,
            positions: if live { Positions::load() } else { Positions::default() },
            player: None,
            missing: None,
            screen: Screen::default(),
            proc: cc.get_proc_address.clone(),
            display,
            st: State { volume: settings.volume, muted: settings.muted, speed: 1.0, ..State::default() },
            settings,
            key: None,
            ended: false,
            audio_mode: false,
            sized_for: None,
            show_queue: false,
            prefs: Prefs::new(),
            actions: None,
            appmenu: if live { AppMenu::start() } else { AppMenu::inert() },
            icons: IconTheme::new(&rivet_look::icons::detect_system_theme()),
            show_info: false,
            on_top: false,
            active_at: 0.0,
            over_controls: false,
            controls_reach: 0.0,
            lines: Lines::new(),
            drops: false,
            tx,
            rx,
            cmds,
            mpris: None,
            seeked: false,
            inhibit: None,
            inhibit_wanted: false,
            previews: Previews::default(),
            art: None,
            chooser: Chooser::default(),
            title: String::new(),
            saved_at: 0.0,
            drag_row: None,
            seek_drag: None,
            still: None,
            cover: None,
            hover_at: None,
            waiting: Vec::new(),
        };
        if !live {
            app.scene();
            return app;
        }
        let ctx = cc.egui_ctx.clone();
        let opts = options(&app.settings);
        let opts: Vec<(&str, &str)> = opts.iter().map(|(k, v)| (*k, v.as_str())).collect();
        match Player::new(&opts, move || ctx.request_repaint()) {
            Ok(p) => app.player = Some(p),
            Err(e) => app.missing = Some(mpv::missing().unwrap_or(e)),
        }
        let ctx = cc.egui_ctx.clone();
        match Mpris::start(cmd_tx, move || ctx.request_repaint()) {
            Ok(m) => app.mpris = Some(m),
            Err(e) => eprintln!("rivet-cinema: {}", t!("error-mpris", error = e.to_string())),
        }
        if app.settings.shuffle {
            app.queue.set_shuffle(true, unix_now());
        }
        if app.player.is_some() {
            app.waiting = files;
        } else {
            app.open(files, true);
        }
        app
    }

    pub(crate) fn live(&self) -> bool {
        self.shot.is_none()
    }

    /// Screenshots: a made-up moment in the sample media, picked by RIVET_CINEMA_SCENE: "video"
    /// (the default), "seek" (a frame over the seek bar), "queue" (the queue beside the video),
    /// "audio" (a music file), "prefs" (Preferences), "empty" (nothing open) and "missing"
    /// (libmpv isn't installed, and why on this computer). RIVET_CINEMA_SAMPLE is the folder of sample media
    /// (utilities/lib/cinema-samples.sh makes it). "details" opens Details over the video, and
    /// "drop" holds files over the window, and "ended" has played to the end with a notice up. RIVET_THEME is light or dark, RIVET_CINEMA_PREFS opens
    /// Preferences on a page (playback, tracks, appearance, keyboard, about), and
    /// RIVET_CINEMA_MENUBAR=1 shows the menu bar.
    fn scene(&mut self) {
        let scene = std::env::var("RIVET_CINEMA_SCENE").unwrap_or_default();
        if let Ok(t) = std::env::var("RIVET_THEME") {
            self.settings.look.for_shot(&t);
        }
        if let Ok(p) = std::env::var("RIVET_CINEMA_PREFS") {
            self.open_prefs(Page::from_name(&p));
        }
        self.settings.show_menubar = std::env::var_os("RIVET_CINEMA_MENUBAR").is_some();
        if scene == "drop" {
            rivet_kit::wldrop::set_preview(true);
        }
        if scene == "missing" {
            self.missing = Some(mpv::missing().unwrap_or_else(|| mpv::missing_words().into()));
            return;
        }
        if scene == "empty" {
            return;
        }
        let sample = std::env::var_os("RIVET_CINEMA_SAMPLE").map(PathBuf::from).unwrap_or_default();
        let files = queue::expand(&[sample], mime_db());
        let kind = |p: &PathBuf| mime_db().guess_by_name(p).unwrap_or_default();
        let video = files.iter().position(|p| p.file_stem().is_some_and(|s| s == "Mandelbrot Zoom")).or_else(|| files.iter().position(|p| kind(p).starts_with("video/")));
        let audio = files.iter().position(|p| kind(p).starts_with("audio/"));
        self.queue.add(files.clone());
        let t = |id: i64, kind: &str, title: Option<&str>, lang: Option<&str>, selected: bool| Track { id, kind: kind.into(), title: title.map(String::from), lang: lang.map(String::from), selected, ..Track::default() };
        self.st.volume = 80.0;
        if scene == "audio" {
            let Some(i) = audio else { return };
            self.queue.set_current(i);
            self.audio_mode = true;
            self.st.length = 154.0;
            self.st.pos = 61.0;
            self.st.loaded = true;
            self.st.tracks = vec![t(1, "audio", None, None, true), Track { albumart: true, ..t(1, "video", None, None, true) }];
            self.st.meta = vec![("title".into(), "Low Tide".into()), ("artist".into(), "Rivet Sample Band".into()), ("album".into(), "Tide Tables".into())];
            self.cover = rivet_media::preview::frame_at(&files[i], 0.0, 720).map(|img| self.ctx.load_texture("cover", img, egui::TextureOptions::LINEAR));
            return;
        }
        let Some(i) = video else { return };
        self.queue.set_current(i);
        self.st.length = 120.0;
        self.st.pos = 47.0;
        self.st.loaded = true;
        self.st.tracks = vec![t(1, "video", None, None, true), t(1, "audio", Some("English"), Some("eng"), true), t(2, "audio", Some("Français"), Some("fre"), false), t(1, "sub", None, Some("eng"), true), t(2, "sub", None, Some("fre"), false)];
        self.st.chapters = vec![(0.0, "Wide".into()), (40.0, "Closer".into()), (85.0, "Deep".into())];
        self.still = rivet_media::preview::frame_at(&files[i], 47.0, 1920).map(|img| self.ctx.load_texture("still", img, egui::TextureOptions::LINEAR));
        match scene.as_str() {
            "seek" => {
                self.hover_at = Some(92.0);
                let (_, at) = crate::previews::bucket(92.0, 120.0);
                if let Some(img) = rivet_media::preview::frame_at(&files[i], at, crate::previews::WIDTH) {
                    let tex = self.ctx.load_texture("seek", img, egui::TextureOptions::LINEAR);
                    self.previews.insert(&files[i], 92.0, 120.0, tex);
                }
            }
            "queue" => self.show_queue = true,
            "prefs" => self.open_prefs(Page::default()),
            "details" => self.show_info = true,
            "ended" => {
                self.ended = true;
                self.note(t!("said-speed", speed = speed_text(1.5)));
            }
            _ => {}
        }
    }

    /// A line over the window about what just happened.
    fn note(&mut self, text: impl Into<String>) {
        self.lines.say(&self.ctx, Line::done(text));
    }

    /// A problem, with mpv's or the system's own words after it.
    fn problem(&mut self, text: impl Into<String>, detail: impl Into<String>) {
        self.lines.say(&self.ctx, Line::problem(text, detail, ""));
    }

    fn is_video(&self) -> bool {
        self.st.tracks.iter().any(|t| t.kind == "video" && !t.albumart)
    }

    fn has_cover(&self) -> bool {
        self.st.tracks.iter().any(|t| t.kind == "video" && t.albumart)
    }

    fn view(&self) -> View {
        if self.queue.current().is_none() || self.missing.is_some() {
            View::Empty
        } else if self.audio_mode {
            View::Audio
        } else {
            View::Video
        }
    }

    fn playing(&self) -> bool {
        self.queue.current().is_some() && !self.ended && !self.st.paused
    }

    // ── What to play ─────────────────────────────────────────────────────────────

    /// Add files, folders or playlists to the queue (read on a thread).
    fn open(&mut self, paths: Vec<PathBuf>, play: bool) {
        if !self.live() || paths.is_empty() {
            return;
        }
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            let list = queue::expand(&paths, mime_db());
            let _ = tx.send(Msg::Expanded(list, play));
            ctx.request_repaint();
        });
    }

    fn pick(&mut self, ask: Ask) {
        if !self.live() {
            return;
        }
        let start = self.queue.current_path().and_then(Path::parent).map(PathBuf::from);
        let question = match ask {
            Ask::File => chooser::Ask::open(t!("picker-file")).filter(Filter::media()).filter(Filter::all()),
            Ask::Folder => chooser::Ask::folder(t!("picker-folder")),
            Ask::Subtitles => chooser::Ask::open(t!("picker-subtitles")).filter(Filter::subtitles()).filter(Filter::all()),
        };
        self.chooser.ask(ask, question.in_folder(start.as_deref()));
    }

    /// What the file picker answered.
    fn chosen(&mut self, ask: Ask, paths: Vec<PathBuf>) {
        let Some(p) = paths.into_iter().next() else { return };
        if ask == Ask::Subtitles {
            if let Some(Err(e)) = self.player.as_ref().map(|pl| pl.command(&["sub-add", &p.to_string_lossy(), "select"])) {
                self.problem(t!("error-subtitles"), e.to_string());
            }
            return;
        }
        self.open(vec![p], true);
    }

    /// Where the file playing is, kept for next time.
    fn remember_position(&mut self) {
        if let Some(key) = &self.key
            && self.st.loaded
            && self.settings.resume
        {
            self.positions.remember(key, self.st.pos, self.st.length, unix_now());
            self.positions.save();
        }
    }

    fn play_index(&mut self, i: usize) {
        self.remember_position();
        self.queue.set_current(i);
        let Some(path) = self.queue.current_path().map(Path::to_path_buf) else { return };
        self.key = std::fs::metadata(&path).ok().map(|m| resume::key(&path, m.len()));
        self.st = State { volume: self.st.volume, muted: self.st.muted, speed: self.st.speed, ..State::default() };
        self.ended = false;
        let loaded = self.player.as_ref().map(|p| {
            let r = p.command(&["loadfile", &path.to_string_lossy(), "replace"]);
            if r.is_ok() {
                p.set_flag("pause", false);
            }
            r
        });
        if let Some(Err(e)) = loaded {
            self.problem(t!("error-play", name = name_of(&path)), e.to_string());
            return;
        }
        self.seeked = true;
    }

    fn next(&mut self, by_hand: bool) {
        match self.queue.next(by_hand) {
            Some(i) => self.play_index(i),
            None => {
                self.remember_position();
                self.ended = true;
                if let Some(p) = &self.player {
                    let _ = p.command(&["stop"]);
                }
            }
        }
    }

    fn previous(&mut self) {
        if self.st.pos > 3.0 {
            self.seek_to(0.0, true);
            return;
        }
        match self.queue.previous() {
            Some(i) => self.play_index(i),
            None => self.seek_to(0.0, true),
        }
    }

    fn toggle_pause(&mut self) {
        if self.ended || !self.st.loaded {
            if let Some(i) = self.queue.current().or((!self.queue.is_empty()).then_some(0)) {
                self.play_index(i);
            }
            return;
        }
        self.set_pause(!self.st.paused);
    }

    fn set_pause(&mut self, on: bool) {
        if let Some(p) = &self.player {
            p.set_flag("pause", on);
        }
        self.st.paused = on;
        if on {
            self.remember_position();
        }
    }

    fn seek_to(&mut self, secs: f64, exact: bool) {
        if let Some(p) = &self.player {
            let _ = p.command(&["seek", &format!("{:.3}", secs.max(0.0)), if exact { "absolute+exact" } else { "absolute+keyframes" }]);
        }
        self.st.pos = secs.max(0.0);
    }

    fn seek_by(&mut self, secs: f64) {
        if let Some(p) = &self.player {
            let _ = p.command(&["seek", &format!("{secs:.3}"), "relative+exact"]);
        }
    }

    fn set_volume(&mut self, v: f64) {
        let v = v.clamp(0.0, 100.0);
        if let Some(p) = &self.player {
            p.set_double("volume", v);
            if v > 0.0 && self.st.muted {
                p.set_flag("mute", false);
            }
        }
        self.st.volume = v;
        self.settings.volume = v;
    }

    fn set_muted(&mut self, on: bool) {
        if let Some(p) = &self.player {
            p.set_flag("mute", on);
        }
        self.st.muted = on;
        self.settings.muted = on;
    }

    fn set_speed(&mut self, s: f64) {
        let s = s.clamp(0.25, 4.0);
        if let Some(p) = &self.player {
            p.set_double("speed", s);
        }
        self.st.speed = s;
        self.note(t!("said-speed", speed = speed_text(s)));
    }

    fn step_speed(&mut self, up: bool) {
        let s = self.st.speed;
        let next = if up { SPEEDS.into_iter().find(|x| *x > s + 0.001) } else { SPEEDS.into_iter().rev().find(|x| *x < s - 0.001) };
        if let Some(n) = next {
            self.set_speed(n);
        }
    }

    fn set_repeat(&mut self, r: Repeat) {
        self.queue.repeat = r;
        self.settings.repeat = r;
        if let Some(p) = &self.player {
            p.set_str("loop-file", if r == Repeat::One { "inf" } else { "no" });
        }
    }

    fn set_shuffle(&mut self, on: bool) {
        self.queue.set_shuffle(on, unix_now());
        self.settings.shuffle = on;
    }

    fn select_track(&mut self, kind: &str, id: Option<i64>) {
        let prop = match kind {
            "audio" => "aid",
            "sub" => "sid",
            _ => "vid",
        };
        if let Some(p) = &self.player {
            p.set_str(prop, &id.map_or("no".to_string(), |i| i.to_string()));
        }
    }

    /// The next track of a kind, round to Off for subtitles.
    fn cycle_track(&mut self, kind: &str) {
        let list: Vec<&Track> = self.st.tracks.iter().filter(|t| t.kind == kind).collect();
        if list.is_empty() {
            return;
        }
        let at = list.iter().position(|t| t.selected);
        let next = match at {
            Some(i) if i + 1 < list.len() => Some(list[i + 1].id),
            Some(_) if kind == "sub" => None,
            _ => Some(list[0].id),
        };
        let label = next.and_then(|id| list.iter().find(|t| t.id == id)).map(|t| track_label(t)).unwrap_or_else(|| t!("said-track-off").into());
        self.select_track(kind, next);
        self.note(if kind == "sub" { t!("said-subtitles", track = label) } else { t!("said-audio", track = label) });
    }

    fn shift_subtitles(&mut self, by: f64) {
        let d = ((self.st.sub_delay + by) * 10.0).round() / 10.0;
        if let Some(p) = &self.player {
            p.set_double("sub-delay", d);
        }
        self.st.sub_delay = d;
        self.note(t!("said-sub-delay", delay = signed(d)));
    }

    fn fullscreen(&self) -> bool {
        self.ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
    }

    fn set_fullscreen(&mut self, on: bool) {
        self.ctx.send_viewport_cmd(ViewportCommand::Fullscreen(on));
    }

    // ── What the threads and mpv said ────────────────────────────────────────────

    fn poll(&mut self, ctx: &egui::Context) {
        let events: Vec<Event> = self.player.as_ref().map(|p| p.events.try_iter().collect()).unwrap_or_default();
        for e in events {
            self.event(e);
        }
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Expanded(list, play) => {
                    if list.is_empty() {
                        self.note(t!("said-nothing"));
                        continue;
                    }
                    let first = self.queue.add(list);
                    if play || self.queue.current().is_none() {
                        self.play_index(first);
                    }
                }
                // Kept only if the screen should still stay awake; dropping it lets it sleep.
                Msg::Inhibit(i) => {
                    if self.inhibit_wanted {
                        self.inhibit = i;
                    }
                }
                Msg::Art(file, art) => {
                    if self.queue.current_path() == Some(file.as_path()) {
                        self.art = art.map(|a| (file, a));
                    }
                }
            }
        }
        let cmds: Vec<Cmd> = self.cmds.try_iter().collect();
        for c in cmds {
            self.command(c, ctx);
        }
    }

    /// Files dropped on the window, with the drop highlight over `area` while they're held
    /// there. Read in `ui` only: while the window is hidden, `logic` sees the last shown frame's
    /// input again and would open them over and over.
    fn dropped(&mut self, ctx: &egui::Context, area: Rect) {
        let dropped = rivet_kit::wldrop::show(ctx, area, t!("drop-title"), t!("drop-line"));
        if !dropped.is_empty() {
            let play = self.queue.is_empty() || self.ended;
            self.open(dropped, play);
        }
    }

    fn event(&mut self, e: Event) {
        match e {
            Event::Changed(name, v) => match name {
                "time-pos" => {
                    if self.seek_drag.is_none() {
                        self.st.pos = v.double().unwrap_or(0.0);
                    }
                }
                "duration" => self.st.length = v.double().unwrap_or(0.0),
                "pause" => self.st.paused = v.flag().unwrap_or(false),
                "volume" => self.st.volume = v.double().unwrap_or(self.st.volume),
                "mute" => self.st.muted = v.flag().unwrap_or(false),
                "speed" => self.st.speed = v.double().unwrap_or(1.0),
                "track-list" => {
                    self.st.tracks = mpv::tracks(&v);
                    if self.st.tracks.iter().any(|t| t.kind == "audio" || t.kind == "video") {
                        self.audio_mode = !self.is_video();
                    }
                }
                "metadata" => self.st.meta = mpv::metadata(&v),
                "dwidth" => self.st.size.0 = v.int().unwrap_or(0),
                "dheight" => self.st.size.1 = v.int().unwrap_or(0),
                "sub-delay" => self.st.sub_delay = v.double().unwrap_or(0.0),
                "paused-for-cache" => self.st.buffering = v.flag().unwrap_or(false),
                "chapter-list" => {
                    let Node::List(list) = &v else { return };
                    self.st.chapters = list.iter().filter_map(|c| Some((c.get("time")?.double()?, c.get("title").and_then(Node::str).unwrap_or_default().to_string()))).collect();
                }
                _ => {}
            },
            Event::StartFile => self.st.loaded = false,
            Event::FileLoaded => {
                self.st.loaded = true;
                let length = self.player.as_ref().and_then(|p| p.get_double("duration")).unwrap_or(self.st.length);
                if self.settings.resume
                    && let Some(at) = self.key.as_ref().and_then(|k| self.positions.get(k))
                    && resume::worth_keeping(at, length)
                {
                    self.seek_to(at, true);
                    self.note(t!("said-resumed", time = duration_text(at)));
                }
                if let (Some(file), Some(key)) = (self.queue.current_path().map(Path::to_path_buf), self.key.clone()) {
                    let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
                    std::thread::spawn(move || {
                        let art = find_cover(&file, &key);
                        let _ = tx.send(Msg::Art(file, art));
                        ctx.request_repaint();
                    });
                }
            }
            Event::EndFile { finished, error } => {
                if let Some(e) = error {
                    let name = self.queue.current_path().map(name_of).unwrap_or_default();
                    self.problem(t!("error-play", name = name.as_str()), e.to_string());
                }
                if finished {
                    if let Some(k) = self.key.clone() {
                        self.positions.forget(&k);
                        self.positions.save();
                    }
                    self.st.loaded = false;
                    self.next(false);
                } else if !self.ended && self.st.loaded {
                    // Stopped for an error mid-way: go on with the queue.
                    self.st.loaded = false;
                }
            }
            Event::Restarted => self.seeked = true,
            Event::Seeking | Event::Shutdown => {}
        }
    }

    fn command(&mut self, c: Cmd, ctx: &egui::Context) {
        match c {
            Cmd::Raise => ctx.send_viewport_cmd(ViewportCommand::Focus),
            Cmd::Quit => ctx.send_viewport_cmd(ViewportCommand::Close),
            Cmd::Play => {
                if self.ended || !self.st.loaded || self.st.paused {
                    self.toggle_pause();
                }
            }
            Cmd::Pause => self.set_pause(true),
            Cmd::PlayPause => self.toggle_pause(),
            Cmd::Stop => {
                self.remember_position();
                if let Some(p) = &self.player {
                    let _ = p.command(&["stop"]);
                }
                self.ended = true;
            }
            Cmd::Next => self.next(true),
            Cmd::Previous => self.previous(),
            Cmd::Seek(by) => self.seek_by(by),
            Cmd::SetPosition(at) => self.seek_to(at, true),
            Cmd::Open(paths, play) => self.open(paths, play),
            Cmd::Volume(v) => self.set_volume(v),
            Cmd::Rate(r) => self.set_speed(r),
            Cmd::Repeat(r) => self.set_repeat(r),
            Cmd::Shuffle(on) => self.set_shuffle(on),
            Cmd::Fullscreen(on) => self.set_fullscreen(on),
        }
    }

    fn now(&self) -> Now {
        let path = self.queue.current_path();
        let title = self.st.meta("title").map(String::from).or_else(|| path.map(name_of)).unwrap_or_default();
        Now {
            status: if path.is_none() || self.ended {
                Status::Stopped
            } else if self.st.paused {
                Status::Paused
            } else {
                Status::Playing
            },
            index: self.queue.current().unwrap_or(0),
            title,
            artist: self.st.meta("artist").or(self.st.meta("album_artist")).unwrap_or_default().to_string(),
            album: self.st.meta("album").unwrap_or_default().to_string(),
            url: path.map(|p| format!("file://{}", rivet_xdg::places::percent_encode_path(p))).unwrap_or_default(),
            art: self.art.as_ref().filter(|(f, _)| Some(f.as_path()) == path).map(|(_, a)| a.clone()),
            length: self.st.length,
            position: self.st.pos,
            volume: self.st.volume,
            rate: self.st.speed,
            repeat: self.queue.repeat,
            shuffle: self.queue.shuffled(),
            fullscreen: self.fullscreen(),
            can_next: self.queue.next(true).is_some(),
            can_previous: self.queue.current().is_some(),
        }
    }

    /// Once a frame: the desktop's view of what is playing, the screen kept awake, the place
    /// in the file kept, and the window's title and size.
    fn tick(&mut self, ctx: &egui::Context) {
        if !self.live() {
            return;
        }
        let now = self.now();
        if let Some(m) = &mut self.mpris {
            m.update(&now, self.seeked);
            m.set_queue(self.queue.items(), self.queue.current());
        }
        self.seeked = false;
        let want = self.playing() && self.st.loaded && self.is_video();
        if want != self.inhibit_wanted {
            self.inhibit_wanted = want;
            if want {
                let (tx, ctx) = (self.tx.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let _ = tx.send(Msg::Inhibit(rivet_xdg::portal::inhibit_idle(t!("inhibit-reason")).ok()));
                    ctx.request_repaint();
                });
            } else {
                self.inhibit = None;
            }
        }
        let t = ctx.input(|i| i.time);
        if self.playing() && t - self.saved_at > 10.0 {
            self.saved_at = t;
            self.remember_position();
        }
        let title = if now.status == Status::Stopped && self.queue.current().is_none() { "Rivet Cinema".to_string() } else { t!("window-title", title = now.title.as_str()) };
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title;
        }
        if self.st.loaded && self.sized_for != Some(self.audio_mode) && !self.fullscreen() {
            // The first file sets the size it needs; after that the window keeps what it was given,
            // unless the kind changes between music and video.
            if self.sized_for.is_some() || self.audio_mode {
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(Vec2::from(if self.audio_mode { AUDIO_SIZE } else { VIDEO_SIZE })));
            }
            self.sized_for = Some(self.audio_mode);
        }
    }

    // ── Keys ─────────────────────────────────────────────────────────────────────

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.egui_wants_keyboard_input() || self.prefs.open;
        let hits = self.settings.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => !typing,
            Scope::Text => false,
        });
        let mut pressed = !hits.is_empty();
        for id in hits {
            self.act(ctx, id);
        }
        if !typing {
            let digits = [Key::Num0, Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];
            let (digit, esc) = ctx.input_mut(|i| (digits.iter().position(|d| rivet_look::keys::take(i, Modifiers::NONE, *d)), rivet_look::keys::take(i, Modifiers::NONE, Key::Escape)));
            let len = self.st.length;
            if let Some(d) = digit
                && len > 0.0
            {
                self.seek_to(len * d as f64 / 10.0, false);
            }
            if esc {
                if self.fullscreen() {
                    self.set_fullscreen(false);
                } else if self.on_top {
                    self.on_top = false;
                }
            }
            pressed |= digit.is_some() || esc;
        }
        if pressed {
            self.active_at = ctx.input(|i| i.time);
        }
    }

    /// Do what an action does: from a key, a menu, a button or Quick Actions.
    fn act(&mut self, ctx: &egui::Context, id: &str) {
        let frame = |app: &PlayApp, cmd: &str| {
            if let Some(p) = &app.player {
                let _ = p.command(&[cmd]);
            }
        };
        match id {
            "open" => self.pick(Ask::File),
            "open_folder" => self.pick(Ask::Folder),
            "details" => self.show_info = !self.show_info,
            "close_window" | "quit" => ctx.send_viewport_cmd(ViewportCommand::Close),
            "preferences" => self.open_prefs(Page::default()),
            "play_pause" => self.toggle_pause(),
            "previous" => self.previous(),
            "next" => self.next(true),
            "start_over" => self.seek_to(0.0, true),
            "slower" => self.step_speed(false),
            "faster" => self.step_speed(true),
            "normal_speed" => self.set_speed(1.0),
            "volume_up" => self.set_volume(self.st.volume + 5.0),
            "volume_down" => self.set_volume(self.st.volume - 5.0),
            "mute" => self.set_muted(!self.st.muted),
            "back_5" => self.seek_by(-5.0),
            "forward_5" => self.seek_by(5.0),
            "back_10" => self.seek_by(-10.0),
            "forward_10" => self.seek_by(10.0),
            "back_1" => self.seek_by(-1.0),
            "forward_1" => self.seek_by(1.0),
            "back_30" => self.seek_by(-30.0),
            "forward_30" => self.seek_by(30.0),
            "frame_back" => frame(self, "frame-back-step"),
            "frame_forward" => frame(self, "frame-step"),
            "next_audio" => self.cycle_track("audio"),
            "next_subtitles" => self.cycle_track("sub"),
            "subtitles_earlier" => self.shift_subtitles(-0.1),
            "subtitles_later" => self.shift_subtitles(0.1),
            "queue" => self.show_queue = !self.show_queue,
            "on_top" => self.on_top = !self.on_top && self.is_video(),
            "full_screen" => self.set_fullscreen(!self.fullscreen()),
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
        let (muted, queue, on_top, full, bar, details) = (self.st.muted, self.show_queue, self.on_top, self.fullscreen(), self.settings.show_menubar, self.show_info);
        let state = |a: &rivet_look::keys::Action| match a.id {
            "mute" => Some(muted),
            "queue" => Some(queue),
            "on_top" => Some(on_top),
            "full_screen" => Some(full),
            "menu_bar" => Some(bar),
            "details" => Some(details),
            _ => None,
        };
        match rivet_look::keys::quick_actions(ctx, &mut panel, &self.settings.keys, &["quick_actions"], state) {
            Some(rivet_look::keys::Quick::Run(id)) => self.act(ctx, id),
            Some(rivet_look::keys::Quick::Close) => {}
            None => self.actions = Some(panel),
        }
    }

    /// A tooltip's words, with the action's key now after them when it has one.
    fn tip(&self, text: &str, a: &rivet_look::keys::Action) -> String {
        self.settings.keys.tip(text, a)
    }

    /// Two actions' keys, "[ and ]", for a tooltip; empty when neither has one.
    fn keys_of(&self, a: &rivet_look::keys::Action, b: &rivet_look::keys::Action) -> String {
        let keys: Vec<String> = [a, b].iter().map(|x| self.settings.keys.shown(x)).filter(|k| !k.is_empty()).collect();
        match keys.as_slice() {
            [a, b] => t!("keys-and", first = a.as_str(), second = b.as_str()),
            _ => keys.join(""),
        }
    }

    // ── Drawing ──────────────────────────────────────────────────────────────────

    /// The seek bar: where it is, chapter marks, and a frame from where the pointer is.
    fn seek_bar(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let v = ui.visuals().clone();
        let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::CLICK | Sense::DRAG);
        let len = self.st.length.max(0.0);
        let resp = resp.role(Role::Slider, t!("seek-name"));
        let at_secs = self.st.pos;
        resp.ctx.accesskit_node_builder(resp.id, |n| {
            n.set_min_numeric_value(0.0);
            n.set_max_numeric_value(len);
            n.set_numeric_value(at_secs);
        });
        // Retro: a thicker track, outlined in ink, and a knob with a hard shadow.
        let retro = rivet_look::style::retro(ui.ctx());
        let track = Rect::from_center_size(r.center(), Vec2::new(r.width(), if retro { 6.0 } else { 4.0 }));
        let frac = if len > 0.0 { (self.st.pos / len).clamp(0.0, 1.0) as f32 } else { 0.0 };
        let p = ui.painter();
        p.rect_filled(track, r_xs(), palette::mix(v.panel_fill, v.text_color(), 0.22));
        p.rect_filled(Rect::from_min_max(track.min, Pos2::new(track.left() + track.width() * frac, track.bottom())), r_xs(), accent);
        if len > 0.0 {
            for (at, _) in self.st.chapters.iter().filter(|(at, _)| *at > 0.5) {
                let x = track.left() + track.width() * (*at / len) as f32;
                p.line_segment([Pos2::new(x, track.top() - 1.0), Pos2::new(x, track.bottom() + 1.0)], egui::Stroke::new(2.0, v.panel_fill));
            }
        }
        if retro {
            p.rect_stroke(track, r_xs(), egui::Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Outside);
        }
        let hover = self.hover_at.map(|s| track.left() + track.width() * (s / len.max(1.0)) as f32).or_else(|| resp.hover_pos().map(|h| h.x));
        if resp.hovered() || resp.dragged() || self.hover_at.is_some() {
            let knob = Pos2::new(track.left() + track.width() * frac, track.center().y);
            if retro {
                p.circle_filled(knob + Vec2::splat(2.0), 6.5, retro_ink(&v));
            }
            p.circle_filled(knob, 6.5, accent);
            if retro {
                p.circle_stroke(knob, 6.5, egui::Stroke::new(1.5, retro_line(&v)));
            }
        }
        if len <= 0.0 {
            return;
        }
        let at = |x: f32| (((x - track.left()) / track.width()).clamp(0.0, 1.0) as f64) * len;
        if let Some(pos) = resp.interact_pointer_pos() {
            let secs = at(pos.x);
            if resp.dragged() {
                // While dragging, seek to the nearest keyframe: quick, and the picture follows.
                if self.seek_drag.is_none_or(|last| (last - secs).abs() > 0.4) {
                    self.seek_drag = Some(secs);
                    self.seek_to(secs, false);
                }
            }
            if resp.drag_stopped() || resp.clicked() {
                self.seek_drag = None;
                self.seek_to(secs, true);
            }
        }
        if let Some(x) = hover {
            let secs = at(x);
            let path = self.queue.current_path().map(Path::to_path_buf);
            let frame = if self.is_video() { path.and_then(|p| self.previews.get(ui.ctx(), &p, secs, len)) } else { None };
            let chapter = self.st.chapters.iter().rev().find(|(c, _)| *c <= secs).map(|(_, n)| n.clone()).filter(|n| !n.is_empty());
            let w = if frame.is_some() { 200.0 } else { 90.0 };
            let x = x.clamp(r.left() + w / 2.0, r.right() - w / 2.0);
            egui::Area::new(egui::Id::unique("seek-preview")).order(rivet_look::windows::OVER_CONTENT).interactable(false).fixed_pos(Pos2::new(x, r.top() - 10.0)).pivot(Align2::CENTER_BOTTOM).show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).inner_margin(6).show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        if let Some(t) = &frame {
                            let size = t.size_vec2();
                            let size = size * (188.0 / size.x.max(1.0));
                            ui.add(egui::Image::new((t.id(), size)).corner_radius(r_sm()));
                        }
                        let text = match chapter {
                            Some(c) => t!("seek-chapter", time = duration_text(secs), chapter = c.as_str()),
                            None => duration_text(secs),
                        };
                        ui.label(egui::RichText::new(text).size(12.5 * rivet_look::fonts::scale()).strong());
                    });
                });
            });
        }
    }

    fn seek_row(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let weak = ui.visuals().weak_text_color();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let time = |s: f64| egui::RichText::new(duration_text(s)).size(12.5 * rivet_look::fonts::scale()).color(weak).monospace();
            ui.add_sized([52.0, 22.0], egui::Label::new(time(self.st.pos)));
            let w = ui.available_width() - 62.0;
            ui.allocate_ui(Vec2::new(w.max(40.0), 22.0), |ui| self.seek_bar(ui, accent));
            ui.add_sized([52.0, 22.0], egui::Label::new(time(self.st.length)));
        });
    }

    fn volume(&mut self, ui: &mut egui::Ui, accent: Color32, width: f32) {
        let g = if self.st.muted || self.st.volume <= 0.0 {
            Glyph::Muted
        } else if self.st.volume < 50.0 {
            Glyph::Volume(1)
        } else {
            Glyph::Volume(2)
        };
        if glyphs::button(ui, g, 32.0, &self.tip(if self.st.muted { t!("tip-unmute") } else { t!("tip-mute") }, &keys::MUTE), false, accent).clicked() {
            self.set_muted(!self.st.muted);
        }
        let mut vol = if self.st.muted { 0.0 } else { self.st.volume };
        ui.spacing_mut().slider_width = width;
        if ui.add(egui::Slider::new(&mut vol, 0.0..=100.0).show_value(false)).accessible_name(t!("volume-name")).on_hover_text(t!("volume-tip", percent = vol.round() as i64)).changed() {
            self.set_volume(vol);
        }
    }

    /// The speeds: the controls' speed button and Playback > Speed.
    fn speed_items(&mut self, m: &mut Menus) {
        let speed = self.st.speed;
        for s in SPEEDS {
            if m.radio(&speed_text(s), &if s == 1.0 { self.settings.keys.shown(&keys::NORMAL_SPEED) } else { String::new() }, (s - speed).abs() < 0.001) {
                self.set_speed(s);
            }
        }
    }

    /// The subtitle tracks: the controls' Subtitles button and Playback > Subtitles.
    fn subtitle_items(&mut self, m: &mut Menus) {
        let subs: Vec<Track> = self.st.tracks.iter().filter(|t| t.kind == "sub").cloned().collect();
        let on = subs.iter().any(|t| t.selected);
        if m.radio(t!("subs-off"), "", !on) {
            self.select_track("sub", None);
        }
        for t in &subs {
            if m.radio(&track_label(t), "", t.selected) {
                self.select_track("sub", Some(t.id));
            }
        }
        m.separator();
        if m.item(t!("subs-add"), "", true) {
            self.pick(Ask::Subtitles);
        }
        if m.item(t!("subs-earlier"), &self.settings.keys.shown(&keys::SUBTITLES_EARLIER), on) {
            self.shift_subtitles(-0.1);
        }
        if m.item(t!("subs-later"), &self.settings.keys.shown(&keys::SUBTITLES_LATER), on) {
            self.shift_subtitles(0.1);
        }
        if on {
            m.note(&t!("subs-delay", delay = signed(self.st.sub_delay)));
        }
    }

    /// The audio tracks: the controls' Audio button and Playback > Audio.
    fn audio_items(&mut self, m: &mut Menus) {
        let audio: Vec<Track> = self.st.tracks.iter().filter(|t| t.kind == "audio").cloned().collect();
        if audio.is_empty() {
            m.note(t!("audio-none"));
        }
        for t in &audio {
            if m.radio(&track_label(t), "", t.selected) {
                self.select_track("audio", Some(t.id));
            }
        }
    }

    fn track_menus(&mut self, ui: &mut egui::Ui) {
        let speed = self.st.speed;
        ui.menu_button(speed_text(speed), |ui| self.speed_items(&mut Menus::popup(ui))).response.accessible_name(t!("speed-name", speed = speed_text(speed))).on_hover_text(match self.keys_of(&keys::SLOWER, &keys::FASTER) {
            k if k.is_empty() => t!("tip-speed").to_string(),
            k => t!("tip-speed-keys", keys = k),
        });
        ui.menu_button(t!("menu-subtitles"), |ui| self.subtitle_items(&mut Menus::popup(ui))).response.on_hover_text(self.tip(t!("tip-subtitles"), &keys::SUBTITLES));
        if self.st.tracks.iter().filter(|t| t.kind == "audio").count() > 1 {
            ui.menu_button(t!("menu-audio"), |ui| self.audio_items(&mut Menus::popup(ui))).response.on_hover_text(self.tip(t!("tip-audio"), &keys::AUDIO_TRACK));
        }
    }

    fn toggle_menubar(&mut self) {
        self.settings.show_menubar = !self.settings.show_menubar;
        if self.live() {
            self.settings.save_soon();
        }
    }

    /// The app's menus, written once: the menu bar, the controls' menu button, or the panel's
    /// App Menu.
    fn menus(&mut self, m: &mut Menus, ctx: &egui::Context) {
        let has = self.queue.current().is_some();
        let run = |this: &mut PlayApp, m: &mut Menus, a: &rivet_look::keys::Action, on: bool| {
            if m.action(&this.settings.keys, a, on) {
                this.act(ctx, a.id);
            }
        };
        let check = |this: &mut PlayApp, m: &mut Menus, a: &rivet_look::keys::Action, on: bool| {
            if m.action_check(&this.settings.keys, a, on) {
                this.act(ctx, a.id);
            }
        };
        m.menu(t!("menu-file"), |m| {
            run(self, m, &keys::OPEN, true);
            run(self, m, &keys::OPEN_FOLDER, true);
            m.separator();
            if m.item(keys::DETAILS.words(), &self.settings.keys.shown(&keys::DETAILS), has) {
                self.show_info = true;
            }
            m.separator();
            run(self, m, &keys::CLOSE_WINDOW, true);
            run(self, m, &keys::QUIT, true);
        });
        m.menu(t!("menu-edit"), |m| {
            run(self, m, &keys::PREFERENCES, true);
        });
        m.menu(t!("menu-playback"), |m| {
            if m.item(if self.playing() { t!("menu-pause") } else { t!("menu-play") }, &self.settings.keys.shown(&keys::PLAY_PAUSE), !self.queue.is_empty()) {
                self.toggle_pause();
            }
            run(self, m, &keys::PREVIOUS, has);
            run(self, m, &keys::NEXT, has);
            run(self, m, &keys::START_OVER, has);
            m.separator();
            m.menu(t!("menu-speed"), |m| self.speed_items(m));
            m.menu(t!("menu-repeat"), |m| {
                for (label, r) in [(t!("repeat-off"), Repeat::Off), (t!("repeat-queue"), Repeat::All), (t!("repeat-one"), Repeat::One)] {
                    if m.radio(label, "", self.queue.repeat == r) {
                        self.set_repeat(r);
                    }
                }
            });
            if m.check(t!("menu-shuffle"), "", self.queue.shuffled()) {
                let on = self.queue.shuffled();
                self.set_shuffle(!on);
            }
            m.separator();
            m.menu(t!("menu-audio"), |m| self.audio_items(m));
            m.menu(t!("menu-subtitles"), |m| self.subtitle_items(m));
            let muted = self.st.muted;
            check(self, m, &keys::MUTE, muted);
        });
        m.menu(t!("menu-view"), |m| {
            let (queue, on_top, full) = (self.show_queue, self.on_top, self.fullscreen());
            check(self, m, &keys::QUEUE, queue);
            check(self, m, &keys::ON_TOP, on_top);
            check(self, m, &keys::FULL_SCREEN, full);
            // On a panel's App Menu the window has no bar to show.
            if !m.recording() {
                m.separator();
                let bar = self.settings.show_menubar;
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

    /// The row of buttons under a video's seek bar.
    fn button_row(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let ctx = ui.ctx().clone();
        let hamburger = self.appmenu.placement(self.settings.show_menubar) == Placement::Hamburger;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            if glyphs::button(ui, Glyph::Previous, 36.0, &self.tip(t!("tip-previous"), &keys::PREVIOUS), false, accent).clicked() {
                self.previous();
            }
            let playing = self.playing();
            if glyphs::button(ui, if playing { Glyph::Pause } else { Glyph::Play }, 36.0, &self.tip(if playing { t!("tip-pause") } else { t!("tip-play") }, &keys::PLAY_PAUSE), false, accent).clicked() {
                self.toggle_pause();
            }
            if glyphs::button(ui, Glyph::Next, 36.0, &self.tip(t!("tip-next"), &keys::NEXT), false, accent).clicked() {
                self.next(true);
            }
            ui.add_space(10.0);
            self.volume(ui, accent, 110.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if hamburger {
                    rivet_menu::hamburger(ui, t!("menu-button"), |m| self.menus(m, &ctx));
                }
                let full = self.fullscreen();
                if glyphs::button(ui, if full { Glyph::Windowed } else { Glyph::Fullscreen }, 36.0, &self.tip(if full { t!("tip-leave-full-screen") } else { t!("tip-full-screen") }, &keys::FULL_SCREEN), false, accent).clicked() {
                    self.set_fullscreen(!full);
                }
                if glyphs::button(ui, Glyph::OnTop, 36.0, &self.tip(t!("tip-on-top"), &keys::ON_TOP), self.on_top, accent).clicked() {
                    self.on_top = !self.on_top;
                }
                if glyphs::button(ui, Glyph::Queue, 36.0, &self.tip(t!("tip-queue"), &keys::QUEUE), false, accent).toggled(self.show_queue).clicked() {
                    self.show_queue = !self.show_queue;
                }
                ui.add_space(6.0);
                self.track_menus(ui);
            });
        });
    }

    fn video(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame, accent: Color32) {
        let ctx = ui.ctx().clone();
        let rect = ui.max_rect();
        let video_name = self.queue.current_path().map_or_else(|| t!("video-name").to_string(), name_of);
        let resp = ui.allocate_rect(rect, Sense::CLICK).role(Role::Video, video_name);
        if let Some(t) = &self.still {
            let size = t.size_vec2();
            let scale = (rect.width() / size.x).min(rect.height() / size.y);
            ui.painter().image(t.id(), Rect::from_center_size(rect.center(), size * scale), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        } else if let Some(p) = &self.player {
            let ppp = ctx.pixels_per_point();
            let px = [(rect.width() * ppp).round() as i32, (rect.height() * ppp).round() as i32];
            if let Some(id) = self.screen.frame(frame, p, self.proc.as_ref(), self.display, &ctx, px) {
                ui.painter().image(id, rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
        }
        if let Some(why) = self.screen.failed.clone() {
            over_video(&ctx, "failed", rect.center(), |ui| {
                ui.label(egui::RichText::new(why).size(15.0 * rivet_look::fonts::scale()));
            });
        }
        if self.st.buffering || (!self.st.loaded && !self.ended && self.live()) {
            over_video(&ctx, "loading", rect.center(), |ui| {
                widgets::page_spinner(ui);
            });
        }
        if self.ended {
            over_video(&ctx, "ended", rect.center(), |ui| {
                ui.label(egui::RichText::new(t!("video-ended")).size(17.0 * rivet_look::fonts::scale()));
            });
        }
        if resp.double_clicked() {
            self.set_fullscreen(!self.fullscreen());
        }
        if resp.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.5 {
                self.set_volume(self.st.volume + f64::from(scroll) / 12.0);
            }
        }
        let t = ctx.input(|i| i.time);
        if ctx.input(|i| i.pointer.delta() != Vec2::ZERO || i.pointer.any_pressed() || i.key_pressed(Key::Tab)) {
            self.active_at = t;
        }
        let shown = !self.live() || !self.playing() || self.over_controls || ctx.any_popup_open() || ctx.accesskit_node_builder(resp.id, |_| ()).is_some() || ctx.memory(|m| m.focused().is_some()) || t - self.active_at < HIDE_AFTER;
        if !shown {
            if resp.hovered() {
                ctx.set_cursor_icon(CursorIcon::None);
            }
            self.over_controls = false;
            return;
        }
        if self.playing() && self.live() && !self.over_controls {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((HIDE_AFTER - (t - self.active_at)).max(0.05)));
        }
        let v = ctx.global_style().visuals.clone();
        let w = (rect.width() - 32.0).clamp(300.0, 1000.0);
        let bar = egui::Area::new(egui::Id::unique("play-controls")).order(rivet_look::windows::OVER_CONTENT).fixed_pos(Pos2::new(rect.center().x, rect.bottom() - 16.0)).pivot(Align2::CENTER_BOTTOM).show(&ctx, |ui| {
            boxed(egui::Frame::new().fill(v.panel_fill.gamma_multiply(0.94)).corner_radius(r_lg()), &v).inner_margin(egui::Margin { left: 16, right: 12, top: 8, bottom: 8 }).show(ui, |ui| {
                ui.set_width(w - 28.0);
                self.seek_row(ui, accent);
                self.button_row(ui, accent);
            });
        });
        self.over_controls = ctx.pointer_hover_pos().is_some_and(|p| bar.response.rect.contains(p));
        self.controls_reach = ctx.content_rect().bottom() - bar.response.rect.top();
        // In fullscreen, what is playing, along the top.
        if self.fullscreen() {
            let title = self.now().title;
            egui::Area::new(egui::Id::unique("play-title")).order(rivet_look::windows::OVER_CONTENT).fixed_pos(rect.left_top() + Vec2::new(20.0, 16.0)).interactable(false).show(&ctx, |ui| {
                boxed(egui::Frame::new().fill(v.panel_fill.gamma_multiply(0.85)).corner_radius(r_md()), &v).inner_margin(egui::Margin::symmetric(12, 6)).show(ui, |ui| {
                    ui.label(egui::RichText::new(title).size(15.0 * rivet_look::fonts::scale()).strong());
                });
            });
        }
    }

    /// The cover (or a music symbol) in a square.
    fn cover(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame, r: Rect) {
        let v = ui.visuals().clone();
        let ctx = ui.ctx().clone();
        // Retro: a box with square corners, a hard shadow and an ink outline over the cover.
        let retro = rivet_look::style::retro(&ctx);
        if retro {
            ui.painter().rect_filled(r.translate(Vec2::splat(4.0)), r_button(), retro_ink(&v));
        }
        ui.painter().rect_filled(r, if retro { r_button() } else { r_lg() }, palette::mix(v.panel_fill, v.text_color(), 0.07));
        let fit = |size: Vec2| Rect::from_center_size(r.center(), size * (r.width() / size.x).min(r.height() / size.y));
        let ppp = ctx.pixels_per_point();
        let px = [(r.width() * ppp).round() as i32, (r.height() * ppp).round() as i32];
        if let Some(t) = &self.cover {
            ui.painter().image(t.id(), fit(t.size_vec2()), Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        } else if self.has_cover()
            && let Some(p) = &self.player
            && let Some(id) = self.screen.frame(frame, p, self.proc.as_ref(), self.display, &ctx, px)
        {
            ui.painter().image(id, r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        } else {
            shapes::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(r.width() * 0.32)), Glyph::Music, palette::mix(v.panel_fill, v.text_color(), 0.35));
        }
        if retro {
            ui.painter().rect_stroke(r, r_button(), egui::Stroke::new(1.5, retro_line(&v)), egui::StrokeKind::Inside);
        }
    }

    /// Play, previous, next, repeat and shuffle, centered.
    fn transport(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let total = 4.0 * 36.0 + 56.0 + 4.0 * 14.0;
        ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - total) / 2.0).max(0.0));
            ui.spacing_mut().item_spacing.x = 14.0;
            let r = self.queue.repeat;
            let tip = match r {
                Repeat::Off => t!("repeat-tip-off"),
                Repeat::All => t!("repeat-tip-queue"),
                Repeat::One => t!("repeat-tip-one"),
            };
            if glyphs::button(ui, if r == Repeat::One { Glyph::RepeatOne } else { Glyph::Repeat }, 36.0, tip, r != Repeat::Off, accent).clicked() {
                self.set_repeat(r.next());
            }
            if glyphs::button(ui, Glyph::Previous, 36.0, &self.tip(t!("tip-previous"), &keys::PREVIOUS), false, accent).clicked() {
                self.previous();
            }
            if glyphs::big_button(ui, self.playing(), 56.0, accent).clicked() {
                self.toggle_pause();
            }
            if glyphs::button(ui, Glyph::Next, 36.0, &self.tip(t!("tip-next"), &keys::NEXT), false, accent).clicked() {
                self.next(true);
            }
            let on = self.queue.shuffled();
            if glyphs::button(ui, Glyph::Shuffle, 36.0, if on { t!("shuffle-on") } else { t!("shuffle-off") }, on, accent).clicked() {
                self.set_shuffle(!on);
            }
        });
    }

    /// A music file: the cover, what it is, the controls, and the queue.
    fn audio(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame, accent: Color32) {
        let full = ui.max_rect().shrink(28.0);
        let wide = full.width() > 760.0;
        let side = if wide { (full.height()).min(full.width() * 0.42) } else { (full.width()).min(340.0).min(full.height() * 0.5) };
        let cover = if wide { Rect::from_min_size(Pos2::new(full.left(), full.center().y - side / 2.0), Vec2::splat(side)) } else { Rect::from_min_size(Pos2::new(full.center().x - side / 2.0, full.top()), Vec2::splat(side)) };
        self.cover(ui, frame, cover);
        let rest = if wide { Rect::from_min_max(Pos2::new(cover.right() + 40.0, full.top()), full.max) } else { Rect::from_min_max(Pos2::new(full.left(), cover.bottom() + 20.0), full.max) };
        let path = self.queue.current_path().map(Path::to_path_buf);
        let title = self.st.meta("title").map(String::from).or_else(|| path.as_deref().map(name_of)).unwrap_or_default();
        let by = [self.st.meta("artist").or(self.st.meta("album_artist")), self.st.meta("album")].into_iter().flatten().collect::<Vec<_>>().join("  ·  ");
        ui.scope_builder(egui::UiBuilder::new().max_rect(rest), |ui| {
            if wide {
                ui.add_space(((rest.height() - 420.0) / 2.0).clamp(0.0, 80.0));
            }
            let center = !wide;
            let text = |ui: &mut egui::Ui, t: egui::RichText| {
                if center {
                    ui.vertical_centered(|ui| ui.add(egui::Label::new(t).truncate()));
                } else {
                    ui.add(egui::Label::new(t).truncate());
                }
            };
            text(ui, egui::RichText::new(title).size(if wide { 26.0 } else { 20.0 }).strong());
            if !by.is_empty() {
                text(ui, egui::RichText::new(by).size(15.0 * rivet_look::fonts::scale()).weak());
            }
            ui.add_space(18.0);
            self.seek_row(ui, accent);
            ui.add_space(8.0);
            self.transport(ui, accent);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let w = 150.0;
                ui.add_space(((ui.available_width() - w - 40.0) / 2.0).max(0.0));
                self.volume(ui, accent, w);
            });
            if self.queue.len() > 1 {
                ui.add_space(14.0);
                self.queue_list(ui, accent);
            }
        });
    }

    /// The queue: what plays, in order. Double-click to play one, drag to reorder.
    fn queue_list(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let v = ui.visuals().clone();
        let n = self.queue.len();
        // The buttons go on a line of their own when the heading's words leave no room for them.
        let video = self.view() == View::Video;
        let width = |ui: &egui::Ui, s: &str, size: f32| ui.painter().layout_no_wrap(s.to_string(), ui_font(size), v.text_color()).size().x;
        let gap = ui.spacing().item_spacing.x;
        let heading = width(ui, t!("queue-title"), 15.0) + gap + width(ui, &t!("queue-files", count = n), 13.5);
        let buttons = if n > 0 { gap + width(ui, t!("queue-clear"), 13.5) } else { 0.0 } + if video { 2.0 * (gap + 30.0) } else { 0.0 };
        let own_line = heading + buttons > ui.available_width();
        ui.horizontal(|ui| {
            if rivet_look::style::retro(ui.ctx()) {
                rivet_look::ink::tag_heading(ui, t!("queue-title"), 14.0, rivet_look::style::drawn(ui.ctx()).bold(0), 0);
            } else {
                ui.label(egui::RichText::new(t!("queue-title")).size(15.0 * rivet_look::fonts::scale()).strong());
            }
            ui.label(egui::RichText::new(t!("queue-files", count = n)).weak());
            if own_line {
                return;
            }
            self.queue_buttons(ui, n, video, accent);
        });
        if own_line && buttons > 0.0 {
            ui.horizontal(|ui| self.queue_buttons(ui, n, video, accent));
        }
        ui.add_space(4.0);
        if self.queue.is_empty() {
            sidebar::empty(ui, t!("queue-empty-title"), t!("queue-empty-line"));
            return;
        }
        self.queue_rows(ui, accent);
    }

    /// The queue heading's buttons, along its right end: Clear, and in a video's queue repeat
    /// and shuffle.
    fn queue_buttons(&mut self, ui: &mut egui::Ui, n: usize, video: bool, accent: Color32) {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if n > 0 && ui.add(egui::Button::new(t!("queue-clear")).frame(false)).on_hover_text(t!("queue-clear-tip")).clicked() {
                self.remember_position();
                self.queue.clear();
                if let Some(p) = &self.player {
                    let _ = p.command(&["stop"]);
                }
            }
            if video {
                let on = self.queue.shuffled();
                if glyphs::button(ui, Glyph::Shuffle, 30.0, if on { t!("shuffle-on") } else { t!("shuffle-off") }, on, accent).clicked() {
                    self.set_shuffle(!on);
                }
                let r = self.queue.repeat;
                if glyphs::button(ui, if r == Repeat::One { Glyph::RepeatOne } else { Glyph::Repeat }, 30.0, t!("repeat-tip"), r != Repeat::Off, accent).clicked() {
                    self.set_repeat(r.next());
                }
            }
        });
    }

    /// The queue's files, one row each.
    fn queue_rows(&mut self, ui: &mut egui::Ui, accent: Color32) {
        let v = ui.visuals().clone();
        const ROW: f32 = list::ROW;
        let names: Vec<String> = self.queue.items().iter().map(|p| name_of(p)).collect();
        let current = self.queue.current();
        let (mut play, mut remove, mut moved) = (None, None, None);
        let released = ui.input(|i| i.pointer.any_released());
        ui.scope_builder(a11y::area(Role::ListBox, t!("queue-title")), |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, ROW, names.len(), |ui, range| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for i in range {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), Sense::click_and_drag());
                    let on = current == Some(i);
                    let resp = resp.role(Role::ListBoxOption, &names[i]).selected(on).described(t!("queue-row-described"));
                    if resp.has_focus() {
                        let (enter, delete, up, down) = ui.input_mut(|inp| (inp.key_pressed(Key::Enter), inp.key_pressed(Key::Delete), inp.consume_key(Modifiers::ALT, Key::ArrowUp), inp.consume_key(Modifiers::ALT, Key::ArrowDown)));
                        if enter {
                            play = Some(i);
                        }
                        if delete {
                            remove = Some(i);
                        }
                        if up && i > 0 {
                            moved = Some((i, i - 1));
                        }
                        if down && i + 1 < names.len() {
                            moved = Some((i, i + 1));
                        }
                    }
                    // The one playing sits on the selected tile, kept clear of the edge so Retro's shadow shows.
                    let tile = Rect::from_min_max(r.min, r.max - Vec2::new(4.0, 0.0)).shrink2(Vec2::new(0.0, 1.0));
                    let ink = list::paint(ui.painter(), tile, &v, v.panel_fill, on, resp.hovered(), None);
                    let num = Rect::from_min_size(r.min, Vec2::new(36.0, ROW));
                    if on && self.playing() {
                        shapes::paint(ui.painter(), Rect::from_center_size(num.center(), Vec2::splat(11.0)), Glyph::Play, ink.text);
                    } else {
                        ui.painter().text(num.center(), Align2::CENTER_CENTER, (i + 1).to_string(), ui_font(12.0), ink.weak);
                    }
                    let col = ink.text;
                    let g = ui.painter().layout_no_wrap(names[i].clone(), ui_font(13.5), col);
                    ui.painter().with_clip_rect(Rect::from_min_max(Pos2::new(r.left() + 36.0, r.top()), Pos2::new(r.right() - 30.0, r.bottom()))).galley(Pos2::new(r.left() + 36.0, r.center().y - g.size().y / 2.0), g, col);
                    if resp.hovered() {
                        let x = Rect::from_center_size(Pos2::new(r.right() - 16.0, r.center().y), Vec2::splat(22.0));
                        let over = ui.ctx().pointer_hover_pos().is_some_and(|p| x.contains(p));
                        shapes::paint(ui.painter(), x.shrink(6.0), Glyph::Close, if over { ink.text } else { ink.weak });
                        if over && resp.clicked() {
                            remove = Some(i);
                            continue;
                        }
                    }
                    if resp.double_clicked() {
                        play = Some(i);
                    }
                    if resp.drag_started() {
                        self.drag_row = Some(i);
                    }
                    if let Some(from) = self.drag_row
                        && from != i
                        && ui.ctx().pointer_hover_pos().is_some_and(|p| r.contains(p))
                    {
                        let y = if from < i { r.bottom() } else { r.top() };
                        ui.painter().hline(r.x_range(), y, egui::Stroke::new(2.0, accent));
                        if released {
                            moved = Some((from, i));
                        }
                    }
                }
            });
        });
        if released {
            self.drag_row = None;
        }
        if let Some((from, to)) = moved {
            self.queue.move_item(from, to);
        }
        if let Some(i) = remove {
            let was_current = current == Some(i);
            self.queue.remove(i);
            if was_current {
                match self.queue.len() {
                    0 => {
                        if let Some(p) = &self.player {
                            let _ = p.command(&["stop"]);
                        }
                    }
                    n => self.play_index(i.min(n - 1)),
                }
            }
        }
        if let Some(i) = play {
            self.play_index(i);
        }
    }

    /// Nothing open: what to do, or what to install.
    fn empty(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let icon = self.icons.symbol(&ctx, &["applications-multimedia-symbolic", "video-x-generic-symbolic"], empty::ICON);
        match self.missing.clone() {
            Some(why) => {
                empty::page(ui, icon.as_ref(), t!("empty-no-mpv"), &why, "");
            }
            None => {
                if empty::page(ui, icon.as_ref(), t!("empty-title"), t!("empty-line"), t!("empty-open")) {
                    self.pick(Ask::File);
                }
            }
        }
    }

    /// The menu button, at the window's top right where there is no row of controls for it.
    fn corner_menu(&mut self, ctx: &egui::Context, rect: Rect) {
        egui::Area::new(egui::Id::unique("cinema-menu")).order(rivet_look::windows::OVER_CONTENT).fixed_pos(rect.right_top() + Vec2::new(-12.0, 9.0)).pivot(Align2::RIGHT_TOP).show(ctx, |ui| {
            rivet_menu::hamburger(ui, t!("menu-button"), |m| self.menus(m, ctx));
        });
    }

    /// What the file playing is: its tracks, size and length.
    fn info_window(&mut self, ctx: &egui::Context) {
        if !self.show_info {
            return;
        }
        let Some(path) = self.queue.current_path().map(Path::to_path_buf) else {
            self.show_info = false;
            return;
        };
        let weak = ctx.global_style().visuals.weak_text_color();
        let closed = rivet_look::dialog::info(ctx, "rivet-cinema-details", t!("details-title"), |ui| {
            egui::Grid::new("details").num_columns(2).spacing([16.0, 6.0]).show(ui, |ui| {
                let mut row = |k: &str, v: String| {
                    ui.label(egui::RichText::new(k).color(weak));
                    ui.add(egui::Label::new(v).wrap());
                    ui.end_row();
                };
                row(t!("details-file"), path.display().to_string());
                if self.st.length > 0.0 {
                    row(t!("details-length"), duration_text(self.st.length));
                }
                if self.st.size.0 > 0 {
                    row(t!("details-picture"), format!("{} × {}", self.st.size.0, self.st.size.1));
                }
                for t in &self.st.tracks {
                    let kind = match t.kind.as_str() {
                        "video" if t.albumart => t!("details-cover"),
                        "video" => t!("details-video"),
                        "audio" => t!("details-audio"),
                        _ => t!("details-subtitles"),
                    };
                    let mut v = track_label(t);
                    if let Some(c) = &t.codec {
                        v = t!("details-track-codec", track = v, codec = c.as_str());
                    }
                    if t.external {
                        v = t!("details-track-external", track = v);
                    }
                    row(kind, v);
                }
                for (k, v) in &self.st.meta {
                    let label = match k.as_str() {
                        "title" => t!("meta-title"),
                        "artist" => t!("meta-artist"),
                        "album" => t!("meta-album"),
                        "date" => t!("meta-date"),
                        "genre" => t!("meta-genre"),
                        _ => continue,
                    };
                    row(label, v.clone());
                }
            });
        });
        if closed {
            self.show_info = false;
        }
    }

    /// Keep on top: the video in a small window of its own, which stays over others where
    /// the desktop lets a window ask (X11), and which compositors can match by its app id.
    fn on_top_window(&mut self, ctx: &egui::Context) {
        let Some(id) = (if self.is_video() { self.screen_id() } else { None }) else {
            self.on_top = false;
            return;
        };
        let builder =
            egui::ViewportBuilder::default().with_title("Rivet Cinema").with_app_id("rivet-cinema-pip").with_inner_size([420.0, 236.0]).with_min_inner_size([200.0, 112.0]).with_decorations(false).with_window_level(egui::WindowLevel::AlwaysOnTop).with_transparent(rivet_look::glass::see_through());
        let mut leave = false;
        let mut toggle = false;
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("rivet-cinema-pip"), builder, |ui, _| {
            let rect = ui.max_rect();
            ui.painter().rect_filled(rect, egui::CornerRadius::ZERO, Color32::BLACK);
            ui.painter().image(id, rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            let resp = ui.allocate_rect(rect, Sense::CLICK | Sense::DRAG).role(Role::Video, t!("pip-name")).described(t!("pip-described"));
            if resp.drag_started() {
                ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
            }
            if resp.double_clicked() || ui.input(|i| i.viewport().close_requested() || i.key_pressed(Key::Escape)) {
                leave = true;
            }
            if resp.clicked() || ui.input(|i| i.key_pressed(Key::Space)) {
                toggle = true;
            }
        });
        if leave {
            self.on_top = false;
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
        if toggle {
            self.toggle_pause();
        }
    }

    fn screen_id(&self) -> Option<egui::TextureId> {
        self.still.as_ref().map(|t| t.id()).or(self.screen.id())
    }
}

/// The boxes over the video: see-through in Modern; in Retro, solid in the Retro box.
fn boxed(modern: egui::Frame, v: &egui::Visuals) -> egui::Frame {
    if rivet_look::theme::retro() { rivet_look::ink::retro_frame(modern.fill(v.panel_fill), v) } else { modern }
}

/// A box in the middle of the video, for what it says while there's no picture.
fn over_video(ctx: &egui::Context, id: &str, at: Pos2, add: impl FnOnce(&mut egui::Ui)) {
    egui::Area::new(egui::Id::unique(("cinema-over", id))).order(rivet_look::windows::OVER_CONTENT).interactable(false).fixed_pos(at).pivot(Align2::CENTER_CENTER).show(ctx, |ui| {
        let v = ui.visuals().clone();
        boxed(egui::Frame::new().fill(v.panel_fill.gamma_multiply(0.94)).corner_radius(r_md()), &v).inner_margin(egui::Margin::symmetric(16, 10)).show(ui, add);
    });
}

impl eframe::App for PlayApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(shot) = &self.shot {
            raw.focused = true;
            rivet_kit::scripted_click("RIVET_CINEMA", shot.frames(), raw);
        }
    }

    /// Playback goes on with the window hidden or the screen locked, when no frame is drawn:
    /// mpv's events, the desktop's player controls and the screen kept awake are handled here,
    /// which eframe still calls then.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll(ctx);
        self.tick(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let live = self.live();
        if !self.drops && live {
            self.drops = true;
            rivet_kit::wldrop::start_for(frame, &ctx);
        }
        if live && let Some(p) = &self.player {
            self.screen.prepare(frame, p, self.proc.as_ref(), self.display, &ctx);
        }
        if !self.waiting.is_empty() {
            let files = std::mem::take(&mut self.waiting);
            self.open(files, true);
        }
        self.look.set_fonts(&ctx, "", "", "");
        self.look.set_style(self.settings.look.style);
        let choice = self.settings.look.choice();
        self.look.frame(&ctx, &choice, live);
        rivet_look::crash::show_unseen(&ctx, rivet_app::crash());
        let accent = self.look.accent(&choice);
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        self.chooser.watch(frame);
        if let Some((ask, paths)) = self.chooser.show(&ctx) {
            self.chosen(ask, paths);
        }
        self.shortcuts(&ctx);
        self.actions_panel(&ctx);
        let v = ctx.global_style().visuals.clone();
        let view = self.view();
        let placement = appmenu.placement(self.settings.show_menubar);
        if placement == Placement::Bar {
            egui::Panel::top("play-menubar").show_separator_line(false).frame(egui::Frame::NONE.fill(v.panel_fill).inner_margin(egui::Margin::symmetric(rivet_look::toolbar::SIDE_PAD, 2))).show(ui, |ui| {
                egui::MenuBar::new().ui(ui, |ui| self.menus(&mut Menus::draw(ui), &ctx));
            });
        }
        if self.show_queue && view != View::Audio {
            egui::Panel::right("play-queue").resizable(false).exact_size(sidebar::TREE_WIDTH).show_separator_line(false).frame(egui::Frame::new().fill(v.panel_fill).inner_margin(egui::Margin::symmetric(12, 12))).show(ui, |ui| self.queue_list(ui, accent));
        }
        let area = match view {
            View::Video => egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::BLACK)).show(ui, |ui| self.video(ui, frame, accent)).response.rect,
            View::Audio => egui::CentralPanel::default().frame(egui::Frame::new().fill(v.panel_fill)).show(ui, |ui| self.audio(ui, frame, accent)).response.rect,
            View::Empty => egui::CentralPanel::default().frame(egui::Frame::new().fill(v.panel_fill)).show(ui, |ui| self.empty(ui)).response.rect,
        };
        if view != View::Video && placement == Placement::Hamburger {
            self.corner_menu(&ctx, area);
        }
        self.dropped(&ctx, ctx.content_rect());
        self.prefs_window(&ctx);
        self.info_window(&ctx);
        if self.on_top && live {
            self.on_top_window(&ctx);
        }
        // A toast floats over the playing controls when they're up, else along the bottom.
        let lift = if self.controls_reach > 0.0 { self.controls_reach + 8.0 } else { 24.0 };
        self.controls_reach = 0.0;
        self.lines.toast_at(&ctx, "cinema", Align2::CENTER_BOTTOM, Vec2::new(0.0, -lift));
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }

    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        if !self.live() {
            return;
        }
        self.remember_position();
        self.settings.volume = self.st.volume;
        self.settings.muted = self.st.muted;
        // Written here, not on a thread: the program is about to end.
        self.settings.save();
        self.screen.free(gl);
        self.player = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(speed_text(1.0), "1×");
        assert_eq!(speed_text(1.25), "1.25×");
        let t = Track { id: 2, kind: "sub".into(), lang: Some("eng".into()), ..Track::default() };
        assert_eq!(track_label(&t), "English");
        let t = Track { title: Some("Commentary".into()), ..t };
        assert_eq!(track_label(&t), "Commentary (English)");
        let t = Track { title: Some("English (SDH)".into()), ..t };
        assert_eq!(track_label(&t), "English (SDH)");
        assert_eq!(track_label(&Track { id: 3, ..Track::default() }), "Track 3");
        assert_eq!(language("tlh"), "tlh");
    }

    #[test]
    fn mpv_is_told_the_settings() {
        let s = Settings { volume: 42.0, repeat: Repeat::One, hardware: false, ..Settings::default() };
        let o = options(&s);
        let get = |k: &str| o.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone());
        assert_eq!(get("volume").as_deref(), Some("42"));
        assert_eq!(get("loop-file").as_deref(), Some("inf"));
        assert_eq!(get("hwdec").as_deref(), Some("no"));
        assert_eq!(get("config").as_deref(), Some("no"));
    }
}
