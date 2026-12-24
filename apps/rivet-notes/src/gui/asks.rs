//! What Notes asks plugins while the person works (API 3, docs/extensions-api.md): code blocks
//! drawn from a plugin's view, more links and tags for each note (in backlinks, the graph and the
//! tags list), suggestions where `[[` and `#` suggestions show, and words about a link or tag
//! under the pointer. Every question has a budget; an answer that comes after it is dropped, and
//! nothing waits for one.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use eframe::egui::{self, Pos2, Vec2};
use rivet_ext::host::Answers;
use rivet_ext::protocol::view::Node;
use rivet_ext::protocol::{self, CompletionItem};
use rivet_ext::{Context, Ticket};
use rivet_look::fonts;
use rivet_look::theme::r_md;

use super::draw::{Sugg, SuggTo};
use super::*;

/// The most code blocks asked about at once, and kept.
const VIEWS_ASKING: usize = 8;
const VIEWS_KEPT: usize = 256;
/// The most notes asked about at once for links and tags.
const PROVIDING: usize = 2;
/// How long the pointer rests on a link or tag before the plugins are asked about it.
const HOVER_AFTER: f64 = 0.55;

/// A code block's view: asked for, or in (None: the plugin has it shown as code).
enum View {
    Asking(Ticket),
    Ready(Option<Arc<Node>>),
}

/// One note's links and tags on their way.
struct Providing {
    path: PathBuf,
    modified: Option<SystemTime>,
    /// The note's body, to turn the plugins' characters into its bytes.
    body: String,
    links: Answers,
    tags: Answers,
    found: (Vec<crate::links::Link>, Vec<String>),
}

/// Plugins' suggestions for the caret: the note, its edit and the caret's byte they're for.
#[derive(Default)]
struct Suggesting {
    at: Option<(PathBuf, u64, usize)>,
    ask: Option<Answers>,
    /// Each as (start byte, end byte, the suggestion).
    items: Vec<(usize, usize, CompletionItem)>,
}

/// The plugins' words about a link or tag under the pointer.
struct Hovering {
    /// The bytes it's about, and where the card goes.
    range: std::ops::Range<usize>,
    at: Pos2,
    since: f64,
    ask: Option<Answers>,
    texts: Vec<(String, String)>,
}

/// A note's links and tags from plugins, with the note's time when it was read.
type Found = (Option<SystemTime>, Vec<crate::links::Link>, Vec<String>);

#[derive(Default)]
pub(super) struct Asks {
    views: HashMap<u64, View>,
    /// Heights of views laid out, by key and width.
    heights: HashMap<(u64, u32), f32>,
    /// The blocks the note last showed that a plugin draws: (language, code).
    pub(super) seen: Vec<(String, String)>,
    /// Links and tags plugins gave each note, with the note's time when it was read.
    found: HashMap<PathBuf, Found>,
    providing: Vec<Providing>,
    /// The notes' generation the plugins' links and tags were last added at.
    merged: Option<u64>,
    /// The providers and renderers last seen, to start again when they change.
    who: Vec<String>,
    suggesting: Suggesting,
    hovering: Option<Hovering>,
    /// The link or tag under the pointer this frame: (its bytes, the character, where).
    pub(super) probe: Option<(std::ops::Range<usize>, usize, Pos2)>,
}

/// A tag written at `byte` in `body` (`#word`, after a space, the start or `(`): its bytes.
pub(super) fn tag_at(body: &str, byte: usize) -> Option<std::ops::Range<usize>> {
    let tag_char = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '/');
    let byte = byte.min(body.len());
    let start = body[..byte].char_indices().rev().take_while(|(_, c)| tag_char(*c) || *c == '#').find(|(_, c)| *c == '#').map(|(i, _)| i)?;
    let before = body[..start].chars().next_back();
    if before.is_some_and(|c| !c.is_whitespace() && c != '(') {
        return None;
    }
    let end = body[start + 1..].char_indices().find(|(_, c)| !tag_char(*c)).map_or(body.len(), |(i, _)| start + 1 + i);
    (end > start + 1 && byte < end.max(start + 1)).then_some(start..end)
}

/// Whether plugins should be asked for suggestions at `caret` (a byte): while a link or tag is
/// typed, or after one of their trigger characters with no space since.
fn wants_suggestions(body: &str, caret: usize, triggers: &[char]) -> bool {
    if crate::links::typing_link(body, caret).is_some() || crate::targets::typing(body, caret).is_some() {
        return true;
    }
    let before: Vec<char> = body[..caret.min(body.len())].chars().rev().take(64).collect();
    let word = before.iter().take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '+' | '/')).count();
    match before.get(word) {
        Some('#') => word > 0 && before.get(word + 1).is_none_or(|c| c.is_whitespace() || *c == '('),
        Some(c) if triggers.contains(c) => before.get(word + 1).is_none_or(|c| !c.is_alphanumeric()),
        _ => false,
    }
}

/// The plugins' suggestions for the caret at `caret` (a byte) in the note `path` as it was at
/// `edited_at`, as the list under it shows them; none when they're for another place or edit.
pub(super) fn plugin_sugg(a: &Asks, path: &std::path::Path, edited_at: f64, caret: usize) -> Vec<Sugg> {
    let s = &a.suggesting;
    if !s.at.as_ref().is_some_and(|(p, e, c)| p == path && *e == edited_at.to_bits() && *c == caret) {
        return Vec::new();
    }
    s.items.iter().take(20).map(|(a, b, i)| Sugg { label: i.label.clone(), kind: i.detail.clone(), to: SuggTo::Plugin { start: *a, end: *b, text: i.text.clone() } }).collect()
}

/// Characters to bytes in `s`, clamped to its end.
fn byte_of(s: &str, ch: usize) -> usize {
    s.char_indices().nth(ch).map_or(s.len(), |(b, _)| b)
}

impl NotesApp {
    /// Once a frame, from [NotesApp::plugins_tick]: takes in what the plugins answered, and asks
    /// what's due.
    pub(super) fn asks_tick(&mut self, ctx: &egui::Context) {
        let who: Vec<String> = {
            let h = &self.plugins.host;
            let mut w: Vec<String> = h.link_providers().into_iter().chain(h.tag_providers()).map(|(m, p)| format!("{}.{}", m.id, p.id)).collect();
            w.extend(h.renderers().into_iter().flat_map(|(m, r)| r.languages.iter().map(move |l| format!("{}:{l}", m.id))));
            w
        };
        if who != self.plugins.asks.who {
            // Plugins turned on or off: their links, tags and views start again.
            let had = !self.plugins.asks.found.is_empty();
            let a = &mut self.plugins.asks;
            a.who = who;
            a.views.clear();
            a.heights.clear();
            a.found.clear();
            a.providing.clear();
            a.merged = None;
            if had {
                self.rescan();
            }
        }
        let mut waiting = self.views_tick();
        waiting |= self.provide_tick();
        waiting |= self.suggest_tick(ctx);
        waiting |= self.hover_tick(ctx);
        if waiting {
            ctx.request_repaint_after(Duration::from_millis(40));
        }
    }

    // ---------------------------------------------------------------- code blocks

    /// The languages a plugin on draws, in small letters.
    pub(super) fn view_langs(&self) -> Vec<String> {
        let mut l: Vec<String> = self.plugins.host.renderers().into_iter().flat_map(|(_, r)| r.languages.clone()).collect();
        l.sort();
        l.dedup();
        l
    }

    /// A code block's view when it's in; asked for when it isn't yet.
    pub(super) fn code_view(&mut self, lang: &str, code: &str) -> Option<Arc<Node>> {
        let key = crate::live::view_key(lang, code);
        match self.plugins.asks.views.get(&key) {
            Some(View::Ready(v)) => return v.clone(),
            Some(View::Asking(_)) => return None,
            None => {}
        }
        let a = &self.plugins.asks;
        if a.views.values().filter(|v| matches!(v, View::Asking(_))).count() >= VIEWS_ASKING {
            return None;
        }
        if a.views.len() >= VIEWS_KEPT {
            self.plugins.asks.views.retain(|_, v| matches!(v, View::Asking(_)));
            self.plugins.asks.heights.clear();
        }
        let file = self.doc.as_ref().map(|d| d.path.clone());
        if let Some(t) = self.plugins.host.codeblock(lang, code, file.as_deref()) {
            self.plugins.asks.views.insert(key, View::Asking(t));
        }
        None
    }

    /// The views of the blocks the open note showed, each with the width it's laid out at and
    /// its height, for live mode; the ones not in yet are asked for.
    pub(super) fn live_views(&mut self, ctx: &egui::Context, width: f32) -> HashMap<u64, (Arc<Node>, f32, f32)> {
        let width = width.max(120.0);
        let size = super::live_edit::view_size(self.s.editor_size * fonts::scale());
        let mut out = HashMap::new();
        for (lang, code) in std::mem::take(&mut self.plugins.asks.seen) {
            let key = crate::live::view_key(&lang, &code);
            if let Some(node) = self.code_view(&lang, &code) {
                let h = *self.plugins.asks.heights.entry((key, width as u32)).or_insert_with(|| rivet_ext::ui::view_height(ctx, &node, width, size));
                out.insert(key, (node, width, h));
            }
            self.plugins.asks.seen.push((lang, code));
        }
        out
    }

    /// Takes in the views that came. True while one is still on its way.
    fn views_tick(&mut self) -> bool {
        let mut waiting = false;
        for v in self.plugins.asks.views.values_mut() {
            if let View::Asking(t) = v {
                match t.take() {
                    Some(a) => *v = View::Ready(a.ok().and_then(|x| rivet_ext::host::code_view(&x)).map(Arc::new)),
                    None => waiting = true,
                }
            }
        }
        waiting
    }

    // ---------------------------------------------------------------- links and tags

    /// Asks the providers about the notes they haven't seen as they are now, a few at a time,
    /// and adds what they found to the notes. True while some are on their way.
    fn provide_tick(&mut self) -> bool {
        let host = &self.plugins.host;
        if host.link_providers().is_empty() && host.tag_providers().is_empty() {
            return false;
        }
        // Answers in.
        let mut done = Vec::new();
        for (k, p) in self.plugins.asks.providing.iter_mut().enumerate() {
            for (_, v) in p.links.take() {
                for l in protocol::Links::from_json(&v).links {
                    let (a, b) = (byte_of(&p.body, l.start), byte_of(&p.body, l.end));
                    let line_start = p.body[..a].rfind('\n').map_or(0, |i| i + 1);
                    let line_end = p.body[a..].find('\n').map_or(p.body.len(), |i| a + i);
                    let context: String = p.body[line_start..line_end].trim().chars().take(140).collect();
                    p.found.0.push(crate::links::Link { target: l.target, section: None, context, range: a..b.max(a) });
                }
            }
            for (_, v) in p.tags.take() {
                p.found.1.extend(protocol::Tags::from_json(&v).tags);
            }
            if !p.links.pending() && !p.tags.pending() {
                done.push(k);
            }
        }
        let mut changed = false;
        for k in done.into_iter().rev() {
            let p = self.plugins.asks.providing.remove(k);
            self.plugins.asks.found.insert(p.path, (p.modified, p.found.0, p.found.1));
            changed = true;
        }
        // More notes to ask about.
        while self.plugins.asks.providing.len() < PROVIDING {
            let a = &self.plugins.asks;
            let Some(n) = self.notes.iter().find(|n| a.found.get(&n.path).is_none_or(|f| f.0 != n.modified) && !a.providing.iter().any(|p| p.path == n.path)) else { break };
            let (path, modified) = (n.path.clone(), n.modified);
            let body = std::fs::read_to_string(&path).map(|t| crate::vault::split(&t).1.to_string()).unwrap_or_default();
            let ctx = Context { file: Some(path.clone()), folder: self.vault.clone(), text: Some(body.clone()), language: Some("markdown".into()), ..Default::default() };
            let links = self.plugins.host.provide(&ctx, false);
            let tags = self.plugins.host.provide(&ctx, true);
            if !links.pending() && !tags.pending() {
                // Nobody could be asked (a plugin that won't start): don't ask again for this version.
                self.plugins.asks.found.insert(path, (modified, Vec::new(), Vec::new()));
                continue;
            }
            self.plugins.asks.providing.push(Providing { path, modified, body, links, tags, found: (Vec::new(), Vec::new()) });
        }
        if changed || self.plugins.asks.merged != Some(self.notes_gen) {
            self.merge_provided();
        }
        !self.plugins.asks.providing.is_empty()
    }

    /// Adds the plugins' links and tags to the notes they're for (never taking one away).
    fn merge_provided(&mut self) {
        let mut added = false;
        for n in &mut self.notes {
            let Some((_, links, tags)) = self.plugins.asks.found.get(&n.path) else { continue };
            for l in links {
                if !n.links.iter().any(|o| o.target == l.target && o.range == l.range) {
                    n.links.push(l.clone());
                    added = true;
                }
            }
            for t in tags {
                if !n.tags.iter().any(|o| o.eq_ignore_ascii_case(t)) {
                    n.tags.push(t.clone());
                    added = true;
                }
            }
        }
        if added {
            self.notes_gen += 1;
        }
        self.plugins.asks.merged = Some(self.notes_gen);
    }

    // ---------------------------------------------------------------- suggestions

    /// Asks the plugins that suggest when the caret is where Notes suggests (a link or tag being
    /// typed, or after a plugin's trigger), and takes in their answers. True while one is due.
    fn suggest_tick(&mut self, ctx: &egui::Context) -> bool {
        let body_id = egui::Id::unique("note-body");
        let here = self.doc.as_ref().filter(|_| ctx.memory(|m| m.has_focus(body_id))).and_then(|d| {
            let c = egui::TextEdit::load_state(ctx, body_id)?.cursor.char_range()?;
            (c.primary == c.secondary).then(|| (d.path.clone(), d.edited_at.to_bits(), byte_of(&d.body, c.primary.index.0), c.primary.index.0))
        });
        let s = &mut self.plugins.asks.suggesting;
        let Some((path, edit, caret, cur)) = here else {
            *s = Suggesting::default();
            return false;
        };
        let key = (path, edit, caret);
        if s.at.as_ref() != Some(&key) {
            *s = Suggesting { at: Some(key), ..Default::default() };
            let triggers = self.plugins.host.triggers();
            let wanted = !self.plugins.host.completers().is_empty() && self.doc.as_ref().is_some_and(|d| wants_suggestions(&d.body, caret, &triggers));
            if wanted {
                let c = self.plugin_context(ctx);
                let trigger = self.doc.as_ref().and_then(|d| d.body[..caret].chars().next_back()).filter(|c| triggers.contains(c));
                let a = self.plugins.host.complete(&c, cur, trigger);
                self.plugins.asks.suggesting.ask = a.pending().then_some(a);
            }
        }
        let s = &mut self.plugins.asks.suggesting;
        let Some(a) = s.ask.as_mut() else { return false };
        let got = a.completions();
        let pending = a.pending();
        if !pending {
            s.ask = None;
        }
        if !got.is_empty()
            && let Some(d) = self.doc.as_ref()
        {
            for (_, i) in got {
                let (a, b) = i.range.map_or((caret, caret), |(a, b)| (byte_of(&d.body, a), byte_of(&d.body, b)));
                if a <= b && b <= caret.max(b) {
                    s.items.push((a, b, i));
                }
            }
            ctx.request_repaint();
        }
        pending
    }

    // ---------------------------------------------------------------- hovers

    /// The pointer resting on a link or tag asks the plugins that hover about it; their words
    /// show in a card over it until the pointer leaves. True while an answer is due.
    fn hover_tick(&mut self, ctx: &egui::Context) -> bool {
        let probe = self.plugins.asks.probe.take();
        if !self.plugins.host.hovers() {
            self.plugins.asks.hovering = None;
            return false;
        }
        let now = ctx.input(|i| i.time);
        let Some((range, ch, pos)) = probe else {
            self.plugins.asks.hovering = None;
            return false;
        };
        if self.plugins.asks.hovering.as_ref().is_none_or(|h| h.range != range) {
            self.plugins.asks.hovering = Some(Hovering { range, at: pos, since: now, ask: None, texts: Vec::new() });
        }
        let ready = self.plugins.asks.hovering.as_ref().is_some_and(|h| h.ask.is_none() && h.texts.is_empty() && now - h.since >= HOVER_AFTER);
        if ready {
            let c = self.plugin_context(ctx);
            let a = self.plugins.host.hover(&c, ch);
            if let Some(h) = self.plugins.asks.hovering.as_mut() {
                h.ask = Some(a);
                h.since = f64::INFINITY;
            }
        }
        let Some(h) = self.plugins.asks.hovering.as_mut() else { return false };
        if h.since.is_finite() {
            ctx.request_repaint_after(Duration::from_secs_f64((HOVER_AFTER - (now - h.since)).max(0.02)));
        }
        if let Some(a) = h.ask.as_mut() {
            for (id, hv) in a.hovers() {
                let name = self.plugins.host.manifest(&id).map(|m| m.name.clone()).unwrap_or(id);
                h.texts.push((name, hv.text));
            }
            if !a.pending() {
                h.ask = None;
            }
        }
        if !h.texts.is_empty() {
            hover_card(ctx, h.at, &h.texts);
        }
        h.ask.is_some()
    }
}

/// The card over a link or tag: each plugin's words, Markdown drawn as Notes draws its text.
fn hover_card(ctx: &egui::Context, at: Pos2, texts: &[(String, String)]) {
    egui::Area::new(egui::Id::unique("notes-plugin-hover")).order(egui::Order::Tooltip).fixed_pos(at - Vec2::new(6.0, 6.0)).pivot(egui::Align2::LEFT_BOTTOM).constrain(true).interactable(false).show(ctx, |ui| {
        egui::Frame::popup(ui.style()).corner_radius(r_md()).inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
            ui.set_max_width(420.0);
            let v = ui.visuals().clone();
            for (k, (name, text)) in texts.iter().enumerate() {
                if k > 0 {
                    ui.separator();
                }
                for line in text.lines().filter(|l| !l.trim().is_empty()).take(30) {
                    ui.add(egui::Label::new(markdown_line(line, &v)).wrap());
                }
                ui.label(egui::RichText::new(name).font(fonts::ui_font(11.0)).color(v.weak_text_color()));
            }
        });
    });
}

/// One line of Markdown as styled text: bold, italic, struck and `code`, links and tags in
/// their colors.
fn markdown_line(line: &str, v: &egui::Visuals) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let font = fonts::ui_font(13.0);
    for i in rivet_md::inlines(line.trim()) {
        let (text, st, color) = match i {
            rivet_md::Inline::Text(t, st) => (t, st, v.text_color()),
            rivet_md::Inline::Link(t, _, st) => (t, st, v.hyperlink_color),
            rivet_md::Inline::Tag(t) => (format!("#{t}"), rivet_md::Style::default(), v.hyperlink_color),
            rivet_md::Inline::Image { alt, .. } => (alt, rivet_md::Style::default(), v.weak_text_color()),
        };
        let format = egui::TextFormat {
            font_id: if st.code { egui::FontId::monospace(12.0) } else { font.clone() },
            color: if st.bold { v.strong_text_color() } else { color },
            italics: st.italic,
            strikethrough: if st.strike { egui::Stroke::new(1.0, color) } else { egui::Stroke::NONE },
            background: if st.code { v.code_bg_color } else { egui::Color32::TRANSPARENT },
            ..Default::default()
        };
        job.append(&text, 0.0, format);
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_and_where_suggestions_are_asked_for() {
        let body = "Plan #work/rivet and (#home) but not a#b";
        assert_eq!(tag_at(body, 7), Some(5..16));
        assert_eq!(tag_at(body, 23), Some(22..27));
        assert_eq!(tag_at(body, 39), None);
        assert_eq!(tag_at(body, 2), None);
        assert!(wants_suggestions("see #wo", 7, &[]));
        assert!(wants_suggestions("see [[Pro", 9, &[]));
        assert!(wants_suggestions("done :ta", 8, &[':']));
        assert!(!wants_suggestions("done :ta", 8, &[]));
        assert!(!wants_suggestions("mailto:ab", 9, &[':']));
        assert!(!wants_suggestions("just words", 10, &[':']));
        assert!(!wants_suggestions("a#b", 3, &[]));
    }
}
