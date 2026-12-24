//! Suggestions as you type (from the language's server and the plugins that suggest, else the
//! words of the file), and the server's errors and warnings: wavy lines under them, the message
//! under the pointer, a count in the status bar.

use std::time::Instant;

use eframe::egui::{self, Align2, Color32, Key, Modifiers, Pos2, Rect, Sense, Stroke, Vec2};
use rivet_look::a11y::{Access, Role};
use rivet_look::fonts;
use rivet_look::theme::{r_button, r_md, r_xs, status};

use super::*;
use crate::lsp::{self, Item};
use crate::syntax::{Lang, Pick};
use rivet_i18n::t;

/// The suggestion list.
pub(crate) struct Complete {
    /// Where the word being completed starts (a character index).
    anchor: usize,
    /// The server's suggestions first, then the file's words that aren't among them.
    items: Vec<Item>,
    /// How many of `items` are the server's.
    server_n: usize,
    /// How many after those are the plugins' (API 3), before the file's words.
    plugin_n: usize,
    /// The plugins' answers still to come, and what was typed when they were asked.
    plugin_ask: Option<rivet_ext::host::Answers>,
    plugin_for: Option<String>,
    /// The next answer to come takes the place of the plugins' items there are.
    plugin_fresh: bool,
    /// What was typed (lowercase) when the file's words were gathered.
    words_for: Option<String>,
    /// Indices into `items` that match what's typed, best first.
    shown: Vec<usize>,
    pub sel: usize,
    /// The questions to the server (None when there's no server).
    ask: Option<lsp::Asking>,
    /// Why the list opened (a trigger character, or a name typed).
    first: lsp::Trigger,
    /// What was typed when `shown` was made (a change puts the choice back at the top).
    prefix: String,
    /// The cursor's line on screen.
    at: Rect,
    /// The server counts in UTF-8 bytes (else UTF-16).
    utf8: bool,
    /// The selected suggestion's documentation asked for: (request, index into `items`).
    resolving: Option<(u64, usize)>,
}

impl Complete {
    /// A made-up suggestion list for screenshots (`RIVET_EDIT_COMPLETE`).
    pub(crate) fn sample(at: Rect) -> Complete {
        let item = |label: &str, detail: &str, kind: u32| lsp::Item { label: label.into(), detail: detail.into(), kind, insert: label.into(), filter: label.into(), sort: label.into(), range: None, snippet: false, extra: Vec::new(), chars: None, doc: String::new(), raw: serde_json::Value::Null };
        Complete {
            anchor: 0,
            items: vec![item("read_to_string", "fn(&Path) -> Result<String>", 3), item("read_dir", "fn(&Path) -> Result<ReadDir>", 3), item("rename", "fn(&Path, &Path) -> Result<()>", 3)],
            server_n: 3,
            plugin_n: 0,
            plugin_ask: None,
            plugin_for: None,
            plugin_fresh: false,
            words_for: None,
            shown: vec![0, 1, 2],
            sel: 0,
            ask: None,
            first: lsp::Trigger::Invoked,
            prefix: "re".into(),
            at,
            utf8: true,
            resolving: None,
        }
    }
}

/// Help for the call being typed, above the cursor's line.
pub(crate) struct SigHelp {
    seq: u64,
    help: Option<lsp::Signature>,
    /// The cursor when it was asked for, and its line.
    cur: usize,
    line: usize,
    at: Rect,
}

/// A snippet put in by a suggestion: its tab stops as character ranges in the text, the one the
/// cursor is in, and the text's length when last seen (to follow typing in a stop).
pub(crate) struct Snippet {
    stops: Vec<(usize, usize)>,
    current: usize,
    len: usize,
    tab: usize,
}

/// The server's state for the status bar: (words, tooltip, trouble).
pub(crate) type LspStatus = (String, String, bool);

/// A problem's place in the text (character indices), how bad (1 error … 4 hint) and what.
pub(crate) type DiagRange = (usize, usize, u8, String);

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Tab {
    /// The language it's shown as, when one with a server is known.
    pub fn lang_now(&self) -> Option<Lang> {
        match self.lang {
            Pick::Plain => None,
            Pick::Lang(l) => Some(l),
            Pick::Auto => crate::syntax::detect(&self.name(), &self.text),
        }
    }
}

/// Character index and byte offset where each line starts.
fn line_starts(text: &str) -> Vec<(usize, usize)> {
    let mut out = vec![(0, 0)];
    for (ci, (bi, c)) in text.char_indices().enumerate() {
        if c == '\n' {
            out.push((ci + 1, bi + 1));
        }
    }
    out
}

fn at(text: &str, starts: &[(usize, usize)], (line, col): (u32, u32), utf8: bool) -> usize {
    let Some(&(ci, bi)) = starts.get(line as usize) else { return text.chars().count() };
    let mut units = 0u32;
    let mut n = 0;
    for c in text[bi..].chars() {
        if units >= col || c == '\n' {
            break;
        }
        units += if utf8 { c.len_utf8() } else { c.len_utf16() } as u32;
        n += 1;
    }
    ci + n
}

impl Complete {
    /// Put the server's new suggestions in place of its old ones, keeping the file's words that
    /// aren't among them.
    fn set_server(&mut self, items: Vec<Item>) {
        let rest = self.items.split_off(self.server_n);
        self.server_n = items.len();
        self.items = items;
        self.items.extend(rest);
        self.resolving = None;
        self.prefix = "\u{0}".into();
    }

    /// The plugins' suggestions in, after the server's: in place of the ones from the last
    /// question, or beside the ones from this one.
    pub(crate) fn add_plugin(&mut self, items: Vec<Item>) {
        let at = self.server_n;
        if self.plugin_fresh {
            self.items.drain(at..at + self.plugin_n);
            self.plugin_n = 0;
            self.plugin_fresh = false;
        }
        let n = items.len();
        let end = at + self.plugin_n;
        self.items.splice(end..end, items);
        self.plugin_n += n;
        self.resolving = None;
        self.prefix = "\u{0}".into();
    }

    /// The plugins' question still out, to take its answers.
    pub(crate) fn plugin_answers(&mut self) -> Option<&mut rivet_ext::host::Answers> {
        self.plugin_ask.as_mut()
    }

    pub(crate) fn plugin_done(&mut self) {
        self.plugin_ask = None;
    }

    /// The server's and the plugins' suggestions: the ones the file's words don't repeat.
    fn known(&self) -> usize {
        self.server_n + self.plugin_n
    }

    fn add_words(&mut self, words: Vec<Item>) {
        let known: HashSet<String> = self.items[..self.known()].iter().flat_map(|i| [i.label.clone(), i.filter.clone()]).collect();
        self.items.extend(words.into_iter().filter(|w| !known.contains(&w.label)));
    }

    /// Gather the file's words for what's typed, once it's two letters or more (and again only
    /// when what's typed no longer starts with what they were gathered for).
    fn refresh_words(&mut self, t: &mut Tab, prefix: &str, cur: usize) {
        let lower = prefix.to_lowercase();
        if prefix.chars().count() < 2 || self.words_for.as_ref().is_some_and(|w| lower.starts_with(w.as_str())) {
            return;
        }
        // The words follow the edits undo sees, so they're read only once it has seen them all.
        if t.hist_seen != t.text.generation() {
            return;
        }
        let b = t.text.byte_of(cur);
        let ws = t.text[..b].char_indices().rev().take_while(|(_, c)| is_word(*c)).last().map_or(b, |(i, _)| i);
        let we = t.text[b..].char_indices().find(|(_, c)| !is_word(*c)).map_or(t.text.len(), |(i, _)| b + i);
        let Some(words) = t.words.starting(&t.text, prefix, &t.text[ws..we], 200) else { return };
        self.items.truncate(self.known());
        self.add_words(words.into_iter().map(lsp::word_item).collect());
        self.words_for = Some(lower);
        self.prefix = "\u{0}".into();
    }

    /// Nothing to show yet, but the server may still send something.
    fn pending(&self) -> bool {
        self.ask.as_ref().is_some_and(|a| a.pending(Instant::now())) || self.plugin_ask.as_ref().is_some_and(|a| a.pending())
    }
}

impl EditApp {
    /// The folder a file's server works in: the workspace when the file's in it.
    pub(crate) fn lsp_root(&self, p: &Path) -> PathBuf {
        match &self.root {
            Some(r) if p.starts_with(r) => r.clone(),
            _ => p.parent().map(Path::to_path_buf).unwrap_or_default(),
        }
    }

    /// Each frame: take in what the servers said, keep the open file's server up to date, and
    /// note its state for the status bar.
    pub(crate) fn lsp_tick(&mut self) {
        let busy = self.tabs.get(self.active).and_then(|t| Some((t.path.clone()?, t.lang_now()?))).is_some_and(|(p, l)| self.lsp.busy(l, &self.lsp_root(&p)));
        for ev in self.lsp.poll() {
            match ev {
                lsp::Event::Completion { seq, items, incomplete, failed } => {
                    if let Some(c) = self.complete.as_mut()
                        && c.ask.as_mut().is_some_and(|a| a.answered(seq, items.is_empty(), incomplete, failed, busy, Instant::now()))
                        && !failed
                    {
                        c.set_server(items);
                    }
                }
                lsp::Event::Resolved { seq, doc, detail } => {
                    if let Some(c) = self.complete.as_mut()
                        && let Some((s, i)) = c.resolving
                        && s == seq
                        && let Some(it) = c.items.get_mut(i)
                    {
                        it.doc = doc;
                        if it.detail.is_empty() {
                            it.detail = detail.lines().next().unwrap_or("").to_string();
                        }
                    }
                }
                lsp::Event::Signature { seq, help } => {
                    if self.sig.as_ref().is_some_and(|s| s.seq == seq) {
                        match help {
                            Some(h) => {
                                if let Some(s) = self.sig.as_mut() {
                                    s.help = Some(h);
                                }
                            }
                            None => self.sig = None,
                        }
                    }
                }
                ev @ (lsp::Event::Edit { .. } | lsp::Event::Formatted { .. } | lsp::Event::Actions { .. } | lsp::Event::ServerEdit { .. } | lsp::Event::Refused { .. }) => self.lsp_change_answer(ev),
                lsp::Event::Places { seq, places } => self.nav_places(seq, places),
                lsp::Event::Hover { seq, text } => self.hover_answer(seq, text),
            }
        }
        let open: HashSet<PathBuf> = if self.s.lsp { self.tabs.iter().filter_map(|t| t.path.clone()).collect() } else { HashSet::new() };
        self.lsp.close_others(&open);
        self.lsp_status = None;
        if !self.s.lsp {
            return;
        }
        let Some(t) = self.tabs.get(self.active) else { return };
        let (Some(path), Some(lang)) = (t.path.clone(), t.lang_now()) else { return };
        let root = self.lsp_root(&path);
        let t = &self.tabs[self.active];
        self.lsp_status = Some(match self.lsp.touch(lsp::Doc { path: &path, root: &root, lang, text: &t.text, generation: t.text.generation() }) {
            lsp::State::Ready(p) => (p.to_string(), t!("lsp-ready", server = p), false),
            lsp::State::Starting(p) => (format!("{p}…"), t!("lsp-starting", server = p), false),
            lsp::State::Working(p, what) => (format!("{p}…"), format!("{p}: {what}"), false),
            lsp::State::Failed(why) => (t!("lsp-none").into(), t!("lsp-failed-why", why = why.as_str()), true),
            lsp::State::None(l) => (t!("lsp-none").into(), t!("lsp-install", lang = l.name(), server = lsp::install_hint(l)), true),
        });
    }

    /// For screenshots that wait for the language server (`RIVET_EDIT_LSP_WAIT`): whether the open
    /// file's server is still starting or loading, or a question to it is still out.
    pub(crate) fn lsp_waiting(&self) -> bool {
        let Some(t) = self.tabs.get(self.active) else { return false };
        let (Some(path), Some(lang)) = (t.path.clone(), t.lang_now()) else { return false };
        self.lsp.busy(lang, &self.lsp_root(&path)) || self.complete.as_ref().is_some_and(Complete::pending) || self.sig.as_ref().is_some_and(|s| s.help.is_none()) || self.lsp_job.is_some()
    }

    /// The open file's problems as character ranges.
    pub(crate) fn diag_ranges(&mut self) -> Vec<DiagRange> {
        let mut out = self.lsp_diag_ranges();
        out.extend(self.plugin_diags());
        out
    }

    /// The language server's problems in the open file.
    fn lsp_diag_ranges(&mut self) -> Vec<DiagRange> {
        if !self.s.lsp {
            return Vec::new();
        }
        let Some(t) = self.tabs.get(self.active) else { return Vec::new() };
        let (Some(path), Some(lang)) = (t.path.clone(), t.lang_now()) else { return Vec::new() };
        let Some(ds) = self.lsp.diags.get(&path).filter(|d| !d.is_empty()).cloned() else { return Vec::new() };
        let root = self.lsp_root(&path);
        let utf8 = self.lsp.utf8(lang, &root);
        let Some(t) = self.tabs.get(self.active) else { return Vec::new() };
        let starts = line_starts(&t.text);
        ds.iter().map(|d| (at(&t.text, &starts, d.start, utf8), at(&t.text, &starts, d.end, utf8), d.severity, d.message.clone())).collect()
    }

    /// Before the text box: the list's keys (Up, Down, Enter, Tab, Esc) while it's open.
    pub(crate) fn complete_keys(&mut self, ctx: &egui::Context, id: egui::Id) {
        if !ctx.memory(|m| m.has_focus(id)) {
            // A screenshot of the suggestion list has no focused editor, so keep the made-up list.
            if std::env::var_os("RIVET_EDIT_COMPLETE").is_none() {
                self.complete = None;
                self.sig = None;
            }
            return;
        }
        let Some(c) = self.complete.as_mut() else { return };
        let n = c.shown.len();
        if n == 0 {
            return;
        }
        let none = Modifiers::NONE;
        let (up, down, pgup, pgdn, enter, tab, esc) =
            ctx.input_mut(|i| (i.consume_key(none, Key::ArrowUp), i.consume_key(none, Key::ArrowDown), i.consume_key(none, Key::PageUp), i.consume_key(none, Key::PageDown), i.consume_key(none, Key::Enter), i.consume_key(none, Key::Tab), i.consume_key(none, Key::Escape)));
        if up {
            c.sel = (c.sel + n - 1) % n;
        }
        if down {
            c.sel = (c.sel + 1) % n;
        }
        if pgup {
            c.sel = c.sel.saturating_sub(8);
        }
        if pgdn {
            c.sel = (c.sel + 8).min(n - 1);
        }
        let sel = c.sel;
        if esc {
            self.complete = None;
        } else if enter || tab {
            self.accept(ctx, id, sel);
        }
    }

    /// Put in the chosen suggestion, in place of the word typed so far, with the changes that
    /// come with it (an import); a snippet's first stop is selected.
    fn accept(&mut self, ctx: &egui::Context, id: egui::Id, k: usize) {
        let Some(c) = self.complete.take() else { return };
        let Some(item) = c.shown.get(k).and_then(|i| c.items.get(*i)).cloned() else { return };
        let Some(t) = self.tabs.get_mut(self.active) else { return };
        let mut st = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
        let Some(r) = st.cursor.char_range() else { return };
        let cur = r.primary.index.0;
        let start = item.chars.map(|(s, _)| s).or_else(|| item.range.map(|(s, _)| lsp::from_pos(&t.text, s.0, s.1, c.utf8))).filter(|s| *s <= cur && cur - *s <= 256).unwrap_or(c.anchor).min(cur);
        let (insert, stops) = if item.snippet { lsp::snippet(&item.insert) } else { (item.insert.clone(), Vec::new()) };
        // Every change as a character range, put in from the last back so the earlier ranges
        // still hold; the others mustn't overlap the suggestion's own.
        let mut edits: Vec<(usize, usize, String)> = item.extra.iter().map(|e| (lsp::from_pos(&t.text, e.start.0, e.start.1, c.utf8), lsp::from_pos(&t.text, e.end.0, e.end.1, c.utf8), e.text.clone())).filter(|(a, b, _)| *b <= start || *a >= cur).collect();
        let shift: isize = edits.iter().filter(|(_, b, _)| *b <= start).map(|(a, b, s)| s.chars().count() as isize - (b - a) as isize).sum();
        edits.push((start, cur, insert.clone()));
        edits.sort_by_key(|e| std::cmp::Reverse(e.0));
        t.text.edit(|s| {
            for (a, b, with) in &edits {
                let byte = |ch: usize| s.char_indices().nth(ch).map(|(i, _)| i).unwrap_or(s.len());
                let (ba, bb) = (byte(*a), byte(*b));
                s.replace_range(ba..bb, with);
            }
        });
        let base = (start as isize + shift).max(0) as usize;
        let end = base + insert.chars().count();
        // The stops in order, $0 (or the end) last; a number used twice keeps its first place.
        let mut seen = HashSet::new();
        let mut order: Vec<(u32, usize, usize)> = stops.into_iter().filter(|(n, _, _)| seen.insert(*n)).collect();
        order.sort_by_key(|(n, _, _)| if *n == 0 { u32::MAX } else { *n });
        let mut ranges: Vec<(usize, usize)> = order.iter().map(|(_, a, b)| (base + a, base + b)).collect();
        if !order.iter().any(|(n, _, _)| *n == 0) {
            ranges.push((end, end));
        }
        let (a, b) = if ranges.len() >= 2 { ranges[0] } else { ranges.first().copied().unwrap_or((end, end)) };
        st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(a), egui::text::CCursor::new(b))));
        st.store(ctx, id);
        self.snippet = (ranges.len() >= 2).then(|| Snippet { stops: ranges, current: 0, len: t.text.char_count(), tab: self.active });
        t.preview = false;
    }

    /// Tab and Shift+Tab move between a snippet's stops (before the editor's own Tab); reaching
    /// the last one, or Esc, ends it.
    pub(crate) fn snippet_keys(&mut self, ctx: &egui::Context, id: egui::Id) {
        let Some(sn) = self.snippet.as_mut() else { return };
        if sn.tab != self.active || !ctx.memory(|m| m.has_focus(id)) {
            self.snippet = None;
            return;
        }
        let (next, prev, esc) = ctx.input_mut(|i| (i.consume_key(Modifiers::NONE, Key::Tab), i.consume_key(Modifiers::SHIFT, Key::Tab), i.key_pressed(Key::Escape)));
        if esc {
            self.snippet = None;
            return;
        }
        if !next && !prev {
            return;
        }
        sn.current = if next { (sn.current + 1).min(sn.stops.len() - 1) } else { sn.current.saturating_sub(1) };
        let (a, b) = sn.stops[sn.current];
        if sn.current + 1 == sn.stops.len() {
            self.snippet = None;
        }
        let mut st = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
        st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(a), egui::text::CCursor::new(b))));
        st.store(ctx, id);
    }

    /// After the text box: typing in a stop moves the stops after it; the cursor leaving the
    /// snippet ends it.
    pub(crate) fn snippet_track(&mut self, cursor: Option<usize>) {
        let Some(sn) = self.snippet.as_mut() else { return };
        let (Some(t), Some(p)) = (self.tabs.get(sn.tab), cursor) else {
            self.snippet = None;
            return;
        };
        let len = t.text.char_count();
        let d = len as isize - sn.len as isize;
        sn.len = len;
        let (a, b) = sn.stops[sn.current];
        if d != 0 {
            let moved = |x: usize| (x as isize + d).max(a as isize) as usize;
            for (k, s) in sn.stops.iter_mut().enumerate() {
                if k == sn.current {
                    s.1 = moved(s.1);
                } else if s.0 >= b && s.0 > a {
                    *s = (moved(s.0), moved(s.1));
                } else if s.1 >= b {
                    s.1 = moved(s.1);
                }
            }
        }
        let lo = sn.stops.iter().map(|s| s.0).min().unwrap_or(0);
        let hi = sn.stops.iter().map(|s| s.1).max().unwrap_or(0);
        if p < lo || p > hi {
            self.snippet = None;
        }
    }

    /// After the text box: open, narrow or close the list for what was just typed, and ask the
    /// server (again) when it's due.
    pub(crate) fn complete_after(&mut self, caret: Option<(usize, Rect)>, typed: Option<char>, ctrl_space: bool) {
        // The made-up list is for a screenshot. Don't narrow it to the cursor's word.
        if std::env::var_os("RIVET_EDIT_COMPLETE").is_some() {
            return;
        }
        let Some((cur, pos)) = caret else {
            self.complete = None;
            return;
        };
        let Some(t) = self.tabs.get(self.active) else { return };
        if t.sels.len() >= 2 {
            self.complete = None;
            return;
        }
        let lang = if self.s.lsp { t.lang_now() } else { None };
        let path = t.path.clone();
        let root = path.as_deref().map(|p| self.lsp_root(p));
        let triggers = match (lang, &root) {
            (Some(l), Some(r)) => self.lsp.triggers(l, r),
            _ => Vec::new(),
        };
        let plugin_triggers = self.plugins.host.triggers();
        let trigger = typed.filter(|c| !is_word(*c) && (triggers.contains(c) || plugin_triggers.contains(c)));
        let wordy = typed.is_some_and(is_word);
        let open_now = ctrl_space || ((wordy || trigger.is_some()) && self.s.autocomplete);
        if self.complete.is_none() && !open_now {
            return;
        }
        let Some(t) = self.tabs.get(self.active) else { return };
        // The word before the cursor, read back from it.
        let mut prefix: Vec<char> = t.text[..t.text.byte_of(cur)].chars().rev().take_while(|c| is_word(*c)).collect();
        let ws = cur - prefix.len();
        prefix.reverse();
        let prefix: String = prefix.into_iter().collect();
        let doc = |t: &'_ Tab| (t.text.clone(), t.text.generation());
        if open_now {
            let fresh = ctrl_space || self.complete.as_ref().is_none_or(|c| c.anchor != ws);
            if fresh {
                if prefix.is_empty() && trigger.is_none() && !ctrl_space {
                    self.complete = None;
                    return;
                }
                let first = match trigger {
                    Some(c) if triggers.contains(&c) => lsp::Trigger::Char(c),
                    _ => lsp::Trigger::Invoked,
                };
                let has_server = matches!((lang, &path, &root), (Some(_), Some(_), Some(_)));
                let utf8 = match (lang, &root) {
                    (Some(l), Some(r)) => self.lsp.utf8(l, r),
                    _ => false,
                };
                let mut c = Complete {
                    anchor: ws,
                    items: Vec::new(),
                    server_n: 0,
                    plugin_n: 0,
                    plugin_ask: None,
                    plugin_for: None,
                    plugin_fresh: false,
                    words_for: None,
                    shown: Vec::new(),
                    sel: 0,
                    ask: has_server.then(|| lsp::Asking::new(Instant::now())),
                    first,
                    prefix: "\u{0}".into(),
                    at: pos,
                    utf8,
                    resolving: None,
                };
                if let Some(t) = self.tabs.get_mut(self.active) {
                    c.refresh_words(t, &prefix, cur);
                }
                self.complete = Some(c);
            }
        } else if let Some(c) = &self.complete
            && (typed.is_some() || cur < c.anchor || ws != c.anchor)
        {
            // Something else typed, or the cursor left the word.
            self.complete = None;
            return;
        }
        // Ask the server when it's due: the first time (as soon as it's ready), after an empty
        // answer while it loads, and as typing goes on after a partial list.
        if let (Some(l), Some(p), Some(r)) = (lang, &path, &root) {
            let ready = self.lsp.ready(l, r);
            let now = Instant::now();
            if let Some(c) = self.complete.as_ref()
                && let Some(a) = &c.ask
            {
                if a.due(&prefix, ready, now) {
                    let kind = a.trigger(c.first);
                    let (text, generation) = doc(&self.tabs[self.active]);
                    self.complete_seq += 1;
                    let seq = self.complete_seq;
                    match self.lsp.complete(lsp::Doc { path: p, root: r, lang: l, text: &text, generation }, cur, kind, seq) {
                        lsp::Asked::Sent => {
                            if let Some(a) = self.complete.as_mut().and_then(|c| c.ask.as_mut()) {
                                a.sent(seq, &prefix);
                            }
                        }
                        lsp::Asked::Later => {}
                        lsp::Asked::No => {
                            if let Some(c) = self.complete.as_mut() {
                                c.ask = None;
                            }
                        }
                    }
                } else if let (Some(wait), Some(ctx)) = (a.wake_in(now), &self.lsp.ctx) {
                    ctx.request_repaint_after(wait);
                }
            }
        }
        // Ask the plugins that suggest, again as what's typed changes; the question before is
        // called off.
        if let Some(c) = self.complete.as_ref()
            && c.plugin_for.as_deref() != Some(prefix.as_str())
            && !self.plugins.host.completers().is_empty()
        {
            let ctx = self.plugin_context_at(cur);
            let plugin_trigger = trigger.filter(|ch| plugin_triggers.contains(ch) && prefix.is_empty());
            let a = self.plugins.host.complete(&ctx, cur, plugin_trigger);
            if let Some(c) = self.complete.as_mut() {
                c.plugin_ask = a.pending().then_some(a);
                c.plugin_for = Some(prefix.clone());
                c.plugin_fresh = true;
            }
            if let Some(ctx) = &self.lsp.ctx {
                ctx.request_repaint_after(rivet_ext::protocol::budget::COMPLETE);
            }
        }
        let Some(t) = self.tabs.get_mut(self.active) else { return };
        let Some(c) = self.complete.as_mut() else { return };
        c.at = pos;
        c.refresh_words(t, &prefix, cur);
        if c.prefix != prefix {
            // Names that start with what's typed first, the server's and the plugins' before the
            // file's words.
            let server_n = c.known();
            let mut ranked: Vec<(bool, bool, i32, usize)> = c.items.iter().enumerate().filter_map(|(i, it)| lsp::score(&it.filter, &prefix).map(|s| (s >= 700, i < server_n, s, i))).collect();
            let items = &c.items;
            ranked.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(b.2.cmp(&a.2)).then_with(|| items[a.3].sort.cmp(&items[b.3].sort)));
            c.shown = ranked.into_iter().map(|(.., i)| i).take(200).collect();
            // Only what's typed already: nothing to add.
            if c.shown.len() == 1 && items[c.shown[0]].insert == prefix {
                c.shown.clear();
            }
            c.sel = 0;
            c.prefix = prefix;
        }
        // A large file's words still being counted: the request stays open, and looks again
        // shortly, until they're in.
        if c.shown.is_empty() && t.words.counting() {
            if let Some(ctx) = &self.lsp.ctx {
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            }
        } else if c.shown.is_empty() && !c.pending() {
            self.complete = None;
            return;
        }
        // The selected suggestion's documentation, when the server sends it on request.
        if let (Some(l), Some(r)) = (lang, &root)
            && let Some(&i) = c.shown.get(c.sel)
            && c.resolving.is_none_or(|(_, k)| k != i)
            && !c.items[i].raw.is_null()
        {
            let raw = std::mem::take(&mut c.items[i].raw);
            self.complete_seq += 1;
            let seq = self.complete_seq;
            if self.lsp.resolve(l, r, &raw, seq)
                && let Some(c) = self.complete.as_mut()
            {
                c.resolving = Some((seq, i));
            }
        }
    }

    /// After the text box: ask for help with the call being typed, on the server's characters
    /// ("(" ","), and keep it up to date while it shows; it closes on another line, or with Esc.
    pub(crate) fn signature_after(&mut self, ctx: &egui::Context, caret: Option<(usize, Rect)>, typed: Option<char>) {
        let Some((cur, pos)) = caret else {
            self.sig = None;
            return;
        };
        let Some(t) = self.tabs.get(self.active) else { return };
        let (Some(path), Some(lang)) = (t.path.clone(), if self.s.lsp { t.lang_now() } else { None }) else {
            self.sig = None;
            return;
        };
        let line = t.text.line_col(cur.min(t.text.char_count())).0;
        if self.sig.as_ref().is_some_and(|s| s.line != line) || ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.sig = None;
        }
        let root = self.lsp_root(&path);
        let (triggers, retriggers) = self.lsp.sig_triggers(lang, &root);
        let open = self.sig.is_some();
        let ask = match typed {
            Some(c) if triggers.contains(&c) || (open && retriggers.contains(&c)) => Some(Some(c)),
            Some(_) if open => Some(None),
            None if self.sig.as_ref().is_some_and(|s| s.cur != cur) => Some(None),
            _ => None,
        };
        let Some(trigger) = ask else {
            if let Some(s) = self.sig.as_mut() {
                s.at = pos;
            }
            return;
        };
        let (text, generation) = (t.text.clone(), t.text.generation());
        self.complete_seq += 1;
        let seq = self.complete_seq;
        if self.lsp.signature(lsp::Doc { path: &path, root: &root, lang, text: &text, generation }, cur, trigger, open, seq) {
            let help = self.sig.take().and_then(|s| s.help);
            self.sig = Some(SigHelp { seq, help, cur, line, at: pos });
        }
    }

    /// The help for the call being typed, above the cursor's line.
    pub(crate) fn signature_box(&self, ctx: &egui::Context, code_font: &egui::FontId, colors: &rivet_look::highlight::Colors) {
        let Some(s) = &self.sig else { return };
        let Some(h) = &s.help else { return };
        let v = ctx.global_style().visuals.clone();
        let font = egui::FontId::monospace((code_font.size - 1.0).max(10.0));
        let mut job = egui::text::LayoutJob::default();
        let active = h.active.and_then(|a| h.params.get(a)).copied();
        let chars: Vec<char> = h.label.chars().collect();
        let mut put = |a: usize, b: usize, on: bool| {
            if a >= b {
                return;
            }
            let s: String = chars[a.min(chars.len())..b.min(chars.len())].iter().collect();
            let fmt = egui::TextFormat { font_id: font.clone(), color: if on { v.hyperlink_color } else { v.text_color() }, underline: if on { Stroke::new(1.0, v.hyperlink_color) } else { Stroke::NONE }, ..Default::default() };
            job.append(&s, 0.0, fmt);
        };
        match active {
            Some((a, b)) => {
                put(0, a, false);
                put(a, b, true);
                put(b, chars.len(), false);
            }
            None => put(0, chars.len(), false),
        }
        if h.count.1 > 1 {
            job.append(&format!("   {}", t!("sig-count", at = h.count.0, count = h.count.1)), 0.0, egui::TextFormat { font_id: fonts::ui_font(11.0), color: v.weak_text_color(), ..Default::default() });
        }
        egui::Area::new(egui::Id::unique("edit-signature")).order(egui::Order::Tooltip).fixed_pos(s.at.left_top() + Vec2::new(-6.0, -4.0)).pivot(Align2::LEFT_BOTTOM).constrain(true).interactable(false).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).corner_radius(corner(rivet_look::style::retro(ctx), r_md())).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                ui.set_max_width(620.0);
                ui.add(egui::Label::new(job).wrap());
                let doc: String = h.doc.split("\n\n").next().unwrap_or("").to_string();
                if !doc.trim().is_empty() {
                    ui.add_space(4.0);
                    super::markdown::show(ui, &doc, &font, colors, 6);
                }
            });
        });
    }

    /// The list, below the cursor's line (above it when there's no room below), and the selected
    /// suggestion's documentation beside it.
    pub(crate) fn complete_popup(&mut self, ctx: &egui::Context, id: egui::Id, code_font: &egui::FontId, colors: &rivet_look::highlight::Colors) {
        let Some(c) = &self.complete else { return };
        if c.shown.is_empty() {
            return;
        }
        let v = ctx.global_style().visuals.clone();
        let weak = v.weak_text_color();
        const ROWS: usize = 10;
        let row_h = 24.0;
        let first = c.sel.saturating_sub(ROWS - 1).min(c.shown.len().saturating_sub(ROWS));
        let rows: Vec<(usize, Item)> = c.shown.iter().enumerate().skip(first).take(ROWS).map(|(k, i)| (k, c.items[*i].clone())).collect();
        let sel = c.sel;
        let selected = c.shown.get(sel).map(|i| c.items[*i].clone());
        let prefix_len = c.prefix.chars().count();
        let prefix_lower = c.prefix.to_lowercase();
        let total = c.shown.len();
        let font = egui::FontId::monospace((code_font.size - 1.0).max(10.0));
        let screen = ctx.content_rect();
        let height = rows.len() as f32 * row_h + 8.0 + if total > ROWS { 20.0 } else { 0.0 };
        let below = screen.bottom() - c.at.bottom() - 4.0;
        let above = c.at.top() - screen.top() - 4.0;
        let (anchor, pivot) = if below >= height || below >= above { (c.at.left_bottom() + Vec2::new(-28.0, 4.0), Align2::LEFT_TOP) } else { (c.at.left_top() + Vec2::new(-28.0, -4.0), Align2::LEFT_BOTTOM) };
        let mut pick = None;
        // Retro: solid fills, mixed with the popup's color rather than laid over it.
        let retro = rivet_look::style::retro(ctx);
        let list = egui::Area::new(egui::Id::unique("edit-complete")).order(egui::Order::Foreground).fixed_pos(anchor).pivot(pivot).constrain(true).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).corner_radius(corner(retro, r_md())).inner_margin(egui::Margin::same(4)).show(ui, |ui| {
                ui.set_width(440.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                for (k, it) in &rows {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), row_h), Sense::click());
                    let on = *k == sel;
                    let resp = resp.role(Role::ListBoxOption, it.label.as_str()).selected(on).described(it.detail.as_str());
                    if on && retro {
                        let (fill, edge) = rivet_look::theme::selected_tile(&v, v.window_fill);
                        ui.painter().rect(r, r_button(), fill, edge, egui::StrokeKind::Inside);
                    } else if on {
                        ui.painter().rect_filled(r, r_button(), v.selection.bg_fill.gamma_multiply(0.28));
                    } else if resp.hovered() {
                        ui.painter().rect_filled(r, r_button(), v.widgets.hovered.weak_bg_fill);
                    }
                    // What kind it is: a little lettered badge.
                    let (letter, col) = kind_badge(it.kind, colors, weak);
                    let b = Rect::from_center_size(Pos2::new(r.left() + 14.0, r.center().y), Vec2::splat(16.0));
                    if retro {
                        ui.painter().rect_filled(b, r_xs(), rivet_look::palette::mix(v.window_fill, col, 0.22));
                    } else {
                        ui.painter().rect_filled(b, r_xs(), col.gamma_multiply(0.22));
                    }
                    ui.painter().text(b.center(), Align2::CENTER_CENTER, letter, fonts::ui_font(10.5), col);
                    // The name, the part typed so far brighter.
                    let mut job = egui::text::LayoutJob::default();
                    let strong = if on { v.strong_text_color() } else { v.text_color() };
                    let split = it.label.char_indices().nth(prefix_len).map(|(i, _)| i).unwrap_or(it.label.len());
                    let matched = it.label[..split].to_lowercase() == prefix_lower;
                    if matched && split > 0 {
                        job.append(&it.label[..split], 0.0, egui::TextFormat { font_id: font.clone(), color: if on { v.strong_text_color() } else { v.hyperlink_color }, ..Default::default() });
                        job.append(&it.label[split..], 0.0, egui::TextFormat { font_id: font.clone(), color: strong, ..Default::default() });
                    } else {
                        job.append(&it.label, 0.0, egui::TextFormat { font_id: font.clone(), color: strong, ..Default::default() });
                    }
                    job.wrap = egui::text::TextWrapping::truncate_at_width(r.width() * 0.6);
                    let g = ui.painter().layout_job(job);
                    let gw = g.size().x;
                    ui.painter().galley(Pos2::new(r.left() + 30.0, r.center().y - g.size().y / 2.0), g, strong);
                    if !it.detail.is_empty() {
                        let mut dj = egui::text::LayoutJob::single_section(it.detail.clone(), egui::TextFormat { font_id: fonts::ui_font(11.5), color: weak, ..Default::default() });
                        let room = (r.width() - gw - 52.0).max(0.0);
                        dj.wrap = egui::text::TextWrapping::truncate_at_width(room);
                        let dg = ui.painter().layout_job(dj);
                        ui.painter().galley(Pos2::new(r.right() - 8.0 - dg.size().x, r.center().y - dg.size().y / 2.0), dg, weak);
                    }
                    if resp.clicked() {
                        pick = Some(*k);
                    }
                }
                if total > ROWS {
                    ui.add_space(2.0);
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        ui.label(egui::RichText::new(t!("sig-count", at = sel + 1, count = total)).font(fonts::ui_font(11.0)).color(weak));
                    });
                }
            });
        });
        // The documentation beside the list: to its right, or its left when there's no room.
        if let Some(it) = selected.filter(|it| !it.doc.trim().is_empty()) {
            const W: f32 = 360.0;
            let lr = list.response.rect;
            let (at, piv) = if screen.right() - lr.right() >= W + 12.0 { (lr.right_top() + Vec2::new(6.0, 0.0), Align2::LEFT_TOP) } else { (lr.left_top() - Vec2::new(6.0, 0.0), Align2::RIGHT_TOP) };
            let (at, piv) = if pivot == Align2::LEFT_BOTTOM { (Pos2::new(at.x, lr.bottom()), if piv == Align2::LEFT_TOP { Align2::LEFT_BOTTOM } else { Align2::RIGHT_BOTTOM }) } else { (at, piv) };
            egui::Area::new(egui::Id::unique("edit-complete-doc")).order(egui::Order::Foreground).fixed_pos(at).pivot(piv).constrain(true).interactable(false).show(ctx, |ui| {
                egui::Frame::popup(ui.style()).corner_radius(corner(retro, r_md())).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                    ui.set_width(W);
                    if !it.detail.is_empty() {
                        ui.add(egui::Label::new(egui::RichText::new(&it.detail).font(font.clone()).color(v.strong_text_color())).wrap());
                        ui.add_space(4.0);
                    }
                    super::markdown::show(ui, &it.doc, &font, colors, 18);
                });
            });
        }
        if let Some(k) = pick {
            self.accept(ctx, id, k);
            ctx.memory_mut(|m| m.request_focus(id));
        }
    }
}

/// A suggestion's kind as a letter and a color from the code's colors.
fn kind_badge(kind: u32, c: &rivet_look::highlight::Colors, weak: Color32) -> (&'static str, Color32) {
    match kind {
        2 => ("m", c.function),
        3 => ("f", c.function),
        4 => ("c", c.function),
        5 | 10 => ("p", c.number),
        6 | 12 => ("v", c.number),
        7 => ("C", c.type_),
        8 => ("I", c.type_),
        9 => ("M", c.keyword),
        13 => ("E", c.type_),
        14 => ("k", c.keyword),
        15 => ("s", c.string),
        20 => ("e", c.type_),
        21 => ("K", c.number),
        22 => ("S", c.type_),
        25 => ("T", c.type_),
        0 => ("w", weak),
        _ => ("·", weak),
    }
}

/// Wavy lines under the problems (red errors, amber warnings, quiet hints) and the message
/// under the pointer.
pub(crate) fn draw_diags(ui: &egui::Ui, cache: &crate::lines::Cache, out: &super::view::Output, diags: &[DiagRange]) {
    if diags.is_empty() {
        return;
    }
    let st = status(ui.ctx());
    let clip = ui.clip_rect();
    let p = ui.painter().with_clip_rect(clip);
    let n = cache.char_count();
    let to_screen = |ch: usize| cache.rect_of(ch.min(n)).translate(out.pos.to_vec2());
    let mut hover: Option<String> = None;
    let pointer = ui.ctx().pointer_hover_pos().filter(|pp| out.response.rect.contains(*pp));
    let under = pointer.map(|pp| cache.char_at(pp - out.pos));
    for (a, b, sev, msg) in diags {
        let (a, b) = ((*a).min(n), (*b).min(n));
        let ra = to_screen(a);
        // Off screen, or in folded lines.
        if ra.bottom() < clip.top() || ra.top() > clip.bottom() || ra.height() < 0.5 {
            continue;
        }
        // The end of its line, to stop a problem that runs on at the end of its first line.
        let next = cache.line_of(a) + 1;
        let line_end = if next < cache.line_count() { cache.line_start(next) - 1 } else { n };
        let b2 = if b <= a { (a + 1).min(line_end.max(a + 1)) } else { b.min(line_end.max(a + 1)) };
        let rb = to_screen(b2);
        let x0 = ra.left();
        let x1 = if (rb.top() - ra.top()).abs() < 1.0 { rb.left().max(x0 + 6.0) } else { x0 + 12.0 };
        let col = match sev {
            1 => st.danger,
            2 => st.warning,
            _ => st.info.gamma_multiply(0.7),
        };
        let y = ra.bottom() - 1.5;
        let mut pts = Vec::new();
        let mut x = x0;
        let mut up = true;
        while x <= x1 {
            pts.push(Pos2::new(x, if up { y - 1.2 } else { y + 1.2 }));
            up = !up;
            x += 2.5;
        }
        if pts.len() >= 2 {
            p.add(egui::Shape::line(pts, Stroke::new(1.1, col)));
        }
        if let Some(u) = under
            && u >= a
            && u <= b2
        {
            hover = Some(match &hover {
                Some(h) => format!("{h}\n{msg}"),
                None => msg.clone(),
            });
        }
    }
    if let Some(msg) = hover {
        out.response.clone().on_hover_text_at_pointer(msg);
    }
}

/// The problems in the status bar: "2 errors · 1 warning".
pub(crate) fn diag_summary(diags: &[DiagRange]) -> Option<(String, bool)> {
    let errors = diags.iter().filter(|d| d.2 == 1).count();
    let warnings = diags.iter().filter(|d| d.2 == 2).count();
    let mut parts = Vec::new();
    if errors > 0 {
        parts.push(t!("diag-errors", count = errors));
    }
    if warnings > 0 {
        parts.push(t!("diag-warnings", count = warnings));
    }
    (!parts.is_empty()).then(|| (parts.join(" · "), errors > 0))
}
