//! Plugins (docs/extensions.md, through rivet-ext): their formatters for Format Document and
//! Format on Save, and their commands in Quick Actions. Every call goes to the plugin's own
//! program or filter and comes back on a later frame.

use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui;
use rivet_ext::host::formatted;
use rivet_ext::{Context, Host, Outcome, Ticket};

use super::*;

/// The plugins Edit comes with, written out where every app finds them.
const INCLUDED: &[rivet_ext::Included] = &[rivet_ext::Included { id: "formatters", files: &[("plugin.conf", include_str!("../../data/plugins/formatters/plugin.conf"))] }];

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
}

impl Plugins {
    /// The live plugins; for a screenshot, the ones Edit comes with in a folder of their own,
    /// with RIVET_EDIT_PLUGINS=on turning them on.
    pub(crate) fn new(checking: bool) -> Plugins {
        let host = if checking {
            let dir = std::env::temp_dir().join(format!("rivet-edit-plugins-{}", std::process::id()));
            rivet_ext::places::write_included(&dir, INCLUDED);
            let mut h = Host::with("edit", env!("CARGO_PKG_VERSION"), vec![dir], None);
            if std::env::var("RIVET_EDIT_PLUGINS").as_deref() == Ok("on") {
                for inc in INCLUDED {
                    h.set_on(inc.id, true);
                }
            }
            h
        } else {
            Host::new("edit", env!("CARGO_PKG_VERSION"), INCLUDED)
        };
        Plugins { host, calls: Vec::new(), format: None }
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

impl EditApp {
    fn plugin_context(&self, ctx: &egui::Context) -> Context {
        let Some(t) = self.tabs.get(self.active) else { return Context { folder: self.root.clone(), ..Default::default() } };
        let selection = egui::TextEdit::load_state(ctx, egui::Id::unique(("edit-body", t.path.clone()))).and_then(|s| s.cursor.char_range()).map(|r| (r.primary.index.0.min(r.secondary.index.0), r.primary.index.0.max(r.secondary.index.0)));
        Context { file: t.path.clone(), folder: self.root.clone(), text: Some(t.text.to_string()), selection, language: Some(language_id(t)) }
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
        if let Some(p) = o.open.filter(|p| p.is_file()) {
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

    /// The plugins' commands for Quick Actions: (plugin, command, title).
    pub(crate) fn plugin_commands(&self) -> Vec<(String, String, String)> {
        self.plugins.host.commands().into_iter().map(|(m, c)| (m.id.clone(), c.id.clone(), c.title.clone())).collect()
    }
}
