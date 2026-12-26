//! Plugins (docs/extensions.md, through rivet-ext): their panels as cards in Peek, their commands
//! in Quick Actions and on their own keys, their templates beside the vault's, and (API 2,
//! docs/extensions-api.md) the events they listen for, their status bar items, and reading and
//! changing the open note; and API 3's questions, in `asks`. Every call goes to the plugin's own
//! program and comes back on a later frame.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui;
use rivet_ext::host::{Ask, Incoming};
use rivet_ext::protocol::{self, Applied, EventKind, caps};
use rivet_ext::{Context, Host, Outcome, Row, Ticket};

use super::*;

/// The plugins Notes comes with, written out where every app finds them.
const INCLUDED: &[rivet_ext::Included] = &[rivet_ext::Included { id: "readability", files: &[("plugin.conf", include_str!("../../data/plugins/readability/plugin.conf")), ("readability.py", include_str!("../../data/plugins/readability/readability.py"))] }];

/// What Notes can do for plugins (API 2).
const CAPABILITIES: &[&str] = &[caps::PANELS, caps::EVENTS, caps::DOCUMENT_READ, caps::DOCUMENT_EDIT, caps::COMMAND_KEYS, caps::STATUS_BAR, caps::COMPLETE, caps::HOVER, caps::CODEBLOCKS, caps::LINKS, caps::TAGS, caps::STORAGE, caps::SETTINGS_CHANGED];

/// How long typing pauses before the panels are asked again.
const PANEL_AFTER: Duration = Duration::from_millis(800);

/// A panel's rows, and the call for newer ones.
#[derive(Default)]
struct Shown {
    rows: Vec<Row>,
    error: Option<String>,
    /// The note and text the rows are for (a hash of the text).
    for_note: Option<(PathBuf, u64)>,
    asking: Option<Ticket>,
}

pub(super) struct Plugins {
    pub(super) host: Host,
    shown: HashMap<(String, String), Shown>,
    /// Commands and clicks waiting for their outcome: the plugin's id and the call.
    calls: Vec<(String, Ticket)>,
    /// The open note's version, for plugins: up by one with each change (API 2).
    version: u64,
    /// What the plugins were last told about: the note, when it was last changed and saved,
    /// the vault, and whether the window had the keyboard.
    told: Told,
    /// The selection while the note last had the keyboard, and the text it was in. The
    /// editor drops its selection once the keyboard is elsewhere (Quick Actions, a menu).
    selected: Option<(u64, usize, usize)>,
    /// API 3's questions: code blocks, links and tags, suggestions and hovers.
    pub(super) asks: super::asks::Asks,
}

#[derive(Default, PartialEq)]
struct Told {
    note: Option<PathBuf>,
    edited_at: f64,
    saved_at: Option<String>,
    vault: Option<PathBuf>,
    focused: Option<bool>,
}

impl Plugins {
    /// The live plugins; for a screenshot, the ones Notes comes with in a folder of their own,
    /// with RIVET_NOTES_PLUGINS=on turning them on.
    pub(super) fn new(checking: bool, ctx: Option<egui::Context>) -> Plugins {
        let host = if checking {
            let dir = std::env::temp_dir().join(format!("rivet-notes-plugins-{}", std::process::id()));
            rivet_ext::places::write_included(&dir, INCLUDED);
            // A folder of plugins being written (RIVET_PLUGINS) is shown beside them.
            let dirs = std::env::var_os("RIVET_PLUGINS").map(PathBuf::from).into_iter().chain([dir]).collect();
            let mut h = Host::with("notes", env!("CARGO_PKG_VERSION"), dirs, None);
            if std::env::var("RIVET_NOTES_PLUGINS").as_deref() == Ok("on") {
                let ids: Vec<String> = h.plugins().iter().map(|p| p.manifest.id.clone()).collect();
                for id in ids {
                    h.set_on(&id, true);
                    h.allow_unsandboxed(&id, true);
                }
            }
            h
        } else {
            Host::new("notes", env!("CARGO_PKG_VERSION"), INCLUDED)
        };
        let mut host = host;
        host.set_capabilities(CAPABILITIES);
        if let Some(ctx) = ctx {
            host.set_waker(move || ctx.request_repaint());
        }
        Plugins { host, shown: HashMap::new(), calls: Vec::new(), version: 1, told: Told::default(), selected: None, asks: Default::default() }
    }
}

fn hash(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

impl NotesApp {
    /// What a plugin call is about: the open note, the vault, and the note's text and selection
    /// (which rivet-ext sends only to plugins allowed to read).
    pub(super) fn plugin_context(&self, ctx: &egui::Context) -> Context {
        let Some(d) = self.doc.as_ref() else { return Context { folder: self.vault.clone(), ..Default::default() } };
        let selection = self.note_selection(ctx, &d.body);
        Context { file: Some(d.path.clone()), folder: self.vault.clone(), text: Some(d.body.clone()), selection, language: Some("markdown".into()), version: self.plugins.version }
    }

    /// The note's selection as (start, end) characters: the editor's, or with the keyboard
    /// elsewhere, the one it had when the note last had it.
    fn note_selection(&self, ctx: &egui::Context, body: &str) -> Option<(usize, usize)> {
        if !ctx.memory(|m| m.has_focus(egui::Id::unique("note-body")))
            && let Some((of, a, b)) = self.plugins.selected
            && of == hash(body)
        {
            return Some((a, b));
        }
        let len = body.chars().count();
        egui::TextEdit::load_state(ctx, egui::Id::unique("note-body")).and_then(|s| s.cursor.char_range()).map(|r| (r.primary.index.0.min(r.secondary.index.0).min(len), r.primary.index.0.max(r.secondary.index.0).min(len)))
    }

    /// Tells the plugins listening what happened since the last frame (API 2): a note opened,
    /// changed, saved or closed, a vault opened, the window gaining or losing the keyboard.
    fn plugin_events(&mut self, ctx: &egui::Context) {
        let now = Told { note: self.doc.as_ref().map(|d| d.path.clone()), edited_at: self.doc.as_ref().map_or(0.0, |d| d.edited_at), saved_at: self.doc.as_ref().and_then(|d| d.saved_at.clone()), vault: self.vault.clone(), focused: Some(ctx.input(|i| i.focused)) };
        if now == self.plugins.told {
            return;
        }
        let was = std::mem::take(&mut self.plugins.told);
        if now.vault != was.vault && now.vault.is_some() {
            let c = self.plugin_context(ctx);
            self.plugins.host.event(EventKind::Folder, &c);
        }
        if now.note != was.note {
            if let Some(old) = &was.note {
                let c = Context { file: Some(old.clone()), folder: was.vault.clone(), language: Some("markdown".into()), version: self.plugins.version, ..Default::default() };
                self.plugins.host.event(EventKind::Close, &c);
            }
            self.plugins.version += 1;
            if now.note.is_some() {
                let c = self.plugin_context(ctx);
                self.plugins.host.event(EventKind::Open, &c);
            }
        } else if now.edited_at != was.edited_at {
            self.plugins.version += 1;
            let c = self.plugin_context(ctx);
            self.plugins.host.event(EventKind::Change, &c);
        }
        if now.note.is_some() && now.note == was.note && now.saved_at != was.saved_at && now.saved_at.is_some() {
            let c = self.plugin_context(ctx);
            self.plugins.host.event(EventKind::Save, &c);
        }
        if now.focused != was.focused && was.focused.is_some() {
            let c = self.plugin_context(ctx);
            self.plugins.host.focus(now.focused == Some(true), &c);
        }
        self.plugins.told = now;
    }

    /// A plugin's change to the open note (API 2): all its edits as one step, which one undo takes
    /// back, made only to the version it read.
    fn plugin_edit(&mut self, ctx: &egui::Context, e: &protocol::EditRequest) -> Applied {
        let version = self.plugins.version;
        let Some(d) = self.doc.as_mut() else { return Applied { applied: false, version, reason: Some("no note is open".into()) } };
        if e.version != version {
            return Applied { applied: false, version, reason: Some("the note changed since that version".into()) };
        }
        let new = match protocol::apply(&d.body, &e.edits) {
            Ok(t) => t,
            Err(why) => return Applied { applied: false, version, reason: Some(format!("{why:?}")) },
        };
        let cursor = egui::TextEdit::load_state(ctx, egui::Id::unique("note-body")).and_then(|s| s.cursor.char_range()).map(|r| r.primary.index.0).unwrap_or(0);
        let to = e.selections.as_ref().and_then(|s| s.first()).map(|s| s.1).unwrap_or_else(|| protocol::shift(cursor, &e.edits));
        d.body = new;
        d.dirty = true;
        d.edited_at = ctx.input(|i| i.time);
        let path = d.path.clone();
        self.caret_at = Some((path, super::journal::byte_of(&d.body, to)));
        // The plugins hear about it as a change, like any other.
        Applied { applied: true, version: version + 1, reason: None }
    }

    /// Once a frame: notices plugins turned on elsewhere, and takes the answers that came.
    pub(super) fn plugins_tick(&mut self, ctx: &egui::Context) {
        if ctx.memory(|m| m.has_focus(egui::Id::unique("note-body"))) {
            self.plugins.selected = self.doc.as_ref().and_then(|d| self.note_selection(ctx, &d.body).map(|(a, b)| (hash(&d.body), a, b)));
        }
        if self.plugins.host.refresh() {
            self.plugins.shown.clear();
        }
        self.plugin_events(ctx);
        for (id, command) in rivet_ext::ui::take_keys(ctx, &self.plugins.host, &self.s.keys) {
            self.plugin_command(ctx, &id, &command);
        }
        for i in self.plugins.host.poll() {
            match i {
                Incoming::Refresh { plugin, panel } => {
                    if let Some(s) = self.plugins.shown.get_mut(&(plugin, panel)) {
                        s.for_note = None;
                    }
                }
                Incoming::Message { text, error, .. } => self.note_msg = Some((text, error)),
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
        self.asks_tick(ctx);
        let mut done = Vec::new();
        self.plugins.calls.retain_mut(|(id, t)| match t.take() {
            Some(a) => {
                done.push((id.clone(), a));
                false
            }
            None => true,
        });
        for (id, a) in done {
            match a {
                Ok(v) => {
                    let Some(m) = self.plugins.host.manifest(&id).cloned() else { continue };
                    self.plugin_outcome(ctx, Outcome::from(&v, &m));
                }
                Err(e) => self.note_msg = Some((e, true)),
            }
        }
        let mut waiting = !self.plugins.calls.is_empty();
        if let Some(d) = self.plugins.host.next_look() {
            ctx.request_repaint_after(d);
        }
        for s in self.plugins.shown.values_mut() {
            if let Some(t) = s.asking.as_mut() {
                match t.take() {
                    Some(Ok(v)) => {
                        s.rows = Row::list(&v);
                        s.error = None;
                        s.asking = None;
                    }
                    Some(Err(e)) => {
                        s.error = Some(e);
                        s.asking = None;
                    }
                    None => waiting = true,
                }
            }
        }
        if waiting {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }

    /// What a command or a click asked for.
    fn plugin_outcome(&mut self, ctx: &egui::Context, o: Outcome) {
        if let Some(t) = o.copy {
            ctx.copy_text(t);
        }
        let selected = self.doc.as_ref().and_then(|d| self.note_selection(ctx, &d.body));
        if let Some(d) = self.doc.as_mut() {
            if let Some(t) = o.replace {
                d.body = t;
                d.fresh = true;
                d.dirty = true;
                d.edited_at = ctx.input(|i| i.time);
            } else if let Some(t) = o.insert {
                let len = d.body.chars().count();
                let (a, b) = selected.unwrap_or((len, len));
                let (a, b) = (super::journal::byte_of(&d.body, a.min(len)), super::journal::byte_of(&d.body, b.min(len)));
                d.body.replace_range(a..b, &t);
                d.dirty = true;
                d.edited_at = ctx.input(|i| i.time);
                let path = d.path.clone();
                self.caret_at = Some((path, a + t.len()));
            }
        }
        // Only a note in the vault, where `..` or a link in the path really leads.
        let vault = self.vault.clone();
        if let Some(p) = o.open.and_then(|p| rivet_ext::host::inside(&p, vault.as_deref().as_slice())).filter(|p| p.is_file()) {
            self.open_note(&p);
        }
        if let Some(m) = o.message {
            self.note_msg = Some((m, false));
        }
    }

    /// The plugins' status bar items, in the status bar; a click runs the item's command.
    pub(super) fn plugin_status(&mut self, ui: &mut egui::Ui) {
        if let Some((id, command)) = rivet_ext::ui::status_items(ui, &self.plugins.host) {
            let ctx = ui.ctx().clone();
            self.plugin_command(&ctx, &id, &command);
        }
    }

    /// Runs a plugin's command from Quick Actions.
    pub(super) fn plugin_command(&mut self, ctx: &egui::Context, id: &str, command: &str) {
        let c = self.plugin_context(ctx);
        let t = self.plugins.host.command(id, command, &c);
        self.plugins.calls.push((id.to_string(), t));
    }

    /// The plugins' commands for Quick Actions: (plugin, command, title, keys).
    pub(super) fn plugin_commands(&self) -> Vec<(String, String, String, String)> {
        self.plugins.host.commands().into_iter().map(|(m, c)| (m.id.clone(), c.id.clone(), c.title.clone(), rivet_ext::ui::usable_keys(&c.keys, &self.s.keys))).collect()
    }

    /// The plugins' templates, by name, with their files.
    pub(super) fn plugin_templates(&self) -> Vec<(String, PathBuf)> {
        self.plugins.host.templates().into_iter().filter(|(_, t)| t.file.is_file()).map(|(_, t)| (t.name.clone(), t.file.clone())).collect()
    }

    /// True when this template is a plugin's: its name, for the note made from it.
    pub(super) fn plugin_template_name(&self, file: &Path) -> Option<String> {
        self.plugins.host.templates().into_iter().find(|(_, t)| t.file == file).map(|(_, t)| t.name.clone())
    }

    /// Each plugin panel as a card in Peek, asking for its rows when the note changed.
    pub(super) fn plugin_cards(&mut self, ui: &mut egui::Ui) {
        let panels: Vec<(String, String, String)> = self.plugins.host.panels().into_iter().map(|(m, p)| (m.id.clone(), p.id.clone(), p.title.clone())).collect();
        if panels.is_empty() {
            return;
        }
        let ctx = ui.ctx().clone();
        let now_note = self.doc.as_ref().map(|d| (d.path.clone(), hash(&d.body)));
        let typing = self.doc.as_ref().is_some_and(|d| d.dirty && ctx.input(|i| i.time) - d.edited_at < PANEL_AFTER.as_secs_f64());
        let mut clicked: Option<(String, String, String)> = None;
        for (id, panel, title) in panels {
            let key = (id.clone(), panel.clone());
            let stale = self.plugins.shown.get(&key).is_none_or(|s| s.for_note != now_note);
            let asking = self.plugins.shown.get(&key).is_some_and(|s| s.asking.is_some());
            if stale && !asking && !(typing && self.plugins.shown.contains_key(&key)) {
                let c = self.plugin_context(&ctx);
                let t = self.plugins.host.panel(&id, &panel, &c);
                let s = self.plugins.shown.entry(key.clone()).or_default();
                s.asking = Some(t);
                s.for_note = now_note.clone();
                ctx.request_repaint_after(Duration::from_millis(50));
            } else if stale && typing {
                ctx.request_repaint_after(PANEL_AFTER);
            }
            let Some(s) = self.plugins.shown.get(&key) else { continue };
            let weak = ui.visuals().weak_text_color();
            super::peek::card(ui, &title, |ui| {
                if let Some(e) = &s.error {
                    ui.add(egui::Label::new(egui::RichText::new(e).small().color(weak)).wrap());
                } else if s.rows.is_empty() && s.asking.is_some() {
                    ui.label(egui::RichText::new("…").color(weak));
                } else if let Some(row) = rivet_ext::ui::rows(ui, &s.rows) {
                    clicked = Some((id.clone(), panel.clone(), row));
                }
            });
        }
        if let Some((id, panel, row)) = clicked {
            let c = self.plugin_context(&ctx);
            let t = self.plugins.host.click(&id, &panel, &row, &c);
            self.plugins.calls.push((id, t));
        }
    }
}
