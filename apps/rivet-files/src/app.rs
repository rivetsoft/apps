//! The file manager window: state, navigation, actions and keyboard handling.
//! Drawing lives in the child modules (chrome, views, dialogs).

use eframe::egui::{self, Color32, Key, Pos2, Rect, Stroke, StrokeKind, Vec2};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use rivet_i18n::t;

use crate::fsops::{self, OpKind, Progress};
use crate::icons::{self, IconTheme};
use crate::launch::{self, DesktopApp};
use crate::mime::MimeDb;
use crate::model::{Entry, Location, Tab};
use crate::places::{self, Bookmark, Mount, UserDirs};
use crate::settings::{Settings, ThemeChoice, ViewMode};
use crate::palette::{self, Palette};
use crate::thumbs::{self, Thumbnailer};

mod chrome;
mod columns;
mod bulkrename;
mod dialogs;
mod filterview;
mod mediatools;
mod netview;
mod peek;
mod plugins;
mod quickview;
mod views;
mod zen;
mod commands;
mod pickview;
mod split;
#[cfg(test)]
mod key_tests;

#[derive(Clone)]
struct DragFiles(Vec<PathBuf>);

enum Action {
    Open(PathBuf),
    OpenInNewTab(PathBuf),
    Navigate(Location),
    OpenWithDialog(Vec<PathBuf>),
    Launch(usize, Vec<PathBuf>),
    Cut,
    Copy,
    Paste(Option<PathBuf>),
    Rename(PathBuf),
    Trash,
    Delete,
    Undo,
    Redo,
    /// The Delete key: ask, offering Move to Trash (default) or Delete Permanently.
    AskDelete,
    Restore,
    EmptyTrash,
    NewFolder,
    NewFile(Option<PathBuf>),
    Properties(Option<PathBuf>),
    Terminal(PathBuf),
    AddBookmark(PathBuf),
    RemoveBookmark(usize),
    RenameBookmark(usize),
    Transfer(Vec<PathBuf>, PathBuf, bool),
    SelectAll,
    CopyLocation,
    Unmount(Mount),
    /// A drive's device, shown in Rivet Disk Jockey.
    OpenInDiskJockey(String),
    CloseTab(usize),
    NewTab,
    /// Another Rivet Files window (its own copy of the program), in the current folder.
    NewWindow,
    Run(PathBuf),
    /// Open the Preview light box on this file.
    QuickView(PathBuf),
    /// Rename several items at once.
    BulkRename(Vec<PathBuf>),
    /// Convert pictures / videos / audio to another format (ffmpeg).
    Convert(Vec<PathBuf>),
    /// Resize pictures (ffmpeg).
    Resize(Vec<PathBuf>),
    /// Ask for a name and format, then make an archive of these items.
    Compress(Vec<PathBuf>),
    /// A plugin's action on these files: the plugin, the action.
    Plugin(String, String, Vec<PathBuf>),
    /// Unpack these archives next to themselves.
    ExtractHere(Vec<PathBuf>),
    /// Sort and filter the lists again, after the frame's item loops are done with them.
    Resort,
}

/// The pages of the Preferences window.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum PrefsTab {
    #[default]
    Appearance,
    Views,
    Behavior,
    Menu,
    Modules,
    System,
    Tools,
    Plugins,
    Keyboard,
    About,
}

impl PrefsTab {
    pub const ALL: [PrefsTab; 10] = [PrefsTab::Appearance, PrefsTab::Views, PrefsTab::Behavior, PrefsTab::Menu, PrefsTab::Modules, PrefsTab::System, PrefsTab::Tools, PrefsTab::Plugins, PrefsTab::Keyboard, PrefsTab::About];

    pub fn label(self) -> &'static str {
        match self {
            PrefsTab::Appearance => rivet_look::prefs::standard_page("Appearance"),
            PrefsTab::Views => t!("prefs-views"),
            PrefsTab::Behavior => t!("prefs-behavior"),
            PrefsTab::Menu => t!("prefs-menu"),
            PrefsTab::Modules => t!("prefs-modules"),
            PrefsTab::System => t!("prefs-system"),
            PrefsTab::Tools => rivet_look::prefs::standard_page("AI Tools"),
            PrefsTab::Plugins => t!("prefs-plugins"),
            PrefsTab::Keyboard => rivet_look::prefs::standard_page("Keyboard"),
            PrefsTab::About => rivet_look::prefs::standard_page("About"),
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            PrefsTab::Menu => t!("prefs-menu-title"),
            t => t.label(),
        }
    }

    /// What the page is for, under its title.
    pub fn about(self) -> &'static str {
        match self {
            PrefsTab::Appearance => t!("prefs-appearance-about"),
            PrefsTab::Views => t!("prefs-views-about"),
            PrefsTab::Behavior => t!("prefs-behavior-about"),
            PrefsTab::Menu => t!("prefs-menu-about"),
            PrefsTab::Modules => t!("prefs-modules-about"),
            PrefsTab::System => t!("prefs-system-about"),
            PrefsTab::Tools => t!("prefs-ai-tools-about"),
            PrefsTab::Plugins => t!("prefs-plugins-about"),
            PrefsTab::Keyboard => t!("prefs-keyboard-about"),
            PrefsTab::About => "",
        }
    }

    pub fn icons(self) -> &'static [&'static str] {
        match self {
            PrefsTab::Appearance => &["preferences-desktop-appearance-symbolic", "applications-graphics-symbolic", "color-select-symbolic"],
            PrefsTab::Views => &["view-grid-symbolic", "view-app-grid-symbolic", "view-list-symbolic"],
            PrefsTab::Behavior => &["input-mouse-symbolic", "preferences-desktop-peripherals-symbolic", "preferences-system-symbolic"],
            PrefsTab::Menu => &["open-menu-symbolic", "view-more-symbolic", "application-menu-symbolic"],
            PrefsTab::Modules => &["application-x-addon-symbolic", "extension-symbolic", "applications-other-symbolic"],
            PrefsTab::System => &["computer-symbolic", "preferences-system-symbolic", "drive-harddisk-symbolic"],
            PrefsTab::Tools => &["system-run-symbolic", "applications-system-symbolic"],
            PrefsTab::Plugins => rivet_ext::ui::ICONS,
            PrefsTab::Keyboard => &["preferences-desktop-keyboard-shortcuts-symbolic", "input-keyboard-symbolic"],
            PrefsTab::About => &["help-about-symbolic", "dialog-information-symbolic"],
        }
    }

    fn from_id(s: &str) -> Option<PrefsTab> {
        PrefsTab::ALL.into_iter().find(|t| t.label().eq_ignore_ascii_case(s) || format!("{t:?}").eq_ignore_ascii_case(s))
    }
}

enum Dialog {
    None,
    Rename { path: PathBuf, text: String, focus: bool },
    NewItem { folder: bool, text: String, focus: bool, template: Option<PathBuf> },
    ConfirmDelete(Box<DeleteAsk>),
    ConfirmEmptyTrash,
    /// Closing the window while files are still being copied or moved.
    ConfirmClose,
    OpenWith { paths: Vec<PathBuf>, mime: String, show_all: bool, filter: String, chosen: Option<usize>, remember: bool, focus: bool },
    RenameBookmark { idx: usize, text: String },
    Message(String, String),
    /// A crash report from last time (and whether it was copied).
    Crash(Box<rivet_look::crash::Notice>),
    Compress { paths: Vec<PathBuf>, name: String, format: crate::archive::Format, focus: bool },
    /// An archive that unpacks to more than the limit, and where it was going: extract it anyway?
    ExtractPastLimit { archive: PathBuf, into: PathBuf },
    BulkRename(Box<bulkrename::BulkState>),
    Convert(Box<mediatools::ConvertState>),
    Resize(Box<mediatools::ResizeState>),
}

/// What the delete confirmation shows.
struct DeleteAsk {
    paths: Vec<PathBuf>,
    /// Offer "Move to Trash" (not inside the Trash itself).
    allow_trash: bool,
    /// "Delete Permanently" comes first (Shift+Delete, or already in the Trash); Return still keeps.
    permanent_default: bool,
    folders: usize,
    files: usize,
    bytes: u64,
    /// Size counting stopped early (very big folders).
    partial: bool,
}

struct PropsState {
    path: PathBuf,
    entry: Option<Entry>,
    name: String,
    mode: u32,
    size: Option<(u64, u64, bool)>,
    owner: String,
    group: String,
    tab: u8,
    /// Whether it was in front of the other in-app windows when last drawn.
    front: bool,
}

pub struct RivetApp {
    s: Settings,
    dirty_settings: bool,
    /// The settings as this window loaded or last saved them, so a save writes only what this
    /// window changed and leaves other windows' changes alone.
    saved_settings: Settings,
    icons: IconTheme,
    system_icon_theme: String,
    installed_themes: Vec<String>,
    /// Shared with the threads that read folders for the column view.
    mime: Arc<MimeDb>,
    thumbs: Thumbnailer,
    apps: Vec<DesktopApp>,
    /// The installed apps, while they're still being read at startup (see `apps_ready`).
    apps_rx: Option<std::sync::mpsc::Receiver<Vec<DesktopApp>>>,
    /// A drive being unmounted, off the window's thread: UDisks may ask for a password first.
    unmounting: Option<(Mount, std::sync::mpsc::Receiver<Unmounted>)>,
    tabs: Vec<Tab>,
    active: usize,
    /// The tabs' folders and which is in front, as last kept for the desktop to put back after
    /// a login (`keep_session`), as a number that changes when they do.
    session_kept: u64,
    clipboard: Option<(Vec<PathBuf>, bool)>,
    /// The text that went with our last file copy (to tell, on X11, whether a paste is ours).
    clipboard_text: String,
    /// The Wayland clipboard / drag worker has been started.
    wl_started: bool,
    /// Where files read from another app's copy go.
    paste_target: Option<PathBuf>,
    /// A drag of files handed to the desktop (the files), and a button release to feed egui
    /// once it ends (the desktop took the pointer, so the window never saw it).
    drag_out: Option<Vec<PathBuf>>,
    inject_release: bool,
    last_pointer: Option<Pos2>,
    /// The Network page (servers, shares, connecting).
    net: netview::NetState,
    /// The Peek panel's preview and video player.
    peek: peek::PeekState,
    /// What the item menu shows for the selection it was worked out for (see `selection_key`).
    menu_sel: Option<((u64, u64), Arc<views::MenuSel>)>,
    /// Each .desktop file's Icon= line, and the modification time it was read at.
    desktop_icons: std::collections::HashMap<PathBuf, (Option<std::time::SystemTime>, Option<String>)>,
    /// The Preview light box, when open.
    quick: Option<quickview::QuickView>,
    /// Zen mode's slide-in panels.
    zen: zen::ZenState,
    /// Quick Open (Ctrl+P), while open.
    spotlight: Option<zen::Spotlight>,
    /// Quick Actions (Ctrl+Shift+P), while open.
    actions: Option<commands::QuickActions>,
    /// Vim keys: the first key of a two-key command (gg, yy, dd).
    vim_pending: Option<char>,
    /// The "Vim keys are on: press / to search" hint was shown this session.
    vim_hint_shown: bool,
    /// Vim keys: a count typed before a motion (5j, 10G); 0 when none.
    vim_count: usize,
    /// Vim keys: how far the next movement goes (set from the count).
    vim_mult: usize,
    /// Vim keys: "go to item N" (a count before G).
    vim_goto: Option<usize>,
    /// Vim keys: visual mode (V) — movement extends the selection.
    vim_visual: bool,
    /// What's typed in the keyboard map's search field.
    /// File picker: the name being saved as, focus it once, files waiting on "Replace?", done.
    pick_name: String,
    pick_focus: bool,
    pick_confirm: Option<Vec<PathBuf>>,
    picked: bool,
    /// Folders visited this session, newest first (Quick Open ranks them first).
    recent_dirs: Vec<PathBuf>,
    net_scan_rx: Option<std::sync::mpsc::Receiver<netview::NetResult>>,
    connect_ask: Option<netview::ConnectAsk>,
    /// Undo / redo for file actions.
    history: crate::undo::History,
    ops: Vec<Arc<Progress>>,
    /// Archives that unpack to more than the limit, and where each was going, to ask about.
    over_limit: Vec<(PathBuf, PathBuf)>,
    /// Close was confirmed while operations were running: let it through.
    allow_close: bool,
    dialog: Dialog,
    prefs_open: bool,
    prefs_win: windows::WinState,
    /// The page shown in Preferences.
    prefs_tab: PrefsTab,
    /// Folder listing behind the location bar's suggestions (folder, its sub-folders).
    path_suggest: Option<(PathBuf, Vec<String>)>,
    /// Open Properties windows (several at once are fine).
    props: Vec<(windows::WinState, PropsState)>,
    next_win_id: u64,
    /// Where in-app windows are this frame, and whether one has the keyboard.
    window_rects: Vec<Rect>,
    window_focus: bool,
    /// Preferences has the keyboard (opened by keyboard, or last clicked).
    prefs_focus: bool,
    /// What was typed into the font list's search field.
    font_filter: String,
    /// Which filter the Filters sidebar is editing.
    filter_scope: Option<crate::filters::Scope>,
    /// The Filters panel (drops down over the files), and where things were last frame.
    filters_open: bool,
    filters_toggled: bool,
    filters_rect: Option<Rect>,
    files_rect: Option<Rect>,
    /// Split view: the other pane's folder (the active pane is the current tab), which side
    /// the active pane is on, where the panes were drawn, and which pane is being drawn now
    /// (it keeps widget ids apart when both show the same folder).
    split: Option<Tab>,
    split_right: bool,
    pane_rects: [Option<Rect>; 2],
    pane_salt: u8,
    /// Column view: the other folders' listings (parents and the chosen folder), by path.
    column_cache: std::collections::HashMap<PathBuf, Tab>,
    /// Column view: folders being read on a thread, each sending back its listing.
    column_jobs: std::collections::HashMap<PathBuf, std::sync::mpsc::Receiver<Tab>>,
    /// The status bar's words for the selection, and the selection they were for.
    status_cache: std::cell::RefCell<Option<((u64, u64), String)>>,
    /// A text field or drop-down list in Preferences was active last frame (Esc then only
    /// leaves it, instead of closing Preferences).
    prefs_busy_last: bool,
    /// The file list's keyboard stop, and whether focus is being moved with the keyboard
    /// (then a focus ring shows where it is).
    file_list_focus: Option<egui::Id>,
    prefs_rect: Option<Rect>,
    path_editing: bool,
    path_text: String,
    path_focus: bool,
    /// Focus the location field with the caret at the end (no selection).
    path_caret_end: bool,
    search_open: bool,
    search_focus: bool,
    user_dirs: UserDirs,
    bookmarks: Vec<Bookmark>,
    mounts: Vec<Mount>,
    trash_empty: bool,
    places_checked: Instant,
    /// Messages: in the status bar, or floating over the window without one.
    lines: rivet_look::status::Lines,
    pending: Vec<Action>,
    /// Plugins: their right-click actions (docs/extensions.md).
    plugins: plugins::Plugins,
    screenshot: Option<PathBuf>,
    frames: u32,
    /// Time spent building each frame (for RIVET_FRAME_STATS).
    frame_times: Vec<f64>,
    first_frame_ms: Option<f64>,
    stats_printed: bool,
    shot_requested: bool,
    shot_done: Arc<AtomicBool>,
    last_title: String,
    applied_visuals: Option<String>,
    palette: Option<Palette>,
    color_watch: palette::Watcher,
    /// Background change detection; the window never polls on its own.
    watch: crate::watch::Watch,
    sidebar_fill: Option<Color32>,
    /// Bumped whenever a movable window opens so it starts centred again.
    popup_serial: u64,
    /// Rivet's own icon, for the About window.
    app_icon: Option<egui::TextureHandle>,
    /// The sample folder used for screenshots (removed on exit).
    demo_dir: Option<PathBuf>,
    /// The font choice currently loaded (to avoid reloading every frame) and its resolved name.
    applied_font: Option<String>,
    font_name: String,
    /// The monospace family in use, and the Nerd Font found for terminal mode's icons.
    mono_name: String,
    /// The monospace font, once found and read: (the choice it's for, (family, file, bytes)).
    mono_loaded: Option<(String, MonoFont)>,
    /// Finding it in the background (outside terminal mode it isn't needed for the first frame).
    mono_rx: Option<std::sync::mpsc::Receiver<(String, MonoFont)>>,
    nerd_font: Option<Arc<crate::nerd::NerdFont>>,
    font_families: Vec<String>,
    mono_families: Vec<String>,
    mono_filter: String,
    /// Font lists fetched (once per Preferences opening).
    fonts_listed: bool,
    toolbar_drawing: bool,
    /// The menus on a panel (Rivet Shell's app menu), when one shows them.
    appmenu: rivet_menu::AppMenu,
    /// Draw tool buttons without a background (toolbar, status bar).
    flat_buttons: bool,
    last_decorations: bool,
    collapsed: std::collections::HashSet<String>,
    tree_expanded: std::collections::HashSet<PathBuf>,
    tree_children: std::collections::HashMap<PathBuf, Vec<PathBuf>>,
}

// The look shared with the other Rivet apps: corner radii (square in terminal mode) and the
// status colours.
pub(crate) use rivet_look::theme::{paint_tex, r_lg, r_md, r_sm, r_xs, selected_tile, set_square, status};
// In-app windows (Preferences, Properties, …), shared with the other Rivet apps.
use rivet_look::windows;

use rivet_look::theme::ACCENTS;

fn accent_color(s: &Settings) -> Color32 {
    let a = s.live_accent.unwrap_or(s.accent);
    Color32::from_rgb(a[0], a[1], a[2])
}

fn fmt_time(t: Option<std::time::SystemTime>) -> String {
    match t {
        Some(t) => {
            let dt: chrono::DateTime<chrono::Local> = t.into();
            let now = chrono::Local::now();
            if dt.date_naive() == now.date_naive() {
                rivet_i18n::fmt::time(&dt)
            } else if (now - dt).num_days() < 7 && dt <= now {
                rivet_i18n::fmt::weekday_time(&dt)
            } else {
                rivet_i18n::fmt::date(&dt)
            }
        }
        None => "—".into(),
    }
}

// The reentrant lookups, with a buffer of our own: Peek looks these up on a thread while the
// window may do the same, and getpwuid and getgrgid share one static result.
fn user_name(uid: u32) -> String {
    let mut buf = vec![0 as libc::c_char; 1024];
    loop {
        // SAFETY: an all-zero passwd is a valid value for the call to fill in.
        let mut pw: libc::passwd = unsafe { std::mem::zeroed() };
        let mut out: *mut libc::passwd = std::ptr::null_mut();
        // SAFETY: `pw` and `buf` outlive the call, and the name is copied out before they go.
        let r = unsafe { libc::getpwuid_r(uid, &mut pw, buf.as_mut_ptr(), buf.len(), &mut out) };
        if r == libc::ERANGE && buf.len() < 1 << 20 {
            buf.resize(buf.len() * 4, 0);
            continue;
        }
        if r != 0 || out.is_null() || pw.pw_name.is_null() {
            return uid.to_string();
        }
        return unsafe { std::ffi::CStr::from_ptr(pw.pw_name) }.to_string_lossy().into_owned();
    }
}

fn group_name(gid: u32) -> String {
    let mut buf = vec![0 as libc::c_char; 1024];
    loop {
        // SAFETY: an all-zero group is a valid value for the call to fill in.
        let mut gr: libc::group = unsafe { std::mem::zeroed() };
        let mut out: *mut libc::group = std::ptr::null_mut();
        // SAFETY: `gr` and `buf` outlive the call, and the name is copied out before they go.
        let r = unsafe { libc::getgrgid_r(gid, &mut gr, buf.as_mut_ptr(), buf.len(), &mut out) };
        if r == libc::ERANGE && buf.len() < 1 << 20 {
            buf.resize(buf.len() * 4, 0);
            continue;
        }
        if r != 0 || out.is_null() || gr.gr_name.is_null() {
            return gid.to_string();
        }
        return unsafe { std::ffi::CStr::from_ptr(gr.gr_name) }.to_string_lossy().into_owned();
    }
}

fn step_in(steps: &[f32], cur: f32, dir: i32) -> f32 {
    let idx = steps.iter().position(|&s| s >= cur - 0.5).unwrap_or(steps.len() - 1) as i32;
    steps[(idx + dir).clamp(0, steps.len() as i32 - 1) as usize]
}


/// The shared "selected" look (selected files, active view and sidebar-mode buttons):
/// the surface tinted with the accent plus a thin accent outline. `bg` is the surface underneath.
/// A small right arrow (drawn, so it looks the same in every font), sized like a label.
pub(crate) fn arrow_label(ui: &mut egui::Ui, color: Color32) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(18.0, 14.0), egui::Sense::hover());
    let c = r.center();
    let st = Stroke::new(1.4, color);
    ui.painter().line_segment([c + Vec2::new(-6.0, 0.0), c + Vec2::new(5.5, 0.0)], st);
    ui.painter().line_segment([c + Vec2::new(1.5, -4.0), c + Vec2::new(5.5, 0.0)], st);
    ui.painter().line_segment([c + Vec2::new(1.5, 4.0), c + Vec2::new(5.5, 0.0)], st);
}

/// A monospace font found on the system: (family, file, its face).
type MonoFont = Option<(String, crate::fonts::FontFile, Arc<egui::FontData>)>;

fn load_mono(choice: &str) -> MonoFont {
    let (name, font) = crate::fonts::resolve_mono(choice)?;
    let face = crate::fonts::data(&font)?;
    Some((name, font, face))
}

/// The pixel size icons are rendered at: the next of a few fixed steps, so dragging the zoom
/// slider doesn't leave a copy of every icon at every size in memory (they're drawn scaled).
fn icon_px(px: f32) -> u32 {
    const STEPS: [u32; 16] = [16, 20, 24, 32, 40, 48, 64, 80, 96, 128, 160, 192, 256, 320, 384, 512];
    let want = px.round().max(8.0) as u32;
    STEPS.iter().copied().find(|&s| s >= want).unwrap_or(want)
}

/// Terminal mode's box line.
pub(crate) fn tui_line(v: &egui::Visuals) -> Stroke {
    Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color)
}

/// Terminal mode: a box's title written into its top border, like " Places ".
pub(crate) fn tui_title(ui: &egui::Ui, rect: Rect, title: &str) {
    let v = ui.visuals();
    let font = egui::FontId::monospace(12.0 * crate::fonts::scale());
    let mut job = egui::text::LayoutJob::simple_singleline(format!(" {title} "), font, v.strong_text_color());
    job.wrap = egui::text::TextWrapping::truncate_at_width((rect.width() - 24.0).max(20.0));
    let g = ui.painter().layout_job(job);
    let pos = Pos2::new(rect.left() + 10.0, rect.top() - g.size().y / 2.0);
    let painter = ui.ctx().layer_painter(ui.layer_id());
    painter.rect_filled(Rect::from_min_size(pos, g.size()), 0.0, v.extreme_bg_color);
    painter.galley(pos, g, v.strong_text_color());
}

/// Terminal mode: finish a panel drawn as a box — fill the gap round it (panels leave
/// their outer margin unpainted) and write its title into the top line.
pub(crate) fn tui_panel(ui: &egui::Ui, panel: Rect, m: egui::Margin, title: &str) {
    let b = Rect::from_min_max(panel.min + Vec2::new(m.left as f32, m.top as f32), panel.max - Vec2::new(m.right as f32, m.bottom as f32));
    let painter = ui.ctx().layer_painter(ui.layer_id());
    let bg = ui.visuals().extreme_bg_color;
    for r in [
        Rect::from_min_max(panel.min, Pos2::new(panel.right(), b.top())),
        Rect::from_min_max(Pos2::new(panel.left(), b.bottom()), panel.max),
        Rect::from_min_max(Pos2::new(panel.left(), b.top()), Pos2::new(b.left(), b.bottom())),
        Rect::from_min_max(Pos2::new(b.right(), b.top()), Pos2::new(panel.right(), b.bottom())),
    ] {
        painter.rect_filled(r, egui::CornerRadius::ZERO, bg);
    }
    tui_title(ui, b, title);
}

impl RivetApp {
    pub fn new(cc: &eframe::CreationContext<'_>, settings: Settings, start: Option<PathBuf>, screenshot: Option<PathBuf>, demo: Option<PathBuf>) -> Self {
        // In screenshot mode nothing personal is shown: no bookmarks, no drive names.
        let private = screenshot.is_some();
        let asked = start.is_some();
        let ctx = cc.egui_ctx.clone();
        let system_icon_theme = icons::detect_system_theme();
        let mime = Arc::new(MimeDb::load());
        let start_loc = match start {
            Some(p) if p.to_string_lossy().starts_with("network:") => Location::Network,
            // `rivet-files trash:///`, as other file managers take it (Rivet Shell's dock opens it so).
            Some(p) if p.to_string_lossy().starts_with("trash:") || p == places::trash_dir().join("files") => Location::Trash,
            Some(p) if p.is_dir() => Location::Dir(std::fs::canonicalize(&p).unwrap_or(p)),
            Some(p) if p.is_file() => Location::Dir(p.parent().map(|x| x.to_path_buf()).unwrap_or_else(places::home)),
            _ => Location::Dir(places::home()),
        };
        let mut tab = Tab::new(start_loc);
        tab.reload(&mime, &settings);
        let last_decorations = settings.decorations;
        let (pal, watched) = palette::load();
        let mut app = RivetApp {
            icons: IconTheme::for_set(&settings.icon_theme),
            system_icon_theme,
            installed_themes: Vec::new(),
            thumbs: Thumbnailer::new(ctx.clone()),
            apps: Vec::new(),
            unmounting: None,
            apps_rx: Some({
                let (tx, rx) = std::sync::mpsc::channel();
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    if tx.send(launch::all_apps()).is_ok() {
                        ctx.request_repaint();
                    }
                });
                rx
            }),
            tabs: vec![tab],
            active: 0,
            session_kept: 0,
            clipboard: None,
            clipboard_text: String::new(),
            wl_started: false,
            paste_target: None,
            drag_out: None,
            inject_release: false,
            last_pointer: None,
            net: Default::default(),
            peek: Default::default(),
            menu_sel: None,
            desktop_icons: Default::default(),
            quick: None,
            zen: Default::default(),
            spotlight: None,
            actions: None,
            vim_pending: None,
            vim_hint_shown: false,
            vim_count: 0,
            vim_mult: 1,
            vim_goto: None,
            vim_visual: false,
            pick_name: crate::picker::request().map(|r| r.name.clone()).unwrap_or_default(),
            pick_focus: crate::picker::request().is_some_and(|r| r.mode == crate::picker::Mode::Save),
            pick_confirm: None,
            picked: false,
            recent_dirs: Vec::new(),
            net_scan_rx: None,
            connect_ask: None,
            history: Default::default(),
            ops: Vec::new(),
            over_limit: Vec::new(),
            allow_close: false,
            dialog: Dialog::None,
            prefs_open: false,
            prefs_win: windows::WinState::new(1, Vec2::new(800.0, 640.0)),
            prefs_tab: PrefsTab::default(),
            path_suggest: None,
            props: Vec::new(),
            next_win_id: 10,
            window_rects: Vec::new(),
            window_focus: false,
            prefs_focus: false,
            font_filter: String::new(),
            filter_scope: None,
            filters_open: false,
            filters_toggled: false,
            filters_rect: None,
            files_rect: None,
            split: None,
            split_right: false,
            pane_rects: [None, None],
            pane_salt: 0,
            column_cache: Default::default(),
            column_jobs: Default::default(),
            status_cache: Default::default(),
            prefs_busy_last: false,
            file_list_focus: None,
            prefs_rect: None,
            path_editing: false,
            path_text: String::new(),
            path_focus: false,
            path_caret_end: false,
            search_open: false,
            search_focus: false,
            user_dirs: places::user_dirs(),
            bookmarks: if private { Vec::new() } else { places::load_bookmarks() },
            mounts: if private { Vec::new() } else { places::mounts() },
            demo_dir: demo,
            trash_empty: places::trash_is_empty(),
            places_checked: Instant::now(),
            lines: rivet_look::status::Lines::new(),
            pending: Vec::new(),
            plugins: plugins::Plugins::new(screenshot.is_some()),
            screenshot,
            frames: 0,
            frame_times: Vec::new(),
            first_frame_ms: None,
            stats_printed: false,
            shot_requested: false,
            shot_done: Arc::new(AtomicBool::new(false)),
            last_title: String::new(),
            applied_visuals: None,
            palette: pal,
            color_watch: palette::Watcher::new(watched),
            watch: crate::watch::Watch::spawn(ctx.clone()),
            sidebar_fill: None,
            popup_serial: 0,
            app_icon: None,
            applied_font: None,
            font_name: String::new(),
            mono_name: String::new(),
            mono_loaded: None,
            mono_rx: None,
            nerd_font: None,
            font_families: Vec::new(),
            mono_families: Vec::new(),
            mono_filter: String::new(),
            fonts_listed: false,
            toolbar_drawing: false,
            // Screenshots: RIVET_APPMENU=1 draws the window as it is with its menus on the panel.
            appmenu: if private {
                if std::env::var("RIVET_APPMENU").as_deref() == Ok("1") { rivet_menu::AppMenu::shown_for_check() } else { rivet_menu::AppMenu::inert() }
            } else if crate::picker::active() {
                rivet_menu::AppMenu::inert()
            } else {
                rivet_menu::AppMenu::start()
            },
            flat_buttons: false,
            last_decorations,
            collapsed: Default::default(),
            tree_expanded: [places::home()].into_iter().collect(),
            tree_children: Default::default(),
            mime,
            saved_settings: settings.clone(),
            s: settings,
            dirty_settings: false,
        };
        app.apply_visuals(&ctx);
        // The desktop is putting the last session back, and no folder was asked for: the
        // folders that were open then, each in its tab.
        if !asked && app.screenshot.is_none() && !crate::picker::active() && !crate::measuring() {
            app.restore_session();
        }
        // Convert & Resize needs ffmpeg: find out in the background (starting ffmpeg takes about
        // a fifth of a second, which the window shouldn't wait for). Its menu items only show
        // once ffmpeg is known to be there.
        crate::media::check_in_background();
        // Test hooks for checks: open a window straight away.
        if std::env::var_os("RIVET_OPEN_PREFS").is_some() {
            app.prefs_open = true;
            app.popup_serial += 1;
        }
        // RIVET_PREFS_TAB=views|behavior|menu|system|about opens Preferences on that page.
        if let Some(t) = std::env::var("RIVET_PREFS_TAB").ok().and_then(|t| PrefsTab::from_id(&t)) {
            app.prefs_tab = t;
            app.open_prefs();
        }
        if let Some(p) = std::env::var_os("RIVET_EXTRA_TAB") {
            app.new_tab(Location::Dir(PathBuf::from(p)));
        }
        // RIVET_SELECT=0,3,7 selects those items; RIVET_SELECT=all selects every one.
        if let Ok(list) = std::env::var("RIVET_SELECT") {
            let t = &mut app.tabs[app.active];
            if list.trim() == "all" {
                t.selected = t.visible.iter().map(|&i| t.entries[i].path.clone()).collect();
            }
            for n in list.split(',').filter_map(|v| v.trim().parse::<usize>().ok()) {
                if let Some(&i) = t.visible.get(n) {
                    let p = t.entries[i].path.clone();
                    t.selected.insert(p);
                }
            }
        }
        // Rivet crashed last time: show the report once. (Checks show it only when asked.)
        if app.screenshot.is_none()
            && !crate::picker::active()
            && let Some(n) = rivet_look::crash::Notice::unseen(crate::crash::APP) {
                app.dialog = Dialog::Crash(Box::new(n));
            }
        // Test hook for checks: RIVET_SPLIT=1 (or a folder for the other pane) opens split view.
        if let Ok(v) = std::env::var("RIVET_SPLIT") {
            app.toggle_split();
            if v != "1"
                && let Some(t) = app.split.as_mut()
            {
                t.loc = Location::Dir(PathBuf::from(v));
                t.reload(&app.mime, &app.s);
            }
        }
        match std::env::var("RIVET_DIALOG").as_deref() {
            Ok("crash") => {
                if let Some(n) = rivet_look::crash::Notice::latest(crate::crash::APP) {
                    app.dialog = Dialog::Crash(Box::new(n));
                }
            }
            Ok("about") => app.open_about(),
            Ok("shortcuts") => app.open_keyboard(),
            Ok("connect") => app.open_connect_dialog(),
            Ok("undo") => app.lines.post(rivet_look::status::Line::undo("Moved 3 items to the Trash.")),
            Ok("compress") => {
                let sel = app.tab().selected_paths();
                app.pending.push(Action::Compress(sel));
            }
            Ok("openwith") => {
                let sel = app.tab().selected_paths();
                app.pending.push(Action::OpenWithDialog(sel));
            }
            Ok("preview") => {
                if let Some(p) = app.tab().selected_paths().first().cloned() {
                    app.pending.push(Action::QuickView(p));
                }
            }
            Ok("convert") => {
                let sel = app.tab().selected_paths();
                app.pending.push(Action::Convert(sel));
            }
            Ok("resize") => {
                let sel = app.tab().selected_paths();
                app.pending.push(Action::Resize(sel));
            }
            Ok("bulkrename") => {
                let sel = app.tab().selected_paths();
                app.pending.push(Action::BulkRename(sel));
            }
            Ok("emptytrash") => app.dialog = Dialog::ConfirmEmptyTrash,
            Ok("extractpastlimit") => app.dialog = Dialog::ExtractPastLimit { archive: PathBuf::from("/home/sam/Downloads/Trip.zip"), into: PathBuf::from("/home/sam/Downloads") },
            Ok("progress") | Ok("close") => {
                let op = fsops::Progress::blank(OpKind::Copy, 7, 0);
                op.done_items.store(3, Ordering::Relaxed);
                *op.current.lock().unwrap_or_else(|e| e.into_inner()) = "holiday.mp4".into();
                app.ops.push(Arc::new(op));
                if std::env::var("RIVET_DIALOG").as_deref() == Ok("close") {
                    app.dialog = Dialog::ConfirmClose;
                }
            }
            Ok("newfolder") => app.pending.push(Action::NewFolder),
            Ok("newfile") => app.pending.push(Action::NewFile(None)),
            Ok("rename") => {
                if let Some(p) = app.tab().selected_paths().first().cloned() {
                    app.pending.push(Action::Rename(p));
                }
            }
            Ok("delete") | Ok("delete-permanently") => {
                let sel = app.tab().selected_paths();
                let perm = std::env::var("RIVET_DIALOG").as_deref() == Ok("delete-permanently");
                app.ask_delete(sel, perm);
            }
            _ => {}
        }
        if std::env::var_os("RIVET_SEARCH").is_some() {
            app.search_open = true;
            app.search_focus = true;
        }
        // RIVET_FILTERS=FILE loads filters from that file (for checks; the real ones live in
        // ~/.config/rivet-files/filters). Folder names may use $START for the start folder.
        if let Ok(f) = std::env::var("RIVET_FILTERS")
            && let Ok(text) = std::fs::read_to_string(f) {
                let start = app.tab().loc.dir().map(|d| d.display().to_string()).unwrap_or_default();
                app.s.filters = crate::filters::FilterSet::parse(&text.replace("$START", &start));
                app.resort_all();
            }
        // RIVET_FILTERS_OPEN opens the Filters panel (for checks).
        if std::env::var_os("RIVET_FILTERS_OPEN").is_some() {
            app.filters_open = true;
        }
        if let Ok(v) = std::env::var("RIVET_EDIT_PATH") {
            app.start_path_editing();
            // RIVET_EDIT_PATH=/some/pa types that text (for checking suggestions).
            if v.starts_with('/') || v.starts_with('~') {
                app.path_text = v;
                app.path_focus = false;
                app.path_caret_end = true;
            }
        }
        if let Ok(list) = std::env::var("RIVET_OPEN_PROPERTIES") {
            for p in list.split(':').filter(|p| !p.is_empty()) {
                app.open_properties(PathBuf::from(p));
            }
        }
        if std::env::var_os("RIVET_PREFS_MAX").is_some() {
            app.prefs_win.maximized = true;
        }
        // RIVET_PROPS_TAB=1 shows the Permissions side of opened Properties windows.
        if std::env::var("RIVET_PROPS_TAB").as_deref() == Ok("1") {
            for (_, st) in app.props.iter_mut() {
                st.tab = 1;
            }
        }
        if std::env::var_os("RIVET_PROPS_ROLLED").is_some() {
            for (w, _) in &mut app.props {
                w.shaded = true;
            }
        }
        app
    }

    fn tab(&self) -> &Tab {
        &self.tabs[self.active]
    }
    fn tab_mut(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }

    /// Re-read the desktop colours (and icon theme) after a theme tool changed them.
    fn reload_desktop_theme(&mut self) {
        let (pal, watched) = palette::load();
        self.palette = pal;
        self.color_watch.set_files(watched);
        let detected = icons::detect_system_theme();
        if detected != self.system_icon_theme {
            self.system_icon_theme = detected;
            if !matches!(self.s.icon_theme, icons::IconSet::Theme(_)) {
                self.icons = IconTheme::for_set(&self.s.icon_theme);
            }
        }
    }

    /// Load the chosen UI font (or the desktop's) and set the text scale.
    fn apply_font(&mut self, ctx: &egui::Context) {
        let size = if self.s.ui_font_size > 0.0 {
            self.s.ui_font_size
        } else {
            crate::fonts::desktop_font_cached().map(|(_, pt)| crate::fonts::points_to_ui(pt)).unwrap_or(crate::fonts::BASE_SIZE)
        };
        crate::fonts::set_scale(size * rivet_look::a11y::text_scale() / crate::fonts::BASE_SIZE);
        // The monospace font arrived from the background: build the fonts again with it.
        if let Some(got) = self.mono_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.mono_rx = None;
            self.mono_loaded = Some(got);
            self.applied_font = None;
        }
        let retro = rivet_look::style::retro(ctx);
        let key = format!("{}|{}|{}|{retro}", self.s.ui_font, self.s.mono_font, self.s.terminal);
        if self.applied_font.as_deref() == Some(key.as_str()) {
            return;
        }
        self.applied_font = Some(key);
        let mut ui_face = None;
        if let Some((name, font)) = crate::fonts::resolve(&self.s.ui_font)
            && let Some(data) = crate::fonts::data(&font) {
                ui_face = Some(data);
                self.font_name = name;
            }
        // The monospace font: text previews, and every label in terminal mode. Only terminal mode
        // needs it for the very first frame; otherwise it's found in the background, so looking
        // it up doesn't hold up the window opening.
        let choice = self.s.mono_font.clone();
        let mono: MonoFont = match self.mono_loaded.as_ref().filter(|(c, _)| *c == choice) {
            Some((_, m)) => m.clone(),
            None if self.s.terminal => {
                let m = load_mono(&choice);
                self.mono_loaded = Some((choice, m.clone()));
                m
            }
            None => {
                if self.mono_rx.is_none() {
                    let (tx, rx) = std::sync::mpsc::channel();
                    let c = ctx.clone();
                    std::thread::spawn(move || {
                        let m = load_mono(&choice);
                        let _ = tx.send((choice, m));
                        c.request_repaint();
                    });
                    self.mono_rx = Some(rx);
                }
                None
            }
        };
        let mono_file = mono.as_ref().map(|(_, f, _)| f.clone());
        let mut mono_face = None;
        if let Some((name, _, face)) = &mono {
            mono_face = Some(face.clone());
            self.mono_name = name.clone();
        }
        // Nerd Font glyphs for terminal mode's icons: from the monospace font if it has them.
        if self.s.terminal && self.nerd_font.as_ref().is_none_or(|f| mono_file.as_ref().is_some_and(|m| m.path != f.path || m.index & 0xffff != f.index)) {
            self.nerd_font = crate::nerd::find(mono_file.as_ref()).map(Arc::new);
        }
        let bold = if retro && !self.s.terminal { crate::fonts::weight_face(ui_face.is_some().then_some(self.font_name.as_str()), ui_face.as_deref(), crate::fonts::Weight::Bold) } else { None };
        crate::fonts::set_loaded(ctx, ui_face, mono_face, bold, self.s.terminal);
    }

    /// The theme's three colors: primary (accent), secondary and tertiary.
    fn theme_trio(&self) -> (Color32, Color32, Color32) {
        let primary = accent_color(&self.s);
        let pal = palette::shown(self.palette.as_ref(), self.s.follow_desktop_colors);
        (
            primary,
            pal.and_then(|p| p.secondary).unwrap_or_else(|| crate::builtin_icons::derive_secondary(primary)),
            pal.and_then(|p| p.tertiary).unwrap_or_else(|| crate::builtin_icons::derive_tertiary(primary)),
        )
    }

    /// The palette colour picked for Rivet's own icons (primary / secondary / tertiary).
    fn icon_base_color(&self) -> Color32 {
        use crate::settings::IconColor;
        let primary = accent_color(&self.s);
        let pal = palette::shown(self.palette.as_ref(), self.s.follow_desktop_colors);
        match self.s.icon_color {
            IconColor::Primary => primary,
            IconColor::Secondary => pal.and_then(|p| p.secondary).unwrap_or_else(|| crate::builtin_icons::derive_secondary(primary)),
            IconColor::Tertiary => pal.and_then(|p| p.tertiary).unwrap_or_else(|| crate::builtin_icons::derive_tertiary(primary)),
        }
    }

    /// Keep Rivet's own icon set (if chosen, and standing in for icons the theme lacks)
    /// coloured like the rest of the window.
    fn sync_builtin_icons(&mut self, ctx: &egui::Context) {
        // Terminal mode: Nerd Font glyphs in file-kind colours.
        let nerd = match (&self.nerd_font, self.s.terminal) {
            (Some(f), true) => {
                let st = ctx.style_of(ctx.theme());
                let v = &st.visuals;
                Some((f.clone(), crate::nerd::NerdColors::from_theme(accent_color(&self.s), v.text_color(), v.dark_mode)))
            }
            _ => None,
        };
        self.icons.set_nerd(nerd);
        let st = ctx.style_of(ctx.theme());
        let v = &st.visuals;
        let colors = crate::builtin_icons::BuiltinColors { accent: self.icon_base_color(), bg: v.extreme_bg_color, fg: v.text_color(), dark: v.dark_mode };
        self.icons.use_set(&self.s.icon_theme, colors);
    }

    fn apply_visuals(&mut self, ctx: &egui::Context) {
        rivet_look::a11y::setup(ctx, self.screenshot.is_none());
        let pal = palette::shown(self.palette.as_ref(), self.s.follow_desktop_colors).cloned();
        let style = rivet_look::style::current(self.s.style);
        let key = format!("{:?}{:?}{:?}{}{}{style:?}{:?}{}{}{}{}", self.s.theme, self.s.accent, pal, crate::fonts::scale(), self.s.terminal, rivet_look::style::strength(), rivet_look::a11y::generation(), rivet_look::a11y::high_contrast(), rivet_look::a11y::reduced_motion(), rivet_look::glass::key());
        if self.applied_visuals.as_ref() == Some(&key) {
            return;
        }
        self.applied_visuals = Some(key);
        self.s.live_accent = pal.as_ref().and_then(|p| p.accent).map(|c| [c.r(), c.g(), c.b()]);
        self.sidebar_fill = pal.as_ref().and_then(|p| p.sidebar_bg);
        let accent = accent_color(&self.s);
        let mode = match self.s.theme {
            ThemeChoice::System => rivet_look::theme::Mode::System,
            ThemeChoice::Light => rivet_look::theme::Mode::Light,
            ThemeChoice::Dark => rivet_look::theme::Mode::Dark,
        };
        rivet_look::theme::apply(ctx, &rivet_look::theme::Look { mode, accent, palette: pal.as_ref(), terminal: self.s.terminal, style });
    }

    // ---------------------------------------------------------------- icons

    fn icon(&mut self, ctx: &egui::Context, names: &[&str], px: f32) -> Option<egui::TextureHandle> {
        let ppp = ctx.pixels_per_point();
        self.icons.texture(ctx, names, icon_px(px * ppp))
    }

    fn entry_texture(&mut self, ctx: &egui::Context, e: &Entry, px: f32) -> Option<egui::TextureHandle> {
        // Terminal mode shows glyphs in the file list; pictures are seen in Peek and Preview.
        if self.s.show_thumbnails && !self.s.terminal && px >= 32.0 && !e.is_dir && thumbs::thumbnailable(&e.mime)
            && let Some(t) = self.thumbs.get(&e.path, e.size, &e.mime, e.modified, (px * ctx.pixels_per_point()).ceil() as u32) {
                return Some(t);
            }
        self.entry_icon(ctx, e, px, false)
    }

    /// The entry's icon as a single-colour silhouette (tint it), for highlighted rows.
    fn entry_mask(&mut self, ctx: &egui::Context, e: &Entry, px: f32) -> Option<egui::TextureHandle> {
        self.entry_icon(ctx, e, px, true)
    }

    /// On light backgrounds: a soft shadow and a faint edge under a file's icon (or
    /// thumbnail), so white "paper" icons and pale pictures don't melt into the background.
    /// Call before painting the icon itself.
    fn icon_lift(&mut self, ctx: &egui::Context, painter: &egui::Painter, e: &Entry, tex: &egui::TextureHandle, rect: Rect, dark: bool) {
        if dark || rect.width() < 14.0 {
            return;
        }
        let z = rect.width();
        if tex.name().starts_with("thumb:") || tex.name().starts_with("peek:") {
            let size = tex.size_vec2();
            let scale = (rect.width() / size.x).min(rect.height() / size.y);
            let r = Rect::from_center_size(rect.center(), size * scale);
            painter.rect_filled(r.translate(Vec2::new(0.0, 1.0)), 1.5, Color32::from_black_alpha(18));
            painter.rect_stroke(r, rivet_look::theme::r_xs(), Stroke::new(0.5, Color32::from_black_alpha(22)), StrokeKind::Outside);
            return;
        }
        let Some(mask) = self.entry_mask(ctx, e, z) else { return };
        // A barely-there edge and a soft shadow just below: enough to separate a white
        // page from a white background without drawing an outline.
        let d = (z / 48.0).clamp(0.5, 1.2);
        for off in [Vec2::new(-0.4, 0.0), Vec2::new(0.4, 0.0), Vec2::new(0.0, -0.4)] {
            paint_tex(painter, &mask, rect.translate(off * d), Color32::from_black_alpha(10));
        }
        paint_tex(painter, &mask, rect.translate(Vec2::new(0.0, 0.8 * d)), Color32::from_black_alpha(20));
        paint_tex(painter, &mask, rect.translate(Vec2::new(0.0, 1.8 * d)), Color32::from_black_alpha(9));
    }

    fn icon_or_mask(&mut self, ctx: &egui::Context, names: &[&str], px: f32, mask: bool) -> Option<egui::TextureHandle> {
        if mask {
            let ppp = ctx.pixels_per_point();
            self.icons.mask(ctx, names, icon_px(px * ppp))
        } else {
            self.icon(ctx, names, px)
        }
    }

    /// A .desktop file's own icon, read once per modification rather than every frame.
    fn desktop_icon(&mut self, e: &Entry) -> Option<String> {
        if let Some((m, icon)) = self.desktop_icons.get(&e.path)
            && *m == e.modified
        {
            return icon.clone();
        }
        let icon = std::fs::read_to_string(&e.path).ok().and_then(|text| text.lines().find_map(|l| l.strip_prefix("Icon=").map(|s| s.trim().to_string())));
        self.desktop_icons.insert(e.path.clone(), (e.modified, icon.clone()));
        icon
    }

    fn entry_icon(&mut self, ctx: &egui::Context, e: &Entry, px: f32, mask: bool) -> Option<egui::TextureHandle> {
        if e.is_dir {
            if let Some(special) = places::special_folder_icon(&e.path, &self.user_dirs) {
                return self.icon_or_mask(ctx, &[special, "folder"], px, mask);
            }
            return self.icon_or_mask(ctx, &["folder", "inode-directory"], px, mask);
        }
        if e.broken_link {
            return self.icon_or_mask(ctx, &["emblem-unreadable", "text-x-generic"], px, mask);
        }
        if (e.mime == "application/x-desktop" || e.name.ends_with(".desktop"))
            && let Some(icon) = self.desktop_icon(e) {
                if icon.starts_with('/') {
                    let ppp = ctx.pixels_per_point();
                    let size = (px * ppp) as u32;
                    let t = if mask { self.icons.mask_from_path(ctx, Path::new(&icon), size) } else { self.icons.texture_from_path(ctx, Path::new(&icon), size) };
                    if t.is_some() {
                        return t;
                    }
                } else if let Some(t) = self.icon_or_mask(ctx, &[icon.as_str()], px, mask) {
                    return Some(t);
                }
            }
        let names = self.mime.icon_names(&e.mime);
        let mut refs: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        if e.is_executable() && !e.mime.starts_with("text/") && !e.mime.contains("script") {
            refs.insert(0, "application-x-executable");
        }
        self.icon_or_mask(ctx, &refs, px, mask)
    }

    // ---------------------------------------------------------------- navigation

    fn navigate(&mut self, loc: Location) {
        if self.tab().loc == loc {
            return;
        }
        self.remember_dir(&loc);
        let t = &mut self.tabs[self.active];
        let old = std::mem::replace(&mut t.loc, loc);
        t.back.push(old);
        t.forward.clear();
        self.after_location_change(None);
    }

    fn after_location_change(&mut self, select: Option<PathBuf>) {
        self.vim_pending = None;
        self.vim_count = 0;
        self.vim_visual = false;
        let t = &mut self.tabs[self.active];
        t.selected.clear();
        t.anchor = None;
        t.cursor = None;
        t.filter.clear();
        t.search_rx = None;
        t.searching = false;
        t.entries.clear();
        t.reload(&self.mime, &self.s);
        if let Some(p) = select {
            t.selected.insert(p.clone());
            t.cursor = t.visible_index_of(&p);
            t.anchor = t.cursor;
            t.scroll_to = Some(p);
        }
        self.search_open = false;
        self.path_editing = false;
    }

    fn go_back(&mut self) {
        let t = &mut self.tabs[self.active];
        if let Some(prev) = t.back.pop() {
            let cur = std::mem::replace(&mut t.loc, prev);
            let sel = cur.dir().map(|p| p.to_path_buf());
            t.forward.push(cur);
            self.after_location_change(sel);
        }
    }

    fn go_forward(&mut self) {
        let t = &mut self.tabs[self.active];
        if let Some(next) = t.forward.pop() {
            let cur = std::mem::replace(&mut t.loc, next);
            t.back.push(cur);
            self.after_location_change(None);
        }
    }

    fn go_up(&mut self) {
        if let Some(d) = self.tab().loc.dir() {
            if let Some(parent) = d.parent() {
                let parent = parent.to_path_buf();
                let child = d.to_path_buf();
                self.navigate(Location::Dir(parent));
                let t = self.tab_mut();
                t.selected.insert(child.clone());
                t.cursor = t.visible_index_of(&child);
                t.anchor = t.cursor;
                t.scroll_to = Some(child);
            }
        } else {
            self.navigate(Location::Dir(places::home()));
        }
    }

    fn current_dir(&self) -> Option<PathBuf> {
        self.tab().loc.dir().map(|p| p.to_path_buf())
    }

    fn open_entry(&mut self, path: &Path, new_tab: bool) {
        let Some(e) = Entry::from_path(path.to_path_buf(), &self.mime) else {
            self.message(t!("error-open-title"), &t!("error-gone", path = path.display().to_string()));
            return;
        };
        if matches!(self.tab().loc, Location::Trash) && !e.is_dir {
            self.flash(t!("flash-restore-to-open"));
            return;
        }
        if e.is_dir {
            if new_tab {
                self.new_tab(Location::Dir(e.path.clone()));
            } else {
                self.navigate(Location::Dir(e.path.clone()));
            }
            return;
        }
        let native = matches!(e.mime.as_str(), "application/x-executable" | "application/x-pie-executable" | "application/x-sharedlib");
        let view = launch::default_app(&self.apps, &e.mime).filter(|a| a.id == "rivet-longshot.desktop" && !places::in_flatpak()).cloned();
        let res = if e.is_executable() && native {
            launch::run_executable(&e.path)
        } else if let Some(view) = view {
            // Rivet Long Shot steps through the folder in the order it's shown here.
            let mut argv = launch::exec_args(&view, std::slice::from_ref(&e.path));
            argv.splice(1..1, self.view_order());
            launch::spawn(Path::new(&argv[0]), &argv[1..])
        } else {
            launch::open_default(&self.apps, &e.mime, &e.path)
        };
        match res {
            Ok(()) => self.flash(&t!("flash-opening", name = e.name.as_str())),
            Err(err) => self.message(t!("error-open-file-title"), &err),
        }
    }

    /// How this folder is sorted, as Rivet Long Shot is told it (`--sort size --desc`).
    pub(crate) fn view_order(&self) -> Vec<String> {
        let key = match self.s.sort {
            crate::settings::SortKey::Name => "name",
            crate::settings::SortKey::Size => "size",
            crate::settings::SortKey::Type => "type",
            crate::settings::SortKey::Modified => "modified",
        };
        let mut v = vec!["--sort".to_string(), key.to_string()];
        if self.s.sort_desc {
            v.push("--desc".into());
        }
        v
    }

    /// Rivet Long Shot, the picture viewer, when it is installed: beside this program, else on the
    /// path. Looked for once.
    pub(crate) fn rivet_longshot() -> Option<&'static Path> {
        static FOUND: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
        FOUND.get_or_init(|| launch::rivet_program("rivet-longshot")).as_deref()
    }

    /// Rivet Disk Jockey, which looks after drives, when it is installed. Looked for once.
    pub(crate) fn rivet_diskjockey() -> Option<&'static Path> {
        static FOUND: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
        FOUND.get_or_init(|| launch::rivet_program("rivet-diskjockey")).as_deref()
    }

    /// Rivet Edit, the code editor, when it is installed. Looked for once.
    pub(crate) fn rivet_edit() -> Option<&'static Path> {
        static FOUND: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
        FOUND.get_or_init(|| launch::rivet_program("rivet-edit")).as_deref()
    }

    /// Open a folder in Rivet Edit, as its workspace.
    pub(crate) fn open_in_edit(&mut self, dir: &Path) {
        let Some(edit) = Self::rivet_edit() else { return };
        if let Err(e) = launch::spawn(edit, &[dir.to_string_lossy().to_string()]) {
            self.message(t!("error-open-edit-title"), &e);
        }
    }

    /// Open a picture in Rivet Long Shot, which steps through the rest of the folder in this order.
    pub(crate) fn open_in_view(&mut self, path: &Path) {
        let Some(view) = Self::rivet_longshot() else { return };
        let mut args = self.view_order();
        args.push(path.to_string_lossy().to_string());
        if let Err(e) = launch::spawn(view, &args) {
            self.message(t!("error-open-longshot-title"), &e);
        }
    }

    /// Open the folders the last session's window had in its tabs, when the desktop started
    /// this one to put that session back (`rivet_xdg::session`).
    fn restore_session(&mut self) {
        let Some(kept) = rivet_xdg::session::restore(crate::crash::APP.state) else { return };
        let dirs: Vec<PathBuf> = kept.iter().filter_map(|l| l.strip_prefix("tab ")).map(PathBuf::from).filter(|p| p.is_dir()).collect();
        let Some((first, rest)) = dirs.split_first() else { return };
        let mut tab = Tab::new(Location::Dir(first.clone()));
        tab.reload(&self.mime, &self.s);
        self.tabs = vec![tab];
        self.active = 0;
        for d in rest {
            self.new_tab(Location::Dir(d.clone()));
        }
        let front = kept.iter().find_map(|l| l.strip_prefix("front ")?.parse::<usize>().ok()).unwrap_or(0);
        self.active = front.min(self.tabs.len() - 1);
    }

    /// Keep the tabs' folders, and which is in front, for the desktop to put back after a
    /// login. Written only when they change.
    fn keep_session(&mut self) {
        use std::hash::{Hash, Hasher};
        if self.screenshot.is_some() || crate::picker::active() || crate::measuring() {
            return;
        }
        let dirs = || self.tabs.iter().enumerate().filter_map(|(i, t)| t.loc.dir().map(|d| (i, d)));
        let front = dirs().position(|(i, _)| i == self.active).unwrap_or(0);
        let mut h = std::collections::hash_map::DefaultHasher::new();
        front.hash(&mut h);
        dirs().for_each(|(_, d)| d.hash(&mut h));
        let now = h.finish();
        if now == self.session_kept {
            return;
        }
        let mut lines: Vec<String> = dirs().map(|(_, d)| format!("tab {}", d.display())).collect();
        lines.push(format!("front {front}"));
        self.session_kept = now;
        let _ = rivet_xdg::session::save(crate::crash::APP.state, &lines);
    }

    fn new_tab(&mut self, loc: Location) {
        let mut t = Tab::new(loc);
        t.reload(&self.mime, &self.s);
        self.tabs.insert(self.active + 1, t);
        self.active += 1;
    }

    fn flash(&mut self, msg: &str) {
        self.lines.post(rivet_look::status::Line::done(msg));
    }

    fn message(&mut self, title: &str, body: &str) {
        self.dialog = Dialog::Message(title.into(), body.into());
    }

    fn reload_all(&mut self) {
        for t in self.tabs.iter_mut().chain(self.split.as_mut()) {
            t.reload(&self.mime, &self.s);
        }
        self.column_cache.clear();
        self.column_jobs.clear();
        self.trash_empty = places::trash_is_empty();
    }

    fn resort_all(&mut self) {
        for t in self.tabs.iter_mut().chain(self.split.as_mut()) {
            t.resort(&self.mime, &self.s);
        }
        self.column_cache.clear();
        self.column_jobs.clear();
        self.dirty_settings = true;
    }

    fn start_op(&mut self, kind: OpKind, src: Vec<PathBuf>, dest: Option<PathBuf>) {
        if src.is_empty() && kind != OpKind::EmptyTrash {
            return;
        }
        self.ops.push(fsops::spawn_op(kind, src, dest));
    }

    fn set_icon_set(&mut self, set: icons::IconSet) {
        self.s.icon_theme = set;
        self.icons = IconTheme::for_set(&self.s.icon_theme);
        self.dirty_settings = true;
    }

    /// Back to the zoom Rivet Files starts with, for this view.
    fn zoom_reset(&mut self) {
        let d = Settings::default();
        match self.s.view {
            ViewMode::List | ViewMode::Compact | ViewMode::Columns => self.s.list_zoom = d.list_zoom,
            ViewMode::Icons => self.s.zoom = d.zoom,
        }
        self.dirty_settings = true;
    }

    fn zoom(&mut self, dir: i32) {
        match self.s.view {
            ViewMode::List | ViewMode::Compact | ViewMode::Columns => {
                self.s.list_zoom = step_in(&[16.0, 22.0, 32.0, 48.0, 64.0], self.s.list_zoom, dir);
            }
            ViewMode::Icons => {
                self.s.zoom = step_in(&[32.0, 48.0, 64.0, 96.0, 128.0, 192.0, 256.0], self.s.zoom, dir);
            }
        }
        self.dirty_settings = true;
    }

    /// The installed apps are read on a thread at startup (they take a while with many
    /// installed). They're in long before anyone can click, but a click, key or queued action
    /// that comes first waits for them, so Open With and default apps never see an empty list.
    fn apps_ready(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.apps_rx else { return };
        let busy = !self.pending.is_empty() || ctx.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { .. } | egui::Event::PointerButton { .. } | egui::Event::Text(_))));
        let got = if busy { rx.recv().ok() } else { rx.try_recv().ok() };
        if let Some(apps) = got {
            self.apps = apps;
            self.apps_rx = None;
        } else if busy {
            // The thread failed; read them here instead.
            self.apps = launch::all_apps();
            self.apps_rx = None;
        }
    }

    /// What came of the unmount started by `Action::Unmount`, once it's over.
    fn unmount_done(&mut self) {
        let Some((m, rx)) = &self.unmounting else { return };
        let done = match rx.try_recv() {
            Ok(done) => done,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Unmounted::Failed,
        };
        let m = m.clone();
        self.unmounting = None;
        match done {
            Unmounted::Done => {
                self.flash(&t!("flash-safe-to-remove", name = m.label.as_str()));
                self.mounts = places::mounts();
                if self.tab().loc.dir().is_some_and(|d| d.starts_with(&m.path)) {
                    self.navigate(Location::Dir(places::home()));
                }
            }
            Unmounted::Dismissed => {}
            Unmounted::Failed => self.message(t!("error-eject-title"), &t!("error-eject", name = m.label.as_str())),
        }
    }

    fn close_tab(&mut self, i: usize, ctx: &egui::Context) {
        if self.tabs.len() <= 1 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        self.tabs.remove(i);
        if self.active >= self.tabs.len() || self.active > i {
            self.active = self.active.saturating_sub(1);
        }
    }

    // ---------------------------------------------------------------- actions

    fn process_actions(&mut self, ctx: &egui::Context) {
        // A picker chooses files; it doesn't move, delete or change them (whether asked by a key,
        // a menu, Vim keys or a drag). Opening in a tab just opens.
        if crate::picker::active() {
            self.pending.retain(|a| {
                !matches!(
                    a,
                    Action::Cut
                        | Action::Copy
                        | Action::Paste(_)
                        | Action::Trash
                        | Action::Delete
                        | Action::AskDelete
                        | Action::Restore
                        | Action::EmptyTrash
                        | Action::NewFile(_)
                        | Action::Terminal(_)
                        | Action::Transfer(..)
                        | Action::Undo
                        | Action::Redo
                        | Action::BulkRename(_)
                        | Action::Convert(_)
                        | Action::Resize(_)
                        | Action::Compress(_)
                        | Action::Plugin(..)
                        | Action::ExtractHere(_)
                        | Action::OpenWithDialog(_)
                        | Action::Launch(..)
                        | Action::Run(_)
                        | Action::NewTab
                        | Action::Unmount(_)
                )
            });
            for a in &mut self.pending {
                if let Action::OpenInNewTab(p) = a {
                    *a = Action::Open(p.clone());
                }
            }
        }
        let actions = std::mem::take(&mut self.pending);
        for a in actions {
            match a {
                Action::Open(p) if crate::picker::active() => self.picker_open(ctx, &p),
                Action::Open(p) => self.open_entry(&p, false),
                Action::OpenInNewTab(p) => self.open_entry(&p, true),
                Action::Navigate(l) => self.navigate(l),
                Action::OpenWithDialog(paths) => {
                    let mime = paths.first().and_then(|p| Entry::from_path(p.clone(), &self.mime)).map(|e| e.mime).unwrap_or_default();
                    let chosen = launch::default_app(&self.apps, &mime).and_then(|d| self.apps.iter().position(|a| a.id == d.id));
                    self.dialog = Dialog::OpenWith { paths, mime, show_all: false, filter: String::new(), chosen, remember: false, focus: true };
                }
                Action::Launch(i, paths) => {
                    if let Some(app) = self.apps.get(i).cloned()
                        && let Err(e) = launch::launch_app(&app, &paths) {
                            self.message(t!("error-open-title"), &e);
                        }
                }
                Action::Cut | Action::Copy => {
                    let cut = matches!(a, Action::Cut);
                    let sel = self.tab().selected_paths();
                    if !sel.is_empty() && !matches!(self.tab().loc, Location::Trash) {
                        let text = sel.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n");
                        // Wayland: offer the files the way other apps want them; else as text.
                        if !crate::wlclip::set_files(sel.clone(), cut) {
                            ctx.copy_text(text.clone());
                        }
                        self.clipboard_text = text;
                        let n = sel.len();
                        self.flash(&if cut { t!("flash-cut", count = n) } else { t!("flash-copied", count = n) });
                        self.clipboard = Some((sel, cut));
                    }
                }
                Action::Paste(target) => {
                    let Some(dest) = target.or_else(|| self.current_dir()) else { continue };
                    if self.clipboard.is_none() && crate::wlclip::others_have_files() {
                        // Files another app copied: read them, then copy or move (below).
                        self.paste_target = Some(dest);
                        crate::wlclip::read_files();
                    } else if let Some((files, cut)) = self.clipboard.clone() {
                        self.start_op(if cut { OpKind::Move } else { OpKind::Copy }, files, Some(dest));
                        if cut {
                            self.clipboard = None;
                        }
                    }
                }
                Action::Convert(paths) => {
                    let mimes: Vec<String> = paths.iter().filter_map(|p| Entry::from_path(p.clone(), &self.mime)).map(|e| e.mime).collect();
                    let refs: Vec<&str> = mimes.iter().map(|m| m.as_str()).collect();
                    if let Some(kind) = crate::media::common_kind(&refs) {
                        // Default to the first format the files aren't already in.
                        let current = paths.first().and_then(|p| p.extension()).map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
                        let ext = crate::media::formats(kind).iter().map(|(e, _)| *e).find(|e| *e != current && !(current == "jpeg" && *e == "jpg")).unwrap_or("png");
                        self.dialog = Dialog::Convert(Box::new(mediatools::ConvertState { files: paths, kind, ext: ext.to_string(), quality: 90, keep: crate::media::Keep::Originals }));
                    }
                }
                Action::Resize(paths) => {
                    let files: Vec<(PathBuf, u32, u32)> = paths.into_iter().filter_map(|p| image::image_dimensions(&p).ok().map(|(w, h)| (p, w, h))).collect();
                    if !files.is_empty() {
                        self.dialog = Dialog::Resize(Box::new(mediatools::ResizeState { files, by_percent: true, percent: 50, width: 1920, height: 1080, keep: crate::media::Keep::Originals }));
                    }
                }
                Action::BulkRename(paths) => {
                    // In folder order, so numbering follows what you see.
                    let t = self.tab();
                    let items: Vec<(PathBuf, bool, Option<std::time::SystemTime>)> = t
                        .visible
                        .iter()
                        .map(|&i| &t.entries[i])
                        .filter(|e| paths.contains(&e.path))
                        .map(|e| (e.path.clone(), e.is_dir, e.modified))
                        .collect();
                    if !items.is_empty() {
                        self.dialog = Dialog::BulkRename(Box::new(bulkrename::BulkState::new(items)));
                    }
                }
                // An item in the Trash keeps its name: the note saying where it came from goes
                // by it, and Restore needs that note. The menus already leave Rename out there.
                Action::Rename(p) if fsops::in_trash(&p) => {}
                Action::Rename(p) => {
                    let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                    self.dialog = Dialog::Rename { path: p, text: name, focus: true };
                }
                Action::Trash => {
                    let sel = self.tab().selected_paths();
                    if sel.is_empty() {
                        continue;
                    }
                    let in_trash = matches!(self.tab().loc, Location::Trash);
                    if in_trash || self.s.confirm_trash {
                        self.ask_delete(sel, in_trash);
                    } else {
                        self.start_op(OpKind::Trash, sel, None);
                    }
                }
                Action::AskDelete => {
                    let sel = self.tab().selected_paths();
                    if !sel.is_empty() {
                        let in_trash = matches!(self.tab().loc, Location::Trash);
                        self.ask_delete(sel, in_trash);
                    }
                }
                Action::Delete => {
                    let sel = self.tab().selected_paths();
                    if !sel.is_empty() {
                        self.ask_delete(sel, true);
                    }
                }
                Action::Undo | Action::Redo => {
                    let undoing = matches!(a, Action::Undo);
                    let step = if undoing { self.history.pop_undo() } else { self.history.pop_redo() };
                    match step {
                        Some(step) => {
                            let what = step.describe();
                            self.run_inverse(step, if undoing { 1 } else { 2 });
                            self.flash(&if undoing { t!("flash-undo", what = what) } else { t!("flash-redo", what = what) });
                        }
                        None => self.flash(if undoing { t!("flash-nothing-to-undo") } else { t!("flash-nothing-to-redo") }),
                    }
                }
                Action::Restore => {
                    let sel = self.tab().selected_paths();
                    self.start_op(OpKind::Restore, sel, None);
                }
                Action::EmptyTrash => self.dialog = Dialog::ConfirmEmptyTrash,
                Action::NewFolder => {
                    if let Some(d) = self.current_dir() {
                        let p = fsops::unique_new_name(&d, t!("new-folder-name"));
                        let text = p.file_name().unwrap().to_string_lossy().to_string();
                        self.dialog = Dialog::NewItem { folder: true, text, focus: true, template: None };
                    }
                }
                Action::NewFile(template) => {
                    if let Some(d) = self.current_dir() {
                        let base = template.as_ref().and_then(|t| t.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| t!("new-file-name").into());
                        let p = fsops::unique_new_name(&d, &base);
                        let text = p.file_name().unwrap().to_string_lossy().to_string();
                        self.dialog = Dialog::NewItem { folder: false, text, focus: true, template };
                    }
                }
                Action::Properties(p) => {
                    if let Some(p) = p.or_else(|| self.current_dir()) {
                        self.open_properties(p);
                    }
                }
                Action::Terminal(d) => {
                    if let Err(e) = launch::open_terminal(&d) {
                        self.message(t!("error-terminal-title"), &e);
                    }
                }
                Action::AddBookmark(p) => {
                    if !self.bookmarks.iter().any(|b| b.path == p) {
                        let label = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "/".into());
                        self.bookmarks.push(Bookmark { path: p.clone(), label: label.clone() });
                        let _ = places::add_bookmark(&p);
                        self.flash(&t!("flash-bookmarked", name = label.as_str()));
                    }
                }
                Action::RemoveBookmark(i) => {
                    if i < self.bookmarks.len() {
                        let b = self.bookmarks.remove(i);
                        let _ = places::remove_bookmark(&b.path);
                    }
                }
                Action::RenameBookmark(i) => {
                    if let Some(b) = self.bookmarks.get(i) {
                        self.dialog = Dialog::RenameBookmark { idx: i, text: b.label.clone() };
                    }
                }
                Action::Transfer(files, dest, copy) => {
                    let files: Vec<PathBuf> = files.into_iter().filter(|f| *f != dest).collect();
                    if dest == places::trash_dir().join("files") {
                        self.start_op(OpKind::Trash, files, None);
                    } else {
                        self.start_op(if copy { OpKind::Copy } else { OpKind::Move }, files, Some(dest));
                    }
                }
                Action::Resort => self.resort_all(),
                Action::SelectAll => {
                    let t = self.tab_mut();
                    t.selected = t.visible.iter().map(|&i| t.entries[i].path.clone()).collect();
                }
                Action::CopyLocation => {
                    let sel = self.tab().selected_paths();
                    let text = if sel.is_empty() {
                        self.current_dir().map(|d| d.display().to_string()).unwrap_or_default()
                    } else {
                        sel.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n")
                    };
                    ctx.copy_text(text);
                    self.flash(t!("flash-location-copied"));
                }
                Action::Unmount(m) => {
                    if self.unmounting.is_none() {
                        let (tx, rx) = std::sync::mpsc::channel();
                        let (device, path, ctx) = (m.device.clone(), m.path.clone(), ctx.clone());
                        std::thread::spawn(move || {
                            let _ = tx.send(unmount(&device, &path));
                            ctx.request_repaint();
                        });
                        self.unmounting = Some((m, rx));
                    }
                }
                Action::OpenInDiskJockey(device) => {
                    if let Some(program) = Self::rivet_diskjockey()
                        && let Err(e) = launch::spawn(program, &[device])
                    {
                        self.message(t!("error-open-diskjockey-title"), &e);
                    }
                }
                Action::CloseTab(i) => self.close_tab(i, ctx),
                Action::NewTab => {
                    let loc = self.tab().loc.clone();
                    self.new_tab(loc);
                }
                Action::NewWindow => {
                    if self.screenshot.is_none()
                        && let Ok(exe) = std::env::current_exe()
                    {
                        let mut c = std::process::Command::new(exe);
                        match self.current_dir() {
                            Some(d) => c.arg(d),
                            None => c.arg("--home"),
                        };
                        if let Err(e) = c.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() {
                            self.flash(&t!("flash-window-failed", error = e.to_string()));
                        }
                    }
                }
                Action::Plugin(id, action, paths) => self.plugin_action(&id, &action, &paths),
                Action::Compress(paths) => {
                    if !paths.is_empty() {
                        let format = crate::archive::Format::from_id(&self.s.compress_format);
                        let format = if format.available() { format } else { crate::archive::Format::ALL.into_iter().find(|f| f.available()).unwrap_or(format) };
                        self.dialog = Dialog::Compress { name: crate::archive::suggest_name(&paths), paths, format, focus: true };
                    }
                }
                Action::ExtractHere(archives) => {
                    let into = archives.first().and_then(|a| a.parent()).map(|d| d.to_path_buf());
                    if let Some(into) = into {
                        self.ops.push(crate::archive::spawn_extract(archives, into, crate::archive::Limit::USUAL));
                    }
                }
                Action::QuickView(p) => self.open_quick_view(ctx, p),
                Action::Run(p) => {
                    if let Err(e) = launch::run_executable(&p) {
                        self.message(t!("error-run-title"), &e);
                    }
                }
            }
        }
    }

    /// Where in-app windows may live: the whole app minus a small margin.
    fn window_area(&self, ctx: &egui::Context) -> Rect {
        ctx.content_rect().shrink(6.0)
    }

    /// Title bar textures for an in-app window.
    fn window_chrome(&mut self, title: &str, icon: &[&str], ctx: &egui::Context) -> windows::Chrome {
        windows::Chrome {
            title: title.to_string(),
            icon: self.icon(ctx, icon, 16.0),
            close: self.icon(ctx, &["window-close-symbolic"], 14.0),
            flush: false,
        }
    }

    /// Rivet's own app icon as a texture, in the window's style.
    fn app_icon_texture(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        self.app_icon = rivet_look::app_icon::texture(ctx, &crate::desktop::ICON, (96.0 * ctx.pixels_per_point()) as u32);
        self.app_icon.clone()
    }

    /// Run the opposite of a recorded step. `role` 1 = undo, 2 = redo; the result is
    /// recorded on the other stack when it finishes.
    fn run_inverse(&mut self, step: crate::undo::Step, role: u8) {
        use crate::undo::Step;
        match step {
            Step::Copied(paths) => self.ops.push(fsops::spawn_op_role(OpKind::Trash, paths, None, role)),
            Step::Created(p) => self.ops.push(fsops::spawn_op_role(OpKind::Trash, vec![p], None, role)),
            Step::Moved(pairs) => self.ops.push(fsops::spawn_move_pairs(pairs.into_iter().map(|(from, to)| (to, from)).collect(), role)),
            Step::Trashed(pairs) => self.ops.push(fsops::spawn_op_role(OpKind::Restore, pairs.into_iter().map(|(_, t)| t).collect(), None, role)),
            Step::Restored(pairs) => self.ops.push(fsops::spawn_op_role(OpKind::Trash, pairs.into_iter().map(|(_, r)| r).collect(), None, role)),
            Step::RenamedMany(pairs) => {
                // Back to the old names, with the same two-pass safety as the rename itself.
                let back = crate::rename::reverse(&pairs);
                match crate::rename::apply(&back) {
                    Ok(done) => {
                        self.history.record_role(Step::RenamedMany(done.clone()), role);
                        self.reload_all();
                        let t = self.tab_mut();
                        t.selected = done.iter().map(|(_, n)| n.clone()).collect();
                    }
                    Err((done, e)) => {
                        if !done.is_empty() {
                            self.history.record_role(Step::RenamedMany(done), role);
                            self.reload_all();
                        }
                        self.message(t!("error-undo-rename-title"), &e);
                    }
                }
            }
            Step::Renamed(old, new) => {
                match crate::rename::one(&new, &old) {
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => self.message(t!("error-undo-rename-title"), &t!("error-already-exists", name = old.display().to_string())),
                    Ok(()) => {
                        self.history.record_role(Step::Renamed(new, old.clone()), role);
                        self.reload_all();
                        let t = self.tab_mut();
                        t.selected.clear();
                        t.selected.insert(old.clone());
                        t.scroll_to = Some(old);
                    }
                    Err(e) => self.message(t!("error-undo-rename-title"), &e.to_string()),
                }
            }
        }
    }

    /// Open the delete confirmation for these items (counts and size measured up front).
    fn ask_delete(&mut self, paths: Vec<PathBuf>, permanent_default: bool) {
        let allow_trash = !matches!(self.tab().loc, Location::Trash);
        let (mut folders, mut files, mut bytes, mut partial) = (0, 0, 0u64, false);
        let deadline = Instant::now() + std::time::Duration::from_millis(400);
        for p in &paths {
            match std::fs::symlink_metadata(p) {
                Ok(m) if m.is_dir() => {
                    folders += 1;
                    let (b, _, complete) = fsops::dir_size(p, deadline);
                    bytes += b;
                    partial |= !complete;
                }
                Ok(m) => {
                    files += 1;
                    bytes += m.len();
                }
                Err(_) => {}
            }
        }
        self.dialog = Dialog::ConfirmDelete(Box::new(DeleteAsk {
            paths,
            allow_trash,
            permanent_default: permanent_default || !allow_trash,
            folders,
            files,
            bytes,
            partial,
        }));
    }

    /// Help → About: the About page of Preferences.
    fn open_about(&mut self) {
        self.prefs_tab = PrefsTab::About;
        self.open_prefs();
    }

    /// Preferences, on its Keyboard page (F1).
    fn open_keyboard(&mut self) {
        self.prefs_tab = PrefsTab::Keyboard;
        self.open_prefs();
    }

    fn open_prefs(&mut self) {
        // Fresh font lists each time (fonts may have been installed meanwhile).
        self.fonts_listed = false;
        if !self.prefs_open {
            self.popup_serial += 1; // a fresh window id re-centres it
        }
        self.prefs_open = true;
        // The keyboard goes to Preferences straight away (arrows move between its pages).
        self.prefs_focus = true;
        self.window_focus = true;
    }

    fn open_properties(&mut self, p: PathBuf) {
        // Already open? Just bring it back up.
        if let Some((w, _)) = self.props.iter_mut().find(|(_, s)| s.path == p) {
            w.shaded = false;
            self.prefs_focus = false;
            self.window_focus = true;
            return;
        }
        use std::os::unix::fs::MetadataExt;
        let entry = Entry::from_path(p.clone(), &self.mime);
        let meta = std::fs::metadata(&p).ok();
        let mode = entry.as_ref().map(|e| e.mode).unwrap_or(0);
        let size = if entry.as_ref().is_some_and(|e| e.is_dir) {
            Some(fsops::dir_size(&p, Instant::now() + std::time::Duration::from_millis(1500)))
        } else {
            None
        };
        let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "/".into());
        self.next_win_id += 1;
        let mut win = windows::WinState::new(self.next_win_id, Vec2::new(480.0, 560.0));
        // Cascade new windows a little so they don't sit exactly on top of each other.
        win.cascade = Vec2::splat(32.0 * (self.props.len() % 6) as f32);
        self.props.push((win, PropsState {
            owner: meta.as_ref().map(|m| user_name(m.uid())).unwrap_or_default(),
            group: meta.as_ref().map(|m| group_name(m.gid())).unwrap_or_default(),
            path: p,
            entry,
            name,
            mode,
            size,
            tab: 0,
            front: true,
        }));
        // The keyboard goes to it straight away, so Esc closes it.
        self.prefs_focus = false;
        self.window_focus = true;
    }

    // ---------------------------------------------------------------- per-frame housekeeping

    fn housekeeping(&mut self, ctx: &egui::Context) {
        self.thumbs.poll(ctx);
        let mut changed = false;
        let mut created: Vec<PathBuf> = Vec::new();
        let mut errors: Vec<String> = Vec::new();
        let mut undoable: Vec<String> = Vec::new();
        let history = &mut self.history;
        let over_limit = &mut self.over_limit;
        self.ops.retain(|op| {
            if op.finished.load(Ordering::Acquire) {
                changed = true;
                if op.kind == OpKind::EmptyTrash {
                    history.forget_trash();
                } else if let Some(step) = crate::undo::Step::from_op(op.kind, op.done.lock().unwrap_or_else(|e| e.into_inner()).clone()) {
                    // An undo or redo says so itself; anything else can be taken back from its message.
                    if op.role == 0
                        && let Some(words) = step.done()
                    {
                        undoable.push(words);
                    }
                    history.record_role(step, op.role);
                }
                created.extend(op.created.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned());
                errors.extend(op.errors.lock().unwrap_or_else(|e| e.into_inner()).iter().cloned());
                over_limit.extend(op.over_limit.lock().unwrap_or_else(|e| e.into_inner()).drain(..));
                false
            } else {
                true
            }
        });
        for words in undoable {
            self.lines.say(ctx, rivet_look::status::Line::undo(words));
        }
        // One question at a time, once no other is up.
        if matches!(self.dialog, Dialog::None) && !self.over_limit.is_empty() {
            let (archive, into) = self.over_limit.remove(0);
            self.dialog = Dialog::ExtractPastLimit { archive, into };
        }
        if !self.ops.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        if changed {
            self.reload_all();
            let t = &mut self.tabs[self.active];
            let here: Vec<PathBuf> = created.into_iter().filter(|p| t.loc.dir().is_some_and(|d| p.parent() == Some(d))).collect();
            if !here.is_empty() {
                t.selected = here.iter().cloned().collect();
                t.scroll_to = here.first().cloned();
            }
            if !errors.is_empty() {
                self.message(t!("error-some-items-title"), &errors.join("\n"));
            }
        }
        // search results
        {
            let t = &mut self.tabs[self.active];
            if let Some(rx) = &t.search_rx {
                let mut got = Vec::new();
                loop {
                    match rx.try_recv() {
                        Ok(batch) => got.extend(batch),
                        Err(std::sync::mpsc::TryRecvError::Empty) => break,
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            t.searching = false;
                            t.search_rx = None;
                            break;
                        }
                    }
                }
                if !got.is_empty() {
                    for p in got {
                        if let Some(e) = Entry::from_path(p, &self.mime) {
                            t.entries.push(e);
                        }
                    }
                    t.resort(&self.mime, &self.s);
                }
            }
        }
        // Tell the watcher what to look at: every open folder and the colour files.
        let mut watched: Vec<PathBuf> = self.tabs.iter().chain(self.split.as_ref()).filter_map(|t| t.watched_dir()).collect();
        watched.push(places::trash_dir().join("files"));
        watched.extend(self.color_watch.files().iter().cloned());
        self.watch.set_paths(watched);
        // With no status bar, messages float over the window as a toast.
        if (!self.s.show_statusbar || self.s.zen) && self.lines.toast(ctx, "files-flash").is_some_and(|l| l.fix == rivet_look::status::UNDO) {
            self.pending.push(Action::Undo);
        }
        // Files dropped from other applications (X11, and Wayland through rivet_kit::wldrop):
        // copy into the current folder.
        let dropped = rivet_kit::wldrop::poll(ctx).files;
        // Our own drag, out and back into the folder it came from: nothing to do.
        let home_again = |d: &Path| dropped.iter().all(|p| p.parent() == Some(d));
        if !dropped.is_empty()
            && let Some(d) = self.current_dir()
            && !home_again(&d) {
                self.start_op(OpKind::Copy, dropped, Some(d));
            }
        let mut title = self.tab().loc.title();
        if let Some(r) = crate::picker::request() {
            title = format!("{} — {title}", r.window_title());
        }
        if title != self.last_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }
        if self.s.decorations != self.last_decorations {
            self.last_decorations = self.s.decorations;
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(self.s.decorations));
            self.dirty_settings = true;
        }
    }

    // ---------------------------------------------------------------- keyboard

    /// Vim keys: turn letters into the keys and commands they stand for. Movement becomes
    /// arrow / Home / End / Enter presses (so every view handles it as usual); the rest runs
    /// directly. Typed letters no longer filter the folder ("/" does that).
    fn vim_translate(&mut self, events: &[egui::Event]) -> Vec<egui::Event> {
        let grid = self.s.view != ViewMode::List;
        let key = |k: Key| egui::Event::Key { key: k, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() };
        let mut out = Vec::new();
        self.vim_mult = 1;
        for e in events {
            match e {
                egui::Event::Text(t) => {
                    for c in t.chars() {
                        // A count: 5j moves five, 10G goes to the tenth item (a leading 0 isn't one).
                        if c.is_ascii_digit() && (c != '0' || self.vim_count > 0) {
                            self.vim_count = (self.vim_count * 10 + c.to_digit(10).unwrap() as usize).min(9999);
                            continue;
                        }
                        let count = std::mem::take(&mut self.vim_count);
                        let pending = self.vim_pending.take();
                        // In visual mode y / d act on the selection at once, then leave it.
                        if self.vim_visual && matches!(c, 'y' | 'd' | 'x') {
                            self.pending.push(if c == 'y' { Action::Copy } else { Action::Cut });
                            self.vim_visual = false;
                            continue;
                        }
                        match (pending, c) {
                            (Some('g'), 'g') => match count {
                                0 => out.push(key(Key::Home)),
                                n => self.vim_goto = Some(n),
                            },
                            (Some('y'), 'y') => self.pending.push(Action::Copy),
                            (Some('d'), 'd') => self.pending.push(Action::Cut),
                            (Some('c'), 'w') => {
                                let sel = self.tab().selected_paths();
                                if sel.len() > 1 && self.s.bulk_rename {
                                    self.pending.push(Action::BulkRename(sel));
                                } else if let Some(p) = sel.into_iter().next() {
                                    self.pending.push(Action::Rename(p));
                                }
                            }
                            (Some('z'), 'h') | (_, '.') => {
                                self.s.show_hidden = !self.s.show_hidden;
                                self.resort_all();
                                self.dirty_settings = true;
                            }
                            (_, 'g' | 'y' | 'd' | 'c' | 'z') => {
                                self.vim_pending = Some(c);
                                // Keep the count for gg (10gg is the same as 10G).
                                self.vim_count = count;
                            }
                            (_, 'j' | 'k' | 'h' | 'l') if c == 'j' || c == 'k' || grid => {
                                let k = match c {
                                    'j' => Key::ArrowDown,
                                    'k' => Key::ArrowUp,
                                    'h' => Key::ArrowLeft,
                                    _ => Key::ArrowRight,
                                };
                                // Several presses in one frame (fast typing) add up instead of
                                // counting once.
                                let n = count.max(1);
                                if out.iter().any(|e| matches!(e, egui::Event::Key { key, .. } if *key == k)) {
                                    self.vim_mult += n;
                                } else {
                                    out.push(key(k));
                                    self.vim_mult = n;
                                }
                            }
                            // In the list (one column) h / l go to the parent folder / open,
                            // like a terminal file manager; - and o do that in every view.
                            (_, 'h' | '-') => self.go_up(),
                            (_, 'l' | 'o') => out.push(key(Key::Enter)),
                            (_, 'G') => match count {
                                0 => out.push(key(Key::End)),
                                n => self.vim_goto = Some(n),
                            },
                            (_, 'V' | 'v') => {
                                self.vim_visual = !self.vim_visual;
                                if self.vim_visual {
                                    let t = self.tab_mut();
                                    t.anchor = t.cursor;
                                }
                            }
                            (_, 'x') => self.pending.push(Action::Cut),
                            (_, 'D') => self.pending.push(Action::AskDelete),
                            (_, 'H') => self.go_back(),
                            (_, 'L') => self.go_forward(),
                            (_, 'p') => self.pending.push(Action::Paste(None)),
                            (_, '~') => self.navigate(Location::Dir(places::home())),
                            (_, '/') => {
                                self.search_open = true;
                                self.search_focus = true;
                            }
                            (_, ':') => self.toggle_actions(),
                            // A letter that isn't a command: likely trying to type a name.
                            (_, c) if c.is_alphanumeric() && !self.vim_hint_shown => {
                                self.vim_hint_shown = true;
                                self.flash(t!("flash-vim-keys-on"));
                            }
                            _ => {}
                        }
                    }
                }
                // The letter and digit keys themselves are spent (shortcuts with Ctrl or Alt still work).
                egui::Event::Key { key: k, modifiers: md, .. } if !md.command && !md.alt && k.name().len() == 1 && k.name().chars().all(|c| c.is_ascii_alphanumeric()) => {}
                egui::Event::Key { key: Key::Escape, .. } => {
                    // Esc leaves visual mode and drops a half-typed command first.
                    let busy = self.vim_visual || self.vim_pending.is_some() || self.vim_count > 0;
                    self.vim_pending = None;
                    self.vim_count = 0;
                    self.vim_visual = false;
                    if !busy {
                        out.push(e.clone());
                    }
                }
                _ => out.push(e.clone()),
            }
        }
        out
    }

    /// What the status bar shows for Vim keys: "-- VISUAL --" and a half-typed command ("5", "g").
    pub(super) fn vim_status(&self) -> Option<String> {
        if !self.s.vim_keys {
            return None;
        }
        let mut parts = Vec::new();
        if self.vim_visual {
            parts.push(t!("status-vim-visual").to_string());
        }
        let typed = format!(
            "{}{}",
            if self.vim_count > 0 { self.vim_count.to_string() } else { String::new() },
            self.vim_pending.map(String::from).unwrap_or_default()
        );
        if !typed.is_empty() {
            parts.push(typed);
        }
        (!parts.is_empty()).then(|| parts.join("  "))
    }

    /// True while a text field has the keyboard (the file list's own stop is no field).
    fn typing(&self, ctx: &egui::Context) -> bool {
        ctx.egui_wants_keyboard_input() && ctx.memory(|m| m.focused()) != self.file_list_focus
    }

    /// `typed`: a text field had the keyboard when this frame's keys came in. Return lets go of
    /// a field while it's drawn, so a key it took must not reach the file view after it.
    fn keyboard(&mut self, ctx: &egui::Context, cols: usize, typed: bool, esc_taken: bool) {
        // A check must not be steered by whatever the person is typing elsewhere
        // (unless it tests the keyboard itself: RIVET_KEYBOARD=1 with typed RIVET_CLICKS).
        if self.screenshot.is_some() && !cfg!(test) && std::env::var_os("RIVET_KEYBOARD").is_none() {
            return;
        }
        // A focused widget takes the keyboard — except the file list's own stop.
        let typing = typed || self.typing(ctx);
        // Dialogs block shortcuts; in-app windows only while you're working in one.
        let modal = !matches!(self.dialog, Dialog::None) || self.window_focus || self.connect_ask.is_some() || self.quick.is_some();
        let quick = self.spotlight.is_some() || self.actions.is_some();
        // Vim keys (an option): letters become commands while the file list has the keyboard.
        if self.s.vim_keys && !typing && !modal && !self.prefs_focus && !quick {
            let events = ctx.input(|i| i.events.clone());
            let events = self.vim_translate(&events);
            ctx.input_mut(|i| i.events = events);
        }
        let hits = self.s.keys.take(ctx, |s| match s {
            rivet_look::keys::Scope::Window => true,
            rivet_look::keys::Scope::Browse => !typing && !modal,
            rivet_look::keys::Scope::Text => false,
        });
        let acted = !hits.is_empty();
        for id in hits {
            self.run_key(ctx, id, modal, quick);
        }
        // Quick Open and Quick Actions have the keyboard while open; their keys close them again.
        if quick {
            return;
        }
        const TABS: [Key; 9] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];
        if !modal
            && let Some(n) = ctx.input_mut(|i| TABS.iter().position(|k| rivet_look::keys::take(i, egui::Modifiers::ALT, *k)))
            && n < self.tabs.len()
        {
            self.active = n;
        }
        let (events, m) = ctx.input(|i| (i.events.clone(), i.modifiers));
        let pressed = |k: Key| events.iter().any(|e| matches!(e, egui::Event::Key { key, pressed: true, .. } if *key == k));
        let cmd = m.command;

        if pressed(Key::Escape) {
            let front = self.props.iter().position(|(_, p)| p.front);
            if let Some(i) = front.filter(|_| self.window_focus && !typing && !esc_taken) {
                self.props.remove(i);
            } else if self.path_editing {
                self.path_editing = false;
            } else if self.search_open {
                self.search_open = false;
                self.tab_mut().filter.clear();
                self.tabs[self.active].resort(&self.mime, &self.s);
            } else if !modal {
                self.tab_mut().selected.clear();
            }
        }
        // Mouse side buttons (back / forward) work like the toolbar arrows (even while a text box has focus).
        let (mouse_back, mouse_fwd) = ctx.input(|i| (i.pointer.button_pressed(egui::PointerButton::Extra1), i.pointer.button_pressed(egui::PointerButton::Extra2)));
        if mouse_back {
            self.go_back();
        }
        if mouse_fwd {
            self.go_forward();
        }
        if modal {
            return;
        }
        if typing {
            return;
        }

        for e in &events {
            match e {
                egui::Event::Copy => self.pending.push(Action::Copy),
                egui::Event::Cut => self.pending.push(Action::Cut),
                egui::Event::Paste(text) => {
                    // Ours when Rivet's copy is still the newest one (on X11: the same text).
                    let ours = self.clipboard.is_some() && (crate::wlclip::available() || text.trim() == self.clipboard_text.trim());
                    if ours || crate::wlclip::others_have_files() {
                        if !ours {
                            self.clipboard = None;
                        }
                        self.pending.push(Action::Paste(None));
                    } else if let Some(d) = self.current_dir() {
                        // Paths copied from other applications.
                        let files: Vec<PathBuf> = text
                            .lines()
                            .map(|l| l.trim())
                            .map(|l| l.strip_prefix("file://").map(places::percent_decode).unwrap_or_else(|| l.to_string()))
                            .map(PathBuf::from)
                            .filter(|p| p.is_absolute() && p.exists())
                            .collect();
                        if !files.is_empty() {
                            self.start_op(OpKind::Copy, files, Some(d));
                        }
                    }
                }
                egui::Event::Text(t) if !cmd && !m.alt && !acted && !t.trim().is_empty() => {
                    // Type-ahead: start filtering the folder.
                    self.search_open = true;
                    self.search_focus = true;
                    self.tab_mut().filter.push_str(t);
                    self.tabs[self.active].resort(&self.mime, &self.s);
                }
                _ => {}
            }
        }

        if pressed(Key::BrowserBack) {
            self.go_back();
        }
        if pressed(Key::BrowserForward) {
            self.go_forward();
        }
        if events.iter().any(|e| matches!(e, egui::Event::Key { key: Key::Enter, pressed: true, modifiers, .. } if !modifiers.command && !modifiers.ctrl && !modifiers.alt)) {
            for p in self.tab().selected_paths().iter().take(10) {
                self.pending.push(Action::Open(p.clone()));
            }
        }

        // Column view: ← back to the parent's column, → into the chosen folder's.
        if self.columns_shown() && !m.alt && !m.shift && !cmd {
            if pressed(Key::ArrowLeft) {
                self.column_left();
                return;
            }
            if pressed(Key::ArrowRight) {
                self.column_right();
                return;
            }
        }

        // Arrow keys move the selection.
        let n = self.tab().visible.len();
        if n == 0 || m.alt {
            return;
        }
        let (step_lr, step_ud) = match self.s.view {
            ViewMode::Icons => (1isize, cols.max(1) as isize),
            ViewMode::List | ViewMode::Columns => (0, 1),
            ViewMode::Compact => (cols.max(1) as isize, 1),
        };
        let mut delta: isize = 0;
        if pressed(Key::ArrowRight) {
            delta = step_lr;
        }
        if pressed(Key::ArrowLeft) {
            delta = -step_lr;
        }
        if pressed(Key::ArrowDown) {
            delta = step_ud;
        }
        if pressed(Key::ArrowUp) {
            delta = -step_ud;
        }
        // Vim keys: a count moves that many steps (5j).
        let mult = std::mem::replace(&mut self.vim_mult, 1).max(1) as isize;
        let unit = delta;
        delta *= mult;
        // From where the keyboard was, or else from the one item chosen some other way (just
        // renamed, pasted or made).
        let cur = self.tab().cursor.filter(|&c| c < n).or_else(|| {
            let t = self.tab();
            t.selected.iter().next().filter(|_| t.selected.len() == 1).and_then(|p| t.visible_index_of(p))
        });
        let mut target: Option<usize> = None;
        if let Some(g) = self.vim_goto.take() {
            target = Some(g.clamp(1, n) - 1);
        }
        if delta != 0 {
            target = Some(match cur {
                Some(c) => (c as isize + delta).clamp(0, n as isize - 1) as usize,
                // Nothing chosen yet: the first step lands on the first item, the rest go on from there.
                None => (unit * (mult - 1)).clamp(0, n as isize - 1) as usize,
            });
        }
        if pressed(Key::Home) {
            target = Some(0);
        }
        if pressed(Key::End) {
            target = Some(n - 1);
        }
        let extend = m.shift || self.vim_visual;
        if let Some(ti) = target {
            let t = self.tab_mut();
            let p = t.entries[t.visible[ti]].path.clone();
            if extend {
                let a = t.anchor.or(cur).unwrap_or(ti);
                let (lo, hi) = if a < ti { (a, ti) } else { (ti, a) };
                t.selected = (lo..=hi).map(|i| t.entries[t.visible[i]].path.clone()).collect();
                t.anchor = Some(a);
            } else {
                t.selected.clear();
                t.selected.insert(p.clone());
                t.anchor = Some(ti);
            }
            t.cursor = Some(ti);
            t.scroll_to = Some(p);
        }
    }

    /// Runs the action whose keys were pressed. `modal`: a dialog or in-app window has the
    /// keyboard; `quick`: Quick Open or Quick Actions is open, and only their keys work.
    fn run_key(&mut self, ctx: &egui::Context, id: &str, modal: bool, quick: bool) {
        use crate::keys as k;
        let is = |a: &rivet_look::keys::Action| a.id == id;
        if quick && !(is(&k::QUICK_OPEN) || is(&k::QUICK_ACTIONS) || is(&k::CLOSE_WINDOW)) {
            return;
        }
        if is(&k::QUICK_OPEN) && (!modal || quick) {
            self.toggle_spotlight();
        } else if is(&k::QUICK_ACTIONS) && (!modal || quick) {
            self.toggle_actions();
        } else if is(&k::ZEN) && !modal {
            self.toggle_zen();
        } else if is(&k::SPLIT_VIEW) && !modal && !crate::picker::active() {
            self.toggle_split();
        } else if is(&k::OTHER_PANE) && !modal && self.split.is_some() {
            self.focus_pane(!self.split_right);
        } else if is(&k::TERMINAL_MODE) && !modal {
            self.s.terminal = !self.s.terminal;
            self.dirty_settings = true;
        } else if is(&k::LOCATION) {
            self.edit_location();
        } else if is(&k::FILTERS) {
            self.toggle_filters();
        } else if is(&k::SEARCH) {
            self.search_open = true;
            self.search_focus = true;
        } else if is(&k::PREFERENCES) && !crate::picker::active() {
            if self.prefs_open {
                self.prefs_open = false;
            } else {
                self.open_prefs();
            }
        } else if is(&k::KEYBOARD_SHORTCUTS) {
            self.open_keyboard();
        } else if is(&k::CLOSE_WINDOW) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if is(&k::NEW_TAB) {
            self.pending.push(Action::NewTab);
        } else if is(&k::CLOSE_TAB) {
            self.pending.push(Action::CloseTab(self.active));
        } else if is(&k::NEXT_TAB) || is(&k::PREVIOUS_TAB) {
            let n = self.tabs.len();
            if n > 1 {
                self.active = if is(&k::NEXT_TAB) { (self.active + 1) % n } else { (self.active + n - 1) % n };
            }
        } else if is(&k::MOVE_TAB_RIGHT) {
            if self.active + 1 < self.tabs.len() {
                self.tabs.swap(self.active, self.active + 1);
                self.active += 1;
            }
        } else if is(&k::MOVE_TAB_LEFT) {
            if self.active > 0 {
                self.tabs.swap(self.active, self.active - 1);
                self.active -= 1;
            }
        } else if is(&k::STATUS_BAR) {
            self.s.show_statusbar = !self.s.show_statusbar;
            self.dirty_settings = true;
        } else if is(&k::SIDEBAR) {
            self.s.show_sidebar = !self.s.show_sidebar;
            self.dirty_settings = true;
        } else if is(&k::PEEK) {
            self.s.show_peek = !self.s.show_peek;
            self.dirty_settings = true;
        } else if is(&k::MENU_BAR) {
            self.s.show_menubar = !self.s.show_menubar;
            self.dirty_settings = true;
            if !self.s.show_menubar {
                let key = self.s.keys.shown(&k::MENU_BAR);
                self.flash(&if key.is_empty() { t!("flash-menu-bar-hidden").to_string() } else { t!("flash-menu-bar-hidden-key", key = key) });
            }
        } else if !modal {
            self.run_list_key(id);
        }
    }

    /// The actions that work only while the file list has the keyboard.
    fn run_list_key(&mut self, id: &str) {
        use crate::keys as k;
        let is = |a: &rivet_look::keys::Action| a.id == id;
        if is(&k::PREVIEW) {
            let sel = self.tab().selected_entries();
            if let Some(e) = sel.first().filter(|e| sel.len() == 1 && Self::quick_viewable(e)) {
                self.pending.push(Action::QuickView(e.path.clone()));
            }
        } else if is(&k::BACK) {
            self.go_back();
        } else if is(&k::FORWARD) {
            self.go_forward();
        } else if is(&k::UP) {
            self.go_up();
        } else if is(&k::HOME) {
            self.navigate(Location::Dir(places::home()));
        } else if is(&k::RELOAD) {
            self.reload_all();
        } else if is(&k::HIDDEN_FILES) {
            self.s.show_hidden = !self.s.show_hidden;
            self.resort_all();
        } else if is(&k::UNDO) {
            self.pending.push(Action::Undo);
        } else if is(&k::REDO) {
            self.pending.push(Action::Redo);
        } else if is(&k::SELECT_ALL) {
            self.pending.push(Action::SelectAll);
        } else if is(&k::NEW_WINDOW) {
            self.pending.push(Action::NewWindow);
        } else if is(&k::NEW_FOLDER) {
            self.pending.push(Action::NewFolder);
        } else if is(&k::NEW_DOCUMENT) {
            if self.current_dir().is_some() {
                self.pending.push(Action::NewFile(None));
            }
        } else if is(&k::OPEN_IN_TERMINAL) && !places::in_flatpak() {
            if let Some(d) = self.current_dir() {
                self.pending.push(Action::Terminal(d));
            }
        } else if is(&k::COPY_LOCATION) {
            self.pending.push(Action::CopyLocation);
        } else if is(&k::ADD_BOOKMARK) {
            if let Some(d) = self.current_dir() {
                self.pending.push(Action::AddBookmark(d));
            }
        } else if is(&k::ZOOM_IN) {
            self.zoom(1);
        } else if is(&k::ZOOM_OUT) {
            self.zoom(-1);
        } else if is(&k::ZOOM_RESET) {
            self.zoom_reset();
        } else if let Some(v) = [(&k::ICONS, ViewMode::Icons), (&k::LIST, ViewMode::List), (&k::COMPACT, ViewMode::Compact), (&k::COLUMNS, ViewMode::Columns)].into_iter().find(|(a, _)| is(a)).map(|(_, v)| v) {
            self.s.view = v;
            self.dirty_settings = true;
        } else if is(&k::RENAME) {
            let sel = self.tab().selected_paths();
            if sel.len() == 1 {
                self.pending.push(Action::Rename(sel[0].clone()));
            } else if sel.len() > 1 && self.s.bulk_rename && !matches!(self.tab().loc, Location::Trash) {
                self.pending.push(Action::BulkRename(sel));
            }
        } else if is(&k::TRASH) {
            self.pending.push(Action::AskDelete);
        } else if is(&k::DELETE) {
            self.pending.push(Action::Delete);
        } else if is(&k::PROPERTIES) {
            let first = self.tab().selected_paths().first().cloned();
            self.pending.push(Action::Properties(first));
        }
    }

    /// Ctrl+L, Location… and the toolbar's button: type a location, starting from this one.
    fn edit_location(&mut self) {
        self.path_editing = true;
        self.path_focus = true;
        self.path_text = self.current_dir().map(|d| d.display().to_string()).unwrap_or_default();
    }

    // ---------------------------------------------------------------- item interaction

    fn click_item(&mut self, vis_idx: usize, ctx: &egui::Context, resp: &egui::Response) {
        let m = ctx.input(|i| i.modifiers);
        let open_now = if self.s.single_click { resp.clicked() && !m.command && !m.shift } else { resp.double_clicked() };
        let t = &mut self.tabs[self.active];
        let path = t.entries[t.visible[vis_idx]].path.clone();
        if resp.clicked() || (resp.secondary_clicked() && !t.selected.contains(&path)) {
            if m.command && resp.clicked() {
                if !t.selected.remove(&path) {
                    t.selected.insert(path.clone());
                }
                t.anchor = Some(vis_idx);
            } else if m.shift && resp.clicked() {
                let a = t.anchor.unwrap_or(vis_idx);
                let (lo, hi) = if a < vis_idx { (a, vis_idx) } else { (vis_idx, a) };
                t.selected = (lo..=hi).map(|i| t.entries[t.visible[i]].path.clone()).collect();
            } else {
                t.selected.clear();
                t.selected.insert(path.clone());
                t.anchor = Some(vis_idx);
            }
            t.cursor = Some(vis_idx);
        }
        if resp.clicked_by(egui::PointerButton::Middle) {
            self.pending.push(Action::OpenInNewTab(path));
        } else if open_now {
            self.pending.push(Action::Open(path));
        }
    }

    /// Drag source + drop target handling for an item.
    fn dnd_item(&mut self, ctx: &egui::Context, vis_idx: usize, resp: &egui::Response) {
        let t = &self.tabs[self.active];
        let e = &t.entries[t.visible[vis_idx]];
        if resp.drag_started() && !matches!(t.loc, Location::Trash) {
            let payload = if t.selected.contains(&e.path) { t.selected_paths() } else { vec![e.path.clone()] };
            resp.dnd_set_drag_payload(DragFiles(payload));
        }
        if e.is_dir
            && let Some(p) = resp.dnd_release_payload::<DragFiles>()
                && !p.0.contains(&e.path) {
                    let copy = ctx.input(|i| i.modifiers.ctrl);
                    self.pending.push(Action::Transfer(p.0.clone(), e.path.clone(), copy));
                }
    }

    fn drop_highlight(&self, ui: &egui::Ui, rect: Rect, resp: &egui::Response, is_dir: bool) {
        if is_dir && resp.dnd_hover_payload::<DragFiles>().is_some() {
            ui.painter().rect_stroke(rect, r_sm(), Stroke::new(2.0, accent_color(&self.s)), StrokeKind::Inside);
        }
    }

    // ---------------------------------------------------------------- screenshot mode

    fn screenshot_step(&mut self, ctx: &egui::Context) {
        let Some(path) = self.screenshot.clone() else { return };
        // Checks never touch the real clipboard: report what would be copied instead.
        ctx.output_mut(|o| {
            o.commands.retain(|c| match c {
                egui::OutputCommand::CopyText(t) => {
                    println!("copied: {t}");
                    false
                }
                _ => true,
            })
        });
        self.frames += 1;
        ctx.request_repaint();
        // Keep painting even if the compositor reports the window as hidden.
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        if self.shot_done.load(Ordering::Acquire) {
            if std::env::var_os("RIVET_FRAME_STATS").is_some() && self.frame_times.len() > 10 && !self.stats_printed {
                self.stats_printed = true;
                if let Some(f) = self.first_frame_ms {
                    println!("first frame ready {f:.0} ms after start");
                }
                // Skip the first frames (fonts, icons and the folder are loaded then).
                let mut t: Vec<f64> = self.frame_times[10..].to_vec();
                t.sort_by(|a, b| a.partial_cmp(b).unwrap());
                let first: f64 = self.frame_times[..10].iter().sum();
                println!("first 10 frames: {first:.1} ms total; afterwards median {:.2} ms, 95th percentile {:.2} ms per frame", t[t.len() / 2], t[t.len() * 95 / 100]);
            }
            if let Some(d) = self.demo_dir.take() {
                places::remove_demo_dir(&d);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if self.frames >= 120 && !self.shot_requested {
            self.shot_requested = true;
            let done = self.shot_done.clone();
            let ctx2 = ctx.clone();
            ctx.request_screenshot(move |img: Arc<egui::ColorImage>| {
                let [w, h] = img.size;
                let mut buf = Vec::with_capacity(w * h * 4);
                for p in &img.pixels {
                    buf.extend_from_slice(&p.to_srgba_unmultiplied());
                }
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if let Err(e) = image::save_buffer(&path, &buf, w as u32, h as u32, image::ExtendedColorType::Rgba8) {
                    eprintln!("could not save screenshot: {e}");
                }
                done.store(true, Ordering::Release);
                ctx2.request_repaint();
            });
        }
        if self.frames > 900 {
            eprintln!("screenshot timed out");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl eframe::App for RivetApp {
    /// Runs every frame and also while the window is hidden, so a new matugen/GTK
    /// scheme is picked up even when the file manager is in the background.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.keep_session();
        self.plugins_tick(ctx);
        self.unmount_done();
        if let (Some(secs), Some(t)) = (crate::MEASURE_SECS.get(), crate::STARTED.get()) {
            let left = secs - t.elapsed().as_secs_f64();
            if left <= 0.0 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
        }
        // Only when the background watcher saw a change (no polling here).
        if self.watch.take() {
            if self.color_watch.changed() {
                let before = self.palette.clone();
                self.reload_desktop_theme();
                self.apply_visuals(ctx);
                // The look file also holds contrast, motion and text size, which aren't colors.
                if self.palette != before {
                    self.flash(t!("flash-desktop-colors"));
                }
            }
            // Every open folder, including the other pane in split view.
            for t in self.tabs.iter_mut().chain(self.split.as_mut()) {
                // (Thumbnails notice a changed file by its modified time.)
                if t.needs_refresh() {
                    t.reload(&self.mime, &self.s);
                }
            }
            if self.screenshot.is_none() {
                self.mounts = places::mounts();
            }
            self.trash_empty = places::trash_is_empty();
            self.places_checked = Instant::now();
            ctx.request_repaint();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let frame_start = Instant::now();
        let ctx = ui.ctx().clone();
        // Who had the keyboard when this frame's keys came in, before any field lets go of it.
        let typed = self.typing(&ctx);
        let menu_open = egui::Popup::is_any_open(&ctx);
        // Test hook: RIVET_CRASH_TEST=1 panics on the third frame (to check crash reports).
        if self.frames == 3 && std::env::var_os("RIVET_CRASH_TEST").is_some() {
            panic!("Crash test (RIVET_CRASH_TEST)");
        }
        self.apps_ready(&ctx);
        self.system_clipboard(&ctx, frame);
        // Split view: a press in a pane makes it the active one first.
        self.split_follow_pointer(&ctx);
        set_square(self.s.terminal);
        self.apply_font(&ctx);
        self.apply_visuals(&ctx);
        self.sync_builtin_icons(&ctx);
        self.housekeeping(&ctx);
        // Closing stops copies and moves partway: ask first.
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && !self.ops.is_empty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.dialog = Dialog::ConfirmClose;
        }
        // The menus on the panel: what was chosen there runs here, and F10 opens them there.
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));

        if !self.s.decorations {
            self.window_resize_edges(&ctx);
        }
        self.header(ui, &ctx);
        // Answering another app's Open / Save: a title across the top, its bar along the bottom.
        self.picker_header(ui, &ctx);
        self.picker_bar(ui, &ctx);
        let zen = self.s.zen;
        // What's left below the title bar: Zen mode's panels slide in at its edges.
        let zen_area = ui.available_rect_before_wrap();
        // Toolbar and status bar can each sit at the top or the bottom. Panels added first sit
        // nearer the window edge: at the top the toolbar comes first, at the bottom the status
        // bar is outermost with the toolbar stacked just above it.
        let status = self.s.show_statusbar;
        let both_bottom = status && self.s.toolbar_bottom && !self.s.statusbar_top;
        if zen {
            // No bars: the files fill the window.
        } else if both_bottom {
            self.status_bar(ui, &ctx);
            self.flat_buttons = false;
            self.toolbar(ui, &ctx);
        } else {
            self.toolbar(ui, &ctx);
            if status {
                self.status_bar(ui, &ctx);
                self.flat_buttons = false;
            }
        }
        if self.s.show_sidebar && !zen {
            self.sidebar(ui, &ctx);
        }
        if self.s.show_peek && !zen {
            self.peek_panel(ui, &ctx);
        } else if !self.s.show_peek {
            self.peek.stop();
        }
        // Added after the sidebar, so the tab strip starts where the sidebar ends.
        if self.tabs.len() > 1 {
            self.tab_bar(ui, &ctx);
        }
        let cols = self.file_area(ui, &ctx);
        if zen {
            self.zen_overlays(&ctx, zen_area);
        }
        // A dialog answered by Return keeps it: the file view behind would open the selection.
        let asking = !matches!(self.dialog, Dialog::None) || self.connect_ask.is_some() || self.pick_confirm.is_some();
        self.dialogs(&ctx);
        self.window_rects.clear();
        if self.prefs_open {
            self.prefs_window(&ctx);
        }
        self.properties_windows(&ctx);
        self.net_poll();
        self.connect_dialog(&ctx);
        // The Filters panel drops down over the files.
        self.filters_popover(&ctx);
        // Preview draws over everything else and takes the arrow keys while open.
        self.quick_view(&ctx);
        // Quick Open: the jump-anywhere bar (Ctrl+P).
        self.spotlight(&ctx);
        // Quick Actions: every command and option, searchable (Ctrl+Shift+P).
        self.quick_actions(&ctx);
        // The last click decides whether the keyboard belongs to a window or the file view.
        if let Some(p) = ctx.input(|i| if i.pointer.any_pressed() { i.pointer.interact_pos() } else { None }) {
            self.window_focus = self.window_rects.iter().any(|r| r.contains(p));
            self.prefs_focus = self.prefs_open && self.prefs_rect.is_some_and(|r| r.contains(p));
        }
        if !self.prefs_open {
            self.prefs_focus = false;
            self.prefs_rect = None;
        }
        if self.window_rects.is_empty() {
            self.window_focus = false;
        }
        if asking {
            rivet_look::widgets::spend_return(&ctx);
        }
        self.keyboard(&ctx, cols, typed, asking || menu_open);
        self.drag_overlay(&ctx);
        self.process_actions(&ctx);

        if self.dirty_settings && self.screenshot.is_none() && !crate::measuring() && !crate::picker::active() {
            // A picker window's size isn't the main window's.
            if let Some(r) = ctx.input(|i| i.viewport().inner_rect).filter(|_| !crate::picker::active()) {
                self.s.window_w = r.width();
                self.s.window_h = r.height();
            }
            self.s.save(&self.saved_settings);
            self.saved_settings = self.s.clone();
            self.dirty_settings = false;
        }
        if self.screenshot.is_some() {
            self.frame_times.push(frame_start.elapsed().as_secs_f64() * 1000.0);
            if self.first_frame_ms.is_none() {
                self.first_frame_ms = crate::STARTED.get().map(|t| t.elapsed().as_secs_f64() * 1000.0);
            }
        }
        self.screenshot_step(&ctx);
    }

    /// Test hook for screenshots: RIVET_CLICKS="x,y@frame;x,y@frame" clicks there.
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        // A drag handed to the desktop has ended: the button went up out of the window's sight.
        if std::mem::take(&mut self.inject_release) {
            raw.events.push(egui::Event::PointerButton {
                pos: self.last_pointer.unwrap_or_default(),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            });
        }
        if self.screenshot.is_none() {
            return;
        }
        let Ok(list) = std::env::var("RIVET_CLICKS") else { return };
        for item in list.split(';') {
            let Some((xy, f)) = item.split_once('@') else { continue };
            // "hX,Y@N" only moves the pointer there (hover) from frame N on.
            if let Some(rest) = xy.trim().strip_prefix('h') {
                if let (Some((x, y)), Ok(f)) = (rest.split_once(','), f.trim().parse::<u32>())
                    && let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>())
                        && self.frames + 1 >= f {
                            raw.events.push(egui::Event::PointerMoved(Pos2::new(x, y)));
                        }
                continue;
            }
            // "left@N" / "right@N" / "up@N" / "down@N" / "enter@N" / "tab@N" press that key at frame N.
            if matches!(xy.trim(), "left" | "right" | "up" | "down" | "enter" | "tab" | "esc" | "f3" | "f6") {
                if let Ok(f) = f.trim().parse::<u32>()
                    && self.frames + 1 == f {
                        let key = match xy.trim() {
                            "left" => egui::Key::ArrowLeft,
                            "right" => egui::Key::ArrowRight,
                            "tab" => egui::Key::Tab,
                            "up" => egui::Key::ArrowUp,
                            "down" => egui::Key::ArrowDown,
                            "esc" => egui::Key::Escape,
                            "f3" => egui::Key::F3,
                            "f6" => egui::Key::F6,
                            _ => egui::Key::Enter,
                        };
                        raw.events.push(egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() });
                    }
                continue;
            }
            // "key:ctrl+shift+n@N" presses that key (egui key names; ctrl / shift / alt) at frame N.
            if let Some(spec) = xy.trim().strip_prefix("key:") {
                // The modifiers go up again the frame after.
                if let Ok(f) = f.trim().parse::<u32>()
                    && self.frames + 1 == f + 1
                    && spec.contains('+')
                {
                    raw.events.push(egui::Event::ModifiersChanged(egui::Modifiers::default()));
                }
                if let Ok(f) = f.trim().parse::<u32>()
                    && self.frames + 1 == f
                {
                    let mut modifiers = egui::Modifiers::default();
                    let mut name = "";
                    for part in spec.split('+') {
                        match part.to_lowercase().as_str() {
                            "ctrl" => {
                                modifiers.ctrl = true;
                                modifiers.command = true;
                            }
                            "shift" => modifiers.shift = true,
                            "alt" => modifiers.alt = true,
                            _ => name = part,
                        }
                    }
                    let up = name.to_uppercase();
                    let key = egui::Key::from_name(name).or_else(|| egui::Key::from_name(&up)).or_else(|| {
                        let mut c = name.chars();
                        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).and_then(|n| egui::Key::from_name(&n))
                    });
                    if let Some(key) = key {
                        raw.events.push(egui::Event::ModifiersChanged(modifiers));
                        raw.events.push(egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers });
                    }
                }
                continue;
            }
            // "type:TEXT@N" types TEXT at frame N.
            if let Some(text) = xy.trim().strip_prefix("type:") {
                if let Ok(f) = f.trim().parse::<u32>()
                    && self.frames + 1 == f {
                        raw.events.push(egui::Event::Text(text.to_string()));
                    }
                continue;
            }
            // "paste@N" pastes at frame N (what Rivet copied last; checks have no real clipboard).
            if xy.trim() == "paste" {
                if let Ok(f) = f.trim().parse::<u32>()
                    && self.frames + 1 == f
                {
                    raw.events.push(egui::Event::Paste(self.clipboard_text.clone()));
                }
                continue;
            }
            // "copy@N" sends Ctrl+C at frame N.
            if xy.trim() == "copy" {
                if let Ok(f) = f.trim().parse::<u32>()
                    && self.frames + 1 == f {
                        let m = egui::Modifiers::COMMAND;
                        raw.events.push(egui::Event::Key { key: egui::Key::C, physical_key: None, pressed: true, repeat: false, modifiers: m });
                        raw.events.push(egui::Event::Copy);
                    }
                continue;
            }
            // "r" in front means a right click: "r400,300@5".
            let (button, xy) = match xy.trim().strip_prefix('r') {
                Some(rest) => (egui::PointerButton::Secondary, rest),
                None => (egui::PointerButton::Primary, xy),
            };
            let Some((x, y)) = xy.split_once(',') else { continue };
            let (Ok(x), Ok(y), Ok(f)) = (x.trim().parse::<f32>(), y.trim().parse::<f32>(), f.trim().parse::<u32>()) else { continue };
            let pos = Pos2::new(x, y);
            if self.frames + 1 == f {
                raw.events.push(egui::Event::PointerMoved(pos));
                raw.events.push(egui::Event::PointerButton { pos, button, pressed: true, modifiers: Default::default() });
            } else if self.frames + 1 == f + 1 {
                raw.events.push(egui::Event::PointerButton { pos, button, pressed: false, modifiers: Default::default() });
            } else if self.frames + 1 > f + 1 {
                raw.events.push(egui::Event::PointerMoved(pos));
            }
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.screenshot.is_none() && !crate::measuring() {
            self.s.save(&self.saved_settings);
        }
        if let Some(d) = self.demo_dir.take() {
            places::remove_demo_dir(&d);
        }
    }
}

impl RivetApp {
    /// The desktop's clipboard and drags out of the window (Wayland; see wlclip.rs).
    fn system_clipboard(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        if self.screenshot.is_some() || crate::picker::active() {
            return;
        }
        if !self.wl_started {
            self.wl_started = true;
            use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle};
            if let (Ok(d), Ok(w)) = (frame.display_handle(), frame.window_handle())
                && let (RawDisplayHandle::Wayland(d), RawWindowHandle::Wayland(w)) = (d.as_raw(), w.as_raw())
            {
                crate::wlclip::start(d.display.as_ptr(), w.surface.as_ptr(), ctx.clone());
                rivet_kit::wldrop::start(d.display.as_ptr(), w.surface.as_ptr(), ctx.clone());
            }
        }
        // Another app copied something since: Rivet's own copy is no longer the one to paste.
        if self.clipboard.is_some() && crate::wlclip::available() && !crate::wlclip::still_ours() {
            self.clipboard = None;
        }
        // Files read from another app's copy arrived.
        if let Some((files, cut)) = crate::wlclip::take_pasted()
            && let Some(dest) = self.paste_target.take()
            && !files.is_empty()
        {
            self.start_op(if cut { OpKind::Move } else { OpKind::Copy }, files, Some(dest));
        }
        // A drag of files leaving the window becomes the desktop's drag, for other apps.
        if let Some(p) = ctx.input(|i| i.pointer.latest_pos()) {
            self.last_pointer = Some(p);
        }
        if self.drag_out.is_none()
            && let Some(files) = egui::DragAndDrop::payload::<DragFiles>(ctx)
        {
            // Out of the window: the pointer is past its edge (Wayland keeps reporting it during a
            // drag) or the window lost it.
            let outside = ctx.input(|i| {
                let gone = !i.pointer.has_pointer();
                let past = i.pointer.latest_pos().is_none_or(|p| !i.content_rect().shrink(2.0).contains(p));
                (gone || past) && i.pointer.primary_down()
            });
            if outside && crate::wlclip::drag(files.0.clone()) {
                self.drag_out = Some(files.0.clone());
                egui::DragAndDrop::clear_payload(ctx);
            }
        }
        if self.drag_out.is_some() && crate::wlclip::drag_ended() {
            self.drag_out = None;
            self.inject_release = true;
            ctx.request_repaint();
        }
    }
}

/// How an unmount ended.
enum Unmounted {
    Done,
    /// The person closed the password window.
    Dismissed,
    Failed,
}

/// Unmount a drive through UDisks, which asks for a password when the system wants one (and works
/// from inside the Flatpak), else with `umount`, for what UDisks doesn't manage, such as network
/// shares in fstab.
fn unmount(device: &str, path: &Path) -> Unmounted {
    match unmount_udisks(device) {
        Ok(()) => return Unmounted::Done,
        Err(zbus::Error::MethodError(name, _, _)) if name.as_str() == "org.freedesktop.UDisks2.Error.NotAuthorizedDismissed" => return Unmounted::Dismissed,
        Err(_) => {}
    }
    let ok = std::process::Command::new("umount").arg(path).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success());
    if ok { Unmounted::Done } else { Unmounted::Failed }
}

/// Ask UDisks to unmount the filesystem on `device`, over the system bus.
fn unmount_udisks(device: &str) -> zbus::Result<()> {
    use std::collections::HashMap;
    use zbus::zvariant::{OwnedObjectPath, Value};
    const SERVICE: &str = "org.freedesktop.UDisks2";
    let bus = zbus::blocking::Connection::system()?;
    let manager = zbus::blocking::Proxy::new(&bus, SERVICE, "/org/freedesktop/UDisks2/Manager", "org.freedesktop.UDisks2.Manager")?;
    let spec = HashMap::from([("path", Value::from(device))]);
    let found: Vec<OwnedObjectPath> = manager.call("ResolveDevice", &(spec, HashMap::<&str, Value>::new()))?;
    let Some(block) = found.into_iter().next() else { return Err(zbus::Error::Failure(format!("UDisks knows no {device}"))) };
    let filesystem = zbus::blocking::Proxy::new(&bus, SERVICE, block, "org.freedesktop.UDisks2.Filesystem")?;
    filesystem.call("Unmount", &(HashMap::<&str, Value>::new(),))
}
