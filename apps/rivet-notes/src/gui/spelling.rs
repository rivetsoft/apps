//! Spell checking in the editor: a checker on its own thread (rivet-spell) gets the note's text
//! when it changes, the misspelled words it finds are underlined where they're on screen, and
//! the text's menu offers what may be meant, Add to Dictionary and Ignore.

use std::ops::Range;
use std::path::{Path, PathBuf};

use eframe::egui;
use rivet_i18n::t;
use rivet_spell::{Checker, Dict, Status};

/// What the menu on a misspelled word picked.
pub(super) enum Act {
    Replace(Range<usize>, String, String),
    Add(String),
    Ignore(String),
}

pub(super) struct Spelling {
    checker: Option<Checker>,
    /// What the checker was started for: the setting's on, and its language.
    started_for: Option<(bool, String)>,
    installed: Vec<Dict>,
    /// When the installed dictionaries were looked for (the window's clock).
    scanned_at: f64,
    /// The note and text last sent, and the number sent with it.
    sent: Option<(PathBuf, String)>,
    id: u64,
    /// Texts sent and not answered yet, so an answer about an older text is moved onto the
    /// newest (typing doesn't wait for the checker).
    pending: Vec<(u64, String)>,
    /// The misspelled words in the note's text as it is now.
    marks: Vec<Range<usize>>,
    /// The word the text's menu was opened on.
    menu: Option<(Range<usize>, String)>,
    /// Checks and screenshots: wait for each answer, so a single frame shows it.
    settle: bool,
}

impl Spelling {
    pub(super) fn new(settle: bool) -> Spelling {
        Spelling { checker: None, started_for: None, installed: Vec::new(), scanned_at: f64::NEG_INFINITY, sent: None, id: 0, pending: Vec::new(), marks: Vec::new(), menu: None, settle }
    }

    /// The installed dictionaries, looked for again when they're a few seconds old (a
    /// dictionary installed while Preferences is open shows up).
    pub(super) fn installed(&mut self, now: f64) -> &[Dict] {
        if now - self.scanned_at > 3.0 {
            self.installed = rivet_spell::dicts::installed();
            self.scanned_at = now;
        }
        &self.installed
    }

    /// The dictionary a language setting (empty: the system's) gets: the one asked for, else
    /// the system language's, else none.
    pub(super) fn dict_for(installed: &[Dict], lang: &str) -> Option<Dict> {
        rivet_spell::dicts::pick(installed, Some(lang).filter(|l| !l.is_empty())).or_else(|| rivet_spell::dicts::pick(installed, None)).cloned()
    }

    /// Starts, stops or changes the checker to match the settings.
    pub(super) fn follow_settings(&mut self, ctx: &egui::Context, on: bool, lang: &str) {
        let want = (on, lang.to_string());
        if self.started_for.as_ref() == Some(&want) {
            return;
        }
        self.started_for = Some(want);
        self.marks.clear();
        self.pending.clear();
        self.sent = None;
        self.menu = None;
        self.checker = None;
        if !on {
            return;
        }
        let now = ctx.input(|i| i.time);
        self.scanned_at = f64::NEG_INFINITY;
        let dict = Spelling::dict_for(self.installed(now), lang);
        let wake = ctx.clone();
        let mut c = Checker::start(dict, move || wake.request_repaint());
        if self.settle {
            c.settle();
        }
        self.checker = Some(c);
    }

    /// Sends the note's text when it changed, and takes in the checker's answers.
    pub(super) fn follow(&mut self, path: &Path, text: &str) {
        let Some(c) = self.checker.as_mut() else { return };
        if matches!(c.status(), Status::Missing | Status::Failed(_)) {
            return;
        }
        match &self.sent {
            Some((p, t)) if p == path && t == text => {}
            Some((p, t)) if p == path => {
                crate::spell::shift(t, text, &mut self.marks);
                self.send(path, text);
            }
            _ => {
                self.marks.clear();
                self.pending.clear();
                self.menu = None;
                self.send(path, text);
            }
        }
        let Some(c) = self.checker.as_mut() else { return };
        c.update();
        if let Some((id, mut bad)) = c.take_checked()
            && let Some(k) = self.pending.iter().position(|(i, _)| *i == id)
        {
            let (_, was) = &self.pending[k];
            crate::spell::shift(was, text, &mut bad);
            self.marks = bad;
            self.pending.drain(..=k);
        }
    }

    fn send(&mut self, path: &Path, text: &str) {
        let Some(c) = self.checker.as_mut() else { return };
        self.id += 1;
        c.check(self.id, text.to_string(), crate::spell::skip(text));
        self.pending.push((self.id, text.to_string()));
        if self.pending.len() > 8 {
            self.pending.remove(0);
        }
        self.sent = Some((path.to_path_buf(), text.to_string()));
        if self.settle {
            c.settle();
        }
    }

    /// Underlines the misspelled words on screen, except one the caret (a char index) is in or
    /// just after, which is still being typed.
    pub(super) fn draw(&self, ui: &egui::Ui, text: &str, out: &egui::text_edit::TextEditOutput, caret: Option<usize>, size: f32) {
        if self.marks.is_empty() {
            return;
        }
        let clip = out.text_clip_rect;
        let origin = out.galley_pos.to_vec2();
        let first = out.galley.cursor_from_pos(egui::Vec2::new(0.0, clip.top() - out.galley_pos.y)).index.0;
        let last = out.galley.cursor_from_pos(egui::Vec2::new(clip.width(), clip.bottom() - out.galley_pos.y)).index.0;
        let color = rivet_look::theme::status(ui.ctx()).danger;
        let painter = ui.painter().with_clip_rect(clip);
        // Byte ranges to char indexes, counting once through the text.
        let (mut byte, mut ch) = (0usize, 0usize);
        let mut sorted: Vec<&Range<usize>> = self.marks.iter().collect();
        sorted.sort_by_key(|r| r.start);
        for r in sorted {
            if r.start < byte || r.end > text.len() || !text.is_char_boundary(r.start) || !text.is_char_boundary(r.end) {
                continue;
            }
            ch += text[byte..r.start].chars().count();
            let a = ch;
            let b = a + text[r.clone()].chars().count();
            byte = r.start;
            if b < first {
                continue;
            }
            if a > last {
                break;
            }
            if caret.is_some_and(|c| c >= a && c <= b) {
                continue;
            }
            // A row at a time: a long word can wrap.
            let mut row: Option<(f32, f32, f32)> = None;
            for i in a..b {
                let x0 = out.galley.pos_from_cursor(egui::text::CCursor::new(i)).translate(origin);
                let x1 = out.galley.pos_from_cursor(egui::text::CCursor::new(i + 1)).translate(origin);
                let y = x0.bottom() - (x0.height() - size * 1.2).max(0.0) * 0.5;
                match row {
                    Some((s, _, ry)) if (ry - y).abs() < 1.0 => row = Some((s, x1.left(), ry)),
                    Some((s, e, ry)) => {
                        rivet_look::widgets::squiggle(&painter, s, e, ry, size, color);
                        row = Some((x0.left(), x1.left(), y));
                    }
                    None => row = Some((x0.left(), x1.left(), y)),
                }
            }
            if let Some((s, e, y)) = row {
                rivet_look::widgets::squiggle(&painter, s, e, y, size, color);
            }
        }
    }

    /// A right-click on the text: remembers the misspelled word under the pointer (if any) for
    /// the menu, and asks for its suggestions.
    pub(super) fn right_click(&mut self, text: &str, byte: usize) {
        self.menu = self.marks.iter().find(|r| r.start <= byte && byte <= r.end).filter(|r| text.get((*r).clone()).is_some()).map(|r| (r.clone(), text[r.clone()].to_string()));
        if let (Some((_, w)), Some(c)) = (&self.menu, &self.checker) {
            c.suggest(w);
            if self.settle
                && let Some(c) = self.checker.as_mut()
            {
                c.settle();
            }
        }
    }

    /// The word the menu is open on and its suggestions (None while they're coming), while
    /// it's still there in the text.
    pub(super) fn menu_word(&self, text: &str) -> Option<(Range<usize>, String, Option<Vec<String>>)> {
        let (r, w) = self.menu.as_ref()?;
        (text.get(r.clone()) == Some(w.as_str())).then(|| (r.clone(), w.clone(), self.checker.as_ref().and_then(|c| c.suggestions(w)).map(<[String]>::to_vec)))
    }

    /// The text's menu closed.
    pub(super) fn menu_closed(&mut self) {
        self.menu = None;
    }

    /// The menu's rows for a misspelled word, above the text's own; what was picked.
    pub(super) fn menu_rows(m: &mut rivet_menu::Menus, word: &(Range<usize>, String, Option<Vec<String>>)) -> Option<Act> {
        let (r, w, list) = word;
        let mut act = None;
        match list {
            None => {
                m.item(t!("spell-looking"), "", false);
            }
            Some(l) if l.is_empty() => {
                m.item(t!("spell-none"), "", false);
            }
            Some(l) => {
                for s in l {
                    if m.item(s, "", true) {
                        act = Some(Act::Replace(r.clone(), w.clone(), s.clone()));
                    }
                }
            }
        }
        m.separator();
        if m.item(t!("spell-add"), "", true) {
            act = Some(Act::Add(w.clone()));
        }
        if m.item(t!("spell-ignore"), "", true) {
            act = Some(Act::Ignore(w.clone()));
        }
        m.separator();
        act
    }

    /// Does what the menu picked; true when the note's text changed.
    pub(super) fn apply(&mut self, act: Act, text: &mut String) -> bool {
        self.menu = None;
        match act {
            Act::Replace(r, was, with) => {
                if text.get(r.clone()) != Some(was.as_str()) {
                    return false;
                }
                text.replace_range(r.clone(), &with);
                self.marks.retain(|m| m.start != r.start);
                true
            }
            Act::Add(w) => {
                if let Some(c) = &self.checker {
                    c.add(&w);
                }
                self.unmark(text, &w);
                false
            }
            Act::Ignore(w) => {
                if let Some(c) = &self.checker {
                    c.ignore(&w);
                }
                self.unmark(text, &w);
                false
            }
        }
    }

    /// Takes the underline off every place a word is, before the checker's next answer.
    fn unmark(&mut self, text: &str, word: &str) {
        self.marks.retain(|m| text.get(m.clone()) != Some(word));
    }
}
