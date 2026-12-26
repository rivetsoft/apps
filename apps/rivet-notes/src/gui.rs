//! The Rivet Notes window: the vault's notes by folder or by tag on the left, the open note
//! (its properties from the frontmatter, then its text) on the right. Built on the Rivet
//! apps' shared look: theme and desktop colors, icons, fonts, in-app windows.

mod asks;
mod draw;
mod graph_view;
mod headings;
mod journal;

pub(crate) use journal::parse_target;
mod live_edit;
mod peek;
mod plugins;
mod prefs;
mod props;
mod quick;
mod read;
mod resolve;
mod share;
mod spelling;
mod templates;
mod todos;
mod zen;
mod zoom;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use eframe::egui::{self, Key, KeyboardShortcut, Modifiers, Vec2};
use rivet_look::icons::{self, IconTheme};
use rivet_look::keys::Scope;
use rivet_look::live::{Choice, LiveLook};
use rivet_look::windows;

use crate::keys;
use rivet_i18n::t;
use crate::settings::{Browse, Settings};
use crate::vault::{self, Frontmatter, Note, Value};

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-notes", retro: include_str!("../data/rivet-notes.svg"), modern: include_str!("../data/rivet-notes-modern.svg") };

/// The open note, as it's being edited.
/// A note linking to the open one: its file, its title, and the lines the links are on.
pub(super) type Backlink = (PathBuf, String, Vec<String>);

/// What links to the open note: whole notes, then each block links point at.
#[derive(Clone, Default)]
pub(super) struct Backlinks {
    /// How many notes link here.
    count: usize,
    notes: Vec<Backlink>,
    blocks: Vec<BlockLinks>,
}

/// The notes linking to one block of the open note.
#[derive(Clone)]
pub(super) struct BlockLinks {
    /// The section a link names it by.
    section: String,
    /// Its first line.
    label: String,
    code: bool,
    from: Vec<Backlink>,
}

struct Doc {
    path: PathBuf,
    fm: Option<Frontmatter>,
    body: String,
    dirty: bool,
    /// When it was last changed (seconds, the window's clock), for saving after a pause.
    edited_at: f64,
    /// The file's date when read or saved (to notice changes made elsewhere).
    disk: Option<std::time::SystemTime>,
    /// The file's text when read or saved: what a change made elsewhere is merged against, and
    /// the frontmatter written back as it was.
    read: String,
    /// The text was replaced since the editor last showed it, so its undo history is another
    /// text's.
    fresh: bool,
    saved_at: Option<String>,
    /// A property being added: its name.
    new_prop: Option<String>,
    /// The new property's type.
    new_type: crate::props::PropType,
    /// What's being typed into each list or tags property's "add" box.
    item_input: std::collections::HashMap<String, String>,
    /// Each property's type (worked out once, or chosen from its menu).
    types: Vec<(String, crate::props::PropType)>,
    /// A property being renamed: its row and the new name.
    renaming: Option<(usize, String)>,
    /// The properties block is open (not folded).
    props_open: bool,
    /// Where a property is being added or renamed: the note's Properties block or Peek's.
    prop_place: props::Place,
    /// Live mode: the line being edited and the heading level it had when the cursor came to
    /// it (kept until the cursor leaves, so the line doesn't change under the typing).
    live_held: Option<(usize, u8)>,
    /// Live mode: where the check boxes were drawn last frame, and the byte each ticks.
    live_boxes: Vec<(egui::Rect, live_edit::Hit)>,
    /// Checks: the note's text as last laid out, and where.
    #[cfg(test)]
    laid: Option<(std::sync::Arc<egui::Galley>, egui::Pos2)>,
    /// A press on one of those: the text's caret and whether it had the keyboard, put back
    /// every frame until the button comes up, so the release doesn't click into the text.
    live_hold: Option<(Option<egui::text_edit::TextEditState>, bool)>,
    /// The title while it's being edited in the heading.
    title_buf: Option<String>,
    /// A block of lines being dragged by its handle: its first and last line.
    line_drag: Option<(usize, usize)>,
    /// The line handle last shown: its block and where it is (kept while it's pressed).
    grip: Option<(usize, usize, egui::Rect)>,
    /// A line a link led to, lit up from this time (the window's clock).
    flash: Option<(usize, f64)>,
    /// A line to scroll to once it's laid out.
    scroll_to: Option<usize>,
    /// How far down the note is scrolled, as last drawn.
    scroll: f32,
    /// A scroll position to go back to, and how many more frames to try (a note just opened
    /// is laid out on its first).
    restore_scroll: Option<(f32, u8)>,
    /// The journal bullet the note is zoomed into, by key (as its fold is kept).
    zoom: Option<String>,
    /// A heading the caret is on: its line and its words when the caret came to it, so links
    /// to it can follow a rename when the caret leaves.
    heading_edit: Option<(usize, String)>,
    /// The selected node: the line of the journal bullet whose dot was clicked. While one is
    /// selected the text gives up the keyboard (its caret is kept), and Up, Down, Esc and the
    /// menu key act on the node.
    node: Option<usize>,
    /// Checks: the hovered node and the guides drawn last frame.
    #[cfg(test)]
    nodes: live_edit::Nodes,
}

/// An editing command from the text's right-click menu, carried out on the next frame (once
/// the text has the keyboard again).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum EditCmd {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    SelectAll,
}

enum Prompt {
    NewNote {
        folder: String,
        title: String,
    },
    NewFolder {
        parent: String,
        name: String,
    },
    Rename {
        path: PathBuf,
        name: String,
    },
    Delete(PathBuf),
    /// Open a folder as a vault: the path being typed.
    /// The open note changed on disk while it had unsaved changes.
    Conflict,
}

pub struct NotesApp {
    s: Settings,
    look: LiveLook,
    icons: IconTheme,
    app_icon: Option<egui::TextureHandle>,
    vault: Option<PathBuf>,
    notes: Vec<Note>,
    folders: Vec<String>,
    scanned_at: f64,
    doc: Option<Doc>,
    search: String,
    /// The folder new notes go in (vault-relative).
    current_folder: String,
    prompt: Option<Prompt>,
    note_msg: Option<(String, bool)>,
    /// A link to another app's kind of address, waiting on the person's answer.
    link_ask: Option<read::LinkAsk>,
    /// Plugins: their panels, commands and templates (docs/extensions.md).
    plugins: plugins::Plugins,
    prefs_open: bool,
    prefs_win: windows::WinState,
    prefs_page: prefs::Page,
    about_open: bool,
    /// Share by link, for a note in a vault that syncs with Burrow Bubble.
    share: Option<share::SharePanel>,
    shot: Option<rivet_kit::Shot>,
    /// Spell checking in the editor.
    spelling: spelling::Spelling,
    /// The menus on a panel (Rivet Shell's app menu), when one shows them.
    pub(super) appmenu: rivet_menu::AppMenu,
    /// The desktop's folder picker, open on a thread to choose a vault.
    chooser: rivet_look::chooser::Chooser<()>,
    edit_cmd: Option<EditCmd>,
    /// The window title shown (it names the vault).
    title: String,
    /// Installed font families, for Preferences (listed once, when first needed).
    families: Option<(Vec<String>, Vec<String>)>,
    /// The reading view, when open.
    reading: Option<read::Reading>,
    /// A format chosen from a menu, applied to the editor's selection next frame.
    pending_fmt: Option<rivet_md::format::Fmt>,
    /// Where the selection's format bar was last drawn (kept up while the pointer is on it).
    fmt_bar: Option<egui::Rect>,
    /// The note's page inside the window (for a centered column's margins).
    page_rect: egui::Rect,
    /// Quick Open or Quick Actions, while one is up.
    quick: Option<(quick::QuickKind, rivet_look::quick::QuickPanel)>,
    /// Bumped whenever the list of notes changes (to know when backlinks need working out).
    notes_gen: u64,
    /// Note suggestions after `[[`: the highlighted one, where a dismissed list started, and a
    /// clicked suggestion waiting to go in (where its name starts and ends, and the name).
    link_sel: usize,
    link_hide: Option<usize>,
    link_pending: Option<(usize, usize, draw::Sugg)>,
    /// The slash menu: the highlighted item, where a dismissed menu's `/` was, and a clicked
    /// item waiting to go in (the `/`, the end of what's typed, the item).
    slash_sel: usize,
    slash_hide: Option<usize>,
    slash_pending: Option<(usize, usize, crate::slash::Kind)>,
    /// The Todos page is showing (instead of a note).
    todo_page: bool,
    todo_view: todos::TodoView,
    /// A super todo's popover, and a line whose popover should open once it's laid out.
    task_pop: Option<todos::TaskPop>,
    task_pop_line: Option<usize>,
    /// The note text's cursor (character) as of the last frame.
    caret_state: Option<(egui::Id, usize)>,
    /// Pictures shown in notes (live mode), by file.
    note_images: std::collections::HashMap<PathBuf, Option<egui::TextureHandle>>,
    /// The check's test drop happened.
    drop_done: bool,
    /// The Wayland drop listener was started.
    wl_drops_started: bool,
    /// The window was kept open once because the note couldn't be saved.
    close_refused: bool,
    /// The open note's backlinks: for which note and list, and the notes with their lines.
    backlinks: Option<(PathBuf, u64, Backlinks)>,
    /// Rivet Notes crashed last time: the report, shown once.
    crash: Option<Box<rivet_look::crash::Notice>>,
    /// Riveting's memory folder, while Notes asks whether to add it as a vault.
    memories_offer: Option<PathBuf>,
    /// Burrow Bubble: pairing, and syncing the vaults whose switch is on.
    pub(crate) cloud: crate::cloud::Ui,
    /// The vault's conflict copies, found on each scan.
    conflicts: Vec<crate::conflicts::Conflict>,
    /// A note and its copy side by side, in place of the note, while the person chooses.
    comparing: Option<crate::conflicts::Compare>,
    /// What the last resolution did, shown with Undo for a few seconds.
    resolved: Option<resolve::Notice>,
    /// The window's clock as of the last frame, in seconds.
    clock: f64,
    /// Which journal bullets are folded, in every note.
    folds: crate::folds::Folds,
    /// The open note's bullets other notes link to (for which note and list).
    bullet_links: Option<(PathBuf, u64, std::collections::HashMap<String, Vec<String>>)>,
    /// The open note's links to blocks, with what each shows on hover (None: it's gone), for
    /// the vault's state and the links they were worked out for.
    link_cards: Option<journal::LinkCards>,
    /// Start a journal block at the caret on the next frame (chosen from a menu).
    journal_pending: bool,
    /// Copy Block Link's key was pressed: the note's text makes the link where the caret is.
    block_link_pending: bool,
    /// The places the window has been, for Ctrl+[ (back) and Ctrl+] (forward).
    back: Vec<zoom::Place>,
    forward: Vec<zoom::Place>,
    /// Going back or forward: the move isn't recorded as a new place.
    going: bool,
    /// Where a template put the caret: the note, and a byte in its text.
    caret_at: Option<(PathBuf, usize)>,
    /// The Graph page is showing (instead of a note), and its state, kept while it's closed.
    graph_open: bool,
    graph: graph_view::GraphPage,
    /// Peek's Graph card.
    peek_graph: graph_view::GraphView,
    /// Zen mode, while it's on (for this session only).
    zen: Option<zen::Zen>,
}

const SAVE_AFTER: f64 = 1.0;

impl NotesApp {
    pub fn new(_cc: &eframe::CreationContext, open: Option<PathBuf>, screenshot: Option<PathBuf>) -> NotesApp {
        let checking = screenshot.is_some();
        if checking {
            crate::settings::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        let mut s = if checking { Settings::default() } else { Settings::load() };
        // Test hooks for checks.
        // Test hook: RIVET_NOTES_CLOUD=ai lists Work, Journal and Rivet memories as vaults too.
        if checking && std::env::var("RIVET_NOTES_CLOUD").as_deref() == Ok("ai") {
            s.vaults.extend(["/home/you/Notes/Work".into(), "/home/you/Notes/Journal".into(), vault::rivet_memories()]);
        }
        if let Ok(v) = std::env::var("RIVET_NOTES_BROWSE") {
            s.layout = match v.as_str() {
                "tags" => crate::layout::Layout::tabs(Browse::Tags),
                "below" => crate::layout::Layout::stacked(),
                _ => crate::layout::Layout::tabs(Browse::Folders),
            };
        }
        // Test hook: RIVET_NOTES_FONTS=ui|editor|mono (family names, empty for the default).
        if let Ok(f) = std::env::var("RIVET_NOTES_FONTS") {
            let mut it = f.split('|').map(str::to_string);
            s.ui_font = it.next().unwrap_or_default();
            s.editor_font = it.next().unwrap_or_default();
            s.mono_font = it.next().unwrap_or_default();
        }
        // Test hook: RIVET_NOTES_SYSTEM_ICONS uses the desktop's icon theme.
        if std::env::var_os("RIVET_NOTES_SYSTEM_ICONS").is_some() {
            s.builtin_icons = false;
        }
        // Test hooks: RIVET_NOTES_PEEK opens Peek; RIVET_NOTES_WIDTH=centered|full.
        // Test hook: RIVET_NOTES_NO_CRUMBS hides the breadcrumb bar.
        if std::env::var_os("RIVET_NOTES_NO_CRUMBS").is_some() {
            s.show_breadcrumbs = false;
        }
        // Test hook: RIVET_NOTES_DAILY turns the daily notes module on.
        if std::env::var_os("RIVET_NOTES_DAILY").is_some() {
            s.daily_notes = true;
        }
        // Test hook: RIVET_NOTES_DAILY_TEMPLATE=NAME makes daily notes from that template.
        if let Ok(t) = std::env::var("RIVET_NOTES_DAILY_TEMPLATE") {
            s.daily_template = t;
        }
        // Test hook: RIVET_NOTES_JOURNAL turns the journal blocks module on.
        if std::env::var_os("RIVET_NOTES_JOURNAL").is_some() {
            s.journal_blocks = true;
        }
        // Test hook: RIVET_NOTES_TODOS turns super todos on (=page also opens the Todos page).
        if std::env::var_os("RIVET_NOTES_TODOS").is_some() {
            s.super_todos = true;
        }
        // Test hook: RIVET_NOTES_QUICK=open|actions[:query] opens a quick panel (applied below).
        // Test hook: RIVET_NOTES_NO_STATUS hides the status bar.
        if std::env::var_os("RIVET_NOTES_NO_STATUS").is_some() {
            s.show_statusbar = false;
        }
        // Test hook: RIVET_NOTES_NO_PROPS hides the properties.
        if std::env::var_os("RIVET_NOTES_NO_PROPS").is_some() {
            s.show_properties = false;
        }
        // Test hook: RIVET_NOTES_LIVE turns live mode on.
        if std::env::var_os("RIVET_NOTES_LIVE").is_some() {
            s.live_mode = true;
        }
        if std::env::var_os("RIVET_NOTES_PEEK").is_some() {
            s.show_peek = true;
        }
        // Test hook: RIVET_NOTES_HEADINGS colors the headings.
        if std::env::var_os("RIVET_NOTES_HEADINGS").is_some() {
            s.colored_headings = true;
        }
        match std::env::var("RIVET_NOTES_WIDTH").as_deref() {
            Ok("centered") => s.centered = true,
            Ok("full") => s.centered = false,
            _ => {}
        }
        match std::env::var("RIVET_NOTES_THEME").as_deref() {
            Ok("light") => (s.look.mode, s.look.follow_desktop_colors) = (rivet_look::theme::Mode::Light, false),
            Ok("dark") => (s.look.mode, s.look.follow_desktop_colors) = (rivet_look::theme::Mode::Dark, false),
            _ => {}
        }
        let mut app = NotesApp {
            s,
            look: LiveLook::new(),
            icons: IconTheme::new(&icons::detect_system_theme()),
            app_icon: None,
            vault: None,
            notes: Vec::new(),
            folders: Vec::new(),
            scanned_at: 0.0,
            doc: None,
            search: String::new(),
            current_folder: String::new(),
            prompt: None,
            note_msg: None,
            link_ask: None,
            plugins: plugins::Plugins::new(checking, Some(_cc.egui_ctx.clone())),
            prefs_open: std::env::var_os("RIVET_NOTES_PREFS").is_some(),
            prefs_win: windows::WinState::new(20, Vec2::new(800.0, 620.0)),
            // Test hook: RIVET_NOTES_PREFS=editor opens that page.
            prefs_page: prefs::Page::from_name(&std::env::var("RIVET_NOTES_PREFS").unwrap_or_default()),
            about_open: false,
            share: None,
            // Screenshots: RIVET_APPMENU=1 draws the window as it is with its menus on the panel.
            appmenu: match &screenshot {
                Some(_) if std::env::var("RIVET_APPMENU").as_deref() == Ok("1") => rivet_menu::AppMenu::shown_for_check(),
                Some(_) => rivet_menu::AppMenu::inert(),
                None => rivet_menu::AppMenu::start(),
            },
            shot: screenshot.map(rivet_kit::Shot::new),
            spelling: spelling::Spelling::new(checking),
            chooser: Default::default(),
            edit_cmd: None,
            title: String::new(),
            families: None,
            reading: None,
            pending_fmt: None,
            fmt_bar: None,
            page_rect: egui::Rect::NOTHING,
            quick: None,
            notes_gen: 0,
            link_sel: 0,
            link_hide: None,
            link_pending: None,
            slash_sel: 0,
            slash_hide: None,
            slash_pending: None,
            todo_page: false,
            todo_view: Default::default(),
            task_pop: None,
            task_pop_line: None,
            caret_state: None,
            note_images: Default::default(),
            drop_done: false,
            wl_drops_started: false,
            close_refused: false,
            backlinks: None,
            // Test hook: RIVET_NOTES_CRASH shows the newest crash report.
            crash: if checking { std::env::var_os("RIVET_NOTES_CRASH").and_then(|_| rivet_look::crash::Notice::latest(crate::CRASH)).map(Box::new) } else { rivet_look::crash::Notice::unseen(crate::CRASH).map(Box::new) },
            // Test hook: RIVET_NOTES_MEMORIES=offer asks to add Rivet memories as a vault; any value
            // shows Add Rivet Memories on the Vaults page.
            conflicts: Vec::new(),
            comparing: None,
            resolved: None,
            clock: 0.0,
            folds: if checking { crate::folds::Folds::default() } else { crate::folds::Folds::load(crate::folds::Folds::path()) },
            bullet_links: None,
            link_cards: None,
            journal_pending: false,
            block_link_pending: false,
            back: Vec::new(),
            forward: Vec::new(),
            going: false,
            caret_at: None,
            graph_open: false,
            graph: Default::default(),
            peek_graph: Default::default(),
            zen: None,
            memories_offer: if checking { std::env::var("RIVET_NOTES_MEMORIES").ok().filter(|v| v == "offer").map(|_| vault::rivet_memories()) } else { None },
            cloud: if checking {
                crate::cloud::Ui::sample()
            } else {
                let ctx = _cc.egui_ctx.clone();
                crate::cloud::Ui::live(move || ctx.request_repaint())
            },
        };
        // Riveting keeps its Rivets' memories as notes: ask once whether to add them as a vault.
        let memories = vault::rivet_memories();
        if !checking && !app.s.memories_asked && memories.is_dir() && !app.s.vaults.iter().any(|v| vault::is_rivet_memories(v)) {
            app.memories_offer = Some(memories);
        }
        let start = open.or_else(|| app.s.vaults.iter().find(|p| p.is_dir()).cloned());
        if let Some(v) = start {
            app.open_vault(v);
        }
        // A note to start on: `--note` on the command line (RIVET_NOTES_OPEN for checks).
        if let Some(rel) = std::env::var("RIVET_NOTES_OPEN").ok().or_else(|| crate::START_NOTE.get().cloned())
            && let Some(v) = &app.vault
        {
            let p = v.join(rel);
            app.open_note(&p);
        }
        // A note named on the command line (a file address may name a bullet: `#^abc123`).
        if let Some((p, section)) = crate::START_FILE.get().cloned() {
            app.open_note(&p);
            if let Some(s) = section {
                app.show_section(&s, false);
            }
        }
        // Test hooks for checks: RIVET_NOTES_FOLD=words|words folds the journal bullets with those
        // words; RIVET_NOTES_REVEAL=^id shows a bullet as a link to it would.
        if checking
            && let Ok(f) = std::env::var("RIVET_NOTES_FOLD")
            && let Some(d) = app.doc.as_ref()
        {
            let want: Vec<&str> = f.split('|').collect();
            let lines: Vec<&str> = d.body.split('\n').collect();
            let all = crate::outline::bullets(&d.body);
            let keys = crate::outline::keys(&d.body, &all);
            for (b, k) in all.iter().zip(&keys) {
                if b.children && want.contains(&crate::outline::words(lines[b.line], b)) {
                    app.folds.set(&d.path, k, true, b.collapsed);
                }
            }
        }
        if checking && let Ok(r) = std::env::var("RIVET_NOTES_REVEAL") {
            app.reveal(&r);
        }
        // RIVET_NOTES_ZOOM=words zooms into the journal bullet with those words.
        if checking
            && let Ok(w) = std::env::var("RIVET_NOTES_ZOOM")
            && let Some(d) = app.doc.as_mut()
        {
            let lines: Vec<&str> = d.body.split('\n').collect();
            let all = crate::outline::bullets(&d.body);
            if let Some(b) = all.iter().find(|b| crate::outline::words(lines[b.line], b) == w) {
                d.zoom = zoom::key_at(&d.body, b.line);
            }
        }
        // RIVET_NOTES_NODE=words selects the journal bullet with those words, as a click on its dot does.
        if checking
            && let Ok(w) = std::env::var("RIVET_NOTES_NODE")
            && let Some(d) = app.doc.as_mut()
        {
            let lines: Vec<&str> = d.body.split('\n').collect();
            d.node = crate::outline::bullets(&d.body).into_iter().find(|b| crate::outline::words(lines[b.line], b) == w).map(|b| b.line);
        }
        // Test hook for checks: RIVET_NOTES_SELECT=A,B selects those characters in the note's text.
        if let Some((a, b)) = std::env::var("RIVET_NOTES_SELECT").ok().and_then(|v| {
            let (a, b) = v.split_once(',')?;
            Some((a.trim().parse::<usize>().ok()?, b.trim().parse::<usize>().ok()?))
        }) {
            let id = egui::Id::unique("note-body");
            let mut st = egui::TextEdit::load_state(&_cc.egui_ctx, id).unwrap_or_default();
            st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(a), egui::text::CCursor::new(b))));
            st.store(&_cc.egui_ctx, id);
            _cc.egui_ctx.memory_mut(|m| m.request_focus(id));
        }
        // Test hook for checks: RIVET_NOTES_NEW opens the New Note (or =folder, New Folder) question.
        match std::env::var("RIVET_NOTES_NEW").as_deref() {
            Ok("folder") => app.prompt = Some(Prompt::NewFolder { parent: app.current_folder.clone(), name: String::new() }),
            Ok(_) => app.prompt = Some(Prompt::NewNote { folder: app.current_folder.clone(), title: String::new() }),
            Err(_) => {}
        }
        // Test hook for checks: RIVET_NOTES_SHARE=on|off|local opens the open note's Share panel.
        if checking && let Ok(mode) = std::env::var("RIVET_NOTES_SHARE") {
            let title = app.doc.as_ref().and_then(|d| app.notes.iter().find(|n| n.path == d.path)).map(|n| n.title.clone()).unwrap_or_default();
            app.share = Some(share::SharePanel::sample(&mode, title));
        }
        // Test hook for checks: RIVET_NOTES_READ opens the reading view.
        if std::env::var_os("RIVET_NOTES_READ").is_some() {
            app.toggle_reading(&_cc.egui_ctx);
        }
        // Test hook for checks: RIVET_NOTES_EDIT=selectall|delete runs a text-menu command.
        app.edit_cmd = match std::env::var("RIVET_NOTES_EDIT").as_deref() {
            Ok("selectall") => Some(EditCmd::SelectAll),
            Ok("delete") => Some(EditCmd::Delete),
            _ => None,
        };
        if app.edit_cmd.is_some() {
            _cc.egui_ctx.memory_mut(|m| m.request_focus(egui::Id::unique("note-body")));
        }
        // Test hook for checks: RIVET_NOTES_FMT=bold,6,6 formats the open note's text there.
        if let Ok(spec) = std::env::var("RIVET_NOTES_FMT")
            && let Some(d) = app.doc.as_mut()
        {
            let mut it = spec.split(',');
            let f = match it.next().unwrap_or("") {
                "bold" => Some(rivet_md::format::Fmt::Bold),
                "italic" => Some(rivet_md::format::Fmt::Italic),
                "link" => Some(rivet_md::format::Fmt::Link),
                "h2" => Some(rivet_md::format::Fmt::Heading(2)),
                "task" => Some(rivet_md::format::Fmt::Task),
                _ => None,
            };
            let a: usize = it.next().and_then(|x| x.parse().ok()).unwrap_or(0);
            let b: usize = it.next().and_then(|x| x.parse().ok()).unwrap_or(a);
            if let Some(f) = f {
                let (t, _) = rivet_md::format::apply(&d.body, (a, b), f);
                d.body = t;
                d.dirty = true;
            }
        }
        // Test hook for checks: RIVET_NOTES_APPEND adds text to the open note and, with
        // RIVET_NOTES_WRITE, saves it (only on a throwaway vault).
        if let Ok(extra) = std::env::var("RIVET_NOTES_APPEND")
            && let Some(d) = app.doc.as_mut()
        {
            d.body.push_str(&extra.replace("\\n", "\n"));
            d.dirty = true;
            if std::env::var_os("RIVET_NOTES_WRITE").is_some() {
                crate::settings::NO_SAVE.store(false, std::sync::atomic::Ordering::Relaxed);
                app.save_now();
                crate::settings::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }
        if let Ok(q) = std::env::var("RIVET_NOTES_QUICK") {
            let (k, query) = q.split_once(':').unwrap_or((q.as_str(), ""));
            app.toggle_quick(match k {
                "actions" => quick::QuickKind::Actions,
                "template" => quick::QuickKind::Template(templates::Use::New),
                "insert" => quick::QuickKind::Template(templates::Use::Insert),
                _ => quick::QuickKind::Open,
            });
            if let Some((_, p)) = app.quick.as_mut() {
                p.query = query.to_string();
            }
        }
        if let Ok(k) = std::env::var("RIVET_NOTES_TODOS")
            && (k == "page" || k == "board")
        {
            app.todo_page = true;
            app.s.todo_board = k == "board";
        }
        // Test hooks for checks: RIVET_NOTES_GRAPH=vault|note opens the Graph page (note: the open
        // note's neighbors); RIVET_NOTES_GRAPH_SEARCH=words searches it; RIVET_NOTES_GRAPH_SHOW=
        // tags,folders,depth2,no-orphans,templates,no-daily sets what it shows.
        if checking && let Ok(g) = std::env::var("RIVET_NOTES_GRAPH") {
            for w in std::env::var("RIVET_NOTES_GRAPH_SHOW").unwrap_or_default().split(',') {
                match w.trim() {
                    "tags" => app.s.graph_tags = true,
                    "folders" => app.s.graph_folder_colors = true,
                    "depth2" => app.s.graph_depth = 2,
                    "no-orphans" => app.s.graph_orphans = false,
                    "templates" => app.s.graph_templates = true,
                    "no-daily" => app.s.graph_daily = false,
                    _ => {}
                }
            }
            app.toggle_graph(g == "note");
            app.graph.search = std::env::var("RIVET_NOTES_GRAPH_SEARCH").unwrap_or_default();
        }
        app.resolve_hook();
        // Test hook for checks: RIVET_NOTES_ZEN=1 starts in Zen mode (=bar with its bar down, =dim
        // dimming all but the caret's paragraph).
        if checking && let Ok(z) = std::env::var("RIVET_NOTES_ZEN") {
            app.s.zen_dim = z == "dim";
            app.toggle_zen(&_cc.egui_ctx);
            app.zen_settled();
        }
        // Test hook for checks: RIVET_NOTES_RETITLE with RIVET_NOTES_WRITE renames the open note
        // as if its title had been typed in the heading (only on a throwaway vault).
        if let Ok(t) = std::env::var("RIVET_NOTES_RETITLE")
            && std::env::var_os("RIVET_NOTES_WRITE").is_some()
            && app.doc.is_some()
        {
            crate::settings::NO_SAVE.store(false, std::sync::atomic::Ordering::Relaxed);
            app.retitle(&t);
            crate::settings::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        app
    }

    fn choice(&self) -> Choice {
        self.s.look.choice()
    }

    /// Colored headings, H1 to H6, when they're on: from the palette the window follows and its
    /// accent, readable on the note's page.
    fn heading_colors(&self, v: &egui::Visuals) -> Option<[egui::Color32; 6]> {
        if !self.s.colored_headings {
            return None;
        }
        let c = self.choice();
        let accent = self.look.accent(&c);
        // Readable on the note's page and on the reading view's window. The palette's other colors go with its own accent only (not with one chosen in Notes).
        let pal = rivet_look::palette::shown(self.look.palette(), c.follow_desktop_colors).filter(|p| p.accent == Some(accent));
        Some(headings::colors(pal, accent, v.strong_text_color(), &[v.extreme_bg_color, v.panel_fill, rivet_look::windows::surface(v)]))
    }

    fn icon(&mut self, ctx: &egui::Context, names: &[&str], px: f32) -> Option<egui::TextureHandle> {
        self.icons.texture(ctx, names, (px * ctx.pixels_per_point()).round() as u32)
    }

    fn app_icon(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        self.app_icon = rivet_look::app_icon::texture(ctx, &ICON, (96.0 * ctx.pixels_per_point()) as u32);
        self.app_icon.clone()
    }

    // ---------------------------------------------------------------- vaults

    /// Choose a vault with the desktop's folder picker, so it is always a real folder.
    pub(crate) fn ask_vault(&mut self) {
        if self.shot.is_some() {
            return;
        }
        let start = self.vault.as_ref().and_then(|v| v.parent()).map(Path::to_path_buf).unwrap_or_else(rivet_xdg::places::home);
        self.chooser.ask((), rivet_look::chooser::Ask::folder(t!("vault-open-title")).in_folder(Some(&start)));
    }

    fn open_vault(&mut self, p: PathBuf) {
        let p = std::fs::canonicalize(&p).unwrap_or(p);
        if !p.is_dir() {
            self.note_msg = Some((t!("msg-no-folder", path = p.display().to_string()), true));
            return;
        }
        if !self.save_now() {
            return;
        }
        self.doc = None;
        self.vault = Some(p.clone());
        self.current_folder.clear();
        self.search.clear();
        self.s.use_vault(p);
        self.s.save();
        self.rescan();
    }

    fn rescan(&mut self) {
        let Some(v) = &self.vault else { return };
        self.notes = vault::scan(v);
        self.folders = vault::folders(v);
        self.name_templates();
        self.notes_gen += 1;
        self.find_conflicts();
    }

    /// Opens Share by link for a note in the open vault.
    fn open_share(&mut self, p: &Path, ctx: &egui::Context) {
        let Some(root) = self.vault.clone() else { return };
        let Ok(rel) = p.strip_prefix(&root) else { return };
        let rel = rel.to_string_lossy().replace('\\', "/");
        let title = self.notes.iter().find(|n| n.path == p).map(|n| n.title.clone()).unwrap_or_else(|| rel.trim_end_matches(".md").to_string());
        self.share = Some(if self.shot.is_some() { share::SharePanel::sample("on", title) } else { share::SharePanel::new(self.cloud.vault_id(&root), rel, title, ctx) });
    }

    fn vault_name(&self) -> String {
        self.vault.as_deref().map(vault::vault_name).unwrap_or_else(|| t!("no-vault").into())
    }

    /// Asks once whether to add Riveting's memory folder as a vault. Either answer is kept; the
    /// Vaults page in Preferences can add it later.
    fn ask_memories(&mut self, ctx: &egui::Context) {
        let Some(dir) = self.memories_offer.clone() else { return };
        let q = rivet_look::dialog::Question::new(t!("memories-ask-title"), t!("memories-ask-add")).line(t!("memories-ask-line")).no(t!("memories-ask-no"));
        let answer = rivet_look::dialog::confirm(ctx, "rivet-memories-offer", &q).map(|a| a == rivet_look::dialog::Answer::Yes);
        let Some(add) = answer else { return };
        self.memories_offer = None;
        if add {
            self.add_memories(dir, ctx);
        } else {
            self.s.memories_asked = true;
            self.s.save();
        }
    }

    /// Rivet memories follows the Rivets: Riveting's folder while they run on this computer, the
    /// server's, synced into Notes' own folder, while they run on Burrow Bubble. A computer that
    /// isn't paired keeps Riveting's folder.
    fn follow_memories(&mut self, ctx: &egui::Context) {
        if self.shot.is_some() {
            return;
        }
        let Some((on_server, server)) = self.cloud.rivets_on_server(ctx) else { return };
        let Some(i) = self.s.vaults.iter().position(|v| vault::is_rivet_memories(v)) else {
            if on_server && !self.s.memories_asked && self.memories_offer.is_none() {
                self.memories_offer = Some(vault::rivet_memories_synced());
            }
            return;
        };
        let was = self.s.vaults[i].clone();
        if on_server == vault::is_synced_rivet_memories(&was) {
            return;
        }
        let (now, said) = if on_server {
            if let Err(e) = crate::cloud::join_memories(&vault::rivet_memories_synced(), &server) {
                self.note_msg = Some((e, true));
                return;
            }
            self.cloud.kick();
            (Some(vault::rivet_memories_synced()), t!("memories-now-server"))
        } else {
            let _ = crate::cloud::turn_off(&was);
            let here = vault::rivet_memories();
            if here.is_dir() { (Some(here), t!("memories-now-here")) } else { (None, t!("memories-stopped")) }
        };
        self.note_msg = Some((said.into(), false));
        let Some(now) = now else {
            self.s.save();
            return;
        };
        let now = std::fs::canonicalize(&now).unwrap_or(now);
        self.s.vaults[i] = now.clone();
        if self.vault.as_ref() == Some(&was) {
            self.open_vault(now);
        } else {
            self.s.save();
        }
    }

    /// Adds Rivet memories to the vaults, and opens it when no vault is open: Notes' synced
    /// folder, which joins the server's, or Riveting's folder on this computer.
    pub(crate) fn add_memories(&mut self, dir: PathBuf, ctx: &egui::Context) {
        self.s.memories_asked = true;
        if vault::is_synced_rivet_memories(&dir) {
            let Some((true, server)) = self.cloud.rivets_on_server(ctx) else { return };
            if let Err(e) = crate::cloud::join_memories(&dir, &server) {
                self.note_msg = Some((e, true));
                return;
            }
            self.cloud.kick();
        }
        let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
        if self.vault.is_none() {
            return self.open_vault(dir);
        }
        if !self.s.vaults.contains(&dir) {
            self.s.vaults.push(dir);
        }
        self.s.save();
        self.note_msg = Some((t!("memories-added", name = vault::RIVET_MEMORIES), false));
    }

    // ---------------------------------------------------------------- notes

    fn open_note(&mut self, p: &Path) {
        self.todo_page = false;
        self.graph_open = false;
        self.comparing = None;
        self.task_pop = None;
        if self.doc.as_ref().is_some_and(|d| d.path == p) {
            return;
        }
        if !self.save_now() {
            return;
        }
        let Ok(text) = std::fs::read_to_string(p) else {
            self.note_msg = Some((t!("msg-open-failed", path = p.display().to_string()), true));
            return;
        };
        let before = self.place();
        let (fm, body) = vault::split(&text);
        self.doc = Some(Doc {
            path: p.to_path_buf(),
            fm,
            body: body.to_string(),
            dirty: false,
            edited_at: 0.0,
            disk: mtime(p),
            read: text.clone(),
            fresh: true,
            saved_at: None,
            new_prop: None,
            new_type: crate::props::PropType::Text,
            item_input: Default::default(),
            types: Vec::new(),
            renaming: None,
            props_open: true,
            prop_place: Default::default(),
            title_buf: None,
            line_drag: None,
            grip: None,
            live_held: None,
            live_boxes: Vec::new(),
            #[cfg(test)]
            laid: None,
            live_hold: None,
            flash: None,
            scroll_to: None,
            scroll: 0.0,
            restore_scroll: None,
            zoom: None,
            heading_edit: None,
            node: None,
            #[cfg(test)]
            nodes: Default::default(),
        });
        self.record(before);
        if let (Some(v), Some(dir)) = (&self.vault, p.parent()) {
            self.current_folder = dir.strip_prefix(v).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default();
        }
    }

    /// Write the open note if it has changes. False when it couldn't be saved, so whatever was
    /// going to close it leaves it open.
    fn save_now(&mut self) -> bool {
        let device = self.cloud.device();
        let Some(d) = self.doc.as_mut() else { return true };
        if !d.dirty {
            return true;
        }
        if crate::settings::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) {
            d.dirty = false;
            return true;
        }
        let text = vault::rejoin(&d.read, d.fm.as_ref(), &d.body);
        let device = if device.is_empty() { "this computer".to_string() } else { device };
        match vault::save(&d.path, &d.read, d.disk, &text, &device) {
            Ok(saved) => {
                d.dirty = false;
                d.disk = mtime(&d.path);
                let (now, said) = match saved {
                    vault::Saved::Written => (text, None),
                    vault::Saved::Merged(t) => (t, Some(t!("msg-merged").to_string())),
                    vault::Saved::Copied(t, copy) => {
                        let name = copy.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                        (t, Some(t!("msg-copied", name = name)))
                    }
                };
                if said.is_some() {
                    let (fm, body) = vault::split(&now);
                    (d.fm, d.body, d.fresh) = (fm, body.to_string(), true);
                }
                d.read = now;
                self.cloud.kick();
                d.saved_at = Some(rivet_i18n::fmt::time(&chrono::Local::now()));
                // Its title and tags may have changed.
                if let (Some(v), Some(n)) = (&self.vault, self.notes.iter_mut().find(|n| n.path == d.path))
                    && let Some(fresh) = vault::read_note(v, &d.path)
                {
                    *n = fresh;
                    self.notes_gen += 1;
                    self.name_templates();
                }
                if let Some(t) = said {
                    self.note_msg = Some((t, false));
                    self.rescan();
                }
                true
            }
            Err(e) => {
                self.note_msg = Some((t!("msg-save-failed", error = e.to_string()), true));
                false
            }
        }
    }

    /// A new title typed in the note's heading. The `title` property changes when the note has
    /// one; the file is renamed to match when its name was the title (or there's no property).
    pub(super) fn retitle(&mut self, new: &str) {
        let new = new.trim();
        let Some(d) = self.doc.as_mut() else { return };
        let stem = d.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let (old, from) = vault::note_title(d.fm.as_ref(), &d.path);
        // A file name can't hold a slash; the rest is kept as typed.
        let file = new.replace(['/', '\\'], "-").trim_start_matches(['.', ' ']).to_string();
        if new.is_empty() || (new == old && file == stem) {
            return;
        }
        // The title changes where it comes from…
        match from {
            vault::TitleFrom::Property => {
                if let Some(fm) = d.fm.as_mut() {
                    fm.set("title", Value::Text(new.to_string()));
                }
                d.dirty = true;
            }
            vault::TitleFrom::File => {}
        }
        // …and the file is renamed to match (saving first), so the sidebar shows it.
        let path = d.path.clone();
        if file != stem && !file.is_empty() {
            self.rename(&path, &file);
        }
        self.save_now();
    }

    /// Today's daily note: opened when it's there, else made in the daily notes folder.
    pub(super) fn daily_note(&mut self) {
        let folder = self.s.daily_folder.trim_matches('/').to_string();
        let made = self.daily_path(false).is_some_and(|p| !p.exists());
        let Some(path) = self.daily_path(true) else { return };
        self.open_note(&path);
        self.reveal_folder(&folder);
        if made {
            self.note_msg = Some((t!("msg-daily-made", date = crate::when::weekday_day_month(chrono::Local::now().date_naive())), false));
        }
    }

    /// Today's daily note; with `make`, made in the daily notes folder when it isn't there yet.
    pub(super) fn daily_path(&mut self, make: bool) -> Option<PathBuf> {
        let v = self.vault.clone()?;
        let folder = self.s.daily_folder.trim_matches('/').to_string();
        let dir = v.join(&folder);
        let today = chrono::Local::now();
        let path = dir.join(format!("{}.md", today.format("%Y-%m-%d"))); // check-app: allow (ISO 8601, as the files and their names have it)
        if path.exists() || !make {
            return Some(path);
        }
        if let Err(e) = std::fs::create_dir_all(&dir) {
            self.note_msg = Some((t!("msg-daily-folder-failed", error = e.to_string()), true));
            return None;
        }
        let mut fm = Frontmatter::default();
        fm.set("created", Value::Text(today.format("%Y-%m-%d %H:%M").to_string())); // check-app: allow (ISO 8601, as the files and their names have it)
        fm.set("tags", Value::List(vec!["daily".into()]));
        let (text, caret) = match self.daily_template() {
            Some(t) => {
                let stem = today.format("%Y-%m-%d").to_string(); // check-app: allow (ISO 8601, as the files and their names have it)
                let made = crate::templates::make(&t, &stem, today.naive_local(), &fm, false);
                (made.text, made.caret)
            }
            None => (vault::join(Some(&fm), "\n"), None),
        };
        match crate::templates::write_new(&path, &text) {
            Ok(()) => {
                self.rescan();
                if let Some(c) = caret {
                    self.caret_at = Some((path.clone(), c));
                }
                Some(path)
            }
            Err(e) => {
                self.note_msg = Some((t!("msg-daily-failed", error = e.to_string()), true));
                None
            }
        }
    }

    /// Open a folder and its parents in the sidebar, and make it where new notes go.
    fn reveal_folder(&mut self, folder: &str) {
        self.s.collapsed.retain(|k| !(folder == k || folder.starts_with(&format!("{k}/"))));
        self.current_folder = folder.to_string();
    }

    /// Open the note a link names (from the open note), or make it beside the open note when
    /// there's no note by that name yet.
    /// A link to a bullet opens the note zoomed into it, unless `whole` (Ctrl+click) asks for the
    /// whole note, scrolled to it.
    pub(super) fn follow_link(&mut self, target: &str, section: Option<&str>, whole: bool) {
        let from = self.doc.as_ref().map(|d| d.path.clone()).or_else(|| self.vault.clone()).unwrap_or_default();
        if let Some((p, title)) = self.link_home(target, section).map(|n| (n.path.clone(), n.title.clone())) {
            let moved = vault::resolve(&self.notes, &from, target).is_none_or(|n| n.path != p);
            let before = self.place();
            let going = std::mem::replace(&mut self.going, true);
            self.open_note(&p);
            if let Some(s) = section {
                self.show_section(s, whole);
            }
            self.going = going;
            self.record(before);
            if moved {
                self.note_msg = Some((t!("msg-block-moved", note = title.as_str()), false));
            }
            return;
        }
        let folder = from.parent().and_then(|p| self.vault.as_ref().and_then(|v| p.strip_prefix(v).ok())).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
        // A name with folders ("Projects/Plan") goes in that folder.
        let (folder, name) = match target.rsplit_once('/') {
            Some((f, n)) => (f.to_string(), n.to_string()),
            None => (folder, target.to_string()),
        };
        self.new_note(&folder, name.trim());
    }

    /// After a note was renamed from any of `old` (its old file name and title) to `new`: the
    /// links to it in other notes (and the open one) now use the new name. `linking` are the
    /// notes whose links led to it. Returns how many notes changed.
    fn relink(&mut self, linking: &[PathBuf], old: &[String], new: &str) -> usize {
        let mut changed = 0;
        let open = self.doc.as_ref().map(|d| d.path.clone());
        if let Some(d) = self.doc.as_mut()
            && linking.contains(&d.path)
            && let Some(b) = crate::links::rename_links(&d.body, old, new)
        {
            d.body = b;
            d.dirty = true;
            changed += 1;
        }
        for p in linking.iter().filter(|p| Some(*p) != open.as_ref()) {
            let Ok(text) = std::fs::read_to_string(p) else { continue };
            if let Some(t) = crate::links::rename_links(&text, old, new) {
                let tmp = p.with_extension("md.rivet-tmp");
                if std::fs::write(&tmp, t).and_then(|_| std::fs::rename(&tmp, p)).is_ok() {
                    changed += 1;
                }
            }
        }
        changed
    }

    pub(super) fn new_note(&mut self, folder: &str, title: &str) {
        let Some(v) = self.vault.clone() else { return };
        match vault::create_note(&v.join(folder), title) {
            Ok(path) => {
                self.rescan();
                self.open_note(&path);
            }
            Err(e) => self.note_msg = Some((t!("msg-new-failed", error = e.to_string()), true)),
        }
    }

    fn rename(&mut self, path: &Path, name: &str) {
        // A name starting with a dot is a hidden file: Notes and sync would never see it.
        let name = name.trim().trim_start_matches(['.', ' ']);
        if name.is_empty() || name.contains('/') {
            return;
        }
        let is_dir = path.is_dir();
        let new_name = if is_dir || name.ends_with(".md") || name.ends_with(".markdown") { name.to_string() } else { format!("{name}.md") };
        let to = path.with_file_name(new_name);
        if to.exists() {
            self.note_msg = Some((t!("msg-exists", name = name), true));
            return;
        }
        self.save_now();
        // Links to this note, to point at its new name afterwards.
        let old_note = self.notes.iter().find(|n| n.path == path).cloned();
        let linking: Vec<PathBuf> = match &old_note {
            Some(_) => vault::backlinks(&self.notes, path).into_iter().map(|(n, _)| n.path.clone()).collect(),
            None => Vec::new(),
        };
        match std::fs::rename(path, &to) {
            Ok(()) => {
                if let Some(n) = &old_note
                    && !linking.is_empty()
                {
                    let old = vec![n.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), n.title.clone()];
                    let new = to.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    // The renamed note is at its new path now.
                    let linking: Vec<PathBuf> = linking.iter().map(|p| if p == path { to.clone() } else { p.clone() }).collect();
                    self.relink(&linking, &old, &new);
                }
                if self.s.note_widths.iter().any(|(p, _)| p.starts_with(path)) {
                    self.s.moved(path, &to);
                    self.s.save();
                }
                self.folds.moved(path, &to);
                if let Some(d) = self.doc.as_mut() {
                    if d.path == path {
                        d.path = to.clone();
                    } else if let Ok(rest) = d.path.strip_prefix(path) {
                        d.path = to.join(rest);
                    }
                }
                self.rescan();
            }
            Err(e) => self.note_msg = Some((t!("msg-rename-failed", error = e.to_string()), true)),
        }
    }

    /// Move a note or folder into a folder of the vault ("" for the top), keeping the open note
    /// open where it went.
    pub(super) fn move_into(&mut self, src: &Path, folder: &str) {
        let Some(v) = self.vault.clone() else { return };
        let dest = v.join(folder);
        let Some(name) = src.file_name() else { return };
        let to = dest.join(name);
        if src.parent() == Some(dest.as_path()) || dest.starts_with(src) {
            return;
        }
        if to.exists() {
            self.note_msg = Some((if folder.is_empty() { t!("msg-taken-top", name = name.to_string_lossy().into_owned()) } else { t!("msg-taken", name = name.to_string_lossy().into_owned(), folder = folder) }, true));
            return;
        }
        self.save_now();
        match std::fs::rename(src, &to) {
            Ok(()) => {
                if self.s.note_widths.iter().any(|(p, _)| p.starts_with(src)) {
                    self.s.moved(src, &to);
                }
                self.folds.moved(src, &to);
                if let Some(d) = self.doc.as_mut() {
                    if d.path == src {
                        d.path = to.clone();
                    } else if let Ok(rest) = d.path.strip_prefix(src) {
                        d.path = to.join(rest);
                    }
                    d.disk = mtime(&d.path);
                }
                self.current_folder = folder.to_string();
                // Show where it went.
                self.s.collapsed.retain(|k| k != folder);
                let name = name.to_string_lossy().into_owned();
                self.note_msg = Some((if folder.is_empty() { t!("msg-moved-top", name = name) } else { t!("msg-moved", name = name, folder = folder) }, false));
                self.rescan();
            }
            Err(e) => self.note_msg = Some((t!("msg-move-failed", error = e.to_string()), true)),
        }
    }

    /// A copy of a note beside it ("Plans copy.md"), opened.
    fn duplicate(&mut self, path: &Path) {
        self.save_now();
        let Some(dir) = path.parent() else { return };
        let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let to = vault::note_file(dir, &t!("duplicate-name", name = stem));
        match std::fs::copy(path, &to) {
            Ok(_) => {
                self.rescan();
                self.open_note(&to);
            }
            Err(e) => self.note_msg = Some((t!("msg-duplicate-failed", error = e.to_string()), true)),
        }
    }

    /// Move to the desktop's Trash (through gio, like the desktop does).
    fn trash(&mut self, path: &Path) {
        if self.doc.as_ref().is_some_and(|d| d.path == path || d.path.starts_with(path)) {
            // Saved first, so the Trash has what was typed last.
            if !self.save_now() {
                return;
            }
            self.doc = None;
        }
        let ok = std::process::Command::new("gio").arg("trash").arg(path).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success());
        if ok {
            self.note_msg = Some((t!("msg-trashed", name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()), false));
        } else {
            self.note_msg = Some((t!("msg-trash-failed").into(), true));
        }
        self.rescan();
    }

    /// Tags in use, with how many notes have each, most used first.
    fn tag_counts(&self) -> Vec<(String, usize)> {
        let mut m: BTreeMap<String, (String, usize)> = BTreeMap::new();
        for n in self.notes.iter().filter(|n| !self.is_template(n)) {
            for t in &n.tags {
                let e = m.entry(t.to_lowercase()).or_insert((t.clone(), 0));
                e.1 += 1;
            }
        }
        let mut v: Vec<(String, usize)> = m.into_values().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.to_lowercase().cmp(&b.0.to_lowercase())));
        v
    }

    fn matches(&self, n: &Note) -> bool {
        let q = self.search.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        // Templates are left out of what's found.
        if self.is_template(n) {
            return false;
        }
        if let Some(t) = q.strip_prefix('#') {
            return n.tags.iter().any(|x| x.to_lowercase().starts_with(t));
        }
        n.title.to_lowercase().contains(&q) || n.rel.to_lowercase().contains(&q) || n.snippet.to_lowercase().contains(&q) || n.tags.iter().any(|x| x.to_lowercase().contains(&q))
    }

    // ---------------------------------------------------------------- keys and menus

    fn shortcuts(&mut self, ctx: &egui::Context) {
        use keys as k;
        let typing = ctx.memory(|m| m.focused().is_some());
        let in_note = ctx.memory(|m| m.has_focus(egui::Id::unique("note-body")));
        let prompt = self.prompt.is_some();
        let hits = self.s.keys.take(ctx, |s| match s {
            Scope::Window => true,
            Scope::Browse => !prompt && !typing,
            Scope::Text => !prompt && in_note,
        });
        for id in hits {
            let is = |a: &rivet_look::keys::Action| a.id == id;
            if prompt && !is(&k::CLOSE_WINDOW) {
                continue;
            }
            // The rendered page has the keyboard while it's up.
            if self.reading.is_some() && !is(&k::READING_VIEW) && !is(&k::CLOSE_WINDOW) {
                continue;
            }
            self.run_key(ctx, id);
        }
        if prompt || self.reading.is_some() {
            return;
        }
        // Back and forward with the mouse's side buttons. Ctrl+Esc (or Shift+Esc, where the
        // desktop takes Ctrl+Esc) zooms all the way out.
        let (back, fwd, out) = ctx.input_mut(|i| {
            (
                i.pointer.button_pressed(egui::PointerButton::Extra1),
                i.pointer.button_pressed(egui::PointerButton::Extra2),
                self.doc.as_ref().is_some_and(|d| d.zoom.is_some()) && (i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::Escape)) || i.consume_shortcut(&KeyboardShortcut::new(Modifiers::SHIFT, Key::Escape))),
            )
        });
        if back || fwd {
            self.go(ctx, back);
        }
        if out {
            self.zoom_to(ctx, None);
        }
        // Esc closes the graph, when nothing else has the keyboard.
        if self.graph_open && self.zen.is_none() && self.quick.is_none() && !typing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.graph_open = false;
        }
    }

    /// A tooltip with the action's key now: "Graph (Ctrl+G)", or "Graph" with none.
    pub(super) fn tip(&self, words: &str, a: &rivet_look::keys::Action) -> String {
        match self.s.keys.shown(a) {
            k if k.is_empty() => words.to_string(),
            k => format!("{words} ({k})"),
        }
    }

    /// Switch the sidebar's tabs (folders and tags); with no tabs, fold or open the last pane.
    pub(super) fn switch_panels(&mut self) {
        let l = &mut self.s.layout;
        if let Some(i) = l.tabbed() {
            let s = &mut l.slots[i];
            s.active = (s.active + 1) % s.panels.len();
        } else if let Some(last) = l.slots.last() {
            let key = crate::layout::fold_key(last);
            if let Some(i) = self.s.collapsed.iter().position(|x| *x == key) {
                self.s.collapsed.remove(i);
            } else {
                self.s.collapsed.push(key);
            }
        }
    }

    /// Runs the action whose keys were pressed.
    fn run_key(&mut self, ctx: &egui::Context, id: &str) {
        use keys as k;
        let is = |a: &rivet_look::keys::Action| a.id == id;
        let has_vault = self.vault.is_some();
        if let Some((_, f)) = k::FORMATS.iter().find(|(a, _)| is(a)) {
            self.pending_fmt = Some(*f);
        } else if is(&k::JOURNAL_BLOCK) {
            self.journal_pending = true;
        } else if is(&k::COPY_BLOCK_LINK) {
            self.block_link_pending = true;
        } else if is(&k::READING_VIEW) {
            self.toggle_reading(ctx);
        } else if is(&k::CLOSE_WINDOW) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if is(&k::FROM_TEMPLATE) {
            if has_vault {
                self.toggle_quick(quick::QuickKind::Template(templates::Use::New));
            }
        } else if is(&k::INSERT_TEMPLATE) {
            if self.doc.is_some() {
                self.toggle_quick(quick::QuickKind::Template(templates::Use::Insert));
            }
        } else if is(&k::ZEN) {
            self.toggle_zen(ctx);
        } else if is(&k::SUPER_TODO) {
            if self.s.super_todos {
                self.make_super_todo();
            }
        } else if is(&k::DAILY_NOTE) {
            if self.s.daily_notes && has_vault {
                self.daily_note();
            }
        } else if is(&k::NEW_NOTE) {
            if has_vault {
                self.prompt = Some(Prompt::NewNote { folder: self.current_folder.clone(), title: String::new() });
            }
        } else if is(&k::NEW_FOLDER) {
            if has_vault {
                self.prompt = Some(Prompt::NewFolder { parent: self.current_folder.clone(), name: String::new() });
            }
        } else if is(&k::SAVE) {
            self.save_now();
        } else if is(&k::PREFERENCES) {
            self.prefs_open = !self.prefs_open;
        } else if is(&k::KEYBOARD_SHORTCUTS) {
            self.prefs_page = prefs::Page::Keyboard;
            self.prefs_open = true;
        } else if is(&k::MENU_BAR) {
            self.s.show_menubar = !self.s.show_menubar;
            self.s.save();
        } else if is(&k::SIDEBAR) {
            self.s.show_sidebar = !self.s.show_sidebar;
            self.s.save();
        } else if is(&k::PEEK) {
            if has_vault {
                self.s.show_peek = !self.s.show_peek;
                self.s.save();
            }
        } else if is(&k::SWITCH_PANELS) {
            self.switch_panels();
            self.s.save();
        } else if is(&k::QUICK_ACTIONS) {
            self.toggle_quick(quick::QuickKind::Actions);
        } else if is(&k::QUICK_OPEN) {
            if has_vault {
                self.toggle_quick(quick::QuickKind::Open);
            }
        } else if is(&k::FIND) {
            self.find(ctx);
        } else if is(&k::BACK) || is(&k::FORWARD) {
            self.go(ctx, is(&k::BACK));
        } else if is(&k::RENAME) || is(&k::TRASH) {
            if let Some(p) = self.doc.as_ref().map(|d| d.path.clone()) {
                if is(&k::RENAME) {
                    let name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    self.prompt = Some(Prompt::Rename { path: p, name });
                } else {
                    self.prompt = Some(Prompt::Delete(p));
                }
            }
        } else if is(&k::GRAPH) {
            if has_vault && self.zen.is_none() {
                self.toggle_graph(false);
            }
        } else if is(&k::RELOAD) && has_vault {
            self.rescan();
        }
    }

    /// Find: the search field, or in Zen mode (no sidebar) Quick Open.
    fn find(&mut self, ctx: &egui::Context) {
        if self.zen.is_none() {
            ctx.memory_mut(|m| m.request_focus(egui::Id::unique("notes-search")));
        } else if self.vault.is_some() && self.quick.is_none() {
            self.toggle_quick(quick::QuickKind::Open);
        }
    }

    /// The menus, written once: drawn as the menu bar, or shown on the panel by Rivet Shell's
    /// app menu (rivet-menu).
    pub(super) fn menus(&mut self, m: &mut rivet_menu::Menus, ctx: &egui::Context) {
        let has_vault = self.vault.is_some();
        m.menu(t!("menu-file"), |m| {
            if m.action(&self.s.keys, &keys::NEW_NOTE, has_vault) {
                self.prompt = Some(Prompt::NewNote { folder: self.current_folder.clone(), title: String::new() });
            }
            if m.action(&self.s.keys, &keys::FROM_TEMPLATE, has_vault) {
                self.toggle_quick(quick::QuickKind::Template(templates::Use::New));
            }
            if self.s.super_todos && m.item(t!("menu-todos"), "", has_vault) {
                self.save_now();
                self.todo_page = true;
            }
            if self.s.daily_notes && m.action(&self.s.keys, &keys::DAILY_NOTE, has_vault) {
                self.daily_note();
            }
            if m.action(&self.s.keys, &keys::NEW_FOLDER, has_vault) {
                self.prompt = Some(Prompt::NewFolder { parent: self.current_folder.clone(), name: String::new() });
            }
            m.separator();
            m.menu(t!("menu-switch-vault"), |m| self.vault_list(m));
            if m.item(t!("menu-open-vault"), "", true) {
                self.ask_vault();
            }
            if m.item(t!("menu-show-vault-folder"), "", has_vault)
                && let Some(v) = &self.vault
            {
                let _ = rivet_xdg::launch::open_url(&v.to_string_lossy());
            }
            m.separator();
            if m.action(&self.s.keys, &keys::SAVE, self.doc.as_ref().is_some_and(|d| d.dirty)) {
                self.save_now();
            }
            if m.action(&self.s.keys, &keys::CLOSE_WINDOW, true) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });
        m.menu(t!("menu-edit"), |m| {
            let open = self.doc.as_ref().map(|d| d.path.clone());
            if m.action(&self.s.keys, &keys::RENAME, open.is_some())
                && let Some(p) = open.clone()
            {
                let name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                self.prompt = Some(Prompt::Rename { path: p, name });
            }
            if m.action(&self.s.keys, &keys::TRASH, open.is_some())
                && let Some(p) = open
            {
                self.prompt = Some(Prompt::Delete(p));
            }
            if m.action(&self.s.keys, &keys::INSERT_TEMPLATE, self.doc.is_some()) {
                self.toggle_quick(quick::QuickKind::Template(templates::Use::Insert));
            }
            m.separator();
            if m.action(&self.s.keys, &keys::FIND, true) {
                self.find(ctx);
            }
            m.separator();
            if m.action(&self.s.keys, &keys::PREFERENCES, true) {
                self.prefs_open = true;
            }
        });
        m.menu(t!("menu-format"), |m| self.format_items(m));
        m.menu(t!("menu-view"), |m| {
            use crate::layout::Layout;
            for (label, preset) in [(t!("menu-by-folder"), Layout::tabs(Browse::Folders)), (t!("menu-by-tag"), Layout::tabs(Browse::Tags)), (t!("menu-tags-below"), Layout::stacked())] {
                let on = self.s.layout.slots == preset.slots;
                if m.radio(label, "", on) {
                    let split = self.s.layout.split;
                    self.s.layout = Layout { split, ..preset };
                    self.s.save();
                }
            }
            if let Some(ui) = m.ui() {
                ui.label(egui::RichText::new(t!("menu-drag-hint")).small().weak());
            }
            m.separator();
            let mut changed = false;
            for (on, label, keys) in
                [(&mut self.s.show_properties, t!("menu-properties"), String::new()), (&mut self.s.show_sidebar, keys::SIDEBAR.words(), self.s.keys.shown(&keys::SIDEBAR)), (&mut self.s.show_peek, keys::PEEK.words(), self.s.keys.shown(&keys::PEEK)), (&mut self.s.live_mode, t!("menu-live-mode"), String::new()), (&mut self.s.show_breadcrumbs, t!("menu-breadcrumbs"), String::new()), (&mut self.s.centered, t!("menu-center-notes"), String::new())]
            {
                if m.check(label, &keys, *on) {
                    *on = !*on;
                    changed = true;
                }
            }
            // The menu bar can't be turned back on from the panel, so only the window's own has it.
            if !m.recording() && m.action_check(&self.s.keys, &keys::MENU_BAR, self.s.show_menubar) {
                self.s.show_menubar = !self.s.show_menubar;
                changed = true;
            }
            if m.check(t!("menu-status-bar"), "", self.s.show_statusbar) {
                self.s.show_statusbar = !self.s.show_statusbar;
                changed = true;
            }
            if changed {
                self.s.save();
            }
            m.separator();
            if m.action(&self.s.keys, &keys::BACK, !self.back.is_empty()) {
                self.go(ctx, true);
            }
            if m.action(&self.s.keys, &keys::FORWARD, !self.forward.is_empty()) {
                self.go(ctx, false);
            }
            if m.item(t!("menu-zoom-out"), "Esc", self.doc.as_ref().is_some_and(|d| d.zoom.is_some())) {
                self.zoom_out(ctx, false);
            }
            m.separator();
            if m.action(&self.s.keys, &keys::READING_VIEW, self.doc.is_some()) {
                self.toggle_reading(ctx);
            }
            if m.action_check(&self.s.keys, &keys::GRAPH, self.graph_open) {
                self.toggle_graph(self.graph_open && self.graph.local);
            }
            if m.action_check(&self.s.keys, &keys::ZEN, self.zen.is_some()) {
                self.toggle_zen(ctx);
            }
            if m.action(&self.s.keys, &keys::RELOAD, true) {
                self.rescan();
            }
        });
        m.menu(t!("menu-help"), |m| {
            if m.action(&self.s.keys, &keys::QUICK_ACTIONS, true) {
                self.toggle_quick(quick::QuickKind::Actions);
            }
            if m.action(&self.s.keys, &keys::KEYBOARD_SHORTCUTS, true) {
                self.prefs_page = prefs::Page::Keyboard;
                self.prefs_open = true;
            }
            m.separator();
            if m.item(t!("menu-about"), "", true) {
                self.about_open = true;
                self.prefs_open = true;
            }
        });
    }

    /// The Format menu's items.
    fn format_items(&mut self, m: &mut rivet_menu::Menus) {
        let on = self.doc.is_some();
        for (k, (a, f)) in keys::FORMATS.iter().enumerate() {
            // Groups: emphasis, link, headings, lists, code block.
            if [4, 5, 9, 14].contains(&k) {
                m.separator();
            }
            if m.action(&self.s.keys, a, on) {
                self.pending_fmt = Some(*f);
            }
        }
        if self.s.journal_blocks {
            m.separator();
            if m.action(&self.s.keys, &keys::JOURNAL_BLOCK, on) {
                self.journal_pending = true;
            }
        }
    }

    /// The vaults as menu items (switch to one), and Open Folder as Vault.
    fn vault_list(&mut self, m: &mut rivet_menu::Menus) {
        let current = self.vault.clone();
        let vaults = self.s.vaults.clone();
        if vaults.is_empty() {
            m.note(t!("menu-no-vaults"));
        }
        for v in vaults {
            let name = v.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| v.display().to_string());
            let here = current.as_ref() == Some(&v);
            // A vault whose folder is gone can't be opened.
            let chosen = if v.is_dir() { m.radio(&name, "", here) } else { m.item(&name, "", false) };
            if chosen && !here {
                self.open_vault(v);
            }
        }
        m.separator();
        if m.item(t!("menu-open-vault"), "", true) {
            self.ask_vault();
        }
    }
}

fn mtime(p: &Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

impl eframe::App for NotesApp {
    /// Carries out the text menu's command (as the keys or clipboard events it stands for), and
    /// the scripted clicks of checks.
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(shot) = &self.shot {
            rivet_kit::scripted_click("RIVET_NOTES", shot.frames(), raw);
            // A property's box drawn while it's typed in needs a window with the keyboard.
            if std::env::var_os("RIVET_NOTES_PROP_FOCUS").is_some() {
                raw.focused = true;
            }
            // RIVET_NOTES_KEY=end presses that key once the window has settled.
            if shot.frames() == 40
                && let Ok(k) = std::env::var("RIVET_NOTES_KEY")
            {
                let (modifiers, name) = if let Some(n) = k.strip_prefix("ctrl+shift+") {
                    (Modifiers { shift: true, ..Modifiers::COMMAND }, n.to_string())
                } else if let Some(n) = k.strip_prefix("ctrl+alt+") {
                    (Modifiers { alt: true, ..Modifiers::COMMAND }, n.to_string())
                } else {
                    match k.strip_prefix("ctrl+") {
                        Some(n) => (Modifiers::COMMAND, n.to_string()),
                        None => (Modifiers::NONE, k),
                    }
                };
                if let Some(key) = Key::from_name(&name) {
                    raw.events.push(egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers });
                }
            }
            // RIVET_NOTES_HOVER=X,Y: the pointer rests there.
            if let Some(p) = std::env::var("RIVET_NOTES_HOVER").ok().and_then(|v| {
                let (x, y) = v.split_once(',')?;
                Some(egui::Pos2::new(x.trim().parse().ok()?, y.trim().parse().ok()?))
            }) && shot.frames() >= 30
            {
                raw.events.push(egui::Event::PointerMoved(p));
            }
            // RIVET_NOTES_DRAG=X1,Y1>X2,Y2: press at one point, move to the other, let go.
            if let Some((a, b)) = std::env::var("RIVET_NOTES_DRAG").ok().and_then(|v| {
                let (a, b) = v.split_once('>')?;
                let pt = |s: &str| {
                    let (x, y) = s.split_once(',')?;
                    Some(egui::Pos2::new(x.trim().parse().ok()?, y.trim().parse().ok()?))
                };
                Some((pt(a)?, pt(b)?))
            }) {
                let f = shot.frames();
                let button = egui::PointerButton::Primary;
                match f {
                    30 => raw.events.push(egui::Event::PointerMoved(a)),
                    31 => raw.events.push(egui::Event::PointerButton { pos: a, button, pressed: true, modifiers: Default::default() }),
                    32..=45 => raw.events.push(egui::Event::PointerMoved(a + (b - a) * ((f - 31) as f32 / 14.0))),
                    // Hold still over the target for a while (so the drop marker can be seen).
                    46..=59 if std::env::var_os("RIVET_NOTES_DRAG_HOLD").is_some() => {}
                    46 | 60 => raw.events.push(egui::Event::PointerButton { pos: b, button, pressed: false, modifiers: Default::default() }),
                    _ => {}
                }
            }
        }
        let Some(cmd) = self.edit_cmd.take() else { return };
        let key = |key: Key, modifiers: Modifiers| egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers };
        let shift_cmd = Modifiers { shift: true, ..Modifiers::COMMAND };
        match cmd {
            EditCmd::Undo => raw.events.push(key(Key::Z, Modifiers::COMMAND)),
            EditCmd::Redo => raw.events.push(key(Key::Z, shift_cmd)),
            EditCmd::Cut => raw.events.push(egui::Event::Cut),
            EditCmd::Copy => raw.events.push(egui::Event::Copy),
            // The desktop's clipboard is read by the window, which then sends the paste.
            EditCmd::Paste => ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste),
            EditCmd::Delete => raw.events.push(key(Key::Delete, Modifiers::NONE)),
            EditCmd::SelectAll => raw.events.push(key(Key::A, Modifiers::COMMAND)),
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Files dragged in from other apps: the toolkit only reports them on X11, so listen on
        // Wayland too (rivet_kit::wldrop).
        if !self.wl_drops_started && self.shot.is_none() {
            self.wl_drops_started = true;
            rivet_kit::wldrop::start_for(frame, &ctx);
        }
        // Settings changed on another computer: read them again.
        if self.cloud.settings_changed() {
            self.s = Settings::load();
        }
        let c = self.choice();
        // Fonts first, so the look doesn't load the default interface font as well.
        self.look.set_fonts(&ctx, &self.s.ui_font, &self.s.editor_font, &self.s.mono_font);
        self.look.set_style(self.s.look.style);
        self.look.frame(&ctx, &c, self.shot.is_none());
        // Rivet's icon kit, in the theme's colors (they change with it).
        let kit = self.s.builtin_icons.then(|| {
            let v = ctx.global_style().visuals.clone();
            rivet_look::builtin_icons::BuiltinColors { accent: self.look.accent(&c), bg: v.extreme_bg_color, fg: v.text_color(), dark: v.dark_mode }
        });
        self.icons.set_builtin(kit);
        self.chooser.watch(frame);
        if let Some(((), paths)) = self.chooser.show(&ctx)
            && let Some(p) = paths.into_iter().next()
        {
            self.open_vault(p);
        }
        if self.crash.as_mut().is_some_and(|n| n.show(&ctx)) {
            self.crash = None;
        }
        if self.crash.is_none() {
            self.ask_memories(&ctx);
        }
        self.follow_memories(&ctx);
        self.zen_begin(&ctx);
        self.shortcuts(&ctx);
        self.place_caret(&ctx);
        self.plugins_tick(&ctx);
        let now = ctx.input(|i| i.time);
        // Save after a pause in typing; pick up changes made elsewhere every few seconds.
        if let Some(d) = &self.doc
            && d.dirty
            && !matches!(self.prompt, Some(Prompt::Conflict))
        {
            if now - d.edited_at >= SAVE_AFTER {
                self.save_now();
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(SAVE_AFTER));
            }
        }
        if self.vault.is_some() && now - self.scanned_at > 5.0 && self.shot.is_none() {
            self.scanned_at = now;
            if self.notes.len() < 5000 {
                self.rescan();
            }
            if let Some(d) = &self.doc
                && mtime(&d.path) != d.disk
            {
                if d.dirty {
                    self.prompt = Some(Prompt::Conflict);
                } else {
                    let p = d.path.clone();
                    let graph = self.graph_open;
                    self.doc = None;
                    if p.exists() {
                        self.open_note(&p);
                    }
                    self.graph_open = graph;
                }
            }
            ctx.request_repaint_after(std::time::Duration::from_secs(5));
        }
        // A note that couldn't be saved keeps the window open once, to say so.
        if ctx.input(|i| i.viewport().close_requested()) && !self.save_now() && !self.close_refused {
            self.close_refused = true;
            if let Some((t, _)) = &mut self.note_msg {
                t.push(' ');
                t.push_str(t!("msg-close-again"));
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
        // The window's title names the vault (the toolbar no longer does).
        let title = match &self.vault {
            Some(_) => format!("{} – Rivet Notes", self.vault_name()),
            None => "Rivet Notes".to_string(),
        };
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
        if let Some(rx) = &self.cloud.turning
            && let Ok(r) = rx.try_recv()
        {
            self.cloud.turning = None;
            self.cloud.look_again();
            self.cloud.kick();
            self.note_msg = Some(match r {
                Ok(t) => (t, false),
                Err(e) => (e, true),
            });
        }
        if let Some(t) = self.cloud.news() {
            self.note_msg = Some((t, false));
        }
        // The menus on the panel: what was chosen there runs here, and F10 opens them there.
        let appmenu = self.appmenu.clone();
        appmenu.keys(&ctx);
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        self.draw(ui, &ctx);
        self.zen_end(&ctx);
        if let Some(shot) = self.shot.as_mut() {
            shot.step(&ctx);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_now();
    }
}
