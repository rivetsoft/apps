//! The quick panels (Rivet's shared one): Go to File (Ctrl+P) finds a workspace file by
//! typing a few letters of its name or path; Quick Actions (Ctrl+Shift+P) runs anything by name; Go
//! to Line (Ctrl+G); and Open Folder / Open File, where a path is typed with its folders listed.

use std::path::{Path, PathBuf};

use eframe::egui;
use rivet_look::quick::{QuickEvent, QuickPanel, QuickRow, QuickText, fuzzy_score};
use rivet_look::theme::Mode;

use super::folds::TreeCmd;
use super::*;
use crate::keys;

/// At most this many files are listed in Go to File (the best matches).
const SHOWN: usize = 100;

/// Go to File's candidates and their ranking for a query, kept until the query, the file list
/// or the open tabs change.
#[derive(Default)]
pub(crate) struct FileRank {
    query: String,
    files_gen: u64,
    tabs: Vec<Option<PathBuf>>,
    /// Every file: its path and its path inside the workspace.
    pub cands: Vec<(PathBuf, String)>,
    /// Indexes into `cands`, best first.
    pub ranked: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum QuickKind {
    Files,
    Commands,
    Line,
    /// The editor's color schemes, previewed while highlighted.
    Themes,
    /// Definitions or uses found (Go to Definition with several, Find References).
    Places,
    /// The language server's quick fixes and refactorings at the cursor.
    Actions,
    /// The open tab's language: told from the file, plain text, or one chosen.
    Language,
    /// The open tab's indentation: tabs or spaces, how many, convert, detect.
    Indent,
    /// Git branches to switch to, or a new one named by what's typed.
    Branches,
    /// Type a path; `files` also lists (and opens) files, else only folders; `window` opens the
    /// folder chosen in a new window.
    Browse {
        files: bool,
        window: bool,
    },
}

#[derive(Clone, Debug, PartialEq)]
enum Cmd {
    NewFile,
    NewFileHere,
    OpenFolder,
    NewWindow,
    OpenFolderNewWindow,
    OpenFile,
    BrowseFolder,
    BrowseFile,
    Save,
    SaveAs,
    SaveAll,
    CloseTab,
    GoToFile,
    GoToLine,
    Find,
    Replace,
    SearchFiles,
    Sidebar,
    WordWrap,
    LineNumbers,
    StatusBar,
    MenuBar,
    Theme(Mode),
    Bigger,
    Smaller,
    Preferences,
    Themes,
    Language,
    Indentation,
    VimKeys,
    Nav(super::navigate::NavCmd),
    ConvertIndent(bool),
    Reload,
    Recent(PathBuf),
    FormatOnSave,
    /// A plugin's command: the plugin, the command.
    Plugin(String, String),
    ShowGit,
    Commit,
    StageFile(bool),
    StageAll,
    NextChange(bool),
    ShowChange,
    Branches,
    Git(crate::vcs::Op),
    Tree(super::folds::TreeCmd),
    /// Show (true) or hide the terminal panel.
    ShowTerminal(bool),
    /// Any other action, by its id (crate::keys).
    Act(&'static str),
}

struct Action {
    group: &'static str,
    label: String,
    keys: String,
    state: Option<bool>,
    cmd: Cmd,
}

/// `~/x` → the home folder's x.
fn expand(p: &str) -> PathBuf {
    match p.strip_prefix('~') {
        Some(rest) => rivet_xdg::places::home().join(rest.trim_start_matches('/')),
        None => PathBuf::from(p),
    }
}

/// A folder as the folder query shows it: the home folder as `~`, with a `/` after it.
fn folder_query(p: &Path) -> String {
    format!("{}/", rivet_xdg::text::tidy_path(p).trim_end_matches('/'))
}

impl EditApp {
    pub(crate) fn open_quick(&mut self, kind: QuickKind) {
        let mut p = QuickPanel::new();
        if let QuickKind::Browse { .. } = kind {
            p.query = folder_query(self.root.as_deref().and_then(Path::parent).unwrap_or(&rivet_xdg::places::home()));
        }
        self.quick = Some((kind, p));
    }

    /// Rank the files for `q`, reusing the last ranking when nothing changed, and narrowing it
    /// when the query only grew (what didn't match "mai" won't match "main").
    pub(crate) fn rank_files(&mut self, q: &str) {
        let tabs: Vec<Option<PathBuf>> = self.tabs.iter().map(|t| t.path.clone()).collect();
        let mut rank = self.file_rank.take().unwrap_or_default();
        let same_files = rank.files_gen == self.files_gen && rank.tabs == tabs && !rank.cands.is_empty();
        if same_files && rank.query == q {
            self.file_rank = Some(rank);
            return;
        }
        if !same_files {
            let mut cands: Vec<(PathBuf, String)> = Vec::new();
            for p in tabs.iter().flatten() {
                cands.push((p.clone(), self.rel(p)));
            }
            if let Some(r) = &self.root {
                let open: std::collections::HashSet<&PathBuf> = tabs.iter().flatten().collect();
                for f in &self.files {
                    let p = r.join(f);
                    if !open.contains(&p) {
                        cands.push((p, f.clone()));
                    }
                }
            }
            rank.cands = cands;
            rank.ranked.clear();
            rank.query.clear();
        }
        // Narrow the last matches when the query grew; else look at every file.
        let pool: Vec<usize> = if same_files && !rank.query.is_empty() && q.starts_with(rank.query.as_str()) { std::mem::take(&mut rank.ranked) } else { (0..rank.cands.len()).collect() };
        let mut scored: Vec<(i32, usize)> = pool
            .into_iter()
            .filter_map(|i| {
                let rel = &rank.cands[i].1;
                let name = rel.rsplit('/').next().unwrap_or(rel);
                fuzzy_score(name, q).max(fuzzy_score(rel, q).map(|s| s - 150)).map(|s| (s, i))
            })
            .collect();
        if !q.is_empty() {
            scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| rank.cands[a.1].1.len().cmp(&rank.cands[b.1].1.len())));
        }
        rank.ranked = scored.into_iter().map(|(_, i)| i).collect();
        rank.query = q.to_string();
        rank.files_gen = self.files_gen;
        rank.tabs = tabs;
        self.file_rank = Some(rank);
    }

    fn actions(&self) -> Vec<Action> {
        let has_tab = !self.tabs.is_empty();
        let has_root = self.root.is_some();
        let mut out = Vec::new();
        let k = |a: &rivet_look::keys::Action| self.s.keys.shown(a);
        let mut add = |group, label: &str, keys: String, state, cmd, on: bool| {
            if on {
                out.push(Action { group, label: label.to_string(), keys, state, cmd });
            }
        };
        add(t!("quick-group-file"), t!("action-quick_open"), k(&keys::GO_TO_FILE), None, Cmd::GoToFile, has_root || has_tab);
        add(t!("quick-group-file"), t!("action-new_file"), k(&keys::NEW_FILE), None, Cmd::NewFile, true);
        add(t!("quick-group-file"), t!("quick-new-file-in-the-workspace"), String::new(), None, Cmd::NewFileHere, has_root);
        add(t!("quick-group-file"), t!("action-open_folder"), k(&keys::OPEN_FOLDER), None, Cmd::OpenFolder, true);
        add(t!("quick-group-file"), t!("quick-new-window"), k(&keys::NEW_WINDOW), None, Cmd::NewWindow, true);
        add(t!("quick-group-file"), t!("action-open_in_new_window"), k(&keys::OPEN_IN_NEW_WINDOW), None, Cmd::OpenFolderNewWindow, true);
        add(t!("quick-group-file"), t!("action-open_file"), k(&keys::OPEN_FILE), None, Cmd::OpenFile, true);
        add(t!("quick-group-file"), t!("quick-open-folder-by-path"), String::new(), None, Cmd::BrowseFolder, true);
        add(t!("quick-group-file"), t!("quick-open-file-by-path"), String::new(), None, Cmd::BrowseFile, true);
        add(t!("quick-group-file"), t!("ask-save"), k(&keys::SAVE), None, Cmd::Save, has_tab);
        add(t!("quick-group-file"), t!("action-save_as"), k(&keys::SAVE_AS), None, Cmd::SaveAs, has_tab);
        add(t!("quick-group-file"), t!("ask-save-all"), k(&keys::SAVE_ALL), None, Cmd::SaveAll, has_tab);
        add(t!("quick-group-file"), t!("quick-close-tab"), k(&keys::CLOSE_TAB), None, Cmd::CloseTab, has_tab);
        add(t!("quick-group-go"), t!("action-go_to_line"), k(&keys::GO_TO_LINE), None, Cmd::GoToLine, has_tab);
        add(t!("quick-group-go"), t!("action-go_to_definition"), k(&keys::GO_TO_DEFINITION), None, Cmd::Nav(super::navigate::NavCmd::Definition), has_tab);
        add(t!("quick-group-go"), t!("action-find_references"), k(&keys::FIND_REFERENCES), None, Cmd::Nav(super::navigate::NavCmd::References), has_tab);
        add(t!("quick-group-go"), t!("quick-show-what-it-is-hover"), String::new(), None, Cmd::Nav(super::navigate::NavCmd::Hover), has_tab);
        add(t!("quick-group-go"), t!("quick-back"), k(&keys::BACK), None, Cmd::Nav(super::navigate::NavCmd::Back), has_tab);
        add(t!("quick-group-go"), t!("quick-forward"), k(&keys::FORWARD), None, Cmd::Nav(super::navigate::NavCmd::Forward), has_tab);
        add(t!("quick-group-edit"), t!("group-find"), k(&keys::FIND_IN_FILE), None, Cmd::Find, has_tab);
        add(t!("quick-group-edit"), t!("key-replace"), k(&keys::REPLACE), None, Cmd::Replace, has_tab);
        add(t!("quick-group-edit"), t!("action-search_folder"), k(&keys::SEARCH_FOLDER), None, Cmd::SearchFiles, has_root);
        add(t!("quick-group-edit"), t!("action-rename_symbol"), k(&keys::RENAME_SYMBOL), None, Cmd::Nav(super::navigate::NavCmd::Rename), has_tab);
        add(t!("quick-group-edit"), t!("action-format_document"), k(&keys::FORMAT_DOCUMENT), None, Cmd::Nav(super::navigate::NavCmd::Format), has_tab);
        add(t!("quick-group-edit"), t!("action-quick_fix"), k(&keys::QUICK_FIX), None, Cmd::Nav(super::navigate::NavCmd::Actions), has_tab);
        let tree = self.tabs.get(self.active).is_some_and(|t| t.structure.active());
        add(t!("quick-group-edit"), t!("action-expand_selection"), k(&keys::EXPAND_SELECTION), None, Cmd::Tree(TreeCmd::Expand), tree);
        add(t!("quick-group-edit"), t!("action-shrink_selection"), k(&keys::SHRINK_SELECTION), None, Cmd::Tree(TreeCmd::Shrink), tree);
        add(t!("quick-group-view"), t!("action-fold"), k(&keys::FOLD), None, Cmd::Tree(TreeCmd::Fold), tree);
        add(t!("quick-group-view"), t!("action-unfold"), k(&keys::UNFOLD), None, Cmd::Tree(TreeCmd::Unfold), tree);
        add(t!("quick-group-view"), t!("action-fold_all"), k(&keys::FOLD_ALL), None, Cmd::Tree(TreeCmd::FoldAll), tree);
        add(t!("quick-group-view"), t!("action-unfold_all"), k(&keys::UNFOLD_ALL), None, Cmd::Tree(TreeCmd::UnfoldAll), tree);
        add(t!("quick-group-view"), t!("toolbar-sidebar"), k(&keys::SIDEBAR), Some(self.s.show_sidebar), Cmd::Sidebar, true);
        add(t!("quick-group-view"), t!("action-word_wrap"), k(&keys::WORD_WRAP), Some(self.s.word_wrap), Cmd::WordWrap, true);
        add(t!("quick-group-view"), t!("action-line_numbers"), k(&keys::LINE_NUMBERS), Some(self.s.line_numbers), Cmd::LineNumbers, true);
        add(t!("quick-group-view"), t!("action-status_bar"), k(&keys::STATUS_BAR), Some(self.s.show_statusbar), Cmd::StatusBar, true);
        add(t!("quick-group-view"), t!("quick-menu-bar"), k(&keys::MENU_BAR), Some(self.s.show_menubar), Cmd::MenuBar, true);
        add(t!("quick-group-view"), t!("action-zoom_in"), k(&keys::BIGGER_CODE), None, Cmd::Bigger, true);
        add(t!("quick-group-view"), t!("action-zoom_out"), k(&keys::SMALLER_CODE), None, Cmd::Smaller, true);
        add(t!("quick-group-view"), keys::USUAL_CODE_SIZE.words(), k(&keys::USUAL_CODE_SIZE), None, Cmd::Act(keys::USUAL_CODE_SIZE.id), true);
        for a in [keys::NEXT_TAB, keys::PREVIOUS_TAB] {
            add(t!("quick-group-go"), a.words(), k(&a), None, Cmd::Act(a.id), self.tabs.len() > 1);
        }
        add(t!("quick-group-file"), keys::REOPEN_TAB.words(), k(&keys::REOPEN_TAB), None, Cmd::Act(keys::REOPEN_TAB.id), !self.closed.is_empty());
        add(t!("quick-group-view"), keys::TERMINAL.words(), k(&keys::TERMINAL), Some(self.term.open), Cmd::ShowTerminal(!self.term.open), true);
        add(t!("quick-group-view"), keys::NEW_TERMINAL.words(), k(&keys::NEW_TERMINAL), None, Cmd::Act(keys::NEW_TERMINAL.id), true);
        add(t!("quick-group-view"), keys::CLOSE_TERMINAL.words(), k(&keys::CLOSE_TERMINAL), None, Cmd::Act(keys::CLOSE_TERMINAL.id), self.term.open);
        add(t!("quick-group-theme"), t!("quick-follow-system"), String::new(), Some(self.s.look.mode == Mode::System && !self.s.look.follow_desktop_colors), Cmd::Theme(Mode::System), true);
        add(t!("quick-group-theme"), t!("quick-light"), String::new(), Some(self.s.look.mode == Mode::Light && !self.s.look.follow_desktop_colors), Cmd::Theme(Mode::Light), true);
        add(t!("quick-group-theme"), t!("quick-dark"), String::new(), Some(self.s.look.mode == Mode::Dark && !self.s.look.follow_desktop_colors), Cmd::Theme(Mode::Dark), true);
        add(t!("quick-group-editor"), t!("quick-color-theme"), String::new(), None, Cmd::Themes, true);
        add(t!("quick-group-editor"), t!("quick-change-language"), String::new(), None, Cmd::Language, has_tab);
        add(t!("quick-group-editor"), t!("quick-vim-keys"), String::new(), Some(self.s.vim_keys), Cmd::VimKeys, true);
        add(t!("quick-group-editor"), t!("quick-format-on-save"), String::new(), Some(self.s.format_on_save), Cmd::FormatOnSave, true);
        add(t!("quick-group-editor"), t!("quick-indentation"), String::new(), None, Cmd::Indentation, has_tab);
        add(t!("quick-group-editor"), t!("quick-convert-indentation-to-spaces"), String::new(), None, Cmd::ConvertIndent(false), has_tab);
        add(t!("quick-group-editor"), t!("quick-convert-indentation-to-tabs"), String::new(), None, Cmd::ConvertIndent(true), has_tab);
        add(t!("quick-group-app"), t!("start-preferences"), k(&keys::PREFERENCES), None, Cmd::Preferences, true);
        add(t!("quick-group-app"), keys::KEYBOARD_SHORTCUTS.words(), k(&keys::KEYBOARD_SHORTCUTS), None, Cmd::Act(keys::KEYBOARD_SHORTCUTS.id), true);
        add(t!("quick-group-workspace"), t!("tree-reload"), String::new(), None, Cmd::Reload, has_root);
        let repo = self.git.repo.is_some();
        let up = self.git.status.as_ref().is_some_and(|s| s.branch.upstream.is_some());
        add(t!("quick-group-git"), t!("action-show_git"), k(&keys::SHOW_GIT), None, Cmd::ShowGit, has_root);
        add(t!("quick-group-git"), t!("action-commit"), k(&keys::COMMIT), None, Cmd::Commit, repo);
        add(t!("quick-group-git"), t!("action-stage_file"), k(&keys::STAGE_FILE), None, Cmd::StageFile(true), repo && has_tab);
        add(t!("quick-group-git"), t!("action-unstage_file"), k(&keys::UNSTAGE_FILE), None, Cmd::StageFile(false), repo && has_tab);
        add(t!("quick-group-git"), t!("git-stage-all-changes"), String::new(), None, Cmd::StageAll, repo);
        add(t!("quick-group-git"), t!("action-next_change"), k(&keys::NEXT_CHANGE), None, Cmd::NextChange(false), has_tab);
        add(t!("quick-group-git"), t!("action-previous_change"), k(&keys::PREVIOUS_CHANGE), None, Cmd::NextChange(true), has_tab);
        add(t!("quick-group-git"), t!("action-show_change"), k(&keys::SHOW_CHANGE), None, Cmd::ShowChange, has_tab);
        add(t!("quick-group-git"), t!("action-switch_branch"), k(&keys::SWITCH_BRANCH), None, Cmd::Branches, repo);
        add(t!("quick-group-git"), t!("action-fetch"), k(&keys::FETCH), None, Cmd::Git(crate::vcs::Op::Fetch), repo);
        add(t!("quick-group-git"), t!("action-pull"), k(&keys::PULL), None, Cmd::Git(crate::vcs::Op::Pull), repo && up);
        add(t!("quick-group-git"), if up { t!("git-push") } else { t!("git-publish") }, k(&keys::PUSH), None, Cmd::Git(crate::vcs::Op::Push), repo);
        add(t!("quick-group-git"), t!("quick-sync-pull-then-push"), String::new(), None, Cmd::Git(crate::vcs::Op::Sync), repo && up);
        add(t!("quick-group-git"), t!("git-undo-commit"), String::new(), None, Cmd::Git(crate::vcs::Op::UndoCommit), repo);
        add(t!("quick-group-git"), t!("git-init"), String::new(), None, Cmd::ShowGit, has_root && !repo && !self.git.looking);
        for p in &self.s.recent {
            if Some(p) != self.root.as_ref() {
                out.push(Action { group: t!("quick-group-recent"), label: t!("quick-open-recent", path = rivet_xdg::text::tidy_path(p)), keys: String::new(), state: None, cmd: Cmd::Recent(p.clone()) });
            }
        }
        for (id, command, title) in self.plugin_commands() {
            out.push(Action { group: t!("quick-group-plugin"), label: title, keys: String::new(), state: None, cmd: Cmd::Plugin(id, command) });
        }
        out
    }

    fn run(&mut self, ctx: &egui::Context, cmd: Cmd) {
        match cmd {
            Cmd::Act(id) => self.act(ctx, id),
            Cmd::ShowTerminal(on) => self.show_terminal(ctx, on),
            Cmd::NewFile => self.new_tab(),
            Cmd::NewFileHere => self.prompt = Some(Prompt::NewFile { folder: String::new(), name: String::new() }),
            Cmd::OpenFolder => self.ask_open(false, false),
            Cmd::BrowseFolder => self.open_quick(QuickKind::Browse { files: false, window: false }),
            Cmd::BrowseFile => self.open_quick(QuickKind::Browse { files: true, window: false }),
            Cmd::SaveAs => self.save_as(self.active),
            Cmd::NewWindow => self.new_window(None),
            Cmd::OpenFolderNewWindow => self.ask_open(false, true),
            Cmd::OpenFile => self.ask_open(true, false),
            Cmd::Save => self.save_formatted(ctx),
            Cmd::SaveAll => self.save_all(),
            Cmd::CloseTab => self.close_tab(self.active, false),
            Cmd::GoToFile => self.open_quick(QuickKind::Files),
            Cmd::GoToLine => self.open_quick(QuickKind::Line),
            Cmd::Find => self.find_pending = Some(false),
            Cmd::Replace => self.find_pending = Some(true),
            Cmd::SearchFiles => self.open_search(),
            Cmd::Sidebar => self.s.show_sidebar = !self.s.show_sidebar,
            Cmd::WordWrap => self.s.word_wrap = !self.s.word_wrap,
            Cmd::Tree(c) => self.tree_asked = Some(c),
            Cmd::LineNumbers => self.s.line_numbers = !self.s.line_numbers,
            Cmd::StatusBar => self.s.show_statusbar = !self.s.show_statusbar,
            Cmd::MenuBar => self.s.show_menubar = !self.s.show_menubar,
            Cmd::Theme(m) => {
                self.s.look.mode = m;
                self.s.look.follow_desktop_colors = false;
            }
            Cmd::Bigger => self.s.code_size = (self.s.code_size + 1.0).min(32.0),
            Cmd::Smaller => self.s.code_size = (self.s.code_size - 1.0).max(8.0),
            Cmd::Preferences => self.prefs_open = true,
            Cmd::Themes => self.open_quick(QuickKind::Themes),
            Cmd::Language => self.open_quick(QuickKind::Language),
            Cmd::Nav(c) => self.nav.pending = Some(c),
            Cmd::FormatOnSave => self.s.format_on_save = !self.s.format_on_save,
            Cmd::Plugin(id, command) => self.plugin_command(ctx, &id, &command),
            Cmd::VimKeys => {
                self.s.vim_keys = !self.s.vim_keys;
                self.vim = Default::default();
            }
            Cmd::Indentation => self.open_quick(QuickKind::Indent),
            Cmd::ConvertIndent(tabs) => self.convert_indent(tabs),
            Cmd::Reload => self.rescan(),
            Cmd::ShowGit => self.show_git(),
            Cmd::Commit => self.commit(),
            Cmd::StageFile(on) => self.stage_open(on),
            Cmd::StageAll => {
                self.git.run(crate::vcs::Op::StageAll);
            }
            Cmd::NextChange(back) => self.step_change(back),
            Cmd::ShowChange => self.show_change(),
            Cmd::Branches => self.open_branches(),
            Cmd::Git(op) => {
                if !self.git.run(op) {
                    self.note = Some((t!("quick-git-busy").into(), true));
                }
            }
            Cmd::Recent(p) => {
                if p.is_dir() {
                    self.open_folder(p);
                } else {
                    self.open_file(&p);
                }
            }
        }
        self.s.save();
    }

    /// Rewrite the open file's indentation as tabs or spaces (and indent with them from now on).
    pub(crate) fn convert_indent(&mut self, tabs: bool) {
        let Some(t) = self.tabs.get_mut(self.active) else { return };
        let new = crate::ops::convert_indent(&t.text, tabs, t.indent.width);
        t.indent.tabs = tabs;
        t.sels.clear();
        let changed = new != *t.text;
        t.text.set(new);
        if changed {
            t.preview = false;
        }
        self.note = Some((if changed { if tabs { t!("quick-indent-now-tabs") } else { t!("quick-indent-now-spaces") }.to_string() } else { t!("quick-indent-matches").into() }, false));
    }

    /// Draw the open quick panel, if any, and act on what's chosen.
    pub(crate) fn quick_panel(&mut self, ctx: &egui::Context) {
        let Some((kind, mut panel)) = self.quick.take() else { return };
        let q = panel.query.trim().to_string();
        let search = self.icon(ctx, &["edit-find-symbolic", "system-search-symbolic"], 18.0);
        let mut keep = true;
        match kind {
            QuickKind::Files => {
                self.rank_files(&q);
                let rank = self.file_rank.take().unwrap_or_default();
                // Only the rows shown are drawn (icons are cached per kind of file).
                let rows: Vec<QuickRow> = rank
                    .ranked
                    .iter()
                    .take(SHOWN)
                    .map(|i| {
                        let rel = &rank.cands[*i].1;
                        let (dir, name) = rel.rsplit_once('/').unwrap_or(("", rel));
                        let icon = self.file_icon(ctx, name, 24.0);
                        QuickRow::Item { icon, name: name.to_string(), sub: if dir.is_empty() { self.workspace_name().unwrap_or_default() } else { dir.replace('/', " › ") } }
                    })
                    .collect();
                let open_first = match self.s.keys.shown(&keys::OPEN_FOLDER) {
                    k if k.is_empty() => t!("quick-open-folder-first").to_string(),
                    k => t!("quick-open-folder-first-keys", keys = k.as_str()),
                };
                let empty = if self.root.is_none() && self.tabs.is_empty() {
                    open_first.as_str()
                } else if self.scan_running() && self.files.is_empty() {
                    t!("quick-listing")
                } else {
                    t!("quick-files-none")
                };
                let text = QuickText { hint: t!("quick-files-hint"), empty, legend: &rivet_look::quick::legend(&[("Up/Down", t!("legend-choose")), ("Enter", t!("legend-open")), ("Esc", t!("legend-close"))]), none: "" };
                let picked = match panel.show(ctx, "edit-quick-files", &rows, &text, search.as_ref()) {
                    Some(QuickEvent::Pick(i)) => {
                        keep = false;
                        rank.ranked.get(i).map(|c| rank.cands[*c].0.clone())
                    }
                    Some(QuickEvent::Close) => {
                        keep = false;
                        None
                    }
                    None => None,
                };
                self.file_rank = Some(rank);
                if let Some(p) = picked {
                    self.preview_file(&p);
                }
            }
            QuickKind::Commands => {
                let mut ranked: Vec<(i32, Action)> = self
                    .actions()
                    .into_iter()
                    .filter_map(|a| {
                        let by_label = fuzzy_score(&a.label, &q);
                        let by_both = fuzzy_score(&format!("{} {}", a.group, a.label), &q).map(|v| v - 200);
                        by_label.max(by_both).map(|v| (v, a))
                    })
                    .collect();
                if !q.is_empty() {
                    ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
                }
                let rows: Vec<QuickRow> = ranked.iter().map(|(_, a)| QuickRow::Command { group: a.group.to_string(), label: a.label.clone(), keys: a.keys.clone(), state: a.state }).collect();
                let text = QuickText { hint: t!("quick-commands-hint"), empty: t!("quick-commands-none"), legend: &rivet_look::quick::legend(&[("Up/Down", t!("legend-choose")), ("Enter", t!("legend-run")), ("Esc", t!("legend-close"))]), none: "" };
                match panel.show(ctx, "edit-quick-commands", &rows, &text, search.as_ref()) {
                    Some(QuickEvent::Pick(i)) => {
                        if let Some((_, a)) = ranked.into_iter().nth(i) {
                            // On / off options keep the list open, to flip several in a row.
                            let stay = a.state.is_some() && !matches!(a.cmd, Cmd::Theme(_));
                            self.quick = None;
                            self.run(ctx, a.cmd);
                            if stay && self.quick.is_none() {
                                self.quick = Some((kind, panel));
                            }
                            return;
                        }
                        keep = false;
                    }
                    Some(QuickEvent::Close) => keep = false,
                    None => {}
                }
            }
            QuickKind::Themes => {
                // "Follow the app", then every scheme, dark ones first; the highlighted one is
                // shown in the editor straight away (Esc puts the old one back).
                let mut names: Vec<(String, &'static str)> = vec![(String::new(), "Rivet")];
                names.extend(crate::schemes::SCHEMES.iter().filter(|s| s.dark).map(|s| (s.name.to_string(), t!("quick-dark"))));
                names.extend(crate::schemes::SCHEMES.iter().filter(|s| !s.dark).map(|s| (s.name.to_string(), t!("quick-light"))));
                let shown_name = |n: &str| if n.is_empty() { t!("quick-follow-app-colors").to_string() } else { n.to_string() };
                let mut ranked: Vec<(i32, usize)> = names.iter().enumerate().filter_map(|(i, (n, g))| fuzzy_score(&shown_name(n), &q).max(fuzzy_score(&format!("{g} {}", shown_name(n)), &q).map(|v| v - 200)).map(|v| (v, i))).collect();
                if !q.is_empty() {
                    ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
                }
                let current = self.s.code_scheme.clone();
                let rows: Vec<QuickRow> = ranked.iter().map(|(_, i)| QuickRow::Command { group: names[*i].1.to_string(), label: shown_name(&names[*i].0), keys: String::new(), state: Some(names[*i].0 == current) }).collect();
                let text = QuickText { hint: t!("quick-themes-hint"), empty: t!("quick-themes-none"), legend: &rivet_look::quick::legend(&[("Up/Down", t!("legend-preview")), ("Enter", t!("legend-choose-one")), ("Esc", t!("legend-keep-current"))]), none: "" };
                let ev = panel.show(ctx, "edit-quick-themes", &rows, &text, search.as_ref());
                // Preview the highlighted one.
                let hi = ranked.get(panel.sel).map(|(_, i)| names[*i].0.clone());
                if self.scheme_preview != hi {
                    self.scheme_preview = hi;
                    ctx.request_repaint();
                }
                match ev {
                    Some(QuickEvent::Pick(i)) => {
                        if let Some((_, k)) = ranked.get(i) {
                            self.s.code_scheme = names[*k].0.clone();
                            self.s.save();
                        }
                        self.scheme_preview = None;
                        keep = false;
                    }
                    Some(QuickEvent::Close) => {
                        self.scheme_preview = None;
                        keep = false;
                    }
                    None => {}
                }
            }
            QuickKind::Actions => {
                let ranked: Vec<usize> = (0..self.actions.len()).filter(|i| fuzzy_score(&self.actions[*i].title, &q).is_some()).collect();
                let rows: Vec<QuickRow> = ranked.iter().map(|i| QuickRow::Item { icon: None, name: self.actions[*i].title.clone(), sub: action_kind(&self.actions[*i].kind).into() }).collect();
                let text = QuickText { hint: t!("quick-fixes-hint"), empty: t!("quick-nothing-matches"), legend: &rivet_look::quick::legend(&[("Up/Down", t!("legend-choose")), ("Enter", t!("legend-apply")), ("Esc", t!("legend-close"))]), none: "" };
                match panel.show(ctx, "edit-quick-actions", &rows, &text, search.as_ref()) {
                    Some(QuickEvent::Pick(i)) => {
                        if let Some(a) = ranked.get(i).and_then(|k| self.actions.get(*k)).cloned() {
                            self.run_action(a);
                        }
                        keep = false;
                    }
                    Some(QuickEvent::Close) => keep = false,
                    None => {}
                }
            }
            QuickKind::Places => {
                // Filter by file name or line text.
                let ranked: Vec<usize> = (0..self.nav.list.len())
                    .filter(|i| {
                        q.is_empty() || {
                            let s = &self.nav.list[*i];
                            fuzzy_score(&format!("{} {}", s.path.to_string_lossy(), s.preview), &q).is_some()
                        }
                    })
                    .collect();
                let rows: Vec<QuickRow> = self.spot_rows(ctx, &ranked);
                let title = self.nav.list_title.clone();
                let text = QuickText { hint: &title, empty: t!("quick-nothing-matches"), legend: &rivet_look::quick::legend(&[("Up/Down", t!("legend-choose")), ("Enter", t!("legend-go-there")), ("Esc", t!("legend-close"))]), none: "" };
                match panel.show(ctx, "edit-quick-places", &rows, &text, search.as_ref()) {
                    Some(QuickEvent::Pick(i)) => {
                        if let Some(s) = ranked.get(i).and_then(|k| self.nav.list.get(*k)).cloned() {
                            self.jump_to(s.path, s.ch);
                        }
                        keep = false;
                    }
                    Some(QuickEvent::Close) => keep = false,
                    None => {}
                }
            }
            QuickKind::Language => {
                use crate::syntax::{Lang, Pick};
                let Some(t) = self.tabs.get(self.active) else { return };
                let found = crate::syntax::shown_name(&t.name(), &t.text, Pick::Auto);
                let now = t.lang;
                let mut picks: Vec<(Pick, String, &str)> = vec![(Pick::Auto, t!("quick-lang-auto", language = found), t!("quick-group-file")), (Pick::Plain, t!("quick-lang-plain").into(), t!("quick-group-file"))];
                picks.extend(Lang::ALL.iter().map(|l| (Pick::Lang(*l), l.name().to_string(), t!("quick-group-language"))));
                let mut ranked: Vec<(i32, usize)> = picks.iter().enumerate().filter_map(|(i, (_, label, _))| fuzzy_score(label, &q).map(|v| (v, i))).collect();
                if !q.is_empty() {
                    ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
                }
                let rows: Vec<QuickRow> = ranked.iter().map(|(_, i)| QuickRow::Command { group: picks[*i].2.to_string(), label: picks[*i].1.clone(), keys: String::new(), state: Some(picks[*i].0 == now) }).collect();
                let text = QuickText { hint: t!("quick-lang-hint"), empty: t!("quick-lang-none"), legend: &rivet_look::quick::legend(&[("Enter", t!("legend-choose-one")), ("Esc", t!("legend-close"))]), none: "" };
                match panel.show(ctx, "edit-quick-lang", &rows, &text, search.as_ref()) {
                    Some(QuickEvent::Pick(i)) => {
                        if let (Some((_, k)), Some(t)) = (ranked.get(i), self.tabs.get_mut(self.active)) {
                            t.lang = picks[*k].0;
                        }
                        keep = false;
                    }
                    Some(QuickEvent::Close) => keep = false,
                    None => {}
                }
            }
            QuickKind::Indent => {
                let Some(t) = self.tabs.get(self.active) else { return };
                let now = t.indent;
                let found = crate::ops::detect_indent(&t.text);
                #[derive(Clone, Copy)]
                enum Do {
                    Tabs(bool),
                    Width(usize),
                    Detect,
                    Convert(bool),
                }
                let mut opts: Vec<(Do, String, &str, Option<bool>)> = vec![(Do::Tabs(false), t!("quick-indent-spaces").into(), t!("quick-group-tab-key"), Some(!now.tabs)), (Do::Tabs(true), t!("quick-indent-tabs").into(), t!("quick-group-tab-key"), Some(now.tabs))];
                for w in [2usize, 3, 4, 8] {
                    opts.push((Do::Width(w), if now.tabs { t!("quick-tab-size", width = w) } else { t!("quick-spaces", width = w) }, t!("quick-group-width"), Some(now.width == w)));
                }
                let detect = match found {
                    Some(i) if i.tabs => t!("quick-detect-tabs").to_string(),
                    Some(i) => t!("quick-detect-spaces", width = i.width),
                    None => t!("quick-detect-none").to_string(),
                };
                opts.push((Do::Detect, detect, t!("quick-group-file"), None));
                opts.push((Do::Convert(false), t!("quick-convert-indentation-to-spaces").into(), t!("quick-group-file"), None));
                opts.push((Do::Convert(true), t!("quick-convert-indentation-to-tabs").into(), t!("quick-group-file"), None));
                let mut ranked: Vec<(i32, usize)> = opts.iter().enumerate().filter_map(|(i, o)| fuzzy_score(&o.1, &q).map(|v| (v, i))).collect();
                if !q.is_empty() {
                    ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
                }
                let rows: Vec<QuickRow> = ranked.iter().map(|(_, i)| QuickRow::Command { group: opts[*i].2.to_string(), label: opts[*i].1.clone(), keys: String::new(), state: opts[*i].3 }).collect();
                let text = QuickText { hint: t!("quick-indent-hint"), empty: t!("quick-nothing-matches"), legend: &rivet_look::quick::legend(&[("Enter", t!("legend-choose-one")), ("Esc", t!("legend-close"))]), none: "" };
                match panel.show(ctx, "edit-quick-indent", &rows, &text, search.as_ref()) {
                    Some(QuickEvent::Pick(i)) => {
                        if let Some((_, k)) = ranked.get(i) {
                            match opts[*k].0 {
                                Do::Tabs(tabs) => {
                                    if let Some(t) = self.tabs.get_mut(self.active) {
                                        t.indent.tabs = tabs;
                                    }
                                }
                                Do::Width(w) => {
                                    if let Some(t) = self.tabs.get_mut(self.active) {
                                        t.indent.width = w;
                                    }
                                }
                                Do::Detect => {
                                    let text = self.tabs.get(self.active).map(|t| t.text.clone()).unwrap_or_default();
                                    let ind = self.indent_for(&text);
                                    let ind = if self.s.detect_indent { ind } else { crate::ops::detect_indent(&text).unwrap_or(ind) };
                                    if let Some(t) = self.tabs.get_mut(self.active) {
                                        t.indent = ind;
                                    }
                                }
                                Do::Convert(tabs) => self.convert_indent(tabs),
                            }
                        }
                        keep = false;
                    }
                    Some(QuickEvent::Close) => keep = false,
                    None => {}
                }
            }
            QuickKind::Branches => {
                if self.git.branches.is_none() {
                    self.git.load_branches();
                }
                let list = self.git.branches.clone();
                let typed = q.trim().replace(' ', "-");
                let mut ranked: Vec<(i32, usize)> = list.iter().flatten().enumerate().filter_map(|(i, b)| fuzzy_score(&b.name, &q).map(|v| (v, i))).collect();
                if !q.is_empty() {
                    ranked.sort_by_key(|r| std::cmp::Reverse(r.0));
                }
                // A name typed that's no branch yet: offer to make it.
                let create = !typed.is_empty() && list.as_ref().is_some_and(|l| !l.iter().any(|b| b.name == typed));
                let now = chrono::Utc::now().timestamp();
                // The branches matching first; making a new one last (Enter takes the best match).
                let b = list.as_deref().unwrap_or_default();
                let mut rows: Vec<QuickRow> = ranked.iter().map(|(_, i)| QuickRow::Command { group: if b[*i].remote { t!("quick-group-remote").into() } else { t!("quick-group-branch").into() }, label: b[*i].name.clone(), keys: ago(now - b[*i].time), state: b[*i].current.then_some(true) }).collect();
                if create {
                    rows.push(QuickRow::Command { group: t!("quick-group-new").into(), label: t!("quick-create-branch", branch = typed.as_str()), keys: String::new(), state: None });
                }
                let empty = if list.is_none() { t!("quick-branches-reading") } else { t!("quick-branches-none") };
                let text = QuickText { hint: t!("quick-branches-hint"), empty, legend: &rivet_look::quick::legend(&[("Enter", t!("legend-switch")), ("Esc", t!("legend-close"))]), none: "" };
                match panel.show(ctx, "edit-quick-branches", &rows, &text, search.as_ref()) {
                    Some(QuickEvent::Pick(i)) => {
                        if create && i == ranked.len() {
                            self.git.run(crate::vcs::Op::CreateBranch(typed));
                        } else if let Some((_, k)) = ranked.get(i) {
                            let br = &b[*k];
                            if !br.current {
                                self.git.run(crate::vcs::Op::Checkout { name: br.name.clone(), remote: br.remote });
                            }
                        }
                        keep = false;
                    }
                    Some(QuickEvent::Close) => keep = false,
                    None => {
                        if list.is_none() {
                            ctx.request_repaint_after(std::time::Duration::from_millis(50));
                        }
                    }
                }
            }
            QuickKind::Line => {
                let lines = self.tabs.get(self.active).map(|t| t.text.lines().count().max(1)).unwrap_or(1);
                let n = q.parse::<usize>().ok().filter(|n| *n >= 1);
                let rows: Vec<QuickRow> = match n {
                    Some(n) => vec![QuickRow::Command { group: t!("quick-group-go").into(), label: t!("quick-line", line = n.min(lines).to_string()), keys: String::new(), state: None }],
                    None => Vec::new(),
                };
                let hint = t!("quick-line-hint", lines = lines.to_string());
                let text = QuickText { hint: &hint, empty: t!("quick-line-none"), legend: &rivet_look::quick::legend(&[("Enter", t!("legend-go")), ("Esc", t!("legend-close"))]), none: "" };
                match panel.show(ctx, "edit-quick-line", &rows, &text, search.as_ref()) {
                    Some(QuickEvent::Pick(_)) => {
                        if let Some(n) = n {
                            self.goto = Some(n.min(lines));
                        }
                        keep = false;
                    }
                    Some(QuickEvent::Close) => keep = false,
                    None => {}
                }
            }
            QuickKind::Browse { files, window } => {
                // The folder typed so far, and the word after it.
                let (dir_s, word) = match q.rfind('/') {
                    Some(i) => (q[..=i].to_string(), q[i + 1..].to_string()),
                    None => ("~/".to_string(), q.clone()),
                };
                let dir = expand(&dir_s);
                let mut entries: Vec<(bool, String)> = std::fs::read_dir(&dir)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter_map(|e| {
                        let name = e.file_name().to_string_lossy().into_owned();
                        let is_dir = e.path().is_dir();
                        (is_dir || files).then_some((is_dir, name))
                    })
                    .filter(|(_, n)| word.starts_with('.') || !n.starts_with('.'))
                    .collect();
                let mut scored: Vec<(i32, (bool, String))> = entries.drain(..).filter_map(|e| fuzzy_score(&e.1, &word).map(|s| (s + if e.0 { 1 } else { 0 }, e))).collect();
                scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.0.cmp(&a.1.0)).then_with(|| a.1.1.to_lowercase().cmp(&b.1.1.to_lowercase())));
                scored.truncate(200);
                // First row: open the folder typed (folder mode).
                let folder_icon = self.folder_icon(ctx, "", false, 24.0);
                let mut rows: Vec<QuickRow> = Vec::new();
                let open_here = !files && word.is_empty() && dir.is_dir();
                // Tab fills in the highlighted folder or file (the best match when the
                // "Open" row is highlighted), to keep typing below it.
                if !scored.is_empty() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)) {
                    let k = if open_here { panel.sel.saturating_sub(1) } else { panel.sel }.min(scored.len() - 1);
                    let (is_dir, name) = &scored[k].1;
                    panel.query = if *is_dir { format!("{dir_s}{name}/") } else { format!("{dir_s}{name}") };
                    panel.sel = 0;
                    panel.focus = true;
                    ctx.request_repaint();
                }
                if open_here {
                    rows.push(QuickRow::Item {
                        icon: self.folder_icon(ctx, "", true, 24.0),
                        name: t!("quick-open-recent", path = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| dir_s.clone())),
                        sub: if window { t!("quick-as-workspace-new-window").into() } else { t!("quick-as-workspace").into() },
                    });
                }
                for (_, (is_dir, name)) in &scored {
                    let icon = if *is_dir { folder_icon.clone() } else { self.file_icon(ctx, name, 24.0) };
                    rows.push(QuickRow::Item { icon, name: if *is_dir { format!("{name}/") } else { name.clone() }, sub: dir_s.trim_end_matches('/').to_string() });
                }
                let hint = if files {
                    t!("quick-browse-file")
                } else if window {
                    t!("quick-browse-folder-new-window")
                } else {
                    t!("quick-browse-folder")
                };
                let text = QuickText { hint, empty: t!("quick-browse-none"), legend: &rivet_look::quick::legend(&[("Up/Down", t!("legend-choose")), ("Tab", t!("legend-fill-in")), ("Enter", t!("legend-open-or-go-in")), ("Esc", t!("legend-close"))]), none: "" };
                match panel.show(ctx, "edit-quick-browse", &rows, &text, search.as_ref()) {
                    Some(QuickEvent::Pick(i)) => {
                        if open_here && i == 0 {
                            if window {
                                self.new_window(Some(dir.clone()));
                            } else {
                                self.open_folder(dir.clone());
                            }
                            keep = false;
                        } else if let Some((_, (is_dir, name))) = scored.get(i - usize::from(open_here)) {
                            if *is_dir {
                                // Into the folder, to keep typing.
                                panel.query = format!("{dir_s}{name}/");
                                panel.sel = 0;
                                panel.focus = true;
                            } else {
                                self.open_file(&dir.join(name));
                                keep = false;
                            }
                        }
                    }
                    Some(QuickEvent::Close) => keep = false,
                    None => {}
                }
            }
        }
        if keep && self.quick.is_none() {
            self.quick = Some((kind, panel));
        }
    }
}

/// How long ago, shortly ("3 days").
fn ago(secs: i64) -> String {
    let s = secs.max(0);
    match s {
        0..60 => t!("ago-now").into(),
        60..3600 => t!("ago-minutes", count = s / 60),
        3600..86_400 => t!("ago-hours", count = s / 3600),
        86_400..2_592_000 => t!("ago-days", count = s / 86_400),
        2_592_000..31_536_000 => t!("ago-months", count = s / 2_592_000),
        _ => t!("ago-years", count = s / 31_536_000),
    }
}

/// A quick fix's kind, as shown under its title.
fn action_kind(kind: &str) -> &'static str {
    match kind.split('.').take(2).collect::<Vec<_>>().as_slice() {
        ["quickfix", ..] => t!("fix-kind-quickfix"),
        ["refactor", "extract"] => t!("fix-kind-extract"),
        ["refactor", "inline"] => t!("fix-kind-inline"),
        ["refactor", ..] => t!("fix-kind-refactor"),
        ["source", "organizeImports"] => t!("fix-kind-organize-imports"),
        ["source", ..] => t!("fix-kind-source"),
        _ => "",
    }
}
