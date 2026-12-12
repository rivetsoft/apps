//! Journal blocks: a note's nested lists, worked as an outliner. A block is any run of list
//! items, so it sits between paragraphs and headings like any other Markdown and every other
//! app reads it as a list. Bullets fold (kept by Notes, not in the file), move, indent and
//! outdent with what's under them, carry bullet-journal signifiers as alternate check boxes
//! (`- [>]`), and take a block ID (` ^abc123`, as Obsidian writes it) when someone links to
//! one.

use rivet_md::{block_id, indent_width, is_property};

/// One list item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bullet {
    /// Its line (counting from 0).
    pub line: usize,
    /// The last line of the bullet with everything nested under it.
    pub end: usize,
    /// How far it's indented, in columns.
    pub indent: usize,
    /// How many bullets it sits inside.
    pub depth: usize,
    /// Its leading whitespace, as written.
    pub ws: String,
    /// The list mark: `-`, `*`, `+`, or a number with its `.` or `)`.
    pub marker: String,
    /// The character in its box (`- [ ]` is a space), when it has one.
    pub mark: Option<char>,
    /// Where its own words start in the line (bytes).
    pub text_at: usize,
    /// Its block ID, from a ` ^id` at the end of the line.
    pub id: Option<String>,
    /// Logseq marked it folded (a `collapsed:: true` line under it).
    pub collapsed: bool,
    /// Bullets are nested under it.
    pub children: bool,
}

fn lines(body: &str) -> Vec<&str> {
    body.split('\n').collect()
}

/// A list item's mark, box and where its words start, for one line.
fn item(line: &str) -> Option<(String, Option<char>, usize)> {
    let line = line.trim_end_matches('\r');
    let lead = line.len() - line.trim_start_matches([' ', '\t']).len();
    let t = &line[lead..];
    let b = t.as_bytes();
    let marker = if b.len() >= 2 && matches!(b[0], b'-' | b'*' | b'+') && b[1] == b' ' {
        t[..1].to_string()
    } else {
        let digits = t.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 || digits > 9 || !(t[digits..].starts_with(". ") || t[digits..].starts_with(") ")) {
            return None;
        }
        t[..digits + 1].to_string()
    };
    let mut at = lead + marker.len() + 1;
    let rest = &line.as_bytes()[at..];
    let mut mark = None;
    if rest.len() >= 3 && rest[0] == b'[' && rest[2] == b']' && rest[1].is_ascii() && (rest.len() == 3 || rest[3] == b' ') {
        mark = Some(rest[1] as char);
        at = (at + 4).min(line.len());
    }
    // A rule written with dashes (`- - -`) isn't a list.
    if line.trim().chars().all(|c| c == '-' || c == ' ') && line.trim().matches('-').count() >= 3 {
        return None;
    }
    Some((marker, mark, at))
}

/// Every list item of `body`, outside fenced code, in order.
pub fn bullets(body: &str) -> Vec<Bullet> {
    let ls = lines(body);
    let mut out: Vec<Bullet> = Vec::new();
    let mut fence = false;
    // The bullets still open above (their index in `out`), outermost first.
    let mut open: Vec<usize> = Vec::new();
    for (n, l) in ls.iter().enumerate() {
        let t = l.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = !fence;
            open.clear();
            continue;
        }
        if fence {
            continue;
        }
        if l.trim().is_empty() {
            continue;
        }
        let indent = indent_width(l);
        while open.last().is_some_and(|&o| out[o].indent >= indent) {
            open.pop();
        }
        let Some((marker, mark, text_at)) = item(l) else {
            // Text that isn't indented under the bullets above ends them.
            if open.is_empty() || indent == 0 {
                open.clear();
            }
            if is_property(l)
                && l.trim().eq_ignore_ascii_case("collapsed:: true")
                && let Some(&o) = open.last()
            {
                out[o].collapsed = true;
            }
            continue;
        };
        let words = l.trim_end_matches('\r');
        let id = block_id(&words[text_at.min(words.len())..]).map(|(_, id)| id.to_string());
        if let Some(&p) = open.last() {
            out[p].children = true;
        }
        let ws = l[..l.len() - l.trim_start_matches([' ', '\t']).len()].to_string();
        out.push(Bullet { line: n, end: n, indent, depth: open.len(), ws, marker, mark, text_at, id, collapsed: false, children: false });
        open.push(out.len() - 1);
    }
    // Where each one ends: the lines indented under it (blank lines only between them).
    for b in &mut out {
        let mut k = b.line + 1;
        while k < ls.len() {
            if ls[k].trim().is_empty() {
                match (k + 1..ls.len()).find(|&j| !ls[j].trim().is_empty()) {
                    Some(j) if indent_width(ls[j]) > b.indent => k = j,
                    _ => break,
                }
            }
            let t = ls[k].trim_start();
            if indent_width(ls[k]) <= b.indent || t.starts_with("```") || t.starts_with("~~~") {
                break;
            }
            b.end = k;
            k += 1;
        }
    }
    out
}

/// The bullet on `line`, if it's one.
pub fn at_line(all: &[Bullet], line: usize) -> Option<&Bullet> {
    all.iter().find(|b| b.line == line)
}

/// The bullets `line` sits inside, outermost first.
pub fn ancestors(all: &[Bullet], line: usize) -> Vec<usize> {
    let mut out: Vec<usize> = all.iter().filter(|b| b.line < line && b.end >= line).map(|b| b.line).collect();
    out.sort_unstable();
    out
}

/// The words of a bullet: after its mark and box, without its block ID.
pub fn words<'a>(body_line: &'a str, b: &Bullet) -> &'a str {
    let l = body_line.trim_end_matches('\r');
    let t = &l[b.text_at.min(l.len())..];
    block_id(t).map(|(w, _)| w).unwrap_or(t).trim()
}

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// What a bullet's fold is kept under: its block ID when it has one, else its words (and
/// which of the bullets with the same words it is), so it holds while the rest of the note
/// changes.
pub fn keys(body: &str, all: &[Bullet]) -> Vec<String> {
    let ls = lines(body);
    let mut seen: std::collections::HashMap<u64, usize> = Default::default();
    all.iter()
        .map(|b| match &b.id {
            Some(id) => format!("^{id}"),
            None => {
                let h = fnv(words(ls[b.line], b));
                let n = seen.entry(h).or_insert(0);
                *n += 1;
                format!("{h:016x}-{}", *n - 1)
            }
        })
        .collect()
}

/// The lines folded away: under each folded bullet that has bullets nested under it.
pub fn hidden_lines(all: &[Bullet], keys: &[String], folded: &dyn Fn(&str, bool) -> bool) -> Vec<bool> {
    let last = all.iter().map(|b| b.end).max().map(|e| e + 1).unwrap_or(0);
    let mut out = vec![false; last];
    for (b, k) in all.iter().zip(keys) {
        if b.children && folded(k, b.collapsed) {
            for h in out.iter_mut().take(b.end + 1).skip(b.line + 1) {
                *h = true;
            }
        }
    }
    out
}

/// A change to the text, and where the selection goes (bytes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub text: String,
    pub sel: (usize, usize),
}

fn line_starts(body: &str) -> Vec<usize> {
    let mut v = vec![0];
    for (i, c) in body.bytes().enumerate() {
        if c == b'\n' {
            v.push(i + 1);
        }
    }
    v
}

fn line_of(starts: &[usize], byte: usize) -> usize {
    starts.iter().rposition(|&s| s <= byte).unwrap_or(0)
}

/// Rewrite the leading whitespace of some lines: `f` gets each line and returns its new
/// whitespace (None leaves it). The selection follows its lines.
fn rewrite_ws(body: &str, range: std::ops::RangeInclusive<usize>, sel: (usize, usize), f: &dyn Fn(usize, &str) -> Option<String>) -> Option<Edit> {
    let starts = line_starts(body);
    let mut out = String::with_capacity(body.len() + 16);
    // Each line's old and new indent length.
    let mut leads: Vec<(usize, usize)> = Vec::new();
    for (n, l) in body.split('\n').enumerate() {
        if n > 0 {
            out.push('\n');
        }
        let lead = l.len() - l.trim_start_matches([' ', '\t']).len();
        match (range.contains(&n) && !l.trim().is_empty()).then(|| f(n, &l[..lead])).flatten() {
            Some(ws) => {
                leads.push((lead, ws.len()));
                out.push_str(&ws);
                out.push_str(&l[lead..]);
            }
            None => {
                leads.push((lead, lead));
                out.push_str(l);
            }
        }
    }
    if out == body {
        return None;
    }
    let new_starts = line_starts(&out);
    let fix = |p: usize| -> usize {
        let ln = line_of(&starts, p);
        let off = p - starts[ln];
        let (old, new) = leads[ln];
        let off = if off >= old { off + new - old } else { off.min(new) };
        (new_starts[ln] + off).min(out.len())
    };
    let sel = (fix(sel.0), fix(sel.1));
    Some(Edit { text: out, sel })
}

/// The bullets whose lines the selection touches, outermost only (their nested ones move with
/// them).
fn chosen(all: &[Bullet], first: usize, last: usize) -> Vec<&Bullet> {
    let mut picked: Vec<&Bullet> = Vec::new();
    for b in all.iter().filter(|b| b.line >= first && b.line <= last) {
        if !picked.iter().any(|p| p.line < b.line && p.end >= b.line) {
            picked.push(b);
        }
    }
    picked
}

/// Tab: the bullets under the selection go one level in, under the bullet before them.
pub fn indent(body: &str, sel: (usize, usize)) -> Option<Edit> {
    let all = bullets(body);
    let starts = line_starts(body);
    let (a, b) = (sel.0.min(sel.1), sel.0.max(sel.1));
    let first = line_of(&starts, a);
    let last = line_of(&starts, b);
    let picked = chosen(&all, first, last);
    let top = *picked.first()?;
    if top.line != first {
        return None;
    }
    // The bullet it goes under: the one before it at its level.
    let before = all.iter().rev().find(|p| p.line < top.line && p.depth <= top.depth)?;
    if before.depth != top.depth || before.end + 1 < top.line && !(before.end + 1..top.line).all(|k| body.split('\n').nth(k).is_some_and(|l| l.trim().is_empty())) {
        return None;
    }
    // Indented like the bullets already under it, else to where its words start.
    let ls = lines(body);
    let child = all.iter().find(|c| c.line > before.line && c.line <= before.end && c.depth == before.depth + 1);
    let new_ws = match child {
        Some(c) => c.ws.clone(),
        None if before.ws.contains('\t') || all.iter().any(|x| x.ws.starts_with('\t')) => format!("{}\t", before.ws),
        None => format!("{}{}", before.ws, " ".repeat(before.marker.len() + 1)),
    };
    let _ = ls;
    if !new_ws.starts_with(&top.ws) {
        return None;
    }
    let add = new_ws[top.ws.len()..].to_string();
    let spans: Vec<(usize, usize, usize)> = picked.iter().map(|p| (p.line, p.end, p.ws.len())).collect();
    let end = picked.iter().map(|p| p.end).max()?;
    rewrite_ws(body, first..=end, sel, &|n, ws| {
        spans.iter().find(|(l, e, _)| n >= *l && n <= *e).map(|(_, _, w)| {
            let at = (*w).min(ws.len());
            format!("{}{}{}", &ws[..at], add, &ws[at..])
        })
    })
}

/// Shift+Tab: the bullets under the selection come one level out, beside their parent.
pub fn outdent(body: &str, sel: (usize, usize)) -> Option<Edit> {
    let all = bullets(body);
    let starts = line_starts(body);
    let (a, b) = (sel.0.min(sel.1), sel.0.max(sel.1));
    let first = line_of(&starts, a);
    let last = line_of(&starts, b);
    let picked = chosen(&all, first, last);
    let top = *picked.first()?;
    if top.line != first || top.depth == 0 {
        return None;
    }
    let parent = all.iter().rev().find(|p| p.line < top.line && p.depth + 1 == top.depth)?;
    if !top.ws.starts_with(&parent.ws) {
        return None;
    }
    let cut = top.ws.len() - parent.ws.len();
    let keep = parent.ws.len();
    let spans: Vec<(usize, usize)> = picked.iter().filter(|p| p.depth > 0).map(|p| (p.line, p.end)).collect();
    let end = picked.iter().map(|p| p.end).max()?;
    rewrite_ws(body, first..=end, sel, &|n, ws| {
        spans.iter().any(|(l, e)| n >= *l && n <= *e).then(|| {
            let from = keep.min(ws.len());
            let to = (keep + cut).min(ws.len());
            format!("{}{}", &ws[..from], &ws[to..])
        })
    })
}

/// Alt+Up and Alt+Down: the bullet at the caret (with what's under it) trades places with the
/// one before or after it at its level.
pub fn move_bullet(body: &str, sel: (usize, usize), up: bool) -> Option<Edit> {
    let all = bullets(body);
    let starts = line_starts(body);
    let n = line_of(&starts, sel.0.min(sel.1));
    let me = all.iter().filter(|b| b.line <= n && b.end >= n).max_by_key(|b| b.line)?.clone();
    let blank_between = |a: usize, b: usize| (a..b).all(|k| body.split('\n').nth(k).is_some_and(|l| l.trim().is_empty()));
    let (block, gap) = if up {
        let prev = all.iter().rev().find(|p| p.line < me.line && p.depth <= me.depth)?;
        if prev.depth != me.depth || !blank_between(prev.end + 1, me.line) {
            return None;
        }
        ((me.line, me.end), prev.line)
    } else {
        let next = all.iter().find(|p| p.line > me.end && p.depth <= me.depth)?;
        if next.depth != me.depth || !blank_between(me.end + 1, next.line) {
            return None;
        }
        ((next.line, next.end), me.line)
    };
    let text = crate::blocks::move_block(body, block.0, block.1, gap)?;
    // The caret stays on the bullet it was on.
    let new_starts = line_starts(&text);
    let len_me = me.end - me.line + 1;
    let new_first = if up { gap } else { me.line + (block.1 - block.0 + 1) + (block.0 - me.end - 1) };
    let _ = len_me;
    let off = |p: usize| p - starts[me.line];
    let base = new_starts[new_first.min(new_starts.len() - 1)];
    Some(Edit { sel: ((base + off(sel.0)).min(text.len()), (base + off(sel.1)).min(text.len())), text })
}

/// Enter on a bullet: a new bullet after it (the first one under it when it has some showing);
/// on an empty bullet, one level out, or out of the list into a paragraph at the top level.
pub fn enter(body: &str, caret: usize, folded: bool) -> Option<Edit> {
    let all = bullets(body);
    let starts = line_starts(body);
    let n = line_of(&starts, caret);
    let b = at_line(&all, n)?;
    let ls = lines(body);
    let line = ls[n].trim_end_matches('\r');
    let at = caret - starts[n];
    if at < b.text_at.min(line.len()) || at > line.len() {
        return None;
    }
    let empty = line[b.text_at.min(line.len())..].trim().is_empty();
    if empty {
        if b.depth > 0 {
            return outdent(body, (caret, caret));
        }
        // Out of the list: the bullet's line becomes the blank line before the paragraph.
        let s = starts[n];
        let mut text = String::with_capacity(body.len());
        text.push_str(&body[..s]);
        text.push('\n');
        let after = &body[s + line.len()..];
        text.push_str(after);
        let c = s + 1;
        return Some(Edit { sel: (c, c), text });
    }
    let mark = match b.mark {
        None => String::new(),
        Some('o') => "[o] ".into(),
        Some('n') => "[n] ".into(),
        Some(_) => "[ ] ".into(),
    };
    let marker = match b.marker.as_str() {
        m @ ("-" | "*" | "+") => m.to_string(),
        m => {
            let digits: String = m.chars().filter(char::is_ascii_digit).collect();
            let close = m.chars().last().unwrap_or('.');
            format!("{}{close}", digits.parse::<u32>().unwrap_or(1) + 1)
        }
    };
    let first_child = all.iter().find(|c| c.line > b.line && c.line <= b.end && c.depth == b.depth + 1);
    let rest = &line[at..];
    let at_end = rest.trim().is_empty();
    let (ws, marker, insert_after_line) = match first_child {
        // The first bullet under it, written like the others there.
        Some(c) if !folded && at_end => {
            let m = if c.marker.ends_with(['.', ')']) { format!("1{}", &c.marker[c.marker.len() - 1..]) } else { c.marker.clone() };
            (c.ws.clone(), m, n)
        }
        _ if folded && at_end => (b.ws.clone(), marker, b.end),
        _ => (b.ws.clone(), marker, n),
    };
    let new_line = format!("{ws}{marker} {mark}{}", rest.trim_start());
    let mut text = String::with_capacity(body.len() + new_line.len() + 1);
    if insert_after_line == n {
        text.push_str(&body[..starts[n] + at]);
        let keep = text.trim_end_matches([' ']).len().max(starts[n] + b.text_at.min(line.len()));
        text.truncate(keep);
        let cut = text.len();
        text.push('\n');
        text.push_str(&new_line);
        let c = cut + 1 + new_line.len() - rest.trim_start().len();
        text.push_str(&body[starts[n] + line.len()..]);
        Some(Edit { text, sel: (c, c) })
    } else {
        let end_line = ls[insert_after_line];
        let at_end = starts[insert_after_line] + end_line.len();
        text.push_str(&body[..at_end]);
        text.push('\n');
        text.push_str(&new_line);
        let c = text.len();
        text.push_str(&body[at_end..]);
        Some(Edit { text, sel: (c, c) })
    }
}

/// Enter on the words of the bullet a note is zoomed into (its title there): what follows the
/// caret becomes the first bullet under it, as the ones already there are written.
pub fn enter_child(body: &str, caret: usize) -> Option<Edit> {
    let all = bullets(body);
    let starts = line_starts(body);
    let n = line_of(&starts, caret);
    let b = at_line(&all, n)?;
    let line = lines(body)[n].trim_end_matches('\r');
    let at = caret - starts[n];
    if at < b.text_at.min(line.len()) || at > line.len() {
        return None;
    }
    let child = all.iter().find(|c| c.line > b.line && c.line <= b.end && c.depth == b.depth + 1);
    let (ws, marker) = match child {
        Some(c) => (c.ws.clone(), if c.marker.ends_with(['.', ')']) { format!("1{}", &c.marker[c.marker.len() - 1..]) } else { c.marker.clone() }),
        None if b.ws.contains('\t') || all.iter().any(|x| x.ws.starts_with('\t')) => (format!("{}\t", b.ws), "-".to_string()),
        None => (format!("{}{}", b.ws, " ".repeat(b.marker.len() + 1)), "-".to_string()),
    };
    let rest = line[at..].trim_start();
    let new_line = format!("{ws}{marker} {rest}");
    let mut text = String::with_capacity(body.len() + new_line.len() + 1);
    text.push_str(&body[..starts[n] + at]);
    let keep = text.trim_end_matches(' ').len().max(starts[n] + b.text_at.min(line.len()));
    text.truncate(keep);
    text.push('\n');
    let c = text.len() + ws.len() + marker.len() + 1;
    text.push_str(&new_line);
    text.push_str(&body[starts[n] + line.len()..]);
    Some(Edit { text, sel: (c, c) })
}

/// Start a journal block at the caret: a bullet on the caret's line when it's empty, else on
/// a line of its own under it, set apart from the text around it by blank lines. None on a
/// bullet already.
pub fn start_block(body: &str, caret: usize) -> Option<Edit> {
    let starts = line_starts(body);
    let n = line_of(&starts, caret.min(body.len()));
    let ls = lines(body);
    if at_line(&bullets(body), n).is_some() {
        return None;
    }
    let line = ls[n];
    if line.trim().is_empty() {
        let before = if n > 0 && !ls[n - 1].trim().is_empty() { "\n" } else { "" };
        let after = if ls.get(n + 1).is_some_and(|l| !l.trim().is_empty()) { "\n" } else { "" };
        let mut text = body.to_string();
        text.replace_range(starts[n]..starts[n] + line.len(), &format!("{before}- {after}"));
        let c = starts[n] + before.len() + 2;
        return Some(Edit { text, sel: (c, c) });
    }
    let end = starts[n] + line.trim_end_matches('\r').len();
    let next_text = ls.get(n + 1).is_some_and(|l| !l.trim().is_empty());
    let insert = if next_text { "\n\n- \n" } else { "\n\n- " };
    let mut text = body.to_string();
    text.insert_str(end, insert);
    let c = end + 4;
    Some(Edit { text, sel: (c, c) })
}

/// A new block ID: six letters and digits not used in the note yet.
pub fn new_id(body: &str, seed: u64) -> String {
    let mut x = seed ^ 0x9e37_79b9_7f4a_7c15;
    loop {
        let mut id = String::new();
        for _ in 0..6 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let c = b"abcdefghijklmnopqrstuvwxyz0123456789"[(x % 36) as usize];
            id.push(c as char);
        }
        if !id.chars().all(|c| c.is_ascii_digit()) && !body.contains(&format!("^{id}")) {
            return id;
        }
    }
}

/// The bullet on `line` with a block ID: its own when it has one (the text unchanged), else a
/// new one added at the end of the line.
pub fn ensure_id(body: &str, line: usize, seed: u64) -> Option<(String, String)> {
    let all = bullets(body);
    let b = at_line(&all, line)?;
    if let Some(id) = &b.id {
        return Some((body.to_string(), id.clone()));
    }
    let id = new_id(body, seed);
    let starts = line_starts(body);
    let l = lines(body)[line];
    let end = starts[line] + l.trim_end_matches('\r').trim_end().len();
    let mut text = body.to_string();
    text.insert_str(end, &format!(" ^{id}"));
    Some((text, id))
}

/// What kind of block a line is part of, for links to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A list item, journal bullet or todo: its own line.
    Item,
    Paragraph,
    Quote,
    Heading,
    Code,
    Table,
}

/// A block of a note: its kind and its first and last lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    pub kind: Kind,
    pub first: usize,
    pub last: usize,
}

/// A line that's only a block ID (`^abc123`), as written after a code block or a table.
pub fn id_line(line: &str) -> Option<&str> {
    let t = line.trim();
    block_id(t).filter(|(before, _)| before.is_empty()).map(|(_, id)| id)
}

/// The block `line` is part of. None on a blank line, a rule or a line that's only a block ID.
pub fn block_at(body: &str, line: usize) -> Option<Block> {
    let ls = lines(body);
    let l = *ls.get(line)?;
    // Fenced code first: everything between its fences, the fences included.
    let mut open: Option<(usize, &str)> = None;
    for (n, x) in ls.iter().enumerate() {
        let t = x.trim_start();
        match open {
            None if t.starts_with("```") || t.starts_with("~~~") => open = Some((n, &t[..3])),
            Some((a, f)) if t.starts_with(f) => {
                if (a..=n).contains(&line) {
                    return Some(Block { kind: Kind::Code, first: a, last: n });
                }
                open = None;
            }
            _ => {}
        }
        if n > line && open.is_none() {
            break;
        }
    }
    if let Some((a, _)) = open
        && line >= a
    {
        return Some(Block { kind: Kind::Code, first: a, last: ls.len() - 1 });
    }
    let t = l.trim();
    if t.is_empty() || id_line(l).is_some() || (t.len() >= 3 && t.chars().all(|c| matches!(c, '-' | '*' | '_' | ' ')) && item(l).is_none()) {
        return None;
    }
    if at_line(&bullets(body), line).is_some() {
        return Some(Block { kind: Kind::Item, first: line, last: line });
    }
    if crate::live::heading_level(l) > 0 {
        return Some(Block { kind: Kind::Heading, first: line, last: line });
    }
    let same: &dyn Fn(&str) -> bool = if t.starts_with('>') {
        &|x: &str| x.trim_start().starts_with('>')
    } else if t.starts_with('|') {
        &|x: &str| x.trim_start().starts_with('|')
    } else {
        &|x: &str| {
            let y = x.trim();
            !y.is_empty() && !y.starts_with(['>', '|']) && !y.starts_with("```") && !y.starts_with("~~~") && crate::live::heading_level(x) == 0 && item(x).is_none() && id_line(x).is_none()
        }
    };
    let kind = if t.starts_with('>') {
        Kind::Quote
    } else if t.starts_with('|') {
        Kind::Table
    } else {
        Kind::Paragraph
    };
    let mut first = line;
    while first > 0 && same(ls[first - 1]) {
        first -= 1;
    }
    let mut last = line;
    while last + 1 < ls.len() && same(ls[last + 1]) {
        last += 1;
    }
    Some(Block { kind, first, last })
}

/// Where a code block's or table's own-line ID is: the line after the block, past one blank
/// line.
fn id_after(ls: &[&str], last: usize) -> Option<usize> {
    let n = if ls.get(last + 1).is_some_and(|l| l.trim().is_empty()) { last + 2 } else { last + 1 };
    ls.get(n).and_then(|l| id_line(l)).map(|_| n)
}

/// Every block ID in a note's text.
pub fn ids(body: &str) -> Vec<String> {
    lines(body).iter().filter_map(|l| block_id(l.trim_end_matches('\r')).map(|(_, id)| id.to_string())).collect()
}

/// Pasted text without the block IDs `taken` already has (a copy of a linked block mustn't
/// answer to its links too); a block moved with cut and paste keeps its ID.
pub fn drop_taken_ids(text: &str, taken: &dyn Fn(&str) -> bool) -> String {
    let mut out = String::with_capacity(text.len());
    for l in text.split_inclusive('\n') {
        let body = l.trim_end_matches(['\n', '\r']);
        let end = &l[body.len()..];
        match block_id(body) {
            Some((before, id)) if taken(id) => {
                if before.trim().is_empty() {
                    // An ID on a line of its own goes with its line.
                    continue;
                }
                out.push_str(before);
                out.push_str(end);
            }
            _ => out.push_str(l),
        }
    }
    out
}

/// The block on `line` with a block ID, the way Obsidian writes them: its own when it has one
/// (the text unchanged), else a new one at the end of its last line, or on a line of its own
/// after a code block or a table. None for a heading (linked by its words) or no block.
pub fn ensure_block_id(body: &str, line: usize, seed: u64) -> Option<(String, String)> {
    let b = block_at(body, line)?;
    let ls = lines(body);
    let starts = line_starts(body);
    match b.kind {
        Kind::Heading => None,
        Kind::Item => ensure_id(body, line, seed),
        Kind::Paragraph | Kind::Quote => {
            let last = ls[b.last].trim_end_matches('\r');
            if let Some((_, id)) = block_id(last) {
                return Some((body.to_string(), id.to_string()));
            }
            let id = new_id(body, seed);
            let mut text = body.to_string();
            text.insert_str(starts[b.last] + last.trim_end().len(), &format!(" ^{id}"));
            Some((text, id))
        }
        Kind::Code | Kind::Table => {
            if let Some(n) = id_after(&ls, b.last) {
                return Some((body.to_string(), id_line(ls[n])?.to_string()));
            }
            let id = new_id(body, seed);
            let end = starts[b.last] + ls[b.last].len();
            let after = if ls.get(b.last + 1).is_some_and(|l| !l.trim().is_empty()) { "\n" } else { "" };
            let mut text = body.to_string();
            text.insert_str(end, &format!("\n\n^{id}{after}"));
            Some((text, id))
        }
    }
}

/// The line a link's `#section` leads to: a block ID (`^abc123`) or a heading. For an ID on a
/// line of its own, the first line of the block above it; for an ID at the end of a
/// paragraph or quote, its first line.
pub fn find(body: &str, section: &str) -> Option<usize> {
    let section = section.trim();
    if let Some(id) = section.strip_prefix('^') {
        let ls = lines(body);
        let n = ls.iter().position(|l| block_id(l.trim_end_matches('\r')).is_some_and(|(_, i)| i == id))?;
        if id_line(ls[n]).is_some() {
            let mut k = n;
            while k > 0 && ls[k - 1].trim().is_empty() {
                k -= 1;
            }
            return Some(k.checked_sub(1).and_then(|k| block_at(body, k)).map(|b| b.first).unwrap_or(n));
        }
        return Some(block_at(body, n).map(|b| b.first).unwrap_or(n));
    }
    let want = section.to_lowercase();
    let mut fence = false;
    for (n, l) in lines(body).iter().enumerate() {
        let t = l.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = !fence;
            continue;
        }
        if fence {
            continue;
        }
        let level = crate::live::heading_level(l);
        if level > 0 && t[level as usize..].trim().trim_end_matches('#').trim().to_lowercase() == want {
            return Some(n);
        }
    }
    None
}

/// The bullet on `line` with its box set to `mark` (None: a plain bullet). None when it's not a
/// bullet or nothing changes.
pub fn set_mark(body: &str, line: usize, mark: Option<char>) -> Option<String> {
    let all = bullets(body);
    let b = at_line(&all, line)?;
    if b.mark == mark {
        return None;
    }
    let l = lines(body)[line];
    let head = &l[..b.ws.len() + b.marker.len() + 1];
    let tail = &l[b.text_at.min(l.len())..];
    let new = match mark {
        Some(c) => format!("{head}[{c}] {}", tail.trim_start()),
        None => format!("{head}{}", tail.trim_start()),
    };
    crate::tasks::replace_line(body, line, &new)
}

/// Migrate the open task on `line`: here it's marked `[>]`, and the line to add to another day
/// (an open task with the same words, tags and details) comes back with it.
pub fn migrate(body: &str, line: usize) -> Option<(String, String)> {
    let all = bullets(body);
    let b = at_line(&all, line)?;
    if !matches!(b.mark, Some(' ' | '/')) {
        return None;
    }
    let w = words(lines(body)[line], b).to_string();
    let here = set_mark(body, line, Some('>'))?;
    Some((here, format!("- [ ] {w}")))
}

/// The folds kept for the bullets of `old` carried over to `new` when a folded bullet's own
/// words were changed (its key changes with them).
pub fn follow_folds(old: &str, new: &str, folded: &[String]) -> Vec<(String, String)> {
    if old == new || folded.is_empty() {
        return Vec::new();
    }
    let (ob, nb) = (bullets(old), bullets(new));
    let (ok, nk) = (keys(old, &ob), keys(new, &nb));
    // The line where the texts first differ, and how many lines came or went.
    let p = old.bytes().zip(new.bytes()).position(|(a, b)| a != b).unwrap_or(old.len().min(new.len()));
    let changed = old[..p].matches('\n').count();
    let delta = new.matches('\n').count() as isize - old.matches('\n').count() as isize;
    let mut out = Vec::new();
    for (b, k) in ob.iter().zip(&ok) {
        if !folded.contains(k) || nk.contains(k) {
            continue;
        }
        let line = if b.line > changed { (b.line as isize + delta).max(0) as usize } else { b.line };
        if let Some(i) = nb.iter().position(|x| x.line == line) {
            out.push((k.clone(), nk[i].clone()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivet_md::Sign;

    const OBSIDIAN: &str = "# Thursday\n\nSome prose first.\n\n- [ ] Call the bank\n\t- [x] Find the account number\n\t- [>] Ask about fees\n- [o] Standup at 10 ^standup\n- [-] Gym\n- Note to self\n\nMore prose.\n";
    const LOGSEQ: &str = "- Project kickoff\n  collapsed:: true\n\t- Agenda\n\t\t- Budget\n\t- TODO Book the room\n- Lunch\n";
    const SPACES: &str = "- a\n  - a1\n    - a1x\n  - a2\n- b\n";

    #[test]
    fn reads_obsidian_and_logseq_lists() {
        let all = bullets(OBSIDIAN);
        assert_eq!(all.iter().map(|b| (b.line, b.depth, b.end)).collect::<Vec<_>>(), [(4, 0, 6), (5, 1, 5), (6, 1, 6), (7, 0, 7), (8, 0, 8), (9, 0, 9)]);
        assert_eq!(all[2].mark.and_then(Sign::from_mark), Some(Sign::Migrated));
        assert_eq!(all[3].id.as_deref(), Some("standup"));
        assert!(all[0].children && !all[1].children);
        let l = bullets(LOGSEQ);
        assert_eq!(l.iter().map(|b| (b.line, b.depth, b.end)).collect::<Vec<_>>(), [(0, 0, 4), (2, 1, 3), (3, 2, 3), (4, 1, 4), (5, 0, 5)]);
        assert!(l[0].collapsed && !l[1].collapsed);
        assert_eq!(words(LOGSEQ.lines().nth(4).unwrap(), &l[3]), "TODO Book the room");
        // Code and rules aren't bullets.
        assert!(bullets("```\n- no\n```\n- - -\n").is_empty());
    }

    #[test]
    fn keys_hold_while_the_note_changes() {
        let all = bullets(SPACES);
        let k = keys(SPACES, &all);
        let edited = format!("Intro paragraph.\n\n{SPACES}- a\n");
        let all2 = bullets(&edited);
        let k2 = keys(&edited, &all2);
        assert_eq!(k2[..5], k[..]);
        assert_ne!(k2[5], k[0]);
        assert_eq!(keys(OBSIDIAN, &bullets(OBSIDIAN))[3], "^standup");
        // A folded bullet whose own words change keeps its fold.
        let changed = SPACES.replace("- a1\n", "- a1 renamed\n");
        let moved = follow_folds(SPACES, &changed, std::slice::from_ref(&k[1]));
        assert_eq!(moved, vec![(k[1].clone(), keys(&changed, &bullets(&changed))[1].clone())]);
    }

    #[test]
    fn folds_hide_what_is_under() {
        let all = bullets(SPACES);
        let k = keys(SPACES, &all);
        let h = hidden_lines(&all, &k, &|key, _| key == k[1]);
        assert_eq!(h, [false, false, true, false, false]);
        // Logseq's collapsed:: true folds until told otherwise.
        let l = bullets(LOGSEQ);
        let lk = keys(LOGSEQ, &l);
        assert_eq!(hidden_lines(&l, &lk, &|_, c| c), [false, true, true, true, true, false]);
    }

    #[test]
    fn tab_and_shift_tab_move_whole_bullets() {
        // Under the bullet before, like its other children.
        let e = indent(SPACES, (28, 28)).unwrap();
        assert_eq!(e.text, "- a\n  - a1\n    - a1x\n  - a2\n  - b\n");
        assert_eq!(e.sel, (30, 30));
        // Takes what's under it along.
        let e = indent(SPACES, (25, 25)).unwrap();
        assert_eq!(e.text, "- a\n  - a1\n    - a1x\n    - a2\n- b\n");
        // The first bullet has nothing to go under.
        assert_eq!(indent(SPACES, (0, 0)), None);
        assert_eq!(indent("- a\n  - a1\n", (8, 8)), None);
        let e = outdent(SPACES, (6, 6)).unwrap();
        assert_eq!(e.text, "- a\n- a1\n  - a1x\n  - a2\n- b\n");
        assert_eq!(e.sel, (4, 4));
        assert_eq!(outdent(SPACES, (0, 0)), None);
        // Tabs stay tabs.
        let e = indent("- x\n\t- y\n- z\n", (11, 11)).unwrap();
        assert_eq!(e.text, "- x\n\t- y\n\t- z\n");
        assert_eq!(outdent(&e.text, (12, 12)).unwrap().text, "- x\n\t- y\n- z\n");
        // Numbered: under its words.
        assert_eq!(indent("1. one\n2. two\n", (8, 8)).unwrap().text, "1. one\n   2. two\n");
    }

    #[test]
    fn alt_arrows_trade_places_with_siblings() {
        let e = move_bullet(SPACES, (29, 29), true).unwrap();
        assert_eq!(e.text, "- b\n- a\n  - a1\n    - a1x\n  - a2\n");
        assert_eq!(e.sel, (1, 1));
        let e = move_bullet(SPACES, (2, 2), false).unwrap();
        assert_eq!(e.text, "- b\n- a\n  - a1\n    - a1x\n  - a2\n");
        assert_eq!(e.sel, (6, 6));
        assert_eq!(move_bullet(SPACES, (2, 2), true), None);
        let e = move_bullet(SPACES, (24, 24), true).unwrap();
        assert_eq!(e.text, "- a\n  - a2\n  - a1\n    - a1x\n- b\n");
        assert_eq!(e.sel, (7, 7));
    }

    #[test]
    fn enter_makes_siblings_and_leaves_the_list() {
        let e = enter("- [x] done\n", 10, false).unwrap();
        assert_eq!(e.text, "- [x] done\n- [ ] \n");
        assert_eq!(e.sel, (17, 17));
        let e = enter("- [o] Lunch", 11, false).unwrap();
        assert_eq!(e.text, "- [o] Lunch\n- [o] ");
        // Split in the middle.
        let e = enter("- one two", 5, false).unwrap();
        assert_eq!(e.text, "- one\n- two");
        assert_eq!(e.sel, (8, 8));
        // With children showing: the first child; folded: after them.
        assert_eq!(enter(SPACES, 3, false).unwrap().text, "- a\n  - \n  - a1\n    - a1x\n  - a2\n- b\n");
        assert_eq!(enter(SPACES, 3, true).unwrap().text, "- a\n  - a1\n    - a1x\n  - a2\n- \n- b\n");
        // Empty: out a level, then out of the list.
        assert_eq!(enter("- a\n  - ", 8, false).unwrap().text, "- a\n- ");
        let e = enter("- a\n- ", 6, false).unwrap();
        assert_eq!(e.text, "- a\n\n");
        assert_eq!(e.sel, (5, 5));
        let e = enter("- a\n- [ ] \nNext", 10, false).unwrap();
        assert_eq!(e.text, "- a\n\n\nNext");
        assert_eq!(e.sel, (5, 5));
        // Numbers count on.
        assert_eq!(enter("1. one", 6, false).unwrap().text, "1. one\n2. ");
        // Not in the mark, nor off a list.
        assert_eq!(enter("- one", 1, false), None);
        assert_eq!(enter("text", 4, false), None);
    }

    #[test]
    fn blocks_start_between_paragraphs() {
        let e = start_block("Prose.\nMore prose.", 3).unwrap();
        assert_eq!(e.text, "Prose.\n\n- \n\nMore prose.");
        assert_eq!(e.sel, (10, 10));
        let e = start_block("Prose.\n\nNext", 7).unwrap();
        assert_eq!(e.text, "Prose.\n\n- \n\nNext");
        assert_eq!(e.sel, (10, 10));
        let e = start_block("Prose.", 6).unwrap();
        assert_eq!(e.text, "Prose.\n\n- ");
        assert_eq!(start_block("- already", 3), None);
        // Out of a block's last bullet and into a paragraph, then a second block below it.
        let e = enter("- [ ] call\n- ", 13, false).unwrap();
        assert_eq!(e.text, "- [ ] call\n\n");
        let prose = format!("{}Wrote a page of prose.", e.text);
        let e = start_block(&prose, prose.len()).unwrap();
        assert_eq!(e.text, "- [ ] call\n\nWrote a page of prose.\n\n- ");
        let blocks = rivet_md::parse(&e.text);
        assert!(matches!(&blocks[..], [rivet_md::Block::List(_), rivet_md::Block::Para(_), rivet_md::Block::List(_)]), "{blocks:?}");
    }

    #[test]
    fn pasted_copies_drop_ids_already_taken() {
        let taken = |id: &str| id == "k3x9qa" || id == "t1";
        let pasted = "- Ship it ^k3x9qa\n\t- under it ^new1\nWords. ^t1\n\n^t1\nmore\n";
        assert_eq!(drop_taken_ids(pasted, &taken), "- Ship it\n\t- under it ^new1\nWords.\n\nmore\n");
        assert_eq!(drop_taken_ids("plain ^x", &taken), "plain ^x");
        assert_eq!(ids("- a ^k1\npara ^p2\n\n^c3\n"), ["k1", "p2", "c3"]);
    }

    #[test]
    fn ids_on_any_block() {
        let body = "# Plan\n\nFirst line\nsecond line.\n\n> a quote\n> more\n\n```\ncode\n```\n| a | b |\n| - | - |\n| 1 | 2 |\n\n- item\n";
        let kind = |n| block_at(body, n).map(|b| (b.kind, b.first, b.last));
        assert_eq!(kind(0), Some((Kind::Heading, 0, 0)));
        assert_eq!(kind(1), None);
        assert_eq!(kind(3), Some((Kind::Paragraph, 2, 3)));
        assert_eq!(kind(6), Some((Kind::Quote, 5, 6)));
        assert_eq!(kind(9), Some((Kind::Code, 8, 10)));
        assert_eq!(kind(12), Some((Kind::Table, 11, 13)));
        assert_eq!(kind(15), Some((Kind::Item, 15, 15)));
        // Headings are linked by their words, so they get no ID.
        assert_eq!(ensure_block_id(body, 0, 1), None);
        // A paragraph's and a quote's go at the end of their last line.
        let (t, id) = ensure_block_id(body, 2, 1).unwrap();
        assert!(t.contains(&format!("second line. ^{id}\n")));
        assert_eq!(find(&t, &format!("^{id}")), Some(2));
        assert_eq!(ensure_block_id(&t, 3, 9), Some((t.clone(), id.clone())));
        let (t, q) = ensure_block_id(&t, 5, 2).unwrap();
        assert!(t.contains(&format!("> more ^{q}\n")));
        // A code block's and a table's on a line of their own after them, set apart by a blank line.
        let (t, c) = ensure_block_id(&t, 9, 3).unwrap();
        assert!(t.contains(&format!("```\ncode\n```\n\n^{c}\n\n| a | b |")), "{t}");
        assert_eq!(find(&t, &format!("^{c}")), Some(8));
        assert_eq!(ensure_block_id(&t, 10, 4).map(|x| x.1), Some(c.clone()));
        let tl = t.split('\n').position(|l| l == "| 1 | 2 |").unwrap();
        let (t, tb) = ensure_block_id(&t, tl, 5).unwrap();
        assert!(t.contains(&format!("| 1 | 2 |\n\n^{tb}\n\n- item")), "{t}");
        assert_eq!(find(&t, &format!("^{tb}")), Some(tl - 2));
        // The ID's own line isn't a block.
        let idl = t.split('\n').position(|l| l == format!("^{tb}")).unwrap();
        assert_eq!(block_at(&t, idl), None);
    }

    #[test]
    fn ids_and_links_to_bullets() {
        let (t, id) = ensure_id(SPACES, 1, 7).unwrap();
        assert_eq!(id.len(), 6);
        assert_eq!(t, SPACES.replace("- a1\n", &format!("- a1 ^{id}\n")));
        // Asked again: the same ID, and nothing changes.
        assert_eq!(ensure_id(&t, 1, 99).unwrap(), (t.clone(), id.clone()));
        assert_eq!(find(&t, &format!("^{id}")), Some(1));
        assert_eq!(find(OBSIDIAN, "thursday"), Some(0));
        assert_eq!(find(OBSIDIAN, "^nope"), None);
        assert_eq!(ancestors(&bullets(SPACES), 2), [0, 1]);
        // Renaming the note keeps the link to the bullet.
        assert_eq!(crate::links::rename_links("[[Old#^abc123]] [[Old#^abc123|that]]", &["Old".into()], "New").as_deref(), Some("[[New#^abc123]] [[New#^abc123|that]]"));
    }

    #[test]
    fn signifiers_and_migrating() {
        assert_eq!(set_mark("- Call\n", 0, Some('o')).as_deref(), Some("- [o] Call\n"));
        assert_eq!(set_mark("- [o] Call\n", 0, None).as_deref(), Some("- Call\n"));
        assert_eq!(set_mark("  - [ ] Call ^x1\n", 0, Some('-')).as_deref(), Some("  - [-] Call ^x1\n"));
        assert_eq!(set_mark("- [ ] Call\n", 0, Some(' ')), None);
        let (here, there) = migrate("- [ ] Pay rent #home due:2026-12-12\n", 0).unwrap();
        assert_eq!(here, "- [>] Pay rent #home due:2026-12-12\n");
        assert_eq!(there, "- [ ] Pay rent #home due:2026-12-12");
        assert_eq!(migrate("- [x] done\n", 0), None);
    }

    #[test]
    fn notes_open_and_save_byte_for_byte() {
        // Nothing here writes a note unless it's edited, and an edit changes only its lines.
        for text in [format!("---\ntags: [daily]\n---\n{OBSIDIAN}"), LOGSEQ.to_string(), format!("{SPACES}\r\n")] {
            let (fm, body) = crate::vault::split(&text);
            assert_eq!(crate::vault::join(fm.as_ref(), body), text);
            let all = bullets(body);
            let _ = hidden_lines(&all, &keys(body, &all), &|_, _| true);
            let (linked, _) = ensure_id(body, all[0].line, 3).unwrap();
            let changed: Vec<(&str, &str)> = body.split('\n').zip(linked.split('\n')).filter(|(a, b)| a != b).collect();
            assert_eq!(changed.len(), 1, "{changed:?}");
        }
    }

    #[test]
    fn rivet_md_reads_journal_blocks() {
        let blocks = rivet_md::parse(OBSIDIAN);
        let rivet_md::Block::List(items) = &blocks[2] else { panic!("{blocks:?}") };
        assert_eq!(items.iter().map(|i| (i.depth, i.task, i.sign)).collect::<Vec<_>>(), [(0, Some(false), None), (1, Some(true), None), (1, None, Some(Sign::Migrated)), (0, None, Some(Sign::Event)), (0, None, Some(Sign::Cancelled)), (0, None, None)]);
        assert_eq!((items[3].text.as_str(), items[3].id.as_deref()), ("Standup at 10", Some("standup")));
        let blocks = rivet_md::parse(LOGSEQ);
        let rivet_md::Block::List(items) = &blocks[0] else { panic!() };
        assert_eq!(items.iter().map(|i| (i.depth, i.text.as_str())).collect::<Vec<_>>(), [(0, "Project kickoff"), (1, "Agenda"), (2, "Budget"), (1, "TODO Book the room"), (0, "Lunch")]);
    }
}
