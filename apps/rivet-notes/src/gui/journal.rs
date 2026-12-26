//! Journal blocks in the editor: the outliner's keys, folding, the caret kept out of folded
//! bullets, links to a bullet (copied, followed and counted) and migrating a task to today.

use rivet_i18n::t;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use eframe::egui::{self, Key};

use crate::folds::Folds;
use crate::outline;

/// The byte of character `c` in `text`.
pub(super) fn byte_of(text: &str, c: usize) -> usize {
    text.char_indices().nth(c).map(|(b, _)| b).unwrap_or(text.len())
}

/// The character at byte `b` of `text`.
pub(super) fn char_of(text: &str, b: usize) -> usize {
    text[..b.min(text.len())].chars().count()
}

fn line_start(text: &str, line: usize) -> usize {
    text.split_inclusive('\n').take(line).map(str::len).sum()
}

fn line_at(text: &str, b: usize) -> usize {
    text[..b.min(text.len())].matches('\n').count()
}

/// The note's folds, by key, read the way [`Folds::folded`] reads them.
pub(super) fn fold_of(folds: &std::collections::BTreeMap<String, bool>, key: &str, collapsed: bool) -> bool {
    folds.get(key).copied().unwrap_or(collapsed)
}

/// Fold or open the bullet on `line` (`want`: None flips it). Returns whether anything changed.
pub(super) fn set_fold(folds: &mut Folds, path: &Path, body: &str, line: usize, want: Option<bool>) -> bool {
    let all = outline::bullets(body);
    let keys = outline::keys(body, &all);
    let Some(i) = all.iter().position(|b| b.line == line && b.children) else { return false };
    let now = folds.folded(path, &keys[i], all[i].collapsed);
    let to = want.unwrap_or(!now);
    if to == now {
        return false;
    }
    folds.set(path, &keys[i], to, all[i].collapsed);
    true
}

/// Open the bullets `line` is folded away under.
pub(super) fn unfold_to(folds: &mut Folds, path: &Path, body: &str, line: usize) {
    for a in outline::ancestors(&outline::bullets(body), line) {
        set_fold(folds, path, body, a, Some(false));
    }
}

/// Tab, Shift+Tab, Alt+Up/Down (or Shift+Ctrl+Up/Down on a bullet), Ctrl+Up/Down, Enter and Backspace on a journal bullet, before the text
/// sees them. Returns whether the text changed. `zoom` is the line of the bullet the note is
/// zoomed into: its words are the title, so nothing moves it or takes it out of its place.
/// Without the Journal blocks module (`journal` false) a list keeps only what any list does:
/// Enter, Tab, Shift+Tab and Backspace.
#[allow(clippy::too_many_arguments)]
pub(super) fn keys(ctx: &egui::Context, id: egui::Id, body: &mut String, folds: &mut Folds, path: &Path, live: bool, journal: bool, zoom: Option<usize>) -> bool {
    let Some(mut state) = egui::TextEdit::load_state(ctx, id) else { return false };
    let Some(r) = state.cursor.char_range() else { return false };
    let sel = (byte_of(body, r.secondary.index.0), byte_of(body, r.primary.index.0));
    let (lo, hi) = (sel.0.min(sel.1), sel.0.max(sel.1));
    let all = outline::bullets(body);
    let (first, last) = (line_at(body, lo), line_at(body, hi));
    let Some(b) = all.iter().filter(|b| b.line <= first && b.end >= first).max_by_key(|b| b.line).cloned() else { return false };
    let on_bullet = b.line == first;
    let any_bullet = all.iter().any(|x| x.line >= first && x.line <= last);
    // Only these exact keys (a pattern with no Shift would also take Shift+Tab).
    let take = |k: Key, alt: bool, shift: bool, cmd: bool| {
        ctx.input_mut(|i| {
            let at = i.events.iter().position(|e| matches!(e, egui::Event::Key { key, pressed: true, modifiers: m, .. } if *key == k && m.alt == alt && m.shift == shift && m.command == cmd));
            at.map(|p| i.events.remove(p)).is_some()
        })
    };
    let keys_all = outline::keys(body, &all);
    // On the title of a zoom: Enter starts the first bullet under it, and the keys that would
    // move it, or join it to the line above, do nothing.
    if let Some(z) = zoom.and_then(|z| all.iter().find(|x| x.line == z)) {
        let on_title = first == z.line;
        // Ctrl+A on the title takes the title's words; again, everything in the zoom.
        if on_title && last == z.line && take(Key::A, false, false, true) {
            let start = line_start(body, z.line);
            let line = body[start..].split('\n').next().unwrap_or("");
            let line = rivet_md::block_id(line).map_or(line, |(before, _)| before).trim_end();
            let words = (start + z.text_at).min(start + line.len());
            let hashes = body[words..start + line.len()].bytes().take_while(|b| *b == b'#').count();
            let words = if (1..=6).contains(&hashes) && body[words + hashes..].starts_with(' ') { words + hashes + 1 } else { words };
            let mut title = (words, start + line.len());
            if (lo, hi) == title {
                let end = body.split('\n').take(z.end + 1).map(|l| l.len() + 1).sum::<usize>().saturating_sub(1);
                title = (words, end.min(body.len()));
            }
            let (a, b) = (char_of(body, title.0), char_of(body, title.1));
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(a), egui::text::CCursor::new(b))));
            state.store(ctx, id);
            return false;
        }
        let top_child = |x: &outline::Bullet| x.depth == z.depth + 1;
        let swallow = (on_title && (take(Key::Tab, false, true, false) || take(Key::Tab, false, false, false) || take(Key::ArrowUp, true, false, false) || take(Key::ArrowDown, true, false, false) || take(Key::ArrowUp, false, true, true) || take(Key::ArrowDown, false, true, true)))
            || (on_title && lo == hi && lo <= line_start(body, z.line) + z.text_at && take(Key::Backspace, false, false, false))
            || (on_bullet && top_child(&b) && take(Key::Tab, false, true, false))
            || (on_bullet && top_child(&b) && lo == hi && lo == line_start(body, b.line) + b.text_at && take(Key::Backspace, false, false, false))
            || (on_bullet && top_child(&b) && lo == hi && body.split('\n').nth(b.line).is_some_and(|l| l.get(b.text_at..).is_none_or(|w| w.trim().is_empty())) && take(Key::Enter, false, false, false));
        if swallow {
            return false;
        }
        if on_title && lo == hi && take(Key::Enter, false, false, false) {
            let Some(e) = outline::enter_child(body, lo) else { return false };
            *body = e.text;
            let c = char_of(body, e.sel.0);
            state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(c))));
            state.store(ctx, id);
            return true;
        }
    }
    let folded_here = all.iter().position(|x| x.line == b.line).is_some_and(|i| live && journal && b.children && folds.folded(path, &keys_all[i], b.collapsed));
    let edit = if any_bullet && take(Key::Tab, false, true, false) {
        Some(outline::outdent(body, sel))
    } else if any_bullet && take(Key::Tab, false, false, false) {
        Some(outline::indent(body, sel))
    } else if journal && (take(Key::ArrowUp, true, false, false) || (on_bullet && take(Key::ArrowUp, false, true, true))) {
        Some(outline::move_bullet(body, sel, true))
    } else if journal && (take(Key::ArrowDown, true, false, false) || (on_bullet && take(Key::ArrowDown, false, true, true))) {
        Some(outline::move_bullet(body, sel, false))
    } else if live && journal && take(Key::ArrowUp, false, false, true) {
        // Fold the bullet, or the nearest one above it with bullets under it.
        let target = all.iter().filter(|x| x.line <= first && x.end >= first && x.children).max_by_key(|x| x.line).map(|x| x.line);
        if let Some(t) = target {
            set_fold(folds, path, body, t, Some(true));
            if t != first {
                let c = char_of(body, body.split('\n').take(t + 1).map(|l| l.len() + 1).sum::<usize>() - 1);
                state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(c))));
                state.clone().store(ctx, id);
            }
        }
        None
    } else if live && journal && on_bullet && take(Key::ArrowDown, false, false, true) {
        set_fold(folds, path, body, b.line, Some(false));
        None
    } else if live && on_bullet && lo == hi && lo == line_start(body, b.line) + b.text_at && take(Key::Backspace, false, false, false) {
        // Backspace at the start of a bullet's words: out a level, then the mark goes and
        // the words stay as a line of their own.
        if b.depth > 0 {
            Some(outline::outdent(body, sel))
        } else {
            let start = line_start(body, b.line);
            let mut t = body.clone();
            t.replace_range(start..lo, "");
            Some(Some(outline::Edit { text: t, sel: (start, start) }))
        }
    } else if on_bullet && lo == hi && take(Key::Enter, false, false, false) {
        // Not ours (in the list mark): the text gets a plain Enter.
        match outline::enter(body, lo, folded_here) {
            Some(e) => Some(Some(e)),
            None => {
                let mut t = body.clone();
                t.insert(lo, '\n');
                Some(Some(outline::Edit { text: t, sel: (lo + 1, lo + 1) }))
            }
        }
    } else if !on_bullet && lo == hi && b.marker.len() == 1 && take(Key::Enter, false, false, false) {
        // On a line written under a bullet: the next line starts in line with it. An empty
        // one leaves the bullet (inside its code, it stays).
        let start = line_start(body, first);
        let line = body[start..].split('\n').next().unwrap_or("");
        let ws = &line[..line.len() - line.trim_start().len()];
        let in_code = crate::live::analyze(body, None, None).blocks.iter().any(|k| k.inner.contains(&start));
        let mut t = body.clone();
        if line.trim().is_empty() && !in_code {
            t.replace_range(start..start + line.len(), "\n");
            Some(Some(outline::Edit { text: t, sel: (start + 1, start + 1) }))
        } else {
            let ws = ws[..ws.len().min(lo - start)].to_string();
            t.insert_str(lo, &format!("\n{ws}"));
            let c = lo + 1 + ws.len();
            Some(Some(outline::Edit { text: t, sel: (c, c) }))
        }
    } else {
        None
    };
    let Some(Some(e)) = edit else { return false };
    // Folds follow a bullet whose words moved into a new line.
    let moves = outline::follow_folds(body, &e.text, &folds.folded_keys(path));
    folds.rekey(path, &moves);
    *body = e.text;
    let (a, z) = (char_of(body, e.sel.0), char_of(body, e.sel.1));
    state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(a), egui::text::CCursor::new(z))));
    state.store(ctx, id);
    true
}

/// A caret that went into folded bullets comes out: to the end of the folded bullet when it
/// came from below, else to the line after what's folded.
pub(super) fn keep_caret_out(ctx: &egui::Context, id: egui::Id, body: &str, folds: &std::collections::BTreeMap<String, bool>, before: Option<usize>, zoom: Option<usize>) {
    let Some(mut state) = egui::TextEdit::load_state(ctx, id) else { return };
    let Some(r) = state.cursor.char_range() else { return };
    let caret = byte_of(body, r.primary.index.0);
    let all = outline::bullets(body);
    // Zoomed in: the caret and the selection stay between the title's words and the end of
    // what's under it.
    if let Some(z) = zoom.and_then(|z| all.iter().find(|b| b.line == z)) {
        let ends: Vec<usize> = body.match_indices('\n').map(|(i, _)| i).chain(std::iter::once(body.len())).collect();
        let words = line_start(body, z.line) + z.text_at.min(ends[z.line] - line_start(body, z.line));
        let (lo, hi) = (char_of(body, words), char_of(body, ends[z.end.min(ends.len() - 1)]));
        let (a, b) = (r.secondary.index.0.clamp(lo, hi), r.primary.index.0.clamp(lo, hi));
        if (a, b) != (r.secondary.index.0, r.primary.index.0) {
            state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(a), egui::text::CCursor::new(b))));
            state.store(ctx, id);
            return;
        }
    }
    let keys = outline::keys(body, &all);
    let hidden = outline::hidden_lines(&all, &keys, &|k, c| fold_of(folds, k, c));
    let line = line_at(body, caret);
    if !hidden.get(line).copied().unwrap_or(false) {
        return;
    }
    // The folded bullet that shows.
    let Some(top) = all.iter().filter(|b| b.line < line && b.end >= line && !hidden.get(b.line).copied().unwrap_or(false)).min_by_key(|b| b.line) else { return };
    let starts: Vec<usize> = std::iter::once(0).chain(body.match_indices('\n').map(|(i, _)| i + 1)).collect();
    let end_of = |n: usize| starts.get(n + 1).map(|s| s - 1).unwrap_or(body.len());
    let from_below = before.map(|c| byte_of(body, c)).is_some_and(|b| line_at(body, b) > top.end);
    let to = if from_below || top.end + 1 >= starts.len() { end_of(top.lead_end) } else { starts[top.end + 1] };
    let c = char_of(body, to);
    state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(c))));
    state.store(ctx, id);
}

/// A file address for a note (`file:///…/Note.md`), spaces and the like written as `%20`.
pub(crate) fn file_url(path: &Path) -> String {
    let mut s = String::from("file://");
    for b in path.to_string_lossy().bytes() {
        if b.is_ascii_alphanumeric() || b"/-._~".contains(&b) {
            s.push(b as char);
        } else {
            s.push_str(&format!("%{b:02X}"));
        }
    }
    s
}

/// A file address or path from the command line, with what follows its `#`: the note and the
/// heading or bullet to show.
pub(crate) fn parse_target(arg: &str) -> (PathBuf, Option<String>) {
    let decoded = match arg.strip_prefix("file://") {
        Some(rest) => {
            let bytes = rest.as_bytes();
            let mut out = Vec::with_capacity(bytes.len());
            let mut i = 0;
            while i < bytes.len() {
                if bytes[i] == b'%'
                    && i + 2 < bytes.len()
                    && let Some(v) = std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok())
                {
                    out.push(v);
                    i += 3;
                    continue;
                }
                out.push(bytes[i]);
                i += 1;
            }
            String::from_utf8_lossy(&out).into_owned()
        }
        None => arg.to_string(),
    };
    if !Path::new(&decoded).exists()
        && let Some((p, sec)) = decoded.rsplit_once('#')
        && !sec.is_empty()
    {
        return (PathBuf::from(p), Some(sec.to_string()));
    }
    (PathBuf::from(decoded), None)
}

/// What a link to a block shows on hover: where the block is (the note, then the bullets it
/// sits in) and its first lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Card {
    pub path: Vec<String>,
    pub lines: Vec<String>,
    pub code: bool,
}

/// Links to blocks by their note (lowercase, as written) and section: the card, or None when
/// the note has no such block.
pub(super) type Cards = HashMap<(String, String), Option<Card>>;

/// Cards worked out for the vault's state and the links they were worked out for.
pub(super) type LinkCards = (u64, Vec<(String, String)>, Cards);

/// A line's words as they read, without their Markdown.
pub(super) fn plain_words(line: &str) -> String {
    rivet_md::inlines(line)
        .into_iter()
        .map(|i| match i {
            rivet_md::Inline::Text(t, _) | rivet_md::Inline::Link(t, _, _) => t,
            rivet_md::Inline::Tag(t) => format!("#{t}"),
            rivet_md::Inline::Image { alt, .. } => alt,
        })
        .collect()
}

/// The card for the block `section` names in a note's text.
pub(crate) fn card(title: &str, body: &str, section: &str) -> Option<Card> {
    let line = outline::find(body, section)?;
    let ls: Vec<&str> = body.split('\n').collect();
    let all = outline::bullets(body);
    let mut path = vec![title.to_string()];
    for a in outline::ancestors(&all, line) {
        if let Some(b) = outline::at_line(&all, a) {
            path.push(outline::words(ls[a], b).to_string());
        }
    }
    let block = outline::block_at(body, line)?;
    let clean = |l: &str| rivet_md::block_id(l).map(|(t, _)| t).unwrap_or(l).trim_end().to_string();
    let (lines, code): (Vec<String>, bool) = match block.kind {
        outline::Kind::Item => {
            let b = outline::at_line(&all, line)?;
            let mut v = vec![outline::words(ls[line], b).to_string()];
            v.extend(all.iter().filter(|c| c.line > b.line && c.line <= b.end && c.depth == b.depth + 1).take(4).map(|c| format!("• {}", outline::words(ls[c.line], c))));
            (v, false)
        }
        outline::Kind::Heading => {
            let mut v = vec![ls[line].trim().trim_start_matches('#').trim().to_string()];
            v.extend(ls.iter().skip(line + 1).take_while(|l| crate::live::heading_level(l) == 0).filter(|l| !l.trim().is_empty()).take(4).map(|l| clean(l.trim())));
            (v, false)
        }
        outline::Kind::Code => (ls[block.first + 1..block.last.max(block.first + 1)].iter().take(6).map(|l| l.to_string()).collect(), true),
        outline::Kind::Table => (ls[block.first..=block.last].iter().take(5).map(|l| clean(l)).collect(), true),
        outline::Kind::Quote => (ls[block.first..=block.last].iter().take(6).map(|l| clean(l.trim_start().trim_start_matches('>').trim_start())).collect(), false),
        outline::Kind::Paragraph => (ls[block.first..=block.last].iter().take(6).map(|l| clean(l.trim())).collect(), false),
    };
    Some(Card { path, lines, code })
}

impl super::NotesApp {
    /// The open note's links to blocks and headings, each with its card (None when the block
    /// is gone), worked out again only when the links or the vault change.
    pub(super) fn link_cards(&mut self) -> Cards {
        let Some(d) = self.doc.as_ref() else { return Cards::new() };
        let mut want: Vec<(String, String)> = crate::links::outgoing(&d.body).into_iter().filter_map(|l| Some((l.target, l.section?))).collect();
        want.sort();
        want.dedup();
        if let Some((g, w, c)) = &self.link_cards
            && *g == self.notes_gen
            && *w == want
        {
            return c.clone();
        }
        let mut out = Cards::new();
        for (target, section) in &want {
            let Some(n) = self.link_home(target, Some(section)) else { continue };
            let text = if n.path == d.path { Some(d.body.clone()) } else { std::fs::read_to_string(&n.path).ok().map(|t| crate::vault::split(&t).1.to_string()) };
            let Some(text) = text else { continue };
            out.insert((target.to_lowercase(), section.clone()), card(&n.title, &text, section));
        }
        self.link_cards = Some((self.notes_gen, want, out.clone()));
        out
    }

    /// Where a link in the open note leads (the open note's own text counts before it's saved).
    pub(super) fn link_home(&self, target: &str, section: Option<&str>) -> Option<&crate::vault::Note> {
        let d = self.doc.as_ref();
        let from = d.map(|d| d.path.clone()).or_else(|| self.vault.clone()).unwrap_or_default();
        let named = crate::vault::resolve(&self.notes, &from, target);
        if let (Some(n), Some(d), Some(s)) = (named, d, section)
            && n.path == d.path
            && outline::find(&d.body, s).is_some()
        {
            return named;
        }
        crate::vault::link_home(&self.notes, &from, target, section)
    }

    /// The open note's bullets other notes link to: each block ID with the linking notes'
    /// titles (worked out again only when the note or the list changes).
    pub(super) fn bullet_links(&mut self) -> HashMap<String, Vec<String>> {
        let Some(path) = self.doc.as_ref().map(|d| d.path.clone()) else { return HashMap::new() };
        if let Some((p, g, m)) = &self.bullet_links
            && *p == path
            && *g == self.notes_gen
        {
            return m.clone();
        }
        let mut m: HashMap<String, Vec<String>> = HashMap::new();
        for n in self.notes.iter().filter(|n| n.path != path) {
            for l in &n.links {
                if let Some(id) = l.section.as_deref().and_then(|s| s.strip_prefix('^'))
                    && crate::vault::link_home(&self.notes, &n.path, &l.target, l.section.as_deref()).is_some_and(|t| t.path == path)
                {
                    let v = m.entry(id.to_string()).or_default();
                    if !v.contains(&n.title) {
                        v.push(n.title.clone());
                    }
                }
            }
        }
        self.bullet_links = Some((path, self.notes_gen, m.clone()));
        m
    }

    /// Copy a link to the block on `line` (a wiki link, or with `file` a file address for other
    /// apps), giving it a block ID first when it has none. A heading's link names its words.
    pub(super) fn copy_bullet_link(&mut self, ctx: &egui::Context, line: usize, file: bool) {
        let Some(d) = self.doc.as_mut() else { return };
        let Some(block) = outline::block_at(&d.body, line) else { return };
        let section = if block.kind == outline::Kind::Heading {
            let l = d.body.split('\n').nth(line).unwrap_or("").trim();
            l.trim_start_matches('#').trim().trim_end_matches('#').trim().to_string()
        } else {
            let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|t| t.as_nanos() as u64).unwrap_or(7) ^ line as u64;
            let Some((text, id)) = outline::ensure_block_id(&d.body, line, seed) else { return };
            if text != d.body {
                let moves = outline::follow_folds(&d.body, &text, &self.folds.folded_keys(&d.path));
                self.folds.rekey(&d.path, &moves);
                d.body = text;
                d.dirty = true;
                d.edited_at = self.clock;
            }
            format!("^{id}")
        };
        let link = if file {
            format!("{}#{section}", file_url(&d.path))
        } else {
            let stem = d.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            format!("[[{stem}#{section}]]")
        };
        ctx.copy_text(link);
        let said = match block.kind {
            outline::Kind::Item => t!("journal-copied-bullet-link"),
            outline::Kind::Heading => t!("journal-copied-heading-link"),
            _ => t!("journal-copied-block-link"),
        };
        self.note_msg = Some((said.to_string(), false));
    }

    /// Do what the selected node's menu asked: fold it, move it, indent or outdent it, or
    /// delete it. A change is one undo step, and the node stays selected where it went.
    pub(super) fn node_act(&mut self, ctx: &egui::Context, act: super::draw::NodeAct, now: f64) {
        use super::draw::NodeAct;
        let Some(d) = self.doc.as_mut() else { return };
        let all = outline::bullets(&d.body);
        let line = match act {
            NodeAct::Fold(l) | NodeAct::Move(l, _) | NodeAct::Indent(l, _) | NodeAct::Delete(l) => l,
        };
        let Some(b) = all.iter().find(|b| b.line == line) else { return };
        let at = line_start(&d.body, line) + b.text_at;
        let edit = match act {
            NodeAct::Fold(_) => {
                set_fold(&mut self.folds, &d.path, &d.body, line, None);
                return;
            }
            NodeAct::Move(_, up) => outline::move_bullet(&d.body, (at, at), up),
            NodeAct::Indent(_, true) => outline::indent(&d.body, (at, at)),
            NodeAct::Indent(_, false) => outline::outdent(&d.body, (at, at)),
            NodeAct::Delete(_) => {
                let start = line_start(&d.body, line);
                let end = if b.end + 1 < d.body.split('\n').count() { line_start(&d.body, b.end + 1) } else { d.body.len() };
                let mut t = d.body.clone();
                t.replace_range(start..end, "");
                // The last line of the note: the line break before it goes too.
                if end == d.body.len() && start > 0 && t.ends_with('\n') && !d.body.ends_with('\n') {
                    t.pop();
                }
                Some(outline::Edit { sel: (start.min(t.len()), start.min(t.len())), text: t })
            }
        };
        let Some(e) = edit.filter(|e| e.text != d.body) else { return };
        // The text before the change is an undo point of its own.
        let body_id = egui::Id::unique("note-body");
        let mut state = egui::TextEdit::load_state(ctx, body_id).unwrap_or_default();
        let range = state.cursor.char_range().unwrap_or_default();
        let mut undoer = state.undoer();
        undoer.add_undo(&(range, d.body.clone()));
        let moves = outline::follow_folds(&d.body, &e.text, &self.folds.folded_keys(&d.path));
        self.folds.rekey(&d.path, &moves);
        d.body = e.text;
        undoer.add_undo(&(range, d.body.clone()));
        state.set_undoer(undoer);
        state.store(ctx, body_id);
        d.dirty = true;
        d.edited_at = now;
        // Still selected: where it went, or after a delete the bullet now in its place (or the
        // one before it).
        let n = line_at(&d.body, e.sel.0);
        let after = outline::bullets(&d.body);
        d.node = after.iter().find(|x| x.line == n).or_else(|| after.iter().filter(|x| x.line < n).max_by_key(|x| x.line)).map(|x| x.line);
    }

    /// The heading `old` in the open note was renamed `new`: links to it across the vault
    /// follow, as one step Undo puts back (the heading's words too).
    pub(super) fn rename_heading(&mut self, line: usize, old: &str, new: &str) {
        let Some(path) = self.doc.as_ref().map(|d| d.path.clone()) else { return };
        let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let notes = self.notes.clone();
        let to = |from: &std::path::Path, target: &str| crate::vault::resolve(&notes, from, target).is_some_and(|n| n.path == path) || target.eq_ignore_ascii_case(&stem);
        let mut files: Vec<(PathBuf, Option<Vec<u8>>, String)> = Vec::new();
        let mut count = 0;
        for n in notes.iter().filter(|n| n.path != path) {
            let Ok(text) = std::fs::read_to_string(&n.path) else { continue };
            if let Some((t, k)) = crate::links::rename_section(&text, &|x| to(&n.path, x), old, new) {
                count += k;
                files.push((n.path.clone(), Some(text.into_bytes()), t));
            }
        }
        // The open note's own links to it, and the heading as it was for Undo.
        let Some(d) = self.doc.as_mut() else { return };
        let own = crate::links::rename_section(&d.body, &|x| to(&path, x), old, new);
        if count == 0 && own.is_none() {
            return;
        }
        let mut before = d.body.clone();
        if let Some(l) = before.split('\n').nth(line).map(str::to_string) {
            let start: usize = before.split_inclusive('\n').take(line).map(str::len).sum();
            let level = crate::live::heading_level(&l) as usize;
            before.replace_range(start..start + l.len(), &format!("{} {old}", "#".repeat(level.max(1))));
        }
        let mut undo = vec![(path.clone(), Some(crate::vault::rejoin(&d.read, d.fm.as_ref(), &before).into_bytes()))];
        if let Some((t, k)) = own {
            count += k;
            d.body = t;
            d.dirty = true;
        }
        for (p, bytes, t) in files {
            let tmp = p.with_extension("md.rivet-tmp");
            if std::fs::write(&tmp, &t).and_then(|_| std::fs::rename(&tmp, &p)).is_ok() {
                undo.push((p, bytes));
            }
        }
        d.dirty = true;
        self.save_now();
        self.rescan();
        let text = t!("journal-links-updated", count = count);
        self.resolved = Some(super::resolve::Notice::new(text, Some(crate::conflicts::Undo::new(undo)), self.clock, t!("journal-links-undone")));
    }

    /// Show the heading or bullet a link named (`^abc123`): open the bullets it's folded under,
    /// scroll to it and light it up for a moment.
    pub(super) fn reveal(&mut self, section: &str) {
        let Some(d) = self.doc.as_mut() else { return };
        match outline::find(&d.body, section) {
            Some(line) => {
                // Outside the bullet zoomed into: the whole note shows again.
                if let Some(z) = d.zoom.as_deref().and_then(|k| super::zoom::line_of(&d.body, k)).and_then(|z| outline::at_line(&outline::bullets(&d.body), z).cloned())
                    && (line < z.line || line > z.end)
                {
                    d.zoom = None;
                }
                unfold_to(&mut self.folds, &d.path, &d.body, line);
                d.flash = Some((line, -1.0));
                d.scroll_to = Some(line);
            }
            None => self.note_msg = Some((if section.starts_with('^') { t!("msg-block-gone") } else { t!("msg-heading-gone") }.into(), true)),
        }
    }

    /// Migrate the open task on `line` to today's daily note: here it's marked `[>]`, and the
    /// task is added to the end of today's note.
    pub(super) fn migrate_to_today(&mut self, line: usize) {
        let Some(today) = self.daily_path(true) else { return };
        let Some(d) = self.doc.as_mut() else { return };
        if d.path == today {
            self.note_msg = Some((t!("msg-today-already").into(), true));
            return;
        }
        let Some((here, entry)) = outline::migrate(&d.body, line) else { return };
        let Ok(text) = std::fs::read_to_string(&today) else {
            self.note_msg = Some((t!("msg-today-open-failed").into(), true));
            return;
        };
        let mut out = text.trim_end_matches('\n').to_string();
        let last = out.lines().last().unwrap_or("");
        let in_list = outline::bullets(last).first().is_some_and(|b| b.depth == 0);
        if !in_list && !out.trim().is_empty() && !out.ends_with("---") {
            out.push('\n');
        }
        out.push('\n');
        out.push_str(&entry);
        out.push('\n');
        let tmp = today.with_extension("md.rivet-tmp");
        if std::fs::write(&tmp, &out).and_then(|_| std::fs::rename(&tmp, &today)).is_err() {
            self.note_msg = Some((t!("msg-today-add-failed").into(), true));
            return;
        }
        d.body = here;
        d.dirty = true;
        d.edited_at = self.clock;
        self.save_now();
        self.rescan();
        self.note_msg = Some((t!("msg-migrated").into(), false));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_addresses_go_both_ways() {
        let p = Path::new("/home/you/Notes/Daily/Plan B #2.md");
        let url = format!("{}#^abc123", file_url(p));
        assert_eq!(url, "file:///home/you/Notes/Daily/Plan%20B%20%232.md#^abc123");
        assert_eq!(parse_target(&url), (p.to_path_buf(), Some("^abc123".into())));
        assert_eq!(parse_target("/nowhere/Note.md#^q1"), (PathBuf::from("/nowhere/Note.md"), Some("^q1".into())));
        assert_eq!(parse_target("/nowhere/Notes"), (PathBuf::from("/nowhere/Notes"), None));
    }
}
