//! Templates in the window: New Note from Template and Insert Template (both through the shared
//! quick panel), the daily note's template, and keeping templates out of search, tags and the
//! Todos page. What a template makes is worked out in `crate::templates`.

use super::*;
use crate::templates;

/// What a template picked in the quick panel is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Use {
    New,
    Insert,
}

impl NotesApp {
    /// The note is a template, in the vault's templates folder.
    pub(super) fn is_template(&self, n: &Note) -> bool {
        templates::is_template(&n.rel, &self.s.templates_folder)
    }

    /// Templates go by their names: their `title` is the pattern new notes are named from.
    pub(super) fn name_templates(&mut self) {
        let folder = self.s.templates_folder.clone();
        for n in self.notes.iter_mut().filter(|n| templates::is_template(&n.rel, &folder)) {
            n.title = templates::name(&n.rel, &folder).rsplit('/').next().unwrap_or_default().to_string();
        }
    }

    /// The vault's own templates, by name, with their files.
    pub(super) fn vault_templates(&self) -> Vec<(String, PathBuf)> {
        let mut out: Vec<(String, PathBuf)> = self.notes.iter().filter(|n| self.is_template(n)).map(|n| (templates::name(&n.rel, &self.s.templates_folder), n.path.clone())).collect();
        out.sort_by_key(|(n, _)| n.to_lowercase());
        out
    }

    /// The vault's templates and the plugins', by name, with their files.
    pub(super) fn template_list(&self) -> Vec<(String, PathBuf)> {
        let mut out = self.vault_templates();
        // Plugins' templates too, after a vault's own of the same name.
        for (name, file) in self.plugin_templates() {
            if !out.iter().any(|(n, _)| n.eq_ignore_ascii_case(&name)) {
                out.push((name, file));
            }
        }
        out.sort_by_key(|(n, _)| n.to_lowercase());
        out
    }

    /// The daily notes' template's text, when one is chosen and there.
    pub(super) fn daily_template(&self) -> Option<String> {
        let name = self.s.daily_template.trim();
        if name.is_empty() {
            return None;
        }
        let dir = self.vault.as_ref()?.join(self.s.templates_folder.trim_matches('/'));
        std::fs::read_to_string(dir.join(format!("{name}.md"))).ok()
    }

    /// A new note from a template, in the folder new notes go in (the top of the vault while
    /// that's the templates folder), opened with the caret where the template marks it.
    pub(super) fn new_from_template(&mut self, template: &Path) {
        let Some(v) = self.vault.clone() else { return };
        if !self.save_now() {
            return;
        }
        let Ok(text) = std::fs::read_to_string(template) else {
            self.note_msg = Some(("Couldn't read the template. It may have been moved or deleted.".into(), true));
            return;
        };
        let rel = template.strip_prefix(&v).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default();
        let name = self.plugin_template_name(template).unwrap_or_else(|| templates::name(&rel, &self.s.templates_folder));
        let in_templates = templates::is_template(&format!("{}/x.md", self.current_folder), &self.s.templates_folder);
        let folder = if in_templates { String::new() } else { self.current_folder.clone() };
        match templates::create(&v.join(&folder), &text, &name, chrono::Local::now().naive_local()) {
            Ok((path, caret)) => {
                self.rescan();
                self.open_note(&path);
                self.caret_at = Some((path, caret.unwrap_or(0)));
            }
            Err(e) => self.note_msg = Some((format!("Couldn't make the note. Check that you can write to this folder. ({e})"), true)),
        }
    }

    /// A template's text put into the open note at the caret (over the selection), its
    /// properties added to the note's.
    pub(super) fn insert_template(&mut self, ctx: &egui::Context, template: &Path) {
        let Ok(text) = std::fs::read_to_string(template) else {
            self.note_msg = Some(("Couldn't read the template. It may have been moved or deleted.".into(), true));
            return;
        };
        let Some(d) = self.doc.as_mut() else { return };
        let (title, _) = vault::note_title(d.fm.as_ref(), &d.path);
        let (body, caret, fm) = templates::insert(&text, d.fm.as_ref(), &title, chrono::Local::now().naive_local());
        let id = egui::Id::unique("note-body");
        let len = d.body.chars().count();
        let (a, b) = egui::TextEdit::load_state(ctx, id).and_then(|s| s.cursor.char_range()).map(|r| (r.primary.index.0.min(r.secondary.index.0), r.primary.index.0.max(r.secondary.index.0))).unwrap_or((len, len));
        let (a, b) = (super::journal::byte_of(&d.body, a.min(len)), super::journal::byte_of(&d.body, b.min(len)));
        d.body.replace_range(a..b, &body);
        if fm != d.fm {
            d.fm = fm;
            d.types.clear();
        }
        d.dirty = true;
        let path = d.path.clone();
        self.caret_at = Some((path, a + caret.unwrap_or(body.len())));
    }

    /// Puts the caret where a template marked it, once its note is the open one.
    pub(super) fn place_caret(&mut self, ctx: &egui::Context) {
        let Some((path, at)) = self.caret_at.take() else { return };
        let Some(d) = self.doc.as_ref().filter(|d| d.path == path) else { return };
        let at = at.min(d.body.len());
        let c = d.body[..at].chars().count();
        let id = egui::Id::unique("note-body");
        let mut st = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
        st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(c))));
        st.store(ctx, id);
        ctx.memory_mut(|m| m.request_focus(id));
    }
}
