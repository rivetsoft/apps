//! The Rivet Edit window: a folder's files in a tree on the left, open files in tabs on the
//! right, with tree-sitter colors. Ctrl+P finds a file by typing part of its name, Ctrl+Shift+P
//! runs any command. Built on the Rivet apps' shared look: theme and desktop colors, icons,
//! fonts, in-app windows and the quick panel.

mod actions;
#[cfg(test)]
mod bench;
mod complete;
mod context;
mod draw;
mod editing;
mod folds;
mod markdown;
mod navigate;
mod plugins;
mod prefs;
mod quick;
#[cfg(test)]
mod scenarios;
mod scm;
mod terminal;
mod treemenu;
mod view;
mod vimkeys;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use eframe::egui::{self, Key, Modifiers};
use rivet_look::chooser::{Ask, Chooser};
use rivet_look::icons::{self, IconTheme};
use rivet_look::live::{Choice, LiveLook};
use rivet_look::windows;

use crate::keys;
use crate::settings::Settings;
use crate::workspace;
use rivet_i18n::t;

/// The corners of rows, boxes and popups: Retro's 4 px, or `modern` in the Modern style.
pub(crate) fn corner(retro: bool, modern: u8) -> u8 {
    if retro { rivet_look::theme::r_button() } else { modern }
}

/// A finished workspace scan: its files, and whether the list was cut short.
type ScanResult = (Vec<String>, bool);

pub const ICON: rivet_look::app_icon::AppIcon = rivet_look::app_icon::AppIcon { program: "rivet-edit", retro: include_str!("../data/rivet-edit.svg"), modern: include_str!("../data/rivet-edit-modern.svg") };

/// An open file.
pub(crate) struct Tab {
    /// None for a new file not saved yet.
    pub path: Option<PathBuf>,
    pub text: crate::text::Text,
    /// The text as last read or saved (to know whether it changed).
    pub saved: String,
    /// Whether the text differed from `saved`, and the edit it was worked out for.
    pub dirty_seen: std::cell::Cell<(u64, bool)>,
    /// The edit undo last looked at.
    pub hist_seen: u64,
    /// The file's date when read or saved (to notice changes made elsewhere).
    pub disk: Option<SystemTime>,
    pub cache: crate::lines::Cache,
    /// Line and column of the cursor (from 1), for the status bar.
    pub line_col: (usize, usize),
    /// Every cursor and selection when there's more than one (the last is the main one, the
    /// text box's); empty with one.
    pub sels: Vec<crate::ops::Sel>,
    /// A preview: opened with a single click, and replaced by the next one until it's kept
    /// (double-click or Ctrl+click it, double-click its tab, or edit it).
    pub preview: bool,
    /// The language it's shown as (told from the file unless chosen).
    pub lang: crate::syntax::Pick,
    /// Tabs or spaces, and how many: told from the file, or the settings' for new files.
    pub indent: crate::ops::Indent,
    /// Undo and redo.
    pub hist: crate::history::History,
    /// Its changes against the staged copy, for the gutter.
    pub gutter: crate::vcs::Gutter,
    /// Its syntax tree: where it folds, what's folded, and Expand Selection's steps.
    pub structure: crate::structure::Structure,
    /// Its words, for suggestions.
    pub words: crate::words::Words,
}

impl Tab {
    pub fn dirty(&self) -> bool {
        let generation = self.text.generation();
        let (seen, dirty) = self.dirty_seen.get();
        if seen == generation {
            return dirty;
        }
        let dirty = self.text.as_str() != self.saved;
        self.dirty_seen.set((generation, dirty));
        dirty
    }

    /// The text as it is now is what's on disk.
    pub fn mark_saved(&mut self) {
        self.saved = self.text.to_string();
        self.dirty_seen.set((self.text.generation(), false));
    }

    /// Record for undo what changed since the last look, and where the cursors are. Nothing to
    /// compare when the text hasn't been edited since.
    pub fn observe(&mut self, sels: &[crate::ops::Sel]) {
        if self.hist_seen == self.text.generation() {
            self.hist.look(sels);
            return;
        }
        if let Some((at, removed, inserted)) = self.hist.observe(&self.text, sels) {
            self.words.edit(&self.text, at, &removed, inserted);
        }
        self.hist_seen = self.text.generation();
    }

    /// Undo (or redo) a step; the cursors to put back.
    pub fn undo(&mut self, redo: bool) -> Option<Vec<crate::ops::Sel>> {
        let (undos, redos) = self.hist.steps();
        if (if redo { redos } else { undos }) == 0 {
            return None;
        }
        let hist = &mut self.hist;
        let sels = self.text.edit(|s| if redo { hist.redo(s) } else { hist.undo(s) });
        self.hist_seen = self.text.generation();
        self.words.forget();
        sels
    }

    /// The line comment for Ctrl+/ (by the language it's shown as).
    pub fn comment(&self) -> Option<&'static str> {
        use crate::syntax::{Pick, detect};
        match self.lang {
            Pick::Plain => None,
            Pick::Lang(l) => l.comment(),
            Pick::Auto => match detect(&self.name(), &self.text) {
                Some(l) => l.comment(),
                None => crate::ops::comment_token(&self.name()),
            },
        }
    }

    /// The name shown on its tab.
    pub fn name(&self) -> String {
        self.path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| t!("untitled").into())
    }
}

/// A question the window is asking.
pub(crate) enum Prompt {
    /// Close this tab, which has changes.
    CloseTab(usize),
    /// Quit with changes not saved.
    Quit,
    /// Save a new file: where (a path; folders made as needed).
    /// A new file in the workspace: its folder (inside it) and name.
    NewFile { folder: String, name: String },
    /// A new folder in the workspace: where, and its name.
    NewFolder { folder: String, name: String },
    /// A new name for a file or folder in the workspace.
    Rename { rel: String, name: String },
    /// Close this terminal, which has a program running?
    CloseTerminal(u64),
    /// Quit while a program is running in a terminal.
    QuitRunning,
    /// Move a file or folder to the Trash?
    Trash { rel: String, dir: bool },
    /// Replace the workspace search's matches in every file.
    ReplaceInFiles { matches: usize, files: usize },
    /// Discard changes to tracked files and delete new ones (paths in the repository).
    Discard { tracked: Vec<String>, untracked: Vec<String> },
    /// Rename Symbol: a new name for `old`, at character `ch` of `path`.
    RenameSymbol { path: PathBuf, ch: usize, old: String, name: String },
    /// The server's changes, shown before they're made.
    EditPreview { title: String, edit: Vec<crate::lsp::FileEdit>, utf8: bool, rows: Vec<actions::PreviewRow>, stamp: actions::Stamp },
}

pub struct EditApp {
    pub(crate) s: Settings,
    look: LiveLook,
    icons: IconTheme,
    app_icon: Option<egui::TextureHandle>,
    mime: Option<rivet_xdg::mime::MimeDb>,
    icon_names: HashMap<String, Vec<String>>,
    /// The workspace folder, its files (inside it) and folders.
    pub(crate) root: Option<PathBuf>,
    pub(crate) files: Vec<String>,
    pub(crate) folders: Vec<String>,
    pub(crate) files_cut: bool,
    /// Folders open in the sidebar's tree.
    pub(crate) open_dirs: HashSet<String>,
    pub(crate) tabs: Vec<Tab>,
    pub(crate) active: usize,
    /// The folder and the open files as last kept for the desktop to put back after a login
    /// (`keep_session`), as a number that changes when they do.
    session_kept: u64,
    pub(crate) quick: Option<(quick::QuickKind, rivet_look::quick::QuickPanel)>,
    pub(crate) prompt: Option<Prompt>,
    pub(crate) prefs_open: bool,
    prefs_win: windows::WinState,
    pub(crate) prefs_page: prefs::Page,
    families: Option<Vec<String>>,
    /// A message to show next: what happened, or what went wrong (true).
    pub(crate) note: Option<(String, bool)>,
    /// Plugins: their formatters and commands (docs/extensions.md).
    pub(crate) plugins: plugins::Plugins,
    /// The notes on show, above the status bar: a done one goes after a while, a problem stays.
    pub(crate) lines: rivet_look::status::Lines,
    /// What later launches of Rivet Edit asked this window to open.
    inbox: Option<std::sync::mpsc::Receiver<rivet_xdg::instance::Message>>,
    /// Listening for files dropped on Wayland.
    drops_started: bool,
    shot: Option<rivet_kit::Shot>,
    /// The menus on a panel (Rivet Shell's app menu), when one shows them.
    pub(crate) appmenu: rivet_menu::AppMenu,
    title: String,
    /// The checks made every few seconds (none for screenshots).
    pulse: Option<crate::pulse::Pulse>,
    /// A workspace scan running on its own thread: its folder and the answer to come.
    scan_rx: Option<(PathBuf, std::sync::mpsc::Receiver<ScanResult>)>,
    /// Bumped whenever the file list changes (Go to File re-ranks only then).
    pub(crate) files_gen: u64,
    /// Go to File's ranking, kept between frames.
    pub(crate) file_rank: Option<quick::FileRank>,
    /// File icons by kind of file and size.
    ext_icons: HashMap<(String, u32), Option<egui::TextureHandle>>,
    /// File-type icons drawn in their colours: (shape, colour, pixels).
    mdi_icons: HashMap<(usize, [u8; 4], u32), Option<egui::TextureHandle>>,
    /// A line to put the cursor on and show (from Go to Line or Quick Open).
    pub(crate) goto: Option<usize>,
    /// Give the editor the keyboard the next time it's drawn: a file was opened from outside
    /// (the command line, a later launch).
    pub(crate) focus_editor: bool,
    /// Characters to select and show (a found match, a search result).
    pub(crate) select_after: Option<(usize, usize)>,
    /// Bring the cursor into view after the editor's keys moved it.
    pub(crate) reveal: bool,
    pub(crate) find: Option<editing::FindBar>,
    pub(crate) side: editing::Side,
    pub(crate) search: editing::Search,
    pub(crate) last_layout: Option<editing::LastLayout>,
    pub(crate) alt_click: bool,
    /// Undo (false) and Redo (true) asked for by keys, menus and Vim, for the editor this frame.
    pub(crate) undo_asked: Vec<bool>,
    /// The editor's commands chosen from a menu (action ids), for the next frame.
    pub(crate) text_asked: Vec<&'static str>,
    /// Files whose tabs were closed, the last one last, for Reopen Closed Tab.
    closed: Vec<PathBuf>,
    /// A folding or selection command from a key, a menu or the command list, for the editor.
    pub(crate) tree_asked: Option<folds::TreeCmd>,
    /// Checks: folds to make and Expand Selection steps to take once the tree is in.
    tree_script: Option<(String, usize)>,
    /// Open the find bar next frame (from a command; true: with replace).
    pub(crate) find_pending: Option<bool>,
    /// The language servers, and the suggestion list.
    pub(crate) lsp: crate::lsp::Lsp,
    pub(crate) complete: Option<complete::Complete>,
    complete_seq: u64,
    /// Help for the call being typed, and the snippet whose stops Tab moves between.
    pub(crate) sig: Option<complete::SigHelp>,
    pub(crate) snippet: Option<complete::Snippet>,
    /// A rename, formatting or quick fix waiting for the server, and the quick fixes offered.
    pub(crate) lsp_job: Option<(u64, actions::Job)>,
    pub(crate) actions: Vec<crate::lsp::Action>,
    /// The open files' edit numbers when the server was asked for `actions`.
    pub(crate) actions_stamp: actions::Stamp,
    /// Screenshots: hold the scripted keys and the picture while the language server loads, until
    /// then (`RIVET_EDIT_LSP_WAIT=SECONDS`).
    lsp_wait: Option<std::time::Instant>,
    /// This frame was held for it (no scripted input while held).
    lsp_held: bool,
    pub(crate) lsp_status: Option<complete::LspStatus>,
    /// Vim keys' state (when they're on).
    pub(crate) vim: crate::vim::Vim,
    /// Go to Definition, references, hover, Back / Forward.
    pub(crate) nav: navigate::Nav,
    /// Each open file's cursor as last drawn (to come back to it).
    pub(crate) last_cursor: HashMap<PathBuf, usize>,
    /// Events for the next frame (the right-click menu's Cut, Copy, Paste and keys).
    pub(crate) inject: Vec<egui::Event>,
    /// Quitting is fine (changes saved or let go).
    allow_close: bool,
    /// The desktop's file picker, and what it was asked for.
    chooser: Chooser<Want>,
    /// A scheme shown while the theme list is open (before it's chosen).
    pub(crate) scheme_preview: Option<String>,
    /// The workspace's Git repository: status, staged copies, commands running.
    pub(crate) git: crate::vcs::Git,
    /// The box open on one change in the gutter.
    pub(crate) peek: Option<scm::Peek>,
    /// The terminal panel under the editor.
    pub(crate) term: terminal::Terminals,
    /// The Burrow Bubble page in Preferences, and settings sync (not in checks).
    pub(crate) cloud: burrow_bubble_client::ui::page::Page,
    pub(crate) sync: Option<burrow_bubble_client::settings::Syncer>,
    /// Checks: the sync status BURROW_BUBBLE_STATUS names, for the status bar's cloud icon.
    pub(crate) sync_sample: Option<burrow_bubble_client::status::Status>,
}

/// Start the window on these: folders (the first is the workspace) and files.
pub struct Start {
    pub folder: Option<PathBuf>,
    pub files: Vec<PathBuf>,
}

fn mtime(p: &Path) -> Option<SystemTime> {
    std::fs::metadata(p).and_then(|m| m.modified()).ok()
}

impl EditApp {
    /// Keep the folder and the files open in tabs, with the one in front last, for the desktop
    /// to put back after a login (`rivet_xdg::session`). Written only when they change.
    fn keep_session(&mut self) {
        use std::hash::{Hash, Hasher};
        if self.shot.is_some() {
            return;
        }
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.root.hash(&mut h);
        self.active.hash(&mut h);
        self.tabs.iter().for_each(|t| t.path.hash(&mut h));
        let now = h.finish();
        if now == self.session_kept {
            return;
        }
        self.session_kept = now;
        let front = self.tabs.get(self.active).and_then(|t| t.path.as_ref());
        let files = self.tabs.iter().filter_map(|t| t.path.as_ref()).filter(|p| Some(*p) != front).chain(front);
        let lines: Vec<String> = self.root.iter().map(|r| format!("folder {}", r.display())).chain(files.map(|f| format!("file {}", f.display()))).collect();
        let _ = rivet_xdg::session::save(crate::settings::PROGRAM, &lines);
    }

    pub fn new(cc: &eframe::CreationContext, start: Start, screenshot: Option<PathBuf>, inbox: Option<rivet_xdg::instance::Inbox>) -> EditApp {
        let mut s = Settings::load();
        if screenshot.is_some() {
            crate::settings::NO_SAVE.store(true, std::sync::atomic::Ordering::Relaxed);
            rivet_xdg::settings::hold();
            // Checks look the same everywhere: Rivet's own icons, the default fonts.
            s.builtin_icons = true;
            s.code_font.clear();
            // No language servers in checks unless asked for (they're slow to start).
            s.lsp = std::env::var_os("RIVET_EDIT_LSP").is_some();
            s.vim_keys = std::env::var_os("RIVET_EDIT_VIM").is_some();
            // RIVET_EDIT_LINE_HEIGHT=1.5: taller lines (else as the font sets them).
            s.line_height = std::env::var("RIVET_EDIT_LINE_HEIGHT").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(1.0).clamp(1.0, 2.0);
            // Never the person's own recent folders: the sample's files instead.
            s.recent = match &start.folder {
                Some(root) => ["src/main.rs", "README.md", "web/app.js"].iter().map(|r| root.join(r)).collect(),
                None => Vec::new(),
            };
        }
        // Test hooks for checks.
        // Checks: RIVET_EDIT_ACCENT=rrggbb picks the accent (and stops following the desktop).
        if let Some(n) = std::env::var("RIVET_EDIT_ACCENT").ok().and_then(|h| u32::from_str_radix(h.trim_start_matches('#'), 16).ok()) {
            s.look.accent = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
            s.look.follow_desktop_colors = false;
        }
        s.look.for_shot(&std::env::var("RIVET_EDIT_THEME").unwrap_or_default());
        if let Ok(n) = std::env::var("RIVET_EDIT_SCHEME") {
            s.code_scheme = n;
        }
        if std::env::var_os("RIVET_EDIT_WRAP").is_some() {
            s.word_wrap = true;
        }
        let mut app = EditApp {
            s,
            look: LiveLook::new(),
            icons: IconTheme::new(&icons::detect_system_theme()),
            app_icon: None,
            mime: None,
            icon_names: HashMap::new(),
            root: None,
            files: Vec::new(),
            folders: Vec::new(),
            files_cut: false,
            open_dirs: HashSet::new(),
            tabs: Vec::new(),
            active: 0,
            session_kept: 0,
            quick: None,
            prompt: None,
            prefs_open: std::env::var_os("RIVET_EDIT_PREFS").is_some(),
            prefs_win: windows::WinState::new(1, egui::Vec2::new(720.0, 540.0)),
            prefs_page: std::env::var("RIVET_EDIT_PREFS").map(|p| prefs::Page::from_name(&p)).unwrap_or_default(),
            families: None,
            note: None,
            plugins: plugins::Plugins::new(screenshot.is_some(), Some(cc.egui_ctx.clone())),
            lines: rivet_look::status::Lines::new(),
            inbox: inbox.map(|i| {
                let ctx = cc.egui_ctx.clone();
                i.serve(move || ctx.request_repaint())
            }),
            drops_started: false,
            shot: screenshot.clone().map(rivet_kit::Shot::new),
            // Screenshots: RIVET_APPMENU=1 draws the window as it is with its menus on the panel.
            appmenu: match screenshot {
                Some(_) if std::env::var("RIVET_APPMENU").as_deref() == Ok("1") => rivet_menu::AppMenu::shown_for_check(),
                Some(_) => rivet_menu::AppMenu::inert(),
                None => rivet_menu::AppMenu::start(),
            },
            title: String::new(),
            pulse: None,
            scan_rx: None,
            files_gen: 0,
            file_rank: None,
            ext_icons: HashMap::new(),
            mdi_icons: HashMap::new(),
            goto: None,
            focus_editor: false,
            select_after: None,
            reveal: false,
            find: None,
            side: Default::default(),
            search: Default::default(),
            last_layout: None,
            alt_click: false,
            undo_asked: Vec::new(),
            text_asked: Vec::new(),
            closed: Vec::new(),
            tree_asked: None,
            tree_script: None,
            find_pending: None,
            lsp: crate::lsp::Lsp::new(Some(cc.egui_ctx.clone())),
            complete: None,
            complete_seq: 0,
            sig: None,
            snippet: None,
            lsp_job: None,
            actions: Vec::new(),
            actions_stamp: Vec::new(),
            lsp_wait: None,
            lsp_held: false,
            lsp_status: None,
            vim: Default::default(),
            nav: Default::default(),
            last_cursor: HashMap::new(),
            inject: Vec::new(),
            allow_close: false,
            chooser: Chooser::default(),
            scheme_preview: None,
            git: Default::default(),
            peek: None,
            term: Default::default(),
            // Checks: RIVET_EDIT_CLOUD=none|off|synced shows the Burrow Bubble page that way.
            cloud: if screenshot.is_some() { burrow_bubble_client::ui::page::Page::sample(&std::env::var("RIVET_EDIT_CLOUD").unwrap_or_default()) } else { burrow_bubble_client::ui::page::Page::new() },
            sync: screenshot.is_none().then(|| {
                let ctx = cc.egui_ctx.clone();
                burrow_bubble_client::settings::Syncer::start(crate::settings::portable(), move || ctx.request_repaint())
            }),
            sync_sample: screenshot.is_some().then(|| burrow_bubble_client::status::Status::sample(t!("sync-sample"))).flatten(),
        };
        // Checks run git on the window's thread, so the picture has its answers.
        app.git.sync = app.shot.is_some();
        // RIVET_EDIT_LSP_WAIT=SECONDS: the scripted keys and the picture wait (up to that long) for
        // the open file's language server to load and answer, so a picture can show its suggestions.
        if app.shot.is_some()
            && let Some(secs) = std::env::var("RIVET_EDIT_LSP_WAIT").ok().and_then(|v| v.parse::<u64>().ok())
        {
            app.lsp_wait = Some(std::time::Instant::now() + std::time::Duration::from_secs(secs));
        }
        if let Some(f) = start.folder {
            app.open_folder(f);
        }
        app.focus_editor = !start.files.is_empty();
        for f in start.files {
            app.open_file(&f);
        }
        // Test hooks: RIVET_EDIT_OPEN=a,b opens these workspace files; RIVET_EDIT_LINE=N puts
        // the cursor on that line; RIVET_EDIT_QUICK=files|commands[:query].
        if let (Ok(list), Some(root)) = (std::env::var("RIVET_EDIT_OPEN"), app.root.clone()) {
            for rel in list.split(',').filter(|r| !r.is_empty()) {
                app.open_file(&root.join(rel));
            }
        }
        // RIVET_EDIT_PREVIEW=a,b previews these one after the other (like single clicks).
        if let (Ok(list), Some(root)) = (std::env::var("RIVET_EDIT_PREVIEW"), app.root.clone()) {
            for rel in list.split(',').filter(|r| !r.is_empty()) {
                app.preview_file(&root.join(rel));
            }
        }
        // RIVET_EDIT_SELECT=a,b selects those characters; RIVET_EDIT_FIND=query[|replace]
        // opens the find bar; RIVET_EDIT_SEARCH=query searches the folder.
        if let Some((a, b)) = std::env::var("RIVET_EDIT_SELECT").ok().and_then(|v| {
            let (a, b) = v.split_once(',')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        }) {
            app.select_after = Some((a, b));
        }
        if let Ok(f) = std::env::var("RIVET_EDIT_FIND") {
            let (q, r) = f.split_once('|').map(|(a, b)| (a.to_string(), Some(b.to_string()))).unwrap_or((f.clone(), None));
            let mut bar = editing::FindBar::default();
            bar.q.text = q;
            bar.show_replace = r.is_some();
            bar.replace = r.unwrap_or_default();
            app.find = Some(bar);
        }
        // RIVET_EDIT_SIDE=git shows the Git panel; RIVET_EDIT_PEEK=N opens the box on the open
        // file's change N (from 1).
        if std::env::var("RIVET_EDIT_SIDE").is_ok_and(|s| s == "git") {
            app.side = editing::Side::Git;
        }
        if let Some(n) = std::env::var("RIVET_EDIT_PEEK").ok().and_then(|v| v.parse::<usize>().ok())
            && let Some(p) = app.tabs.get(app.active).and_then(|t| t.path.clone())
        {
            app.peek = Some(scm::Peek { path: p, hunk: n.saturating_sub(1), keys: false });
        }
        if let Ok(q) = std::env::var("RIVET_EDIT_SEARCH") {
            app.side = editing::Side::Search;
            app.search.q.text = q;
        }
        // RIVET_EDIT_FOLD=all or a list of lines (from 1) folds those; RIVET_EDIT_EXPAND=N takes N
        // Expand Selection steps from the cursor (after RIVET_EDIT_SELECT or RIVET_EDIT_LINE).
        let fold = std::env::var("RIVET_EDIT_FOLD").unwrap_or_default();
        let expand = std::env::var("RIVET_EDIT_EXPAND").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        if app.shot.is_some() && (!fold.is_empty() || expand > 0) {
            app.tree_script = Some((fold, expand));
        }
        if let Some(n) = std::env::var("RIVET_EDIT_LINE").ok().and_then(|v| v.parse().ok()) {
            app.goto = Some(n);
        }
        // RIVET_EDIT_COMPLETE shows a made-up suggestion list, so its drawing can be checked.
        if std::env::var_os("RIVET_EDIT_COMPLETE").is_some() {
            app.complete = Some(complete::Complete::sample(egui::Rect::from_min_size(egui::pos2(320.0, 200.0), egui::vec2(240.0, 20.0))));
        }
        // RIVET_EDIT_TERMINAL=N opens the terminal panel with N terminals showing sample output
        // (no shell is started).
        if app.shot.is_some()
            && let Some(n) = std::env::var("RIVET_EDIT_TERMINAL").ok().and_then(|v| v.parse::<usize>().ok())
        {
            for _ in 0..n.min(9) {
                app.new_terminal(&cc.egui_ctx, None);
            }
        }
        if let Ok(q) = std::env::var("RIVET_EDIT_QUICK") {
            let (k, query) = q.split_once(':').unwrap_or((q.as_str(), ""));
            let kind = match k {
                "commands" => quick::QuickKind::Commands,
                "line" => quick::QuickKind::Line,
                "themes" => quick::QuickKind::Themes,
                "language" => quick::QuickKind::Language,
                "indent" => quick::QuickKind::Indent,
                "folder" => quick::QuickKind::Browse { files: false, window: false },
                "branches" => quick::QuickKind::Branches,
                _ => quick::QuickKind::Files,
            };
            app.open_quick(kind);
            if let Some((_, p)) = app.quick.as_mut()
                && !query.is_empty()
            {
                p.query = query.to_string();
            }
        }
        app
    }

    fn choice(&self) -> Choice {
        self.s.look.choice()
    }

    /// The editor's scheme now (the one being previewed, else the chosen one).
    pub(crate) fn scheme(&self) -> Option<&'static crate::schemes::Scheme> {
        let name = self.scheme_preview.as_deref().unwrap_or(&self.s.code_scheme);
        crate::schemes::Scheme::by_name(name)
    }

    pub(crate) fn accent(&self) -> egui::Color32 {
        self.look.accent(&self.choice())
    }

    pub(crate) fn palette(&self) -> Option<rivet_look::palette::Palette> {
        self.look.palette().cloned()
    }

    pub(crate) fn icon(&mut self, ctx: &egui::Context, names: &[&str], px: f32) -> Option<egui::TextureHandle> {
        self.icons.texture(ctx, names, (px * ctx.pixels_per_point()).round() as u32)
    }

    pub(crate) fn app_icon(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        self.app_icon = rivet_look::app_icon::texture(ctx, &ICON, (96.0 * ctx.pixels_per_point()) as u32);
        self.app_icon.clone()
    }

    /// A file's icon, by its type.
    pub(crate) fn file_icon(&mut self, ctx: &egui::Context, name: &str, px: f32) -> Option<egui::TextureHandle> {
        if self.s.typed_icons {
            return self.typed_icon(ctx, rivet_look::mdi::for_file(name), px);
        }
        let ext = name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default();
        if !self.icon_names.contains_key(&ext) {
            let db = self.mime.get_or_insert_with(rivet_xdg::mime::MimeDb::load);
            let mime = db.guess_by_name(Path::new(name)).unwrap_or_else(|| "text/plain".into());
            let mut names = db.icon_names(&mime);
            names.push("text-x-generic".into());
            self.icon_names.insert(ext.clone(), names);
        }
        let key = (ext.clone(), (px * ctx.pixels_per_point()).round() as u32);
        if let Some(t) = self.ext_icons.get(&key) {
            return t.clone();
        }
        let names: Vec<String> = self.icon_names.get(&ext).cloned().unwrap_or_default();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let t = self.icon(ctx, &refs, px);
        self.ext_icons.insert(key, t.clone());
        t
    }

    /// A folder's icon (open or shut), by its name.
    pub(crate) fn folder_icon(&mut self, ctx: &egui::Context, name: &str, open: bool, px: f32) -> Option<egui::TextureHandle> {
        if !self.s.typed_icons {
            return self.icon(ctx, if open { &["folder-open", "folder"] } else { &["folder"] }, px);
        }
        let accent = self.accent();
        self.typed_icon(ctx, rivet_look::mdi::for_folder(name, open, accent), px)
    }

    /// A file-type icon in its own colour, nudged toward the theme's accent.
    fn typed_icon(&mut self, ctx: &egui::Context, kind: rivet_look::mdi::Kind, px: f32) -> Option<egui::TextureHandle> {
        let dark = ctx.global_style().visuals.dark_mode;
        let col = rivet_look::mdi::tint(kind.color, self.accent(), dark);
        let size = (px * ctx.pixels_per_point()).round().max(8.0) as u32;
        let key = (kind.path.as_ptr() as usize, col.to_array(), size);
        if let Some(t) = self.mdi_icons.get(&key) {
            return t.clone();
        }
        let t = icons::render_svg(rivet_look::mdi::svg(kind.path, col).as_bytes(), size).map(|img| ctx.load_texture(format!("mdi-{}-{size}-{:?}", kind.key, col.to_array()), img, egui::TextureOptions::LINEAR));
        self.mdi_icons.insert(key, t.clone());
        t
    }

    // ---------------------------------------------------------------- workspace and files

    /// Ask the desktop's file picker for a file to open, or a folder (in a new window with
    /// `window`). Typing a path stays in the quick panel (Open Folder by Path…).
    pub(crate) fn ask_open(&mut self, files: bool, window: bool) {
        if self.shot.is_some() {
            return;
        }
        let start = self.tabs.get(self.active).and_then(|t| t.path.as_deref()).and_then(Path::parent).map(Path::to_path_buf).or_else(|| self.root.clone());
        let (want, ask) = match (files, window) {
            (true, _) => (Want::OpenFile, Ask::open_many(t!("chooser-open-file"))),
            (false, false) => (Want::OpenFolder, Ask::folder(t!("chooser-open-folder"))),
            (false, true) => (Want::OpenFolderNewWindow, Ask::folder(t!("chooser-open-folder-new-window"))),
        };
        self.chooser.ask(want, ask.in_folder(start.as_deref()));
    }

    /// Ask the desktop's file picker where to save a tab.
    pub(crate) fn save_as(&mut self, i: usize) {
        let Some(t) = self.tabs.get(i) else { return };
        if self.shot.is_some() {
            return;
        }
        let name = if t.path.is_some() { t.name() } else { "untitled.txt".to_string() };
        let dir = t.path.as_deref().and_then(Path::parent).map(Path::to_path_buf).or_else(|| self.root.clone()).unwrap_or_else(rivet_xdg::places::home);
        self.chooser.ask(Want::SaveAs(i), Ask::save(t!("chooser-save-as"), &name).in_folder(Some(&dir)));
    }

    /// What the file picker answered.
    fn chosen(&mut self, want: Want, paths: Vec<PathBuf>) {
        let Some(first) = paths.first().cloned() else { return };
        match want {
            Want::OpenFile => {
                for p in &paths {
                    self.open_file(p);
                }
            }
            Want::OpenFolder => self.open_folder(first),
            Want::OpenFolderNewWindow => self.new_window(Some(first)),
            Want::SaveAs(i) => {
                let Some(t) = self.tabs.get_mut(i) else { return };
                t.path = Some(first);
                if self.save(i) {
                    self.rescan();
                }
            }
        }
    }

    pub(crate) fn open_folder(&mut self, p: PathBuf) {
        let p = std::fs::canonicalize(&p).unwrap_or(p);
        if !p.is_dir() {
            self.note = Some((t!("msg-no-folder", path = p.display().to_string()), true));
            return;
        }
        self.root = Some(p.clone());
        self.open_dirs.clear();
        self.files.clear();
        self.folders.clear();
        self.files_gen += 1;
        self.rescan();
        self.s.remember(p);
        self.s.save();
    }

    /// List the workspace's files again, on a thread of its own (a big folder takes seconds);
    /// the answer is taken in by `take_scan`. Checks scan right away, to draw the result.
    pub(crate) fn rescan(&mut self) {
        let Some(root) = self.root.clone() else { return };
        if self.shot.is_some() {
            let (files, cut) = workspace::scan(&root);
            self.set_files(files, cut);
            return;
        }
        if self.scan_rx.as_ref().is_some_and(|(r, _)| *r == root) {
            return; // one is running already
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(workspace::scan(&root));
        });
        self.scan_rx = Some((self.root.clone().unwrap_or_default(), rx));
    }

    fn set_files(&mut self, files: Vec<String>, cut: bool) {
        if files != self.files {
            self.folders = workspace::folders(&files);
            self.files = files;
            self.files_gen += 1;
        }
        self.files_cut = cut;
    }

    pub(crate) fn scan_running(&self) -> bool {
        self.scan_rx.is_some()
    }

    /// A finished scan, when it's for the workspace still open.
    fn take_scan(&mut self, ctx: &egui::Context) {
        let Some((root, rx)) = &self.scan_rx else { return };
        match rx.try_recv() {
            Ok((files, cut)) => {
                let current = self.root.as_ref() == Some(root);
                self.scan_rx = None;
                if current {
                    self.set_files(files, cut);
                    ctx.request_repaint();
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.scan_rx = None,
        }
    }

    /// Open a file in a tab to keep (or show its tab when it's open already).
    pub(crate) fn open_file(&mut self, p: &Path) {
        self.open_file_as(p, false);
    }

    /// Open a file as a preview (single click, Go to File): it takes the place of the last
    /// preview until it's kept.
    pub(crate) fn preview_file(&mut self, p: &Path) {
        self.open_file_as(p, true);
    }

    fn open_file_as(&mut self, p: &Path, preview: bool) {
        // A file opened from a list or the sidebar takes over from the terminal.
        self.term.had_keyboard = false;
        let p = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        if let Some(i) = self.tabs.iter().position(|t| t.path.as_deref() == Some(p.as_path())) {
            self.active = i;
            if !preview {
                self.tabs[i].preview = false;
            }
            return;
        }
        if p.is_dir() {
            self.open_folder(p);
            return;
        }
        match workspace::open_text(&p) {
            Ok(text) => {
                let indent = self.indent_for(&text);
                let tab = Tab {
                    path: Some(p.clone()),
                    saved: text.clone(),
                    text: crate::text::Text::new(text),
                    dirty_seen: Default::default(),
                    hist_seen: 0,
                    disk: mtime(&p),
                    cache: Default::default(),
                    line_col: (1, 1),
                    preview,
                    sels: Vec::new(),
                    lang: Default::default(),
                    indent,
                    hist: Default::default(),
                    gutter: Default::default(),
                    structure: Default::default(),
                    words: Default::default(),
                };
                // A new preview takes the old one's place (when it wasn't changed).
                match self.tabs.iter().position(|t| t.preview && !t.dirty()).filter(|_| preview) {
                    Some(i) => {
                        self.tabs[i] = tab;
                        self.active = i;
                    }
                    None => {
                        self.tabs.push(tab);
                        self.active = self.tabs.len() - 1;
                    }
                }
                // A file from outside the workspace is remembered for itself.
                if !self.root.as_ref().is_some_and(|r| p.starts_with(r)) {
                    self.s.remember(p);
                    self.s.save();
                }
                // Show it in the tree.
                if let (Some(root), Some(path)) = (self.root.clone(), self.tabs.get(self.active).and_then(|t| t.path.clone()))
                    && let Ok(rel) = path.strip_prefix(&root)
                {
                    let mut dir = rel.parent();
                    while let Some(d) = dir.filter(|d| !d.as_os_str().is_empty()) {
                        self.open_dirs.insert(d.to_string_lossy().replace('\\', "/"));
                        dir = d.parent();
                    }
                }
            }
            Err(e) => self.note = Some((t!("msg-open-failed", path = p.display().to_string(), error = e.to_string()), true)),
        }
    }

    pub(crate) fn new_tab(&mut self) {
        let indent = self.default_indent();
        self.tabs.push(Tab {
            path: None,
            text: Default::default(),
            saved: String::new(),
            dirty_seen: Default::default(),
            hist_seen: 0,
            disk: None,
            cache: Default::default(),
            line_col: (1, 1),
            preview: false,
            sels: Vec::new(),
            lang: Default::default(),
            indent,
            hist: Default::default(),
            gutter: Default::default(),
            structure: Default::default(),
            words: Default::default(),
        });
        self.active = self.tabs.len() - 1;
        self.focus_editor = true;
    }

    /// The indentation from the settings (new files, and files that don't show theirs).
    pub(crate) fn default_indent(&self) -> crate::ops::Indent {
        crate::ops::Indent { tabs: self.s.use_tabs, width: self.s.tab_width.clamp(1, 8) }
    }

    /// A file's indentation: its own when it can be told (and that's wanted), else the default.
    pub(crate) fn indent_for(&self, text: &str) -> crate::ops::Indent {
        let d = self.default_indent();
        match crate::ops::detect_indent(text).filter(|_| self.s.detect_indent) {
            // A tab's width isn't in the file: keep the chosen one.
            Some(i) if i.tabs => crate::ops::Indent { tabs: true, width: d.width },
            Some(i) => i,
            None => d,
        }
    }

    /// Save a tab; a new file asks where first. Returns whether it was saved.
    pub(crate) fn save(&mut self, i: usize) -> bool {
        if crate::settings::NO_SAVE.load(std::sync::atomic::Ordering::Relaxed) && std::env::var_os("RIVET_EDIT_WRITE").is_none() {
            return false;
        }
        let Some(t) = self.tabs.get_mut(i) else { return false };
        let Some(p) = t.path.clone() else {
            self.save_as(i);
            return false;
        };
        match workspace::write_text(&p, &t.text) {
            Ok(()) => {
                t.mark_saved();
                t.disk = mtime(&p);
                self.note = Some((t!("msg-saved", name = t.name()), false));
                self.lsp.saved(&p);
                self.git.poke();
                true
            }
            Err(e) => {
                self.note = Some((t!("msg-save-failed", path = p.display().to_string(), error = e.to_string()), true));
                false
            }
        }
    }

    pub(crate) fn save_all(&mut self) {
        for i in 0..self.tabs.len() {
            if self.tabs[i].dirty() && self.tabs[i].path.is_some() {
                self.save(i);
            }
        }
    }

    /// Close a tab, asking first when it has changes (unless `force`).
    pub(crate) fn close_tab(&mut self, i: usize, force: bool) {
        if i >= self.tabs.len() {
            return;
        }
        if !force && self.tabs[i].dirty() {
            self.prompt = Some(Prompt::CloseTab(i));
            return;
        }
        if let Some(p) = self.tabs.remove(i).path {
            self.closed.retain(|c| *c != p);
            self.closed.push(p);
        }
        if self.active >= self.tabs.len() {
            self.active = self.tabs.len().saturating_sub(1);
        } else if self.active > i {
            self.active -= 1;
        }
    }

    pub(crate) fn rel(&self, p: &Path) -> String {
        match &self.root {
            Some(r) => p.strip_prefix(r).map(|x| x.to_string_lossy().into_owned()).unwrap_or_else(|_| p.display().to_string()),
            None => p.display().to_string(),
        }
    }

    /// Another Rivet Edit window (its own copy of the program), on `folder` or empty. Each window
    /// is a workspace of its own: its tabs, language servers and history.
    pub(crate) fn new_window(&mut self, folder: Option<PathBuf>) {
        if self.shot.is_some() {
            return;
        }
        let Ok(exe) = std::env::current_exe() else { return };
        let mut cmd = std::process::Command::new(exe);
        match folder {
            Some(f) => cmd.arg(f),
            None => cmd.arg("--new-window"),
        };
        if let Err(e) = cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() {
            self.note = Some((t!("msg-window-failed", error = e.to_string()), true));
        }
    }

    /// A file or folder dropped on the window or handed over by a later launch: a file opens
    /// in a tab, a folder becomes the workspace (or opens in a window of its own when there is one).
    pub(crate) fn open_dropped(&mut self, p: PathBuf) {
        if !p.is_dir() {
            self.open_file(&p);
        } else if self.root.is_none() {
            self.open_folder(p);
        } else {
            self.new_window(Some(p));
        }
    }

    pub(crate) fn workspace_name(&self) -> Option<String> {
        self.root.as_ref().and_then(|r| r.file_name()).map(|n| n.to_string_lossy().into_owned())
    }

    /// Files changed elsewhere: reloaded when they have no changes here.
    /// Git's tick: the status now and then, staged copies for the open files, and what
    /// finished (a note, and files a command changed on disk read again).
    fn git_tick(&mut self, ctx: &egui::Context) {
        let open: Vec<PathBuf> = self.tabs.iter().filter_map(|t| t.path.clone()).collect();
        let focused = ctx.input(|i| i.focused);
        let was_running = self.git.running.is_some();
        let news = self.git.tick(ctx, self.root.as_deref(), &open, focused);
        if news.note.is_some() {
            self.note = news.note;
        }
        // A command that may have changed files (discard, pull, switching branch): read them.
        if was_running && self.git.running.is_none() {
            self.check_disk();
            self.rescan();
        }
    }

    /// Files changed on disk, the file list and Git's status, checked on another thread.
    fn pulse(&mut self, ctx: &egui::Context) {
        if self.shot.is_some() {
            return;
        }
        let pulse = self.pulse.get_or_insert_with(|| {
            self.git.pulsed = true;
            crate::pulse::Pulse::start(ctx.clone(), self.git.status_reply())
        });
        let focused = ctx.input(|i| i.focused);
        pulse.watch(crate::pulse::Watch { files: self.tabs.iter().filter_map(|t| Some((t.path.clone()?, t.disk))).collect(), root: self.root.clone().filter(|_| !self.files_cut), repo: self.git.repo.clone().filter(|_| focused && self.git.running.is_none()) });
        for f in pulse.found() {
            match f {
                crate::pulse::Found::Disk => self.check_disk(),
                crate::pulse::Found::Files(root, files, cut) => {
                    if self.root.as_ref() == Some(&root) {
                        self.set_files(files, cut);
                    }
                }
            }
        }
    }

    fn check_disk(&mut self) {
        for t in &mut self.tabs {
            let Some(p) = &t.path else { continue };
            let now = mtime(p);
            if now != t.disk {
                if t.dirty() {
                    self.note = Some((t!("msg-changed-on-disk", name = t.name()), true));
                    t.disk = now;
                } else if let Ok(text) = workspace::open_text(p) {
                    t.text.set(text);
                    t.sels.clear();
                    t.mark_saved();
                    t.disk = now;
                }
            }
        }
    }

    // ---------------------------------------------------------------- keys

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.quick.is_some() || self.prompt.is_some() {
            return;
        }
        // A terminal with the keyboard keeps most keys for the program in it; the copy and
        // paste keys are only ever the terminal's.
        let in_term = self.terminal_has_keyboard(ctx);
        let keep = |a: &rivet_look::keys::Action, chord: &rivet_look::keys::Chord| if in_term { terminal::terminal_keeps(a.id, chord) } else { !matches!(a.id, "terminal_copy" | "terminal_paste") };
        for id in self.s.keys.take_where(ctx, |s| s == rivet_look::keys::Scope::Window, keep) {
            match id {
                "next_tab" | "previous_tab" if in_term => self.step_terminal(id == "previous_tab"),
                "preferences" if self.prefs_open => {
                    self.prefs_open = false;
                    rivet_look::prefs::give_back(ctx, &self.prefs_win);
                }
                "go_to_definition" | "find_references" | "rename_symbol" | "format_document" | "quick_fix" | "back" | "forward" if self.prefs_open => {}
                "show_git" => {
                    self.act(ctx, id);
                    ctx.memory_mut(|m| m.request_focus(egui::Id::unique("git-message")));
                }
                id => self.act(ctx, id),
            }
        }
    }

    /// A tooltip's words, with the action's keys now after them when it has any.
    pub(crate) fn tip(&self, text: &str, a: &rivet_look::keys::Action) -> String {
        match self.s.keys.shown(a) {
            k if k.is_empty() => text.to_string(),
            k => t!("tip-keys", words = text, keys = k),
        }
    }

    /// Do what an action does: from its keys, a menu, the command list or the right-click menu.
    pub(crate) fn act(&mut self, ctx: &egui::Context, id: &str) {
        use navigate::NavCmd;
        let has_tab = !self.tabs.is_empty();
        let mut changed = true;
        match id {
            "new_file" => self.new_tab(),
            "new_window" => self.new_window(None),
            "open_folder" => self.ask_open(false, false),
            "open_in_new_window" => self.ask_open(false, true),
            "open_file" => self.ask_open(true, false),
            "save" if has_tab => self.save_formatted(ctx),
            "save_as" if has_tab => self.save_as(self.active),
            "save_all" => self.save_all(),
            "quit" => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            "undo" => self.undo_asked.push(false),
            "redo" => self.undo_asked.push(true),
            "find" | "replace" if has_tab => self.open_find(ctx, id == "replace"),
            "find_next" | "find_previous" => self.find_step(ctx, id == "find_previous"),
            "search_folder" => self.open_search(),
            "go_to_definition" => self.nav.pending = Some(NavCmd::Definition),
            "find_references" => self.nav.pending = Some(NavCmd::References),
            "rename_symbol" => self.nav.pending = Some(NavCmd::Rename),
            "format_document" => self.nav.pending = Some(NavCmd::Format),
            "quick_fix" => self.nav.pending = Some(NavCmd::Actions),
            "back" => self.nav.pending = Some(NavCmd::Back),
            "forward" => self.nav.pending = Some(NavCmd::Forward),
            "toggle_terminal" => self.toggle_terminal(ctx),
            "new_terminal" => self.new_terminal(ctx, None),
            "close_terminal" => {
                if let Some(id) = self.term.tabs.get(self.term.active).map(|t| t.id) {
                    self.close_terminal(ctx, id, false);
                }
            }
            "terminal_copy" => self.terminal_copy(ctx),
            "terminal_paste" => self.terminal_paste(),
            "sidebar" => self.s.show_sidebar = !self.s.show_sidebar,
            "word_wrap" => self.s.word_wrap = !self.s.word_wrap,
            "line_numbers" => self.s.line_numbers = !self.s.line_numbers,
            "status_bar" => self.s.show_statusbar = !self.s.show_statusbar,
            "menu_bar" => self.s.show_menubar = !self.s.show_menubar,
            "zoom_in" => self.s.code_size = (self.s.code_size + 1.0).min(32.0),
            "zoom_out" => self.s.code_size = (self.s.code_size - 1.0).max(8.0),
            "zoom_reset" => self.s.code_size = Settings::default().code_size,
            "quick_open" if self.root.is_some() || has_tab => self.open_quick(quick::QuickKind::Files),
            "go_to_line" if has_tab => self.open_quick(quick::QuickKind::Line),
            "next_tab" | "previous_tab" if has_tab => {
                let step = if id == "next_tab" { 1 } else { self.tabs.len() - 1 };
                self.active = (self.active + step) % self.tabs.len();
            }
            "close_tab" => self.close_tab(self.active, false),
            "reopen_tab" => {
                if let Some(p) = self.closed.pop() {
                    self.open_file(&p);
                }
            }
            "show_git" => self.show_git(),
            "commit" => self.commit(),
            "stage_file" | "unstage_file" if has_tab => self.stage_open(id == "stage_file"),
            "next_change" | "previous_change" if has_tab => self.step_change(id == "previous_change"),
            "show_change" if has_tab => self.show_change(),
            "switch_branch" => self.open_branches(),
            "fetch" => {
                self.git.run(crate::vcs::Op::Fetch);
            }
            "pull" => {
                self.git.run(crate::vcs::Op::Pull);
            }
            "push" | "publish_branch" => {
                self.git.run(crate::vcs::Op::Push);
            }
            "quick_actions" => self.open_quick(quick::QuickKind::Commands),
            "preferences" => self.prefs_open = true,
            "keyboard_shortcuts" | "about" => {
                self.prefs_open = true;
                self.prefs_page = if id == "about" { prefs::Page::About } else { prefs::Page::Keyboard };
            }
            id => {
                changed = false;
                if let Some(n) = keys::TABS_BY_NUMBER.iter().position(|a| a.id == id) {
                    if n < self.tabs.len() {
                        self.active = n;
                    }
                } else if let Some(a) = self.s.keys.action(id).filter(|a| a.scope == rivet_look::keys::Scope::Text) {
                    self.text_asked.push(a.id);
                }
            }
        }
        if changed && matches!(id, "sidebar" | "word_wrap" | "line_numbers" | "status_bar" | "menu_bar" | "zoom_in" | "zoom_out" | "zoom_reset") {
            self.s.save();
        }
    }
}

impl eframe::App for EditApp {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        // What the right-click menu asked for, as if typed.
        raw.events.append(&mut self.inject);
        if let Some(shot) = &self.shot
            && !self.lsp_held
        {
            rivet_kit::scripted_click("RIVET_EDIT", shot.frames(), raw);
            // RIVET_EDIT_PICK=X,Y: a left click there at frame 45 (an item in a menu opened by
            // RIVET_EDIT_RIGHTCLICK).
            if let Some(pos) = std::env::var("RIVET_EDIT_PICK").ok().and_then(|v| {
                let (a, b) = v.split_once(',')?;
                Some(egui::Pos2::new(a.trim().parse().ok()?, b.trim().parse().ok()?))
            }) {
                match shot.frames() {
                    44 => raw.events.push(egui::Event::PointerMoved(pos)),
                    45 => raw.events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: Default::default() }),
                    46 => raw.events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: Default::default() }),
                    _ => {}
                }
            }
            // Checks: RIVET_EDIT_KEY="ctrl+d ctrl+d Tab" presses those, one a frame, once things
            // settle (text:abc types a, b and c, a frame each; _ is a space); RIVET_EDIT_TYPE=text
            // types it after them.
            if let Ok(keys) = std::env::var("RIVET_EDIT_KEY") {
                let list: Vec<String> = keys
                    .split_whitespace()
                    .flat_map(|k| match k.strip_prefix("text:") {
                        Some(t) => t.chars().map(|c| format!("text:{}", if c == '_' { ' ' } else { c })).collect(),
                        None => vec![k.to_string()],
                    })
                    .collect();
                let f = shot.frames() as usize;
                if (40..40 + list.len()).contains(&f)
                    && let Some(t) = list[f - 40].strip_prefix("text:")
                {
                    raw.events.push(egui::Event::Text(t.to_string()));
                } else if (40..40 + list.len()).contains(&f) {
                    let k = list[f - 40].as_str();
                    let mut m = Modifiers::NONE;
                    let mut name = k;
                    while let Some((pre, rest)) = name.split_once('+') {
                        match pre {
                            "ctrl" => m.command = true,
                            "shift" => m.shift = true,
                            "alt" => m.alt = true,
                            _ => {}
                        }
                        m.ctrl = m.command;
                        name = rest;
                    }
                    if let Some(key) = Key::from_name(name).or_else(|| Key::from_name(&name.to_uppercase())) {
                        raw.events.push(egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: m });
                    }
                }
                if f == 40 + list.len()
                    && let Ok(t) = std::env::var("RIVET_EDIT_TYPE")
                {
                    raw.events.push(egui::Event::Text(t));
                }
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.keep_session();
        self.chooser.watch(frame);
        rivet_look::crash::show_unseen(&ctx, &crate::CRASH);
        // Files dragged in from other apps: the toolkit only reports them on X11, so listen on
        // Wayland too.
        if !self.drops_started && self.shot.is_none() {
            self.drops_started = true;
            rivet_kit::wldrop::start_for(frame, &ctx);
        }
        // A later launch handed over what it was asked to open.
        let asked: Vec<rivet_xdg::instance::Message> = self.inbox.as_ref().map(|rx| rx.try_iter().collect()).unwrap_or_default();
        for m in asked {
            let dir = m.dir().unwrap_or_else(rivet_xdg::places::home);
            for a in m.args() {
                let p = dir.join(rivet_xdg::text::expand_home(&a));
                self.focus_editor |= p.is_file();
                self.open_dropped(p);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        if let Some((want, paths)) = self.chooser.show(&ctx) {
            self.chosen(want, paths);
        }
        // Settings changed on another computer: read them again.
        if self.sync.as_ref().is_some_and(|s| s.changed()) {
            self.s = Settings::load();
        }
        let c = self.choice();
        // The code font is the monospace family; the interface follows the desktop.
        self.look.set_fonts(&ctx, "", "", &self.s.code_font);
        self.look.set_style(self.s.look.style);
        self.look.frame(&ctx, &c, self.shot.is_none());
        let kit = self.s.builtin_icons.then(|| {
            let v = ctx.global_style().visuals.clone();
            rivet_look::builtin_icons::BuiltinColors { accent: self.look.accent(&c), bg: v.extreme_bg_color, fg: v.text_color(), dark: v.dark_mode }
        });
        self.icons.set_builtin(kit);
        // Quit was chosen in a question: let this close through.
        if draw::QUIT.swap(false, std::sync::atomic::Ordering::Relaxed) {
            self.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        // Quitting with changes, or with a program running in a terminal: ask first.
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            let ask = if self.tabs.iter().any(Tab::dirty) { Some(Prompt::Quit) } else { self.terminal_running().map(|_| Prompt::QuitRunning) };
            if let Some(ask) = ask {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.prompt = Some(ask);
            }
        }
        if let Some(r) = self.find_pending.take()
            && !self.tabs.is_empty()
        {
            self.open_find(&ctx, r);
        }
        // The menus on the panel: what was chosen there runs here, and F10 opens them there.
        let appmenu = self.appmenu.clone();
        self.terminals_tick(&ctx);
        // F10 is a terminal program's while it has the keyboard.
        if !self.terminal_has_keyboard(&ctx) {
            appmenu.keys(&ctx);
        }
        appmenu.frame(&ctx, |m| self.menus(m, &ctx));
        self.shortcuts(&ctx);
        self.lsp_tick();
        self.nav_tick(&ctx);
        self.plugins_tick(&ctx);
        // A preview that's been edited is kept.
        for t in self.tabs.iter_mut().filter(|t| t.preview && t.dirty()) {
            t.preview = false;
        }
        self.take_scan(&ctx);
        self.pulse(&ctx);
        self.git_tick(&ctx);
        let title = match (self.tabs.get(self.active), self.workspace_name()) {
            (Some(t), Some(w)) => format!("{}{} – {w} – Rivet Edit", if t.dirty() { "● " } else { "" }, t.name()),
            (Some(t), None) => format!("{}{} – Rivet Edit", if t.dirty() { "● " } else { "" }, t.name()),
            (None, Some(w)) => format!("{w} – Rivet Edit"),
            (None, None) => "Rivet Edit".into(),
        };
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
        self.draw(ui, &ctx);
        if self.prefs_open {
            self.prefs_window(&ctx);
        }
        self.lsp_held = self.lsp_wait.is_some_and(|until| std::time::Instant::now() < until) && self.lsp_waiting();
        if let Some(shot) = self.shot.as_mut() {
            if self.lsp_held {
                ctx.request_repaint();
            } else {
                shot.step(&ctx);
            }
        }
    }
}

/// What the file picker was asked for.
enum Want {
    OpenFile,
    OpenFolder,
    OpenFolderNewWindow,
    /// Where to save the tab at this index.
    SaveAs(usize),
}
