//! Plugins (docs/extensions.md, through rivet-ext): their formatters for Format Document and
//! Format on Save, their commands in Quick Actions and on their own keys, and (API 2,
//! docs/extensions-api.md) the events they listen for, their status bar items, their diagnostics
//! beside the language server's, and reading and changing the open file; and (API 3) their
//! suggestions beside the server's, their words about what's under the pointer, values they keep
//! and settings changed while they run. Every call goes to the plugin's own program or filter and
//! comes back on a later frame; a suggestion or a hover that comes after its budget is dropped.

use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui;
use rivet_ext::host::formatted;
use rivet_ext::host::{Ask, Incoming};
use rivet_ext::protocol::{self, Applied, EventKind, caps};
use rivet_ext::{Context, Host, Outcome, Ticket};

use super::*;

/// The plugins Edit comes with, written out where every app finds them.
const INCLUDED: &[rivet_ext::Included] = &[rivet_ext::Included { id: "formatters", files: &[("plugin.conf", include_str!("../../data/plugins/formatters/plugin.conf"))] }];

/// What Edit can do for plugins (API 2).
const CAPABILITIES: &[&str] = &[caps::PANELS, caps::EVENTS, caps::DOCUMENT_READ, caps::DOCUMENT_EDIT, caps::COMMAND_KEYS, caps::STATUS_BAR, caps::DIAGNOSTICS, caps::COMPLETE, caps::HOVER, caps::STORAGE, caps::SETTINGS_CHANGED];

/// What the plugins were last told about: the file shown and its edit number, when it was last
/// saved, the folder, and whether the window had the keyboard.
#[derive(Default, PartialEq)]
struct Told {
    file: Option<PathBuf>,
    generation: u64,
    disk: Option<std::time::SystemTime>,
    root: Option<PathBuf>,
    focused: Option<bool>,
}

/// A plugin's formatting on its way: the file and its edit number when asked, and whether the
/// file is saved once it's in.
struct Formatting {
    path: PathBuf,
    generation: u64,
    save: bool,
    ticket: Ticket,
}

pub(crate) struct Plugins {
    pub(crate) host: Host,
    calls: Vec<(String, Ticket)>,
    format: Option<Formatting>,
    told: Told,
}

impl Plugins {
    /// The live plugins; for a screenshot, the ones Edit comes with in a folder of their own,
    /// with RIVET_EDIT_PLUGINS=on turning them on.
    pub(crate) fn new(checking: bool, ctx: Option<egui::Context>) -> Plugins {
        let host = if checking {
            let dir = std::env::temp_dir().join(format!("rivet-edit-plugins-{}", std::process::id()));
            rivet_ext::places::write_included(&dir, INCLUDED);
            // A folder of plugins being written (RIVET_PLUGINS) is shown beside them.
            let dirs = std::env::var_os("RIVET_PLUGINS").map(PathBuf::from).into_iter().chain([dir]).collect();
            let mut h = Host::with("edit", env!("CARGO_PKG_VERSION"), dirs, None);
            if std::env::var("RIVET_EDIT_PLUGINS").as_deref() == Ok("on") {
                let ids: Vec<String> = h.plugins().iter().map(|p| p.manifest.id.clone()).collect();
                for id in ids {
                    h.set_on(&id, true);
                    h.allow_unsandboxed(&id, true);
                }
            }
            h
        } else {
            Host::new("edit", env!("CARGO_PKG_VERSION"), INCLUDED)
        };
        let mut host = host;
        host.set_capabilities(CAPABILITIES);
        if let Some(ctx) = ctx {
            host.set_waker(move || ctx.request_repaint());
        }
        Plugins { host, calls: Vec::new(), format: None, told: Told::default() }
    }
}

/// A file's language as plugins name it: the language server's id (`rust`, `shellscript`),
/// else the name Edit shows for it in small letters (`markdown`).
pub(crate) fn language_id(t: &Tab) -> String {
    match t.lang_now() {
        Some(l) => crate::lsp::language_id(l).to_string(),
        None => crate::syntax::language_name(&t.name()).to_lowercase().replace(' ', ""),
    }
}

/// A plugin's suggestion as the list shows the server's: its kind as the nearest of LSP's.
pub(crate) fn plugin_item(i: protocol::CompletionItem) -> crate::lsp::Item {
    let kind = match i.kind.as_str() {
        "function" => 3,
        "variable" => 6,
        "value" => 12,
        "keyword" => 14,
        "file" => 17,
        "link" => 18,
        _ => 1,
    };
    crate::lsp::Item { sort: i.label.clone(), label: i.label, detail: i.detail, kind, insert: i.text, filter: i.filter, range: None, snippet: false, extra: Vec::new(), chars: i.range, doc: String::new(), raw: serde_json::Value::Null }
}

impl EditApp {
    /// The open file for a plugin's question, with the cursor at `cur`.
    pub(crate) fn plugin_context_at(&self, cur: usize) -> Context {
        let Some(t) = self.tabs.get(self.active) else { return Context { folder: self.root.clone(), ..Default::default() } };
        Context { file: t.path.clone(), folder: self.root.clone(), text: Some(t.text.to_string()), selection: Some((cur, cur)), language: Some(language_id(t)), version: t.text.generation() }
    }

    fn plugin_context(&self, ctx: &egui::Context) -> Context {
        let Some(t) = self.tabs.get(self.active) else { return Context { folder: self.root.clone(), ..Default::default() } };
        let selection = egui::TextEdit::load_state(ctx, egui::Id::unique(("edit-body", t.path.clone()))).and_then(|s| s.cursor.char_range()).map(|r| (r.primary.index.0.min(r.secondary.index.0), r.primary.index.0.max(r.secondary.index.0)));
        Context { file: t.path.clone(), folder: self.root.clone(), text: Some(t.text.to_string()), selection, language: Some(language_id(t)), version: t.text.generation() }
    }

    /// Tells the plugins listening what happened since the last frame (API 2): a file shown,
    /// changed, saved or put away, a folder opened, the window gaining or losing the keyboard.
    fn plugin_events(&mut self, ctx: &egui::Context) {
        let t = self.tabs.get(self.active);
        let now = Told { file: t.and_then(|t| t.path.clone()), generation: t.map_or(0, |t| t.text.generation()), disk: t.and_then(|t| t.disk), root: self.root.clone(), focused: Some(ctx.input(|i| i.focused)) };
        if now == self.plugins.told {
            return;
        }
        let was = std::mem::take(&mut self.plugins.told);
        if now.root != was.root && now.root.is_some() {
            let c = self.plugin_context(ctx);
            self.plugins.host.event(EventKind::Folder, &c);
        }
        if now.file != was.file {
            if let Some(old) = &was.file {
                let c = Context { file: Some(old.clone()), folder: was.root.clone(), version: was.generation, ..Default::default() };
                self.plugins.host.event(EventKind::Close, &c);
            }
            if now.file.is_some() {
                let c = self.plugin_context(ctx);
                self.plugins.host.event(EventKind::Open, &c);
            }
        } else if now.generation != was.generation {
            let c = self.plugin_context(ctx);
            self.plugins.host.event(EventKind::Change, &c);
        }
        if now.file.is_some() && now.file == was.file && now.disk != was.disk && now.disk.is_some() {
            let c = self.plugin_context(ctx);
            self.plugins.host.event(EventKind::Save, &c);
        }
        if now.focused != was.focused && was.focused.is_some() {
            let c = self.plugin_context(ctx);
            self.plugins.host.focus(now.focused == Some(true), &c);
        }
        self.plugins.told = now;
    }

    /// A plugin's change to the open file (API 2): all its edits as one step, which one undo
    /// takes back, made only to the version it read.
    fn plugin_edit(&mut self, ctx: &egui::Context, e: &protocol::EditRequest) -> Applied {
        let Some(t) = self.tabs.get_mut(self.active) else { return Applied { applied: false, version: 0, reason: Some("no file is open".into()) } };
        let version = t.text.generation();
        if e.version != version {
            return Applied { applied: false, version, reason: Some("the file changed since that version".into()) };
        }
        let new = match protocol::apply(&t.text, &e.edits) {
            Ok(n) => n,
            Err(why) => return Applied { applied: false, version, reason: Some(format!("{why:?}")) },
        };
        let id = egui::Id::unique(("edit-body", t.path.clone()));
        let cursor = egui::TextEdit::load_state(ctx, id).and_then(|s| s.cursor.char_range()).map(|r| r.primary.index.0).unwrap_or(0);
        let to = e.selections.as_ref().and_then(|s| s.first()).map(|s| s.1).unwrap_or_else(|| protocol::shift(cursor, &e.edits));
        t.hist.command();
        t.text.set(new);
        t.sels.clear();
        let mut st = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
        st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(to))));
        st.store(ctx, id);
        Applied { applied: true, version: t.text.generation(), reason: None }
    }

    /// The problems plugins found in the open file, as the editor draws the language server's:
    /// (start, end, severity from 1 error to 4 hint, message), in characters.
    pub(crate) fn plugin_diags(&self) -> Vec<super::complete::DiagRange> {
        let Some(t) = self.tabs.get(self.active) else { return Vec::new() };
        let Some(path) = &t.path else { return Vec::new() };
        let len = t.text.chars().count();
        self.plugins.host.diagnostics(path).into_iter().map(|(name, d)| (d.start.min(len), d.end.min(len), d.severity.lsp(), format!("{} ({name})", d.message))).collect()
    }

    /// The plugins' status bar items, in the status bar; a click runs the item's command.
    pub(crate) fn plugin_status(&mut self, ui: &mut egui::Ui) {
        if let Some((id, command)) = rivet_ext::ui::status_items(ui, &self.plugins.host) {
            let ctx = ui.ctx().clone();
            self.plugin_command(&ctx, &id, &command);
        }
    }

    /// Formats the open file with a plugin's formatter for its language, when one is on, and
    /// saves it after when `save`. False when no plugin formats this language.
    pub(crate) fn plugin_format(&mut self, ctx: &egui::Context, save: bool) -> bool {
        let Some(t) = self.tabs.get(self.active) else { return false };
        let lang = language_id(t);
        let Some((id, fid)) = self.plugins.host.formatter(&lang).map(|(m, f)| (m.id.clone(), f.id.clone())) else { return false };
        let (path, generation, ind) = (t.path.clone().unwrap_or_default(), t.text.generation(), t.indent);
        let c = self.plugin_context(ctx);
        let ticket = self.plugins.host.format(&id, &fid, &c, (ind.width.max(1), !ind.tabs));
        self.plugins.format = Some(Formatting { path, generation, save, ticket });
        ctx.request_repaint_after(Duration::from_millis(30));
        true
    }

    /// Save, after formatting with a plugin's formatter when Format on Save is on and one
    /// formats this file's language.
    pub(crate) fn save_formatted(&mut self, ctx: &egui::Context) {
        let has_path = self.tabs.get(self.active).is_some_and(|t| t.path.is_some());
        if !(self.s.format_on_save && has_path && self.plugin_format(ctx, true)) {
            self.save(self.active);
        }
    }

    fn tab_of(&self, path: &Path) -> Option<usize> {
        self.tabs.iter().position(|t| t.path.as_deref() == Some(path))
    }

    /// Once a frame: notices plugins turned on elsewhere, and takes the answers that came.
    pub(crate) fn plugins_tick(&mut self, ctx: &egui::Context) {
        self.plugins.host.refresh();
        self.plugin_events(ctx);
        for (id, command) in rivet_ext::ui::take_keys(ctx, &self.plugins.host, &self.s.keys) {
            self.plugin_command(ctx, &id, &command);
        }
        for i in self.plugins.host.poll() {
            match i {
                Incoming::Refresh { .. } => {}
                Incoming::Message { text, error, .. } => self.note = Some((text, error)),
                Incoming::Request(r) => match &r.ask {
                    Ask::Read => {
                        let c = self.plugin_context(ctx);
                        self.plugins.host.answer_read(&r, &c);
                    }
                    Ask::Edit(e) => {
                        let done = self.plugin_edit(ctx, e);
                        self.plugins.host.answer(&r, Ok(done.to_json()));
                    }
                },
                Incoming::Shown => ctx.request_repaint(),
            }
        }
        if let Some(d) = self.plugins.host.next_look() {
            ctx.request_repaint_after(d);
        }
        // Suggestions from plugins, into the list while it's open.
        if let Some(c) = self.complete.as_mut()
            && let Some(a) = c.plugin_answers()
        {
            let got = a.take();
            let pending = a.pending();
            let items: Vec<crate::lsp::Item> = got.iter().flat_map(|(_, v)| protocol::Completions::from_json(v).items).map(plugin_item).collect();
            if !got.is_empty() || !pending {
                c.add_plugin(items);
            }
            if pending {
                ctx.request_repaint_after(Duration::from_millis(30));
            } else {
                c.plugin_done();
            }
        }
        self.hover_plugins_tick(ctx);
        let mut waiting = false;
        if let Some(f) = self.plugins.format.as_mut() {
            match f.ticket.take() {
                None => waiting = true,
                Some(answer) => {
                    let f = self.plugins.format.take().expect("formatting");
                    self.formatted(f, answer.and_then(|v| formatted(&v).ok_or_else(|| t!("plugin-format-no-text").to_string())));
                }
            }
        }
        let mut done = Vec::new();
        self.plugins.calls.retain_mut(|(id, t)| match t.take() {
            Some(a) => {
                done.push((id.clone(), a));
                false
            }
            None => true,
        });
        waiting |= !self.plugins.calls.is_empty();
        for (id, a) in done {
            match a {
                Ok(v) => {
                    let Some(m) = self.plugins.host.manifest(&id).cloned() else { continue };
                    self.plugin_outcome(ctx, Outcome::from(&v, &m));
                }
                Err(e) => self.note = Some((e, true)),
            }
        }
        if waiting {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }

    /// A formatter's answer: the file's new text, unless it changed while formatting, then the
    /// save that was waiting for it (which happens whatever the formatter said).
    fn formatted(&mut self, f: Formatting, answer: Result<String, String>) {
        let Some(i) = self.tab_of(&f.path).or(if f.path.as_os_str().is_empty() { Some(self.active) } else { None }) else { return };
        let mut why = None;
        match answer {
            Ok(new) if self.tabs[i].text.generation() != f.generation => {
                let _ = new;
                why = Some(t!("plugin-format-file-changed").to_string());
            }
            Ok(new) => {
                let t = &mut self.tabs[i];
                if new == *t.text {
                    self.note = Some((t!("plugin-format-already").into(), false));
                } else {
                    t.text.set(new);
                    t.sels.clear();
                    t.preview = false;
                    self.note = Some((t!("plugin-format-done").into(), false));
                }
            }
            Err(e) => why = Some(e),
        }
        if f.save {
            if self.save(i)
                && let Some(w) = &why
            {
                self.note = Some((t!("plugin-format-saved-without", reason = w.as_str()), true));
            }
        } else if let Some(w) = why {
            self.note = Some((w, true));
        }
    }

    /// What a command asked for.
    fn plugin_outcome(&mut self, ctx: &egui::Context, o: Outcome) {
        if let Some(t) = o.copy {
            ctx.copy_text(t);
        }
        if let Some(new) = o.replace {
            if let Some(t) = self.tabs.get_mut(self.active) {
                t.text.set(new);
                t.sels.clear();
            }
        } else if let Some(ins) = o.insert {
            let c = self.plugin_context(ctx);
            if let Some(t) = self.tabs.get_mut(self.active) {
                let len = t.text.chars().count();
                let (a, b) = c.selection.unwrap_or((len, len));
                let mut s = t.text.to_string();
                let byte = |s: &str, n: usize| s.char_indices().nth(n).map(|(b, _)| b).unwrap_or(s.len());
                let (a, b) = (byte(&s, a.min(len)), byte(&s, b.min(len)));
                s.replace_range(a..b, &ins);
                t.text.set(s);
                t.sels.clear();
            }
        }
        // A file in the open folder or beside the open file, which is what the plugin reaches
        // already: anywhere else, opening it would give a plugin that reads the text a file it
        // was never handed.
        let beside = self.tabs.get(self.active).and_then(|t| t.path.as_deref()).and_then(Path::parent).map(Path::to_path_buf);
        let open = {
            let within: Vec<&Path> = self.root.iter().chain(beside.iter()).map(PathBuf::as_path).collect();
            o.open.and_then(|p| rivet_ext::host::inside(&p, &within)).filter(|p| p.is_file())
        };
        if let Some(p) = open {
            self.open_file(&p);
        }
        if let Some(m) = o.message {
            self.note = Some((m, false));
        }
    }

    /// Runs a plugin's command from Quick Actions.
    pub(crate) fn plugin_command(&mut self, ctx: &egui::Context, id: &str, command: &str) {
        let c = self.plugin_context(ctx);
        let t = self.plugins.host.command(id, command, &c);
        self.plugins.calls.push((id.to_string(), t));
    }

    /// The plugins' commands for Quick Actions: (plugin, command, title, keys).
    pub(crate) fn plugin_commands(&self) -> Vec<(String, String, String, String)> {
        self.plugins.host.commands().into_iter().map(|(m, c)| (m.id.clone(), c.id.clone(), c.title.clone(), rivet_ext::ui::usable_keys(&c.keys, &self.s.keys))).collect()
    }
}
