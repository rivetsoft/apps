//! What a language server can change: Rename Symbol (F2, with the changes shown before they're
//! made), Format Document (Shift+Alt+F) and Quick Fix (Ctrl+.). Changes to files that aren't
//! open open them in tabs, unsaved, so they can be checked and undone.

use super::*;
use crate::lsp::{self, FileEdit};

/// A question to the server waiting for its answer.
pub(crate) enum Job {
    Rename { old: String, new: String, stamp: Stamp },
    Format { path: PathBuf, generation: u64 },
    Actions { stamp: Stamp },
    Resolve { stamp: Stamp },
}

/// Each open file's edit number when a question was asked: the server's answer is for the text
/// as it was then.
pub(crate) type Stamp = Vec<(PathBuf, u64)>;

/// One changed line in a rename's preview: the file (as shown), its line number, before and after.
pub(crate) type PreviewRow = (String, usize, String, String);

impl EditApp {
    /// The open file with a server, its folder and language, and the cursor's selection.
    fn lsp_here(&self, ctx: &egui::Context) -> Option<(PathBuf, PathBuf, crate::syntax::Lang, (usize, usize))> {
        let t = self.tabs.get(self.active)?;
        let path = t.path.clone()?;
        let lang = if self.s.lsp { t.lang_now()? } else { return None };
        let st = egui::TextEdit::load_state(ctx, egui::Id::unique(("edit-body", Some(path.clone()))))?;
        let r = st.cursor.char_range()?;
        let (a, b) = (r.primary.index.0.min(r.secondary.index.0), r.primary.index.0.max(r.secondary.index.0));
        Some((self.lsp_root(&path), path, lang, (a, b)))
    }

    fn next_job(&mut self, job: Job) -> u64 {
        self.complete_seq += 1;
        self.lsp_job = Some((self.complete_seq, job));
        self.complete_seq
    }

    /// F2: ask for the new name of the thing at the cursor.
    pub(crate) fn rename_start(&mut self, ctx: &egui::Context) {
        let Some((root, path, lang, (a, _))) = self.lsp_here(ctx) else {
            self.note = Some(("Renaming needs a language server for this file".into(), false));
            return;
        };
        if !self.lsp.can(lang, &root).rename {
            self.note = Some((format!("The language server for {} can't rename", lang.name()), false));
            return;
        }
        let Some(t) = self.tabs.get(self.active) else { return };
        let chars: Vec<char> = t.text.chars().collect();
        let Some((x, y)) = crate::ops::word_at(&chars, a) else {
            self.note = Some(("Put the cursor on a name first".into(), false));
            return;
        };
        let old: String = chars[x..y].iter().collect();
        self.prompt = Some(Prompt::RenameSymbol { path, ch: x, name: old.clone(), old });
    }

    /// The new name chosen: ask the server for the changes, shown before they're made.
    pub(crate) fn rename_ask(&mut self, path: PathBuf, ch: usize, old: String, new: String) {
        let new = new.trim().to_string();
        if new.is_empty() || new == old {
            return;
        }
        let Some(t) = self.tabs.iter().find(|t| t.path.as_deref() == Some(path.as_path())) else { return };
        let Some(lang) = t.lang_now() else { return };
        let (text, generation) = (t.text.clone(), t.text.generation());
        let root = self.lsp_root(&path);
        let stamp = self.stamp();
        let seq = self.next_job(Job::Rename { old, new: new.clone(), stamp });
        if !self.lsp.rename(lsp::Doc { path: &path, root: &root, lang, text: &text, generation }, ch, &new, seq) {
            self.lsp_job = None;
        }
    }

    /// Shift+Alt+F: a plugin's formatter for the open file's language, else the server's.
    pub(crate) fn format_start(&mut self, ctx: &egui::Context) {
        if self.plugin_format(ctx, false) {
            return;
        }
        let Some((root, path, lang, _)) = self.lsp_here(ctx) else {
            self.note = Some(("Formatting needs a language server or a formatter plugin for this file".into(), false));
            return;
        };
        if !self.lsp.can(lang, &root).format {
            self.note = Some((format!("The language server for {} can't format", lang.name()), false));
            return;
        }
        let Some(t) = self.tabs.get(self.active) else { return };
        let (text, generation, ind) = (t.text.clone(), t.text.generation(), t.indent);
        let seq = self.next_job(Job::Format { path: path.clone(), generation });
        self.lsp.format(lsp::Doc { path: &path, root: &root, lang, text: &text, generation }, ind.width.max(1), !ind.tabs, seq);
    }

    /// Ctrl+.: the quick fixes and refactorings at the cursor, in the quick panel.
    pub(crate) fn actions_start(&mut self, ctx: &egui::Context) {
        let Some((root, path, lang, range)) = self.lsp_here(ctx) else {
            self.note = Some(("Quick fixes need a language server for this file".into(), false));
            return;
        };
        if !self.lsp.can(lang, &root).actions {
            self.note = Some((format!("The language server for {} has no quick fixes", lang.name()), false));
            return;
        }
        let Some(t) = self.tabs.get(self.active) else { return };
        let (text, generation) = (t.text.clone(), t.text.generation());
        let diags = self.lsp.diags.get(&path).cloned().unwrap_or_default();
        let stamp = self.stamp();
        let seq = self.next_job(Job::Actions { stamp });
        self.lsp.actions(lsp::Doc { path: &path, root: &root, lang, text: &text, generation }, range, &diags, seq);
    }

    /// A quick fix picked: make its changes (asking for them first when the server sends them
    /// later), and have the server run its command.
    pub(crate) fn run_action(&mut self, a: lsp::Action) {
        let Some((root, lang)) = self.tabs.get(self.active).and_then(|t| Some((self.lsp_root(t.path.as_ref()?), t.lang_now()?))) else { return };
        match (&a.edit, &a.command) {
            (Some(edit), _) if !edit.is_empty() => {
                let utf8 = self.lsp.utf8(lang, &root);
                let stamp = self.actions_stamp.clone();
                self.apply_edit(edit.clone(), utf8, Some(&stamp));
                if let Some(c) = &a.command {
                    self.lsp.run_command(lang, &root, c);
                }
            }
            (_, Some(c)) => {
                self.lsp.run_command(lang, &root, c);
            }
            _ if !a.raw.is_null() => {
                let stamp = self.actions_stamp.clone();
                let seq = self.next_job(Job::Resolve { stamp });
                if !self.lsp.resolve_action(lang, &root, &a.raw, seq) {
                    self.lsp_job = None;
                    self.note = Some((format!("{} has no changes to make", a.title), false));
                }
            }
            _ => self.note = Some((format!("{} has no changes to make", a.title), false)),
        }
    }

    /// The server's answers to these questions, and changes it asks for on its own.
    pub(crate) fn lsp_change_answer(&mut self, ev: lsp::Event) {
        let utf8 = self.tabs.get(self.active).and_then(|t| Some((t.path.clone()?, t.lang_now()?))).is_some_and(|(p, l)| self.lsp.utf8(l, &self.lsp_root(&p)));
        if let lsp::Event::ServerEdit { edit } = ev {
            self.apply_edit(edit, utf8, None);
            return;
        }
        let seq = match &ev {
            lsp::Event::Edit { seq, .. } | lsp::Event::Formatted { seq, .. } | lsp::Event::Actions { seq, .. } | lsp::Event::Refused { seq, .. } => *seq,
            _ => return,
        };
        let Some((s, job)) = self.lsp_job.take() else { return };
        if s != seq {
            self.lsp_job = Some((s, job));
            return;
        }
        match (job, ev) {
            (_, lsp::Event::Refused { message, .. }) => {
                let m = message.trim().trim_end_matches('.');
                self.note = Some((if m.is_empty() { "The language server couldn't do that".into() } else { format!("The language server couldn't do that: {m}") }, true));
            }
            (Job::Rename { old, new, stamp }, lsp::Event::Edit { edit, .. }) => {
                if edit.iter().all(|f| f.edits.is_empty()) {
                    self.note = Some((format!("Nothing to rename for {old}"), false));
                    return;
                }
                let rows = self.preview_rows(&edit, utf8);
                self.prompt = Some(Prompt::EditPreview { title: format!("Rename {old} to {new}?"), edit, utf8, rows, stamp });
            }
            (Job::Resolve { stamp }, lsp::Event::Edit { edit, .. }) => {
                self.apply_edit(edit, utf8, Some(&stamp));
            }
            (Job::Format { path, generation }, lsp::Event::Formatted { edits, .. }) => {
                let Some(t) = self.tabs.iter_mut().find(|t| t.path.as_deref() == Some(path.as_path())) else { return };
                if t.text.generation() != generation {
                    self.note = Some(("The file changed while formatting. Try again.".into(), true));
                    return;
                }
                let new = lsp::apply(&t.text, &edits, utf8);
                if new == *t.text {
                    self.note = Some(("Already formatted".into(), false));
                } else {
                    t.text.set(new);
                    t.sels.clear();
                    t.preview = false;
                    self.note = Some(("Formatted".into(), false));
                }
            }
            (Job::Actions { stamp }, lsp::Event::Actions { mut actions, .. }) => {
                if actions.is_empty() {
                    self.note = Some(("No quick fixes here".into(), false));
                    return;
                }
                actions.sort_by_key(|a| (!a.preferred, !a.kind.starts_with("quickfix")));
                self.actions = actions;
                self.actions_stamp = stamp;
                self.open_quick(quick::QuickKind::Actions);
            }
            _ => {}
        }
    }

    /// Each changed line, before and after, for a rename's preview.
    fn preview_rows(&self, edit: &[FileEdit], utf8: bool) -> Vec<PreviewRow> {
        let mut rows = Vec::new();
        for f in edit {
            let old = match self.tabs.iter().find(|t| t.path.as_deref() == Some(f.path.as_path())) {
                Some(t) => t.text.to_string(),
                None => crate::workspace::read_text(&f.path).unwrap_or_default(),
            };
            let new = lsp::apply(&old, &f.edits, utf8);
            let (ol, nl): (Vec<&str>, Vec<&str>) = (old.lines().collect(), new.lines().collect());
            let mut lines: Vec<u32> = f.edits.iter().map(|e| e.start.0).collect();
            lines.sort();
            lines.dedup();
            for l in lines {
                let l = l as usize;
                rows.push((self.rel(&f.path), l + 1, ol.get(l).unwrap_or(&"").trim().to_string(), nl.get(l).unwrap_or(&"").trim().to_string()));
            }
        }
        rows
    }

    /// Every open file's edit number now.
    fn stamp(&self) -> Stamp {
        self.tabs.iter().filter_map(|t| Some((t.path.clone()?, t.text.generation()))).collect()
    }

    /// Whether a file the edit changes was edited here after `stamp` was taken.
    fn changed_since(&self, edit: &[FileEdit], stamp: &Stamp) -> bool {
        edit.iter().filter(|f| !f.edits.is_empty()).any(|f| {
            let path = std::fs::canonicalize(&f.path).unwrap_or_else(|_| f.path.clone());
            self.tabs.iter().filter(|t| t.path.as_deref() == Some(path.as_path())).any(|t| stamp.iter().any(|(p, g)| *p == path && *g != t.text.generation()))
        })
    }

    /// Make the changes, file by file: open tabs change in place, other files open in tabs with
    /// the changes made, unsaved. The tab shown stays the same. With a `stamp`, nothing changes
    /// when a file was edited since the server was asked.
    pub(crate) fn apply_edit(&mut self, edit: Vec<FileEdit>, utf8: bool, stamp: Option<&Stamp>) {
        if stamp.is_some_and(|s| self.changed_since(&edit, s)) {
            self.note = Some(("The file changed in the meantime. Try again.".into(), true));
            return;
        }
        let active = self.active;
        let mut files = 0;
        for f in edit.into_iter().filter(|f| !f.edits.is_empty()) {
            let path = std::fs::canonicalize(&f.path).unwrap_or(f.path);
            let i = match self.tabs.iter().position(|t| t.path.as_deref() == Some(path.as_path())) {
                Some(i) => i,
                None => {
                    let n = self.tabs.len();
                    self.open_file(&path);
                    if self.tabs.len() == n {
                        continue;
                    }
                    self.tabs.len() - 1
                }
            };
            let t = &mut self.tabs[i];
            let new = lsp::apply(&t.text, &f.edits, utf8);
            t.text.set(new);
            t.sels.clear();
            t.preview = false;
            files += 1;
        }
        self.active = active.min(self.tabs.len().saturating_sub(1));
        if files > 1 {
            self.note = Some((format!("Changed {files} files. Save them to keep the changes."), false));
        }
    }
}
