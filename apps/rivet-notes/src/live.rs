//! Live mode: the note is still Markdown text, but every line except the one being edited
//! shows rendered. This works out, for each byte of the text, how it looks: which Markdown
//! marks hide (or show faintly, on the line being edited), which text is bold, a heading, a
//! link, code… plus the things drawn over the text (bullets, check boxes, quote bars, rules).

use std::ops::Range;

/// How a Markdown mark is hidden when its line isn't being edited.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hide {
    #[default]
    No,
    /// Squeezed to almost nothing.
    Tiny,
    /// Invisible but keeping its width (something is drawn in its place).
    Clear,
}

/// How one byte of the text looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct St {
    /// Heading level (1-6) of the line, 0 for none.
    pub heading: u8,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    /// `inline code`.
    pub code: bool,
    /// Inside a fenced code block.
    pub block: bool,
    pub link: bool,
    /// A link to a block or heading that isn't there anymore.
    pub broken: bool,
    pub tag: bool,
    pub quote: bool,
    /// A finished task's text.
    pub done: bool,
    /// A migrated or scheduled task's text (shown faintly, not struck through).
    pub faint: bool,
    /// The line is folded away under a journal bullet.
    pub fold: bool,
    /// A Markdown mark shown faintly (on the line being edited).
    pub marker: bool,
    pub hide: Hide,
    /// The whole line folds away (a code fence off the line being edited).
    pub collapse: bool,
    /// The collapsed opening fence (a little taller: the block's label sits on it).
    pub fence_top: bool,
    /// The line is a picture shown in place: the room it takes (points), else 0.
    pub image_h: u16,
    /// Room a list line takes before this byte (its first byte of a section).
    pub pad: Pad,
}

/// Room laid out before a byte of a bullet's line, so a bullet's mark and words sit in the
/// same columns as the reading view's, whatever the indent is written with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pad {
    #[default]
    None,
    /// Before the list mark of a line being edited: the indent for this depth.
    Lead(u8),
    /// Before a bullet's mark (`-`): the indent, with the dot in its column.
    Dot(u8),
    /// Before a check box or signifier (`[ ]`): the indent, with the box in the dot's column.
    Box(u8),
    /// Before a bullet's words, after its dot.
    DotText,
    /// Before a bullet's words, after its box.
    BoxText,
    /// Before a line written under a bullet (more of its words, code, a quote, a picture): in
    /// line with the words of the bullet at this depth.
    Cont(u8),
}

/// Something drawn over the text; positions are character indices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deco {
    /// A bullet in place of the list mark at this character.
    Bullet(usize),
    /// A check box over `[ ]` starting at this character; `byte` is the space or x inside.
    Check {
        at: usize,
        done: bool,
        doing: bool,
        byte: usize,
    },
    /// A super todo's details, drawn after its text (at this character).
    Todo {
        at: usize,
        due: Option<chrono::NaiveDate>,
        priority: crate::tasks::Priority,
        done: bool,
    },
    /// A super todo's text (characters `from..to` on line `line`): clicking it opens its panel.
    /// A picture shown in place of its line (at this character).
    Image {
        at: usize,
        src: String,
    },
    Super {
        line: usize,
        start: usize,
        from: usize,
        to: usize,
        due: Option<chrono::NaiveDate>,
        priority: crate::tasks::Priority,
        done: bool,
    },
    /// A quote bar at this character (the `>`).
    Quote(usize),
    /// A horizontal rule on the line starting at this character.
    Rule(usize),
    /// A bullet-journal signifier over `[>]` starting at this character.
    Sign {
        at: usize,
        sign: rivet_md::Sign,
    },
    /// A journal bullet's node, over `len` characters from `at`: its dot, its box, or its list
    /// mark on the line being edited. `check` when it's a check box (a click there ticks it).
    Node {
        at: usize,
        len: usize,
        line: usize,
        check: bool,
    },
    /// A journal bullet with bullets under it (its mark at this character, on line `line`).
    Fold {
        at: usize,
        line: usize,
        folded: bool,
        under: usize,
        end: usize,
    },
    /// A bullet's block ID (hidden), with the bullet's text ending at character `at`.
    BlockId {
        at: usize,
        id: String,
    },
    /// A code block a plugin draws (API 3), in place of its lines from this character: its
    /// view's key ([view_key]).
    View {
        at: usize,
        key: u64,
    },
}

/// The key a code block's view is kept by: its language, in small letters, and its code.
pub fn view_key(lang: &str, code: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    lang.trim().to_lowercase().hash(&mut h);
    code.hash(&mut h);
    h.finish()
}

/// A fenced code block's text and language, for coloring.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// The fences and everything between them.
    pub whole: Range<usize>,
    pub inner: Range<usize>,
    pub lang: String,
    /// Where its opening fence's mark is: past the indent of code written under a bullet.
    pub at: usize,
    /// How many columns of each line's indent are the bullet's, not the code's.
    pub strip: usize,
}

impl Block {
    /// The code as written, without the indent it has for sitting under a bullet.
    pub fn code(&self, text: &str) -> String {
        let inner = text[self.inner.clone()].trim_end_matches(['\n', '\r']);
        if self.strip == 0 {
            return inner.to_string();
        }
        inner.split('\n').map(|l| &l[strip_len(l, self.strip)..]).collect::<Vec<_>>().join("\n")
    }
}

/// How many bytes of `line`'s indent make up `cols` columns (a tab to the next multiple of
/// four), stopping at its first letter.
fn strip_len(line: &str, cols: usize) -> usize {
    let mut w = 0;
    for (k, c) in line.char_indices() {
        if w >= cols {
            return k;
        }
        match c {
            ' ' => w += 1,
            '\t' => w = (w / 4 + 1) * 4,
            _ => return k,
        }
    }
    line.len()
}

pub struct Live {
    pub st: Vec<St>,
    pub decos: Vec<Deco>,
    pub blocks: Vec<Block>,
}

/// Work out how `text` looks. `raw` is the bytes being edited (the cursor or selection): the
/// lines it touches keep their marks (shown faintly), and a code block it touches keeps its
/// fences.
/// A line's heading level (1-6), or 0.
pub fn heading_level(line: &str) -> u8 {
    let t = line.trim_start();
    let n = t.bytes().take_while(|b| *b == b'#').count();
    if (1..=6).contains(&n) && t[n..].starts_with(' ') { n as u8 } else { 0 }
}

/// `held` is the line being edited (by index) and the heading level it had when the cursor came
/// to it: that line shows as plain Markdown at that size until the cursor leaves it.
pub fn analyze(text: &str, raw: Option<(usize, usize)>, held: Option<(usize, u8)>) -> Live {
    analyze_with(text, raw, held, &[], &|_| None)
}

/// [`analyze`], with the todo tags that make a task a super todo (its tag and details fold away
/// into a due date and a flag).
pub fn analyze_with(text: &str, raw: Option<(usize, usize)>, held: Option<(usize, u8)>, triggers: &[String], image_h: &dyn Fn(&str) -> Option<f32>) -> Live {
    analyze_outline(text, raw, held, triggers, image_h, &|_, _| false)
}

/// [`analyze_with`], with journal bullets folded where `folded` says (it's given each
/// bullet's key and whether the note marks it folded).
pub fn analyze_outline(text: &str, raw: Option<(usize, usize)>, held: Option<(usize, u8)>, triggers: &[String], image_h: &dyn Fn(&str) -> Option<f32>, folded: &dyn Fn(&str, bool) -> bool) -> Live {
    analyze_zoomed(text, raw, held, triggers, image_h, folded, None)
}

/// [`analyze_outline`], zoomed into the bullet on line `zoom`: the rest of the note folds
/// away, the bullet's words are the page's title, and what's under it moves out to the left
/// edge. The bullet and the ones it sits in show what's under them whatever their folds say.
pub fn analyze_zoomed(text: &str, raw: Option<(usize, usize)>, held: Option<(usize, u8)>, triggers: &[String], image_h: &dyn Fn(&str) -> Option<f32>, folded: &dyn Fn(&str, bool) -> bool, zoom: Option<usize>) -> Live {
    analyze_views(text, raw, held, triggers, image_h, folded, zoom, &|_, _| None)
}

/// [`analyze_zoomed`], with code blocks a plugin draws (API 3): `view_h` gives the room a block's
/// view takes, by its language and code, when there is one; the block then folds away off the
/// line being edited, and a [Deco::View] takes its place.
#[allow(clippy::too_many_arguments)]
pub fn analyze_views(text: &str, raw: Option<(usize, usize)>, held: Option<(usize, u8)>, triggers: &[String], image_h: &dyn Fn(&str) -> Option<f32>, folded: &dyn Fn(&str, bool) -> bool, zoom: Option<usize>, view_h: &dyn Fn(&str, &str) -> Option<f32>) -> Live {
    let bullets = crate::outline::bullets(text);
    let keys = crate::outline::keys(text, &bullets);
    let zb = zoom.and_then(|z| bullets.iter().find(|b| b.line == z)).cloned();
    let open: Vec<&String> = zb.as_ref().map(|z| bullets.iter().zip(&keys).filter(|(b, _)| b.line <= z.line && b.end >= z.line).map(|(_, k)| k).collect()).unwrap_or_default();
    let hidden = crate::outline::hidden_lines(&bullets, &keys, &|k, c| !open.iter().any(|o| *o == k) && folded(k, c));
    let outside = |i: usize| zb.as_ref().is_some_and(|z| i < z.line || i > z.end);
    let shift = zb.as_ref().map(|z| z.depth + 1).unwrap_or(0);
    // A line written under a bullet (not a bullet itself) sits in line with its words: the
    // room before it, by the bullet it's under. Under the bullet zoomed into, at the left edge.
    let cont = |i: usize| -> Option<Pad> {
        let b = bullets.iter().filter(|b| b.line < i && b.end >= i).max_by_key(|b| b.line)?;
        if b.marker.len() != 1 || bullets.iter().any(|o| o.line == i) {
            return None;
        }
        if zb.as_ref().is_some_and(|z| z.line == b.line) {
            return Some(Pad::None);
        }
        Some(Pad::Cont(b.depth.saturating_sub(shift).min(u8::MAX as usize) as u8))
    };
    let mut st = vec![St::default(); text.len()];
    let mut decos = Vec::new();
    let mut blocks = Vec::new();
    // A line is being edited when the cursor is anywhere on it, its end included (the last
    // line may have no newline, so the very end of the text counts too).
    let touches = |r: &Range<usize>| {
        let end = if text[r.clone()].ends_with('\n') { r.end - 1 } else { r.end };
        raw.is_some_and(|(a, b)| r.start <= b && a <= end)
    };
    // Lines with their byte ranges (the newline included).
    let mut lines: Vec<Range<usize>> = Vec::new();
    let mut pos = 0;
    for l in text.split_inclusive('\n') {
        lines.push(pos..pos + l.len());
        pos += l.len();
    }
    // Character index of every byte, for decorations.
    let char_at = |b: usize| text[..b].chars().count();
    let mut i = 0;
    while i < lines.len() {
        let r = lines[i].clone();
        let line = &text[r.clone()];
        let body = line.trim_end_matches(['\n', '\r']);
        let indent = body.len() - body.trim_start().len();
        let t = body.trim_start();
        // ---- folded away under a journal bullet
        if hidden.get(i).copied().unwrap_or(false) || outside(i) {
            for s in &mut st[r.clone()] {
                s.fold = true;
                s.hide = Hide::Tiny;
            }
            i += 1;
            continue;
        }
        // ---- the bullet zoomed into: its words are the title
        if let Some(z) = zb.as_ref().filter(|z| z.line == i) {
            for s in &mut st[r.clone()] {
                s.heading = 1;
            }
            let end = r.start + body.len();
            let mut words = (r.start + z.text_at).min(end);
            // A bullet that's a heading: its mark goes too (the title is a heading already).
            let n = text[words..end].bytes().take_while(|b| *b == b'#').count();
            if (1..=6).contains(&n) && text[words + n..end].starts_with(' ') {
                words += n + 1;
            }
            for s in &mut st[r.start..words] {
                s.hide = Hide::Tiny;
            }
            // A task keeps its check box in front.
            if let Some(m @ (' ' | 'x' | 'X' | '/')) = z.mark {
                let at = r.start + indent + z.marker.len() + 1;
                for s in &mut st[at..at + 3] {
                    s.hide = Hide::Clear;
                    s.heading = 0;
                }
                if !touches(&r) {
                    decos.push(Deco::Check { at: char_at(at), done: matches!(m, 'x' | 'X'), doing: m == '/', byte: at + 1 });
                }
            }
            let mut words_end = end;
            if let Some((before, _)) = rivet_md::block_id(&text[words..end]) {
                for s in &mut st[words + before.len()..end] {
                    s.hide = Hide::Tiny;
                }
                words_end = words + before.len();
            }
            inline(text, &mut st, words..words_end, touches(&r));
            i += 1;
            continue;
        }
        if let Some((k, b)) = bullets.iter().enumerate().find(|(_, b)| b.line == i)
            && b.children
        {
            let under = bullets.iter().filter(|o| o.line > b.line && o.line <= b.end).count();
            decos.push(Deco::Fold { at: char_at(r.start + indent), line: i, folded: folded(&keys[k], b.collapsed), under, end: char_at(r.start + body.len()) });
        }
        // ---- fenced code: find the closing fence, then the whole block at once
        if t.starts_with("```") || t.starts_with("~~~") {
            let fence = &t[..3];
            let lang = t[3..].trim().to_string();
            let mut j = i + 1;
            while j < lines.len() && !text[lines[j].clone()].trim_start().starts_with(fence) {
                j += 1;
            }
            let end = if j < lines.len() { j } else { lines.len() - 1 };
            let whole = r.start..lines[end].end;
            let editing = touches(&whole);
            // Under a bullet: each line's indent, up to the fence's, is the bullet's.
            let strip = if cont(i).is_some() { rivet_md::indent_width(body) } else { 0 };
            if let Some(pad) = cont(i) {
                for lr in lines.iter().take(end + 1).skip(i) {
                    let len = text[lr.clone()].trim_end_matches(['\n', '\r']).len();
                    let n = strip_len(&text[lr.clone()], strip).min(len);
                    for s in &mut st[lr.start..lr.start + n] {
                        s.hide = Hide::Tiny;
                    }
                    if n < len {
                        st[lr.start + n].pad = pad;
                    }
                }
            }
            for (k, lr) in lines.iter().enumerate().take(end + 1).skip(i) {
                let is_fence = k == i || (k == end && j < lines.len());
                for s in &mut st[lr.clone()] {
                    s.block = true;
                    if is_fence {
                        if editing {
                            s.marker = true;
                        } else {
                            s.hide = Hide::Tiny;
                            s.collapse = true;
                            s.fence_top = k == i;
                        }
                    }
                }
            }
            let inner_start = lines.get(i + 1).map(|l| l.start).unwrap_or(r.end).min(lines[end].end);
            let inner_end = if j < lines.len() { lines[end].start } else { lines[end].end };
            let block = Block { whole: whole.clone(), inner: inner_start..inner_end.max(inner_start), lang, at: r.start + indent, strip };
            // A plugin's view of a closed block, off the line being edited: the view's room on
            // its first line, and the rest folded away.
            if !editing
                && j < lines.len()
                && !block.lang.is_empty()
                && let Some(h) = view_h(&block.lang, &block.code(text))
            {
                for (k, lr) in lines.iter().enumerate().take(end + 1).skip(i) {
                    for s in &mut st[lr.clone()] {
                        *s = St { hide: Hide::Tiny, fold: k != i, image_h: if k == i { h.clamp(1.0, 4000.0) as u16 } else { 0 }, pad: s.pad, ..St::default() };
                    }
                }
                decos.push(Deco::View { at: char_at(r.start + indent), key: view_key(&block.lang, &block.code(text)) });
                i = end + 1;
                continue;
            }
            blocks.push(block);
            i = end + 1;
            continue;
        }
        let editing = touches(&r);
        // A bullet's indent, written as tabs or spaces, is laid out by depth instead.
        let bullet = bullets.iter().find(|b| b.line == i && b.marker.len() == 1);
        if let Some(b) = bullet {
            for s in &mut st[r.start..r.start + indent] {
                s.hide = Hide::Tiny;
            }
            if editing {
                let depth = b.depth.saturating_sub(shift).min(u8::MAX as usize) as u8;
                st[r.start + indent].pad = if b.mark.is_some() { Pad::Lead(depth) } else { Pad::Dot(depth) };
                if b.mark.is_none() && r.start + b.text_at < r.start + body.len() {
                    st[r.start + b.text_at].pad = Pad::DotText;
                }
            }
        }
        if bullet.is_none()
            && let Some(pad) = cont(i)
            && indent < body.len()
        {
            for s in &mut st[r.start..r.start + indent] {
                s.hide = Hide::Tiny;
            }
            st[r.start + indent].pad = pad;
        }
        // The line being edited: plain Markdown, at the size it had (nothing re-renders while
        // typing on it).
        if editing {
            // Headings take their size from their marks straight away (so a new heading is
            // the right size before its text is typed); nothing else changes while typing. A
            // bullet's words can be a heading too.
            let _ = held;
            let level = match bullet {
                Some(b) => heading_level(&body[b.text_at.min(body.len())..]),
                None => heading_level(body),
            };
            for s in &mut st[r.clone()] {
                s.heading = level;
            }
            // A bullet keeps its node on its list mark, where its dot was.
            if bullet.is_some() {
                decos.push(Deco::Node { at: char_at(r.start + indent), len: 1, line: i, check: false });
            }
            i += 1;
            continue;
        }
        let at = r.start + indent;
        // A block ID on a line of its own (after a code block or a table) takes no room.
        if crate::outline::id_line(body).is_some() {
            for s in &mut st[r.clone()] {
                s.fold = true;
                s.hide = Hide::Tiny;
            }
            i += 1;
            continue;
        }
        // A line that's just a picture (which could be loaded): the picture, in its place.
        if let Some(src) = image_only(t)
            && let Some(h) = image_h(src)
        {
            for s in &mut st[r.clone()] {
                s.hide = Hide::Tiny;
                s.image_h = h.clamp(1.0, 2000.0) as u16;
            }
            decos.push(Deco::Image { at: char_at(r.start + indent), src: src.to_string() });
            i += 1;
            continue;
        }
        let mark = |st: &mut [St], range: Range<usize>, hide: Hide| {
            for s in &mut st[range] {
                if editing {
                    s.marker = true;
                } else {
                    s.hide = hide;
                }
            }
        };
        let mut rest = at; // where the line's own text starts
        // ---- horizontal rule
        let rule = t.len() >= 3 && ["-", "*", "_"].iter().any(|c| t.chars().all(|x| x.to_string() == *c || x == ' ') && t.matches(c).count() >= 3);
        if rule && !editing {
            for s in &mut st[r.clone()] {
                s.hide = Hide::Clear;
            }
            decos.push(Deco::Rule(char_at(r.start)));
            i += 1;
            continue;
        }
        // ---- heading
        let hashes = t.bytes().take_while(|b| *b == b'#').count();
        if (1..=6).contains(&hashes) && t[hashes..].starts_with(' ') {
            for s in &mut st[r.clone()] {
                s.heading = hashes as u8;
            }
            mark(&mut st, at..at + hashes + 1, Hide::Tiny);
            rest = at + hashes + 1;
        } else if let Some(q) = t.strip_prefix('>') {
            // ---- quote
            for s in &mut st[r.clone()] {
                s.quote = true;
            }
            let n = if q.starts_with(' ') { 2 } else { 1 };
            mark(&mut st, at..at + 1, Hide::Clear);
            if n == 2 {
                mark(&mut st, at + 1..at + 2, Hide::No);
            }
            if !editing {
                decos.push(Deco::Quote(char_at(at)));
            }
            rest = at + n;
        } else if t.len() >= 2 && matches!(t.as_bytes()[0], b'-' | b'*' | b'+') && t.as_bytes()[1] == b' ' {
            // ---- list item, maybe a task
            let after = &t[2..];
            let task = after.len() >= 3 && after.starts_with('[') && matches!(after.as_bytes()[1], b' ' | b'x' | b'X' | b'/') && after.as_bytes()[2] == b']' && (after.len() == 3 || after.as_bytes()[3] == b' ');
            let sign = (after.len() >= 3 && after.starts_with('[') && after.as_bytes()[2] == b']' && (after.len() == 3 || after.as_bytes()[3] == b' ')).then(|| rivet_md::Sign::from_mark(after.as_bytes()[1] as char)).flatten();
            let depth = bullet.map(|b| b.depth.saturating_sub(shift).min(u8::MAX as usize) as u8).unwrap_or(0);
            let words = |st: &mut [St], from: usize, pad: Pad| {
                if from < r.start + body.len() {
                    st[from].pad = pad;
                }
            };
            if (sign.is_some() || task) && !editing {
                st[at + 2].pad = Pad::Box(depth);
                words(&mut st, at + 6, Pad::BoxText);
            } else if !editing {
                st[at].pad = Pad::Dot(depth);
                words(&mut st, at + 2, Pad::DotText);
            }
            if let Some(sign) = sign {
                mark(&mut st, at..at + 2, Hide::Tiny);
                mark(&mut st, at + 2..at + 5, Hide::Clear);
                if !editing {
                    decos.push(Deco::Sign { at: char_at(at + 2), sign });
                }
                rest = (at + 6).min(r.start + body.len());
                for s in &mut st[rest..r.start + body.len()] {
                    match sign {
                        rivet_md::Sign::Cancelled => s.done = true,
                        rivet_md::Sign::Migrated | rivet_md::Sign::Scheduled => s.faint = true,
                        _ => {}
                    }
                }
            } else if task {
                let done = matches!(after.as_bytes()[1], b'x' | b'X');
                let doing = after.as_bytes()[1] == b'/';
                mark(&mut st, at..at + 2, Hide::Tiny);
                mark(&mut st, at + 2..at + 5, Hide::Clear);
                if !editing {
                    decos.push(Deco::Check { at: char_at(at + 2), done, doing, byte: at + 3 });
                }
                rest = (at + 6).min(r.start + body.len());
                if done {
                    for s in &mut st[rest..r.start + body.len()] {
                        s.done = true;
                    }
                }
            } else {
                mark(&mut st, at..at + 1, Hide::Clear);
                if !editing {
                    decos.push(Deco::Bullet(char_at(at)));
                }
                rest = at + 2;
            }
            // Every journal bullet has a node, with or without bullets under it: on its dot or
            // on its box.
            if bullet.is_some() {
                let boxed = sign.is_some() || task;
                decos.push(Deco::Node { at: char_at(if boxed { at + 2 } else { at }), len: if boxed { 3 } else { 1 }, line: i, check: boxed && sign.is_none() });
            }
        }
        // A bullet's words can be a heading, a quote or a picture, drawn as they are anywhere
        // else.
        let mut words_end = r.start + body.len();
        if bullet.is_some() && rest > at && rest < words_end {
            let c = &text[rest..words_end];
            let hashes = c.bytes().take_while(|b| *b == b'#').count();
            if (1..=6).contains(&hashes) && c[hashes..].starts_with(' ') {
                // The bullet's mark stays its size, so its dot and words keep their columns.
                for s in &mut st[rest..r.end] {
                    s.heading = hashes as u8;
                }
                for s in &mut st[rest..rest + hashes + 1] {
                    s.hide = Hide::Tiny;
                }
                rest += hashes + 1;
            } else if let Some(q) = c.strip_prefix('>') {
                for s in &mut st[rest..words_end] {
                    s.quote = true;
                }
                st[rest].hide = Hide::Clear;
                decos.push(Deco::Quote(char_at(rest)));
                rest += if q.starts_with(' ') { 2 } else { 1 };
            } else if let Some(src) = image_only(c)
                && let Some(h) = image_h(src)
            {
                for s in &mut st[rest..words_end] {
                    s.hide = Hide::Tiny;
                }
                for s in &mut st[r.clone()] {
                    s.image_h = h.clamp(1.0, 2000.0) as u16;
                }
                decos.push(Deco::Image { at: char_at(rest), src: src.to_string() });
                rest = words_end;
            }
        }
        // A block ID at the end of a bullet, paragraph or quote folds away off the line being
        // edited.
        if !editing && let Some((before, id)) = rivet_md::block_id(&text[rest.min(words_end)..words_end]) {
            let id_at = rest + before.len();
            for s in &mut st[id_at..words_end] {
                s.hide = Hide::Tiny;
            }
            decos.push(Deco::BlockId { at: char_at(id_at), id: id.to_string() });
            words_end = id_at;
        }
        inline(text, &mut st, rest.min(words_end)..words_end, editing);
        // A super todo: its todo tag and details fold away; a due date and flag show instead.
        if !editing
            && !triggers.is_empty()
            && let Some(it) = crate::tasks::parse_line(i, body)
            && it.is_super(triggers)
        {
            let end = r.start + body.len();
            let mut p = rest;
            while p < end {
                let ws = text[p..end].find(|c: char| !c.is_whitespace()).map(|o| p + o).unwrap_or(end);
                if ws >= end {
                    break;
                }
                let we = text[ws..end].find(char::is_whitespace).map(|o| ws + o).unwrap_or(end);
                let w = &text[ws..we];
                let meta = w.strip_prefix('#').is_some_and(|t| triggers.iter().any(|g| g.eq_ignore_ascii_case(t))) || w.starts_with("due:") || w.starts_with("priority:");
                if meta {
                    for s in &mut st[p..we] {
                        s.hide = Hide::Tiny;
                    }
                }
                p = we;
            }
            // After the last thing still shown.
            let mut last = end;
            while last > rest && (st[last - 1].hide != Hide::No || text.as_bytes()[last - 1].is_ascii_whitespace()) {
                last -= 1;
            }
            decos.push(Deco::Super { line: i, start: char_at(at), from: char_at(rest), to: char_at(last), due: it.due, priority: it.priority, done: it.done });
            if it.due.is_some() || it.priority != crate::tasks::Priority::None {
                decos.push(Deco::Todo { at: char_at(last), due: it.due, priority: it.priority, done: it.done });
            }
        }
        i += 1;
    }
    Live { st, decos, blocks }
}

/// The address of a picture when the line is only `![alt](address)`.
pub fn image_only(line: &str) -> Option<&str> {
    let t = line.trim();
    let rest = t.strip_prefix("![")?;
    let mid = rest.find("](")?;
    let src = rest[mid + 2..].strip_suffix(')')?;
    (!src.is_empty() && !src.contains(char::is_whitespace) && !rest[..mid].contains(']')).then_some(src)
}

/// The picture a line shows: a line that's only a picture, or a bullet whose words are one.
pub fn picture(line: &str) -> Option<&str> {
    let t = line.trim_start();
    let words = t.strip_prefix(['-', '*', '+']).and_then(|r| r.strip_prefix(' ')).map(|r| if r.len() >= 4 && r.starts_with('[') && r.as_bytes()[2] == b']' && r.as_bytes()[3] == b' ' { &r[4..] } else { r });
    image_only(t).or_else(|| words.and_then(image_only))
}

/// Bold, italics, strikethrough, `code`, links and #tags inside one line.
fn inline(text: &str, st: &mut [St], r: Range<usize>, editing: bool) {
    if r.is_empty() {
        return;
    }
    let b = text.as_bytes();
    let mut used = vec![false; r.end - r.start];
    let idx = |p: usize| p - r.start;
    let mark = |st: &mut [St], used: &mut [bool], range: Range<usize>| {
        for p in range {
            used[p - r.start] = true;
            if editing {
                st[p].marker = true;
            } else {
                st[p].hide = Hide::Tiny;
            }
        }
    };
    // `code` first: nothing inside it is Markdown.
    let mut p = r.start;
    while p < r.end {
        if b[p] == b'`'
            && let Some(q) = (p + 1..r.end).find(|&q| b[q] == b'`')
            && q > p + 1
        {
            mark(st, &mut used, p..p + 1);
            mark(st, &mut used, q..q + 1);
            for k in p + 1..q {
                st[k].code = true;
                used[idx(k)] = true;
            }
            p = q + 1;
            continue;
        }
        p += 1;
    }
    // [[wiki links]] and [label](url) (and ![images]). `p` walks bytes, so it can stand inside
    // a letter of more than one byte: marks are looked for in the bytes, and the text is only
    // cut just after a mark, which is always between letters.
    let mut p = r.start;
    while p < r.end {
        if used[idx(p)] {
            p += 1;
            continue;
        }
        if b[p..r.end].starts_with(b"[[")
            && let Some(off) = text[p + 2..r.end].find("]]")
            && off > 0
        {
            let q = p + 2 + off;
            // With an alias (`[[Note#^id|words]]`) only the alias shows: the note it names folds
            // away with the brackets.
            let bar = text[p + 2..q].find('|').map(|b| p + 2 + b);
            let (shown, end) = match bar {
                Some(b) if b + 1 < q => (b + 1, q),
                Some(b) => (p + 2, b),
                None => (p + 2, q),
            };
            mark(st, &mut used, p..shown);
            mark(st, &mut used, end..q + 2);
            for s in &mut st[shown..end] {
                s.link = true;
            }
            p = q + 2;
            continue;
        }
        let img = b[p] == b'!' && p + 1 < r.end && b[p + 1] == b'[';
        let open = if img { p + 1 } else { p };
        if b[open] == b'['
            && let Some(off) = text[open + 1..r.end].find("](")
            && !text[open + 1..open + 1 + off].contains(']')
            && let Some(coff) = text[open + 1 + off + 2..r.end].find(')')
        {
            let label_end = open + 1 + off;
            let close = label_end + 2 + coff;
            mark(st, &mut used, p..open + 1);
            mark(st, &mut used, label_end..close + 1);
            for s in &mut st[open + 1..label_end] {
                s.link = true;
            }
            p = close + 1;
            continue;
        }
        // Bare web addresses.
        if (b[p..r.end].starts_with(b"https://") || b[p..r.end].starts_with(b"http://")) && (p == r.start || !b[p - 1].is_ascii_alphanumeric()) {
            let end = text[p..r.end].find(char::is_whitespace).map(|o| p + o).unwrap_or(r.end);
            for k in p..end {
                st[k].link = true;
                used[idx(k)] = true;
            }
            p = end;
            continue;
        }
        p += 1;
    }
    // Pairs: **bold**, __bold__, ~~strike~~, then *italic* and _italic_.
    let pairs = |st: &mut [St], used: &mut Vec<bool>, m: &str, apply: &dyn Fn(&mut St)| {
        let n = m.len();
        let mut p = r.start;
        while p + n <= r.end {
            let free = |a: usize, used: &Vec<bool>| (a..a + n).all(|k| !used[idx(k)]);
            if b[p..p + n] == *m.as_bytes() && free(p, used) && p + n < r.end && !b[p + n].is_ascii_whitespace() {
                // `_` only at word edges (snake_case stays as it is).
                if m.starts_with('_') && p > r.start && b[p - 1].is_ascii_alphanumeric() {
                    p += 1;
                    continue;
                }
                let mut q = p + n + 1;
                let mut found = None;
                while q + n <= r.end {
                    if b[q..q + n] == *m.as_bytes() && free(q, used) && !b[q - 1].is_ascii_whitespace() && (n > 1 || q + 1 >= r.end || b[q + 1] != m.as_bytes()[0]) {
                        if m.starts_with('_') && q + n < r.end && b[q + n].is_ascii_alphanumeric() {
                            q += 1;
                            continue;
                        }
                        found = Some(q);
                        break;
                    }
                    q += 1;
                }
                if let Some(q) = found {
                    for x in &mut st[p + n..q] {
                        apply(x);
                    }
                    for k in (p..p + n).chain(q..q + n) {
                        used[idx(k)] = true;
                        if editing {
                            st[k].marker = true;
                        } else {
                            st[k].hide = Hide::Tiny;
                        }
                    }
                    p = q + n;
                    continue;
                }
            }
            p += 1;
        }
    };
    pairs(st, &mut used, "**", &|s| s.bold = true);
    pairs(st, &mut used, "__", &|s| s.bold = true);
    pairs(st, &mut used, "~~", &|s| s.strike = true);
    pairs(st, &mut used, "*", &|s| s.italic = true);
    pairs(st, &mut used, "_", &|s| s.italic = true);
    // Super todo details (due:…, priority:…) colored like tags.
    for key in ["due:", "priority:"] {
        let mut from = r.start;
        while let Some(off) = text[from..r.end].find(key) {
            let p = from + off;
            let end = text[p..r.end].find(char::is_whitespace).map(|o| p + o).unwrap_or(r.end);
            if (p == r.start || b[p - 1].is_ascii_whitespace()) && end > p + key.len() && !used[idx(p)] {
                for s in &mut st[p..end] {
                    s.tag = true;
                }
            }
            from = end.max(p + 1);
        }
    }
    // #tags (shown as they are, colored).
    let mut p = r.start;
    while p < r.end {
        if b[p] == b'#' && !used[idx(p)] && (p == r.start || b[p - 1].is_ascii_whitespace() || b[p - 1] == b'(') {
            let end = text[p + 1..r.end].find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | '/'))).map(|o| p + 1 + o).unwrap_or(r.end);
            if end > p + 1 && !text[p + 1..end].chars().all(|c| c.is_ascii_digit()) {
                for s in &mut st[p..end] {
                    s.tag = true;
                }
                p = end;
                continue;
            }
        }
        p += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(text: &str, raw: Option<(usize, usize)>) -> String {
        let l = analyze(text, raw, None);
        text.char_indices().filter(|(i, _)| l.st[*i].hide == Hide::No).map(|(_, c)| c).collect()
    }

    #[test]
    fn hides_marks_off_the_edited_line() {
        let t = "# Title\nSome **bold** and *it* and `code`.\n";
        assert_eq!(shown(t, None), "Title\nSome bold and it and code.\n");
        // Editing the second line: its marks stay (the heading's still hidden).
        assert_eq!(shown(t, Some((10, 10))), "Title\nSome **bold** and *it* and `code`.\n");
        // …and nothing on it is styled while it's being edited.
        let l = analyze(t, Some((10, 10)), None);
        assert!(!l.st[t.find("bold").unwrap()].bold);
        // A line made a heading while editing it takes the heading's size straight away.
        let t2 = "# Title\n## new\n";
        assert_eq!(analyze(t2, Some((10, 10)), Some((1, 0))).st[10].heading, 2);
        assert_eq!(analyze(t2, None, None).st[12].heading, 2);
        let l = analyze(t, None, None);
        assert_eq!(l.st[2].heading, 1);
        assert!(l.st[t.find("bold").unwrap()].bold);
        assert!(l.st[t.find("it*").unwrap()].italic);
        assert!(l.st[t.find("code`").unwrap()].code);
    }

    #[test]
    fn letters_of_more_than_one_byte() {
        let t = "Wait… then **bóld**, ~~é~~, _ñ_ and [[Nöte]] at https://x.org/é…\n";
        assert_eq!(shown(t, None), "Wait… then bóld, é, ñ and Nöte at https://x.org/é…\n");
        assert_eq!(shown(t, Some((0, 0))), t);
    }

    #[test]
    fn links_lists_tasks_and_rules() {
        let t = "See [docs](https://x.org) and [[Note]].\n- item\n- [x] done\n---\n> quote\n";
        assert_eq!(shown(t, None), "See docs and Note.\n item\n done\n quote\n");
        let l = analyze(t, None, None);
        assert!(l.decos.contains(&Deco::Bullet(40)));
        assert!(l.decos.iter().any(|d| matches!(d, Deco::Check { done: true, .. })));
        assert!(l.decos.iter().any(|d| matches!(d, Deco::Rule(_))));
        assert!(l.decos.iter().any(|d| matches!(d, Deco::Quote(_))));
    }

    #[test]
    fn an_aliased_link_shows_only_its_alias() {
        let t = "Finish [[2026-12-11#^k3x9qa|the fold fix]] and [[Plan|]] today.\n";
        assert_eq!(shown(t, None), "Finish the fold fix and Plan today.\n");
        let l = analyze(t, None, None);
        let at = t.find("the fold").unwrap();
        assert!(l.st[at].link && l.st[at - 2].hide == Hide::Tiny && l.st[t.find("2026").unwrap()].hide == Hide::Tiny);
        // On the line being edited it's all there, as written.
        assert_eq!(shown(t, Some((0, 0))), t);
    }

    #[test]
    fn last_line_counts_as_edited_at_its_end() {
        // Typing at the very end of a note with no final newline keeps that line plain.
        let t = "a\nsome **bold**";
        assert!(analyze(t, Some((t.len(), t.len())), None).st[t.len() - 3].marker || !analyze(t, Some((t.len(), t.len())), None).st[t.len() - 3].bold);
        assert_eq!(shown(t, Some((t.len(), t.len()))), t);
        // The start of the next line doesn't make the line above edited.
        assert_eq!(shown("**a**\nb", Some((6, 6))), "a\nb");
    }

    #[test]
    fn super_todos_fold_their_details() {
        let t = "- [ ] Ship it #task #work due:2026-12-01 priority:high\n- [ ] plain #work\n";
        let tags = vec!["task".to_string()];
        let l = analyze_with(t, None, None, &tags, &|_| None);
        let shown: String = t.char_indices().filter(|(i, _)| l.st[*i].hide == Hide::No).map(|(_, c)| c).collect();
        assert!(shown.starts_with(" Ship it #work\n"), "{shown:?}");
        assert!(l.decos.iter().any(|d| matches!(d, Deco::Todo { priority: crate::tasks::Priority::High, due: Some(_), .. })));
        // Without the module (no todo tags) nothing folds.
        assert!(analyze(t, None, None).decos.iter().all(|d| !matches!(d, Deco::Todo { .. })));
    }

    #[test]
    fn bullets_are_laid_out_by_depth_not_by_their_indent() {
        let t = "- a\n\t- b\n  - c\n- [ ] d\n";
        let pads = |raw| {
            let l = analyze(t, raw, None);
            l.st.iter().enumerate().filter(|(_, s)| s.pad != Pad::None).map(|(i, s)| (i, s.pad)).collect::<Vec<_>>()
        };
        // Tab and two spaces nest the same; the indent itself takes no room.
        assert_eq!(pads(None), vec![(0, Pad::Dot(0)), (2, Pad::DotText), (5, Pad::Dot(1)), (7, Pad::DotText), (11, Pad::Dot(1)), (13, Pad::DotText), (17, Pad::Box(0)), (21, Pad::BoxText)]);
        assert_eq!(analyze(t, None, None).st[4].hide, Hide::Tiny);
        // The line being edited keeps its columns, so nothing moves when the caret comes to it.
        let editing = pads(Some((6, 6)));
        assert!(editing.contains(&(5, Pad::Dot(1))) && editing.contains(&(7, Pad::DotText)));
        assert_eq!(analyze(t, Some((6, 6)), None).st[4].hide, Hide::Tiny);
    }

    #[test]
    fn code_blocks_fold_their_fences() {
        let t = "a\n```rust\nlet x = 1;\n```\nb\n";
        let l = analyze(t, None, None);
        assert!(l.st[2].collapse && l.st[t.find("let").unwrap()].block);
        assert_eq!(l.blocks, vec![Block { whole: 2..25, inner: 10..21, lang: "rust".into(), at: 2, strip: 0 }]);
        // Inside the block, the fences show.
        let l = analyze(t, Some((12, 12)), None);
        assert!(!l.st[2].collapse && l.st[2].marker);
        // snake_case isn't italic.
        assert!(!analyze("a_b_c\n", None, None).st[2].italic);
    }

    #[test]
    fn blocks_inside_bullets_draw_like_their_own() {
        let t = crate::outline::tests::RICH;
        let l = analyze(t, None, None);
        // A heading bullet: the heading's size, its marks hidden, its dot drawn.
        assert_eq!(l.st[t.find("Plan").unwrap()].heading, 2);
        assert_eq!(l.st[t.find("##").unwrap()].hide, Hide::Tiny);
        assert!(l.decos.contains(&Deco::Bullet(0)));
        // A quote bullet: a quote's bar and words.
        let q = t.find("> said").unwrap();
        assert!(l.decos.contains(&Deco::Quote(q)) && l.st[q + 2].quote);
        // Lines under a bullet sit in line with its words, their indent hidden; code keeps
        // only its own indent.
        let more = t.find("more").unwrap();
        assert_eq!((l.st[more].pad, l.st[more - 1].hide), (Pad::Cont(0), Hide::Tiny));
        assert_eq!(l.st[t.find("A second").unwrap()].pad, Pad::Cont(0));
        let b = &l.blocks[0];
        assert_eq!((b.strip, b.at, b.code(t)), (2, t.find("```").unwrap(), "- not a bullet".to_string()));
        assert_eq!(l.st[t.find("- not").unwrap()].pad, Pad::Cont(0));
        // A nested bullet's lines go one level further in.
        let n = "- a\n\t- b\n\t  more of b\n";
        assert_eq!(analyze(n, None, None).st[n.find("more").unwrap()].pad, Pad::Cont(1));
        // While edited, a heading bullet keeps its size, and the line under it its column.
        let e = analyze(t, Some((4, 4)), None);
        assert_eq!(e.st[t.find("Plan").unwrap()].heading, 2);
        assert_eq!(analyze(t, Some((more, more)), None).st[more].pad, Pad::Cont(0));
        // A picture bullet: the picture, in the line of the bullet's words.
        let p = "- ![shot](a.png)\n";
        let l = analyze_with(p, None, None, &[], &|_| Some(80.0));
        assert!(l.decos.contains(&Deco::Image { at: 2, src: "a.png".into() }));
        assert_eq!(l.st[0].image_h, 80);
    }
}
