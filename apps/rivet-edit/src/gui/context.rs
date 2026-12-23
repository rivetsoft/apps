//! The editor's right-click menu: Go to Definition, Find References and the rest of the Go
//! commands, then cut / copy / paste, selecting matches, comments, find and search.
//!
//! Right-clicking outside the selection moves the cursor there first (so Go to Definition is
//! about the word clicked). The editing items are asked for as their actions at the start of the
//! next frame, so they go through exactly the same paths as their keys (multiple cursors
//! included); Select All is sent as Ctrl+A, for the text box.

use eframe::egui::{self, Key, Modifiers};
use rivet_look::keys::Action;

use super::navigate::NavCmd;
use super::*;
use crate::find::Query;
use crate::keys;
use rivet_i18n::t;

/// What was chosen in the menu.
#[derive(Clone, Debug, PartialEq)]
enum Act {
    Nav(NavCmd),
    Cut,
    Copy,
    Paste,
    SelectAll,
    Run(&'static str),
    SearchFolder(String),
}

impl EditApp {
    /// A right-click on the text: move the cursor to the click when it's outside the selection.
    pub(crate) fn context_click(&mut self, ctx: &egui::Context, id: egui::Id, ch: usize, sel: (usize, usize)) {
        let (a, b) = (sel.0.min(sel.1), sel.0.max(sel.1));
        if ch < a || ch > b || a == b {
            editing::set_primary(ctx, id, crate::ops::Sel::new(ch, ch));
            if let Some(t) = self.tabs.get_mut(self.active) {
                t.sels.clear();
            }
        }
        ctx.memory_mut(|m| m.request_focus(id));
    }

    /// The menu itself, on the editor's response.
    pub(crate) fn text_menu(&mut self, resp: &egui::Response, id: egui::Id, word: Option<String>, has_sel: bool) {
        let mut act: Option<Act> = None;
        let lsp = self.lsp_status.as_ref().is_some_and(|(_, _, trouble)| !trouble);
        let vim_normal = self.s.vim_keys && self.vim.mode != crate::vim::Mode::Insert;
        let on_word = word.is_some();
        let map = &self.s.keys;
        let run = |m: &mut rivet_menu::Menus, a: &Action, on: bool, act: &mut Option<Act>| {
            if m.action(map, a, on) {
                *act = Some(Act::Run(a.id));
            }
        };
        rivet_menu::context(resp, |m| {
            run(m, &keys::GO_TO_DEFINITION, on_word, &mut act);
            run(m, &keys::FIND_REFERENCES, on_word, &mut act);
            if lsp && m.item(t!("context-show-what"), if self.s.vim_keys { "K" } else { "" }, on_word) {
                act = Some(Act::Nav(NavCmd::Hover));
            }
            if lsp {
                run(m, &keys::RENAME_SYMBOL, on_word, &mut act);
                run(m, &keys::QUICK_FIX, true, &mut act);
                run(m, &keys::FORMAT_DOCUMENT, true, &mut act);
            }
            let can_back = self.nav_can(true);
            let can_fwd = self.nav_can(false);
            if can_back || can_fwd {
                run(m, &keys::BACK, can_back, &mut act);
                run(m, &keys::FORWARD, can_fwd, &mut act);
            }
            m.separator();
            if m.item(t!("context-cut"), "Ctrl+X", has_sel) {
                act = Some(Act::Cut);
            }
            if m.item(t!("context-copy"), "Ctrl+C", has_sel) {
                act = Some(Act::Copy);
            }
            if m.item(t!("context-paste"), "Ctrl+V", true) {
                act = Some(Act::Paste);
            }
            m.separator();
            if m.item(t!("context-select-all"), "Ctrl+A", true) {
                act = Some(Act::SelectAll);
            }
            // Ctrl+D is Vim's half page in Normal mode; the rest work in either.
            if !vim_normal {
                run(m, &keys::ADD_NEXT_MATCH, on_word || has_sel, &mut act);
            }
            run(m, &keys::EVERY_MATCH, on_word || has_sel, &mut act);
            run(m, &keys::COMMENT, true, &mut act);
            m.separator();
            run(m, &keys::FIND_IN_FILE, true, &mut act);
            let label = match &word {
                Some(w) => t!("context-search-folder-for", words = w.chars().take(24).collect::<String>()),
                None => t!("context-search-folder").to_string(),
            };
            if m.item(&label, &map.shown(&keys::SEARCH_FOLDER), self.root.is_some()) {
                act = Some(Act::SearchFolder(word.clone().unwrap_or_default()));
            }
            m.separator();
            run(m, &keys::QUICK_ACTIONS, true, &mut act);
        });
        let Some(act) = act else { return };
        let ctx = resp.ctx.clone();
        ctx.memory_mut(|m| m.request_focus(id));
        match act {
            Act::Nav(c) => self.nav.pending = Some(c),
            Act::Cut => self.inject.push(egui::Event::Cut),
            Act::Copy => self.inject.push(egui::Event::Copy),
            Act::Paste => match self.clipboard_text() {
                Some(t) if !t.is_empty() => self.inject.push(egui::Event::Paste(t)),
                _ => self.note = Some((t!("msg-nothing-to-paste").into(), false)),
            },
            Act::SelectAll => self.inject.push(egui::Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::COMMAND }),
            Act::Run("find") => self.find_pending = Some(false),
            Act::Run(id) => self.act(&ctx, id),
            Act::SearchFolder(w) => {
                if !w.is_empty() {
                    self.search.q = Query { text: w, case: true, word: true, regex: false };
                }
                self.open_search();
            }
        }
        ctx.request_repaint();
    }

    /// The clipboard's text (never read in checks).
    pub(super) fn clipboard_text(&self) -> Option<String> {
        if self.shot.is_some() {
            return std::env::var("RIVET_EDIT_CLIPBOARD").ok();
        }
        arboard::Clipboard::new().ok()?.get_text().ok()
    }
}
