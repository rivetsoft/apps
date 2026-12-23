//! Plugins (docs/extensions.md, through rivet-ext): their panels as cards in Peek, their commands
//! in Quick Actions and their templates beside the vault's. Every call goes to the plugin's own
//! program and comes back on a later frame.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui;
use rivet_ext::{Context, Host, Outcome, Row, Ticket};

use super::*;

/// The plugins Notes comes with, written out where every app finds them.
const INCLUDED: &[rivet_ext::Included] = &[rivet_ext::Included { id: "readability", files: &[("plugin.conf", include_str!("../../data/plugins/readability/plugin.conf")), ("readability.py", include_str!("../../data/plugins/readability/readability.py"))] }];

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
}

impl Plugins {
    /// The live plugins; for a screenshot, the ones Notes comes with in a folder of their own,
    /// with RIVET_NOTES_PLUGINS=on turning them on.
    pub(super) fn new(checking: bool) -> Plugins {
        let host = if checking {
            let dir = std::env::temp_dir().join(format!("rivet-notes-plugins-{}", std::process::id()));
            rivet_ext::places::write_included(&dir, INCLUDED);
            let mut h = Host::with("notes", env!("CARGO_PKG_VERSION"), vec![dir], None);
            if std::env::var("RIVET_NOTES_PLUGINS").as_deref() == Ok("on") {
                for (id, _) in INCLUDED.iter().map(|i| (i.id, ())) {
                    h.set_on(id, true);
                }
            }
            h
        } else {
            Host::new("notes", env!("CARGO_PKG_VERSION"), INCLUDED)
        };
        Plugins { host, shown: HashMap::new(), calls: Vec::new() }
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
    fn plugin_context(&self, ctx: &egui::Context) -> Context {
        let Some(d) = self.doc.as_ref() else { return Context { folder: self.vault.clone(), ..Default::default() } };
        let len = d.body.chars().count();
        let selection = egui::TextEdit::load_state(ctx, egui::Id::unique("note-body")).and_then(|s| s.cursor.char_range()).map(|r| (r.primary.index.0.min(r.secondary.index.0).min(len), r.primary.index.0.max(r.secondary.index.0).min(len)));
        Context { file: Some(d.path.clone()), folder: self.vault.clone(), text: Some(d.body.clone()), selection, language: Some("markdown".into()) }
    }

    /// Once a frame: notices plugins turned on elsewhere, and takes the answers that came.
    pub(super) fn plugins_tick(&mut self, ctx: &egui::Context) {
        if self.plugins.host.refresh() {
            self.plugins.shown.clear();
        }
        for (id, method, params) in self.plugins.host.notes() {
            if method == "refresh" {
                let panel = params.get("panel").and_then(|p| p.as_str()).unwrap_or("").to_string();
                if let Some(s) = self.plugins.shown.get_mut(&(id, panel)) {
                    s.for_note = None;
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
        if let Some(d) = self.doc.as_mut() {
            if let Some(t) = o.replace {
                d.body = t;
                d.fresh = true;
                d.dirty = true;
                d.edited_at = ctx.input(|i| i.time);
            } else if let Some(t) = o.insert {
                let len = d.body.chars().count();
                let (a, b) = egui::TextEdit::load_state(ctx, egui::Id::unique("note-body")).and_then(|s| s.cursor.char_range()).map(|r| (r.primary.index.0.min(r.secondary.index.0), r.primary.index.0.max(r.secondary.index.0))).unwrap_or((len, len));
                let (a, b) = (super::journal::byte_of(&d.body, a.min(len)), super::journal::byte_of(&d.body, b.min(len)));
                d.body.replace_range(a..b, &t);
                d.dirty = true;
                d.edited_at = ctx.input(|i| i.time);
                let path = d.path.clone();
                self.caret_at = Some((path, a + t.len()));
            }
        }
        if let Some(p) = o.open.filter(|p| p.is_file() && self.vault.as_ref().is_some_and(|v| p.starts_with(v))) {
            self.open_note(&p);
        }
        if let Some(m) = o.message {
            self.note_msg = Some((m, false));
        }
    }

    /// Runs a plugin's command from Quick Actions.
    pub(super) fn plugin_command(&mut self, ctx: &egui::Context, id: &str, command: &str) {
        let c = self.plugin_context(ctx);
        let t = self.plugins.host.command(id, command, &c);
        self.plugins.calls.push((id.to_string(), t));
    }

    /// The plugins' commands for Quick Actions: (plugin, command, title).
    pub(super) fn plugin_commands(&self) -> Vec<(String, String, String)> {
        self.plugins.host.commands().into_iter().map(|(m, c)| (m.id.clone(), c.id.clone(), c.title.clone())).collect()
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
