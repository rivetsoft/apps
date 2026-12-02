//! Markdown in a chat message: read into blocks and spans by [`parse`], and drawn by [`show`] as
//! selectable text that wraps to the message. It knows what people and Rivets write in a chat:
//! paragraphs, headings, lists with tasks, quotes, fenced code, rules and tables, with bold,
//! italics, strikes, code, links and bare web addresses. Anything else shows as the text it is,
//! HTML included. A fence still being written shows as code already, so a streamed answer
//! doesn't jump between text and code.

use std::ops::Range;
use std::sync::Arc;

use eframe::egui::{self, Color32, FontId, Pos2, Rect, Stroke, TextFormat, Vec2, text::LayoutJob};
use rivet_kit::mem::ByteCache;
use rivet_look::{builtin_icons, fonts, highlight, palette, theme};

/// A run of inline text with one look.
#[derive(Clone, Debug, PartialEq)]
pub enum Span {
    Text(String),
    Strong(String),
    Emphasis(String),
    Strike(String),
    Code(String),
    Link { text: String, url: String },
}

/// What a list item starts with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Marker {
    Bullet,
    Number(u32),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Paragraph(Vec<Span>),
    /// A heading of level 1 to 6.
    Heading(u8, Vec<Span>),
    /// A list item: how deeply it is nested (0 at the left), its bullet or number, and for a
    /// task whether it is done.
    Item {
        depth: usize,
        marker: Marker,
        task: Option<bool>,
        spans: Vec<Span>,
    },
    Quote(Vec<Span>),
    /// Fenced code; `lang` is the first word after the fence, empty when there is none.
    Code {
        lang: String,
        text: String,
    },
    /// A table, its columns lined up as monospaced text.
    Table(String),
    Rule,
}

/// The lines a block is still collecting, until a line that starts another block.
enum Open<'a> {
    None,
    Para(Vec<&'a str>),
    Quote(Vec<&'a str>),
    Item { depth: usize, marker: Marker, task: Option<bool>, lines: Vec<&'a str> },
}

impl Open<'_> {
    fn close(&mut self, out: &mut Vec<Block>) {
        match std::mem::replace(self, Open::None) {
            Open::None => {}
            Open::Para(lines) => out.push(Block::Paragraph(inline(&join(&lines)))),
            Open::Quote(lines) => out.push(Block::Quote(inline(&join(&lines)))),
            Open::Item { depth, marker, task, lines } => out.push(Block::Item { depth, marker, task, spans: inline(&join(&lines)) }),
        }
    }
}

/// Lines of one paragraph, each line break kept: in a chat a new line is meant as one.
fn join(lines: &[&str]) -> String {
    lines.iter().map(|l| l.trim().trim_end_matches('\\').trim_end()).collect::<Vec<_>>().join("\n")
}

/// A fence's character, its length and what follows it (the language and anything after).
fn fence(t: &str) -> Option<(char, usize, &str)> {
    let c = t.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let n = t.chars().take_while(|x| *x == c).count();
    let info = t[n..].trim();
    (n >= 3 && !(c == '`' && info.contains('`'))).then_some((c, n, info))
}

fn heading(t: &str) -> Option<(u8, &str)> {
    let n = t.chars().take_while(|c| *c == '#').count();
    let rest = &t[n..];
    ((1..=6).contains(&n) && (rest.is_empty() || rest.starts_with([' ', '\t']))).then(|| (n as u8, rest.trim().trim_end_matches('#').trim_end()))
}

fn is_rule(t: &str) -> bool {
    let mut marks = t.chars().filter(|c| !c.is_whitespace());
    let Some(first) = marks.next().filter(|c| matches!(c, '-' | '*' | '_')) else { return false };
    let mut n = 1;
    for c in marks {
        if c != first {
            return false;
        }
        n += 1;
    }
    n >= 3
}

/// A list item's marker and the text after it.
fn list_item(t: &str) -> Option<(Marker, &str)> {
    for m in ["- ", "* ", "+ "] {
        if let Some(rest) = t.strip_prefix(m) {
            return Some((Marker::Bullet, rest));
        }
    }
    let digits = t.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 || digits > 9 {
        return None;
    }
    let rest = t[digits..].strip_prefix(". ").or_else(|| t[digits..].strip_prefix(") "))?;
    Some((Marker::Number(t[..digits].parse().ok()?), rest))
}

/// A task's box at the start of an item: whether it is done, and the text after it.
fn task(t: &str) -> (Option<bool>, &str) {
    for (b, done) in [("[ ]", false), ("[x]", true), ("[X]", true)] {
        if let Some(rest) = t.strip_prefix(b)
            && (rest.is_empty() || rest.starts_with(' '))
        {
            return (Some(done), rest.trim_start());
        }
    }
    (None, t)
}

fn cells(line: &str) -> Vec<&str> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(str::trim).collect()
}

fn is_table_rule(line: &str) -> bool {
    line.contains('-') && line.contains('|') && cells(line).iter().all(|c| !c.is_empty() && c.chars().all(|ch| matches!(ch, '-' | ':')))
}

/// A table's rows lined up in columns, its marks taken off, with a line under the head.
fn table(rows: &[&str]) -> String {
    let rows: Vec<Vec<String>> = rows.iter().filter(|r| !is_table_rule(r)).map(|r| cells(r).iter().map(|c| plain(&inline(c))).collect()).collect();
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut widths = vec![0; cols];
    for row in &rows {
        for (w, c) in widths.iter_mut().zip(row) {
            *w = (*w).max(c.chars().count());
        }
    }
    let mut out = Vec::new();
    for (n, row) in rows.iter().enumerate() {
        let line: Vec<String> = widths.iter().enumerate().map(|(i, w)| format!("{:w$}", row.get(i).map(String::as_str).unwrap_or(""))).collect();
        out.push(line.join(" │ ").trim_end().to_string());
        if n == 0 {
            out.push(widths.iter().map(|w| "─".repeat(*w)).collect::<Vec<_>>().join("─┼─"));
        }
    }
    out.join("\n")
}

/// Columns of indentation, a tab counting four.
fn indent_of(line: &str) -> usize {
    line.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 4 } else { 1 }).sum()
}

/// The blocks of a message. While a message is still arriving (it doesn't end in a new line), a
/// last line that may be the start of a fence is left out, and so is one that may be the fence
/// closing the code, so neither shows for a moment as text.
pub fn parse(text: &str) -> Vec<Block> {
    let lines: Vec<&str> = text.lines().collect();
    let arriving = !text.ends_with('\n');
    let partial_fence = |t: &str| t.len() < 3 && (t.chars().all(|c| c == '`') || t.chars().all(|c| c == '~'));
    let mut out = Vec::new();
    let mut open = Open::None;
    // The indentation of each list level still open, outermost first.
    let mut levels: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let t = line.trim();
        let indent = indent_of(line);
        let last = i + 1 == lines.len();
        i += 1;
        if t.is_empty() {
            open.close(&mut out);
            continue;
        }
        if let Some((c, n, info)) = fence(t) {
            open.close(&mut out);
            if indent == 0 {
                levels.clear();
            }
            let mut code = Vec::new();
            while i < lines.len() {
                let l = lines[i];
                let lt = l.trim();
                i += 1;
                let only_fence = !lt.is_empty() && lt.chars().all(|x| x == c);
                if only_fence && (lt.chars().count() >= n || (i == lines.len() && arriving)) {
                    break;
                }
                // Code indented with its fence (in a list) loses that indentation.
                let strip = l.chars().take(indent).take_while(|ch| ch.is_whitespace()).map(char::len_utf8).sum::<usize>();
                code.push(&l[strip..]);
            }
            out.push(Block::Code { lang: info.split_whitespace().next().unwrap_or("").to_string(), text: code.join("\n") });
            continue;
        }
        if last && arriving && partial_fence(t) {
            continue;
        }
        if let Some((level, title)) = heading(t) {
            open.close(&mut out);
            levels.clear();
            out.push(Block::Heading(level, inline(title)));
            continue;
        }
        if is_rule(t) {
            open.close(&mut out);
            levels.clear();
            out.push(Block::Rule);
            continue;
        }
        if t.contains('|') && lines.get(i).is_some_and(|next| is_table_rule(next)) {
            open.close(&mut out);
            levels.clear();
            let start = i - 1;
            while i < lines.len() && lines[i].contains('|') {
                i += 1;
            }
            out.push(Block::Table(table(&lines[start..i])));
            continue;
        }
        if let Some(rest) = t.strip_prefix('>') {
            let rest = rest.strip_prefix(' ').unwrap_or(rest);
            match &mut open {
                Open::Quote(q) => q.push(rest),
                _ => {
                    open.close(&mut out);
                    levels.clear();
                    open = Open::Quote(vec![rest]);
                }
            }
            continue;
        }
        if let Some((marker, rest)) = list_item(t) {
            open.close(&mut out);
            while levels.last().is_some_and(|l| *l > indent) {
                levels.pop();
            }
            if levels.last() != Some(&indent) {
                levels.push(indent);
            }
            let (task, rest) = task(rest);
            open = Open::Item { depth: levels.len() - 1, marker, task, lines: vec![rest] };
            continue;
        }
        match &mut open {
            Open::Para(l) | Open::Quote(l) | Open::Item { lines: l, .. } => l.push(t),
            Open::None => {
                if indent == 0 {
                    levels.clear();
                }
                open = Open::Para(vec![t]);
            }
        }
    }
    open.close(&mut out);
    out
}

#[derive(Debug)]
enum Tok {
    Text(String),
    Code(String),
    Link {
        text: String,
        url: String,
    },
    /// A run of `*`, `_` or `~~`, and whether it may open or close emphasis.
    Delim {
        ch: char,
        n: usize,
        open: bool,
        close: bool,
    },
}

/// Where a bare web address ends: before white space, and without the punctuation or the
/// closing bracket a sentence puts after it.
fn url_end(cs: &[char], start: usize) -> usize {
    let mut end = start;
    while end < cs.len() && !cs[end].is_whitespace() && !matches!(cs[end], '<' | '>' | '"' | '`') {
        end += 1;
    }
    while end > start {
        let c = cs[end - 1];
        let opens = cs[start..end].iter().filter(|x| **x == '(').count();
        let closes = cs[start..end].iter().filter(|x| **x == ')').count();
        if matches!(c, '.' | ',' | ':' | ';' | '!' | '?' | '\'' | '*' | '_' | '~') || (c == ')' && closes > opens) {
            end -= 1;
        } else {
            break;
        }
    }
    end
}

fn starts_with(cs: &[char], at: usize, s: &str) -> bool {
    s.chars().enumerate().all(|(k, c)| cs.get(at + k) == Some(&c))
}

/// The index of the bracket closing the one at `at`, counting nested pairs.
fn closing(cs: &[char], at: usize, open: char, close: char) -> Option<usize> {
    let mut depth = 0;
    let mut k = at;
    while k < cs.len() {
        match cs[k] {
            '\\' => k += 1,
            c if c == open => depth += 1,
            c if c == close => {
                depth -= 1;
                if depth == 0 {
                    return Some(k);
                }
            }
            '\n' if open == '(' => return None,
            _ => {}
        }
        k += 1;
    }
    None
}

/// A link or picture starting at the `[` at `at`: its text, its address, and where it ends.
fn link_at(cs: &[char], at: usize) -> Option<(String, String, usize)> {
    let close = closing(cs, at, '[', ']')?;
    if cs.get(close + 1) != Some(&'(') {
        return None;
    }
    let end = closing(cs, close + 1, '(', ')')?;
    let inside: String = cs[close + 2..end].iter().collect();
    let url = inside.split_whitespace().next().unwrap_or("").trim_start_matches('<').trim_end_matches('>').to_string();
    let text = plain(&inline(&cs[at + 1..close].iter().collect::<String>()));
    Some((if text.is_empty() { url.clone() } else { text }, url, end + 1))
}

fn tokens(text: &str) -> Vec<Tok> {
    let cs: Vec<char> = text.chars().collect();
    let mut toks = Vec::new();
    let mut buf = String::new();
    let push = |toks: &mut Vec<Tok>, buf: &mut String, t: Tok| {
        if !buf.is_empty() {
            toks.push(Tok::Text(std::mem::take(buf)));
        }
        toks.push(t);
    };
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let prev = if i == 0 { ' ' } else { cs[i - 1] };
        match c {
            '\\' if cs.get(i + 1).is_some_and(|n| n.is_ascii_punctuation()) => {
                buf.push(cs[i + 1]);
                i += 2;
            }
            '`' => {
                let n = cs[i..].iter().take_while(|x| **x == '`').count();
                let mut k = i + n;
                let mut found = None;
                while k < cs.len() {
                    let m = cs[k..].iter().take_while(|x| **x == '`').count();
                    if m == n {
                        found = Some(k);
                        break;
                    }
                    k += m.max(1);
                }
                match found {
                    Some(k) => {
                        let body: String = cs[i + n..k].iter().map(|c| if *c == '\n' { ' ' } else { *c }).collect();
                        let body = if body.len() > 2 && body.starts_with(' ') && body.ends_with(' ') { body[1..body.len() - 1].to_string() } else { body };
                        push(&mut toks, &mut buf, Tok::Code(body));
                        i = k + n;
                    }
                    None => {
                        buf.extend(&cs[i..i + n]);
                        i += n;
                    }
                }
            }
            '!' | '[' => {
                let at = if c == '!' { i + 1 } else { i };
                match (cs.get(at) == Some(&'[')).then(|| link_at(&cs, at)).flatten() {
                    Some((text, url, end)) => {
                        push(&mut toks, &mut buf, Tok::Link { text, url });
                        i = end;
                    }
                    None => {
                        buf.push(c);
                        i += 1;
                    }
                }
            }
            '<' if ["http://", "https://", "mailto:"].iter().any(|s| starts_with(&cs, i + 1, s)) => match cs[i + 1..].iter().position(|x| *x == '>' || x.is_whitespace()).map(|p| i + 1 + p).filter(|e| cs[*e] == '>') {
                Some(e) => {
                    let url: String = cs[i + 1..e].iter().collect();
                    push(&mut toks, &mut buf, Tok::Link { text: url.clone(), url });
                    i = e + 1;
                }
                None => {
                    buf.push(c);
                    i += 1;
                }
            },
            'h' if !prev.is_alphanumeric() && (starts_with(&cs, i, "http://") || starts_with(&cs, i, "https://")) => {
                let end = url_end(&cs, i);
                let url: String = cs[i..end].iter().collect();
                if url.ends_with("//") {
                    buf.push_str(&url);
                } else {
                    push(&mut toks, &mut buf, Tok::Link { text: url.clone(), url });
                }
                i = end;
            }
            '*' | '_' | '~' => {
                let n = cs[i..].iter().take_while(|x| **x == c).count();
                let next = cs.get(i + n).copied().unwrap_or(' ');
                let ws = |c: char| c.is_whitespace();
                let punct = |c: char| !c.is_alphanumeric() && !c.is_whitespace();
                // Flanking as CommonMark has it: a run that may open is followed by text, one
                // that may close is preceded by it.
                let left = !ws(next) && (!punct(next) || ws(prev) || punct(prev));
                let right = !ws(prev) && (!punct(prev) || ws(next) || punct(next));
                let (open, close) = match c {
                    // Underscores inside a word (snake_case) are part of it.
                    '_' => (left && (!right || punct(prev)), right && (!left || punct(next))),
                    // A lone asterisk between two letters or digits is arithmetic: 2*3*4.
                    '*' if n == 1 && prev.is_alphanumeric() && next.is_alphanumeric() => (false, false),
                    '~' if n != 2 => (false, false),
                    _ => (left, right),
                };
                if open || close {
                    push(&mut toks, &mut buf, Tok::Delim { ch: c, n, open, close });
                } else {
                    buf.extend(&cs[i..i + n]);
                }
                i += n;
            }
            _ => {
                buf.push(c);
                i += 1;
            }
        }
    }
    if !buf.is_empty() {
        toks.push(Tok::Text(buf));
    }
    toks
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Text,
    Strong,
    Emphasis,
    Strike,
}

fn add(out: &mut Vec<Span>, look: Look, s: &str) {
    if s.is_empty() {
        return;
    }
    match (out.last_mut(), look) {
        (Some(Span::Text(t)), Look::Text) | (Some(Span::Strong(t)), Look::Strong) | (Some(Span::Emphasis(t)), Look::Emphasis) | (Some(Span::Strike(t)), Look::Strike) => t.push_str(s),
        _ => out.push(match look {
            Look::Text => Span::Text(s.to_string()),
            Look::Strong => Span::Strong(s.to_string()),
            Look::Emphasis => Span::Emphasis(s.to_string()),
            Look::Strike => Span::Strike(s.to_string()),
        }),
    }
}

/// The spans of `toks[range]`; marks nested in marks take the innermost look.
fn build(toks: &[Tok], partner: &[Option<usize>], range: Range<usize>, look: Look, out: &mut Vec<Span>) {
    let mut k = range.start;
    while k < range.end {
        match &toks[k] {
            Tok::Text(s) => add(out, look, s),
            Tok::Code(s) => out.push(Span::Code(s.clone())),
            Tok::Link { text, url } => out.push(Span::Link { text: text.clone(), url: url.clone() }),
            Tok::Delim { ch, n, .. } => match partner[k] {
                Some(end) => {
                    let inner = match (ch, n) {
                        ('~', _) => Look::Strike,
                        (_, 1) => Look::Emphasis,
                        _ => Look::Strong,
                    };
                    build(toks, partner, k + 1..end, inner, out);
                    k = end;
                }
                None => add(out, look, &ch.to_string().repeat(*n)),
            },
        }
        k += 1;
    }
}

/// The spans of one paragraph's text.
fn inline(text: &str) -> Vec<Span> {
    let toks = tokens(text);
    let mut partner = vec![None; toks.len()];
    let mut stack: Vec<usize> = Vec::new();
    for (k, tok) in toks.iter().enumerate() {
        let Tok::Delim { ch, n, open, close } = *tok else { continue };
        if close && let Some(pos) = stack.iter().rposition(|&o| matches!(toks[o], Tok::Delim { ch: c, n: m, .. } if c == ch && m.min(3) == n.min(3))) {
            partner[stack[pos]] = Some(k);
            stack.truncate(pos);
            continue;
        }
        if open {
            stack.push(k);
        }
    }
    let mut out = Vec::new();
    build(&toks, &partner, 0..toks.len(), Look::Text, &mut out);
    out
}

/// A message as plain text, for Copy: the marks taken off, links as their text and address.
pub fn plain_text(text: &str) -> String {
    let mut out = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            out.push(line.to_string());
            continue;
        }
        let mut l = line.trim_start_matches('#').trim_start_matches('>').to_string();
        if l.len() != line.len() {
            l = l.trim_start().to_string();
        }
        for mark in ["**", "__", "~~", "`"] {
            l = l.replace(mark, "");
        }
        while let Some(a) = l.find('[')
            && let Some(b) = l[a..].find("](").map(|b| a + b)
            && let Some(c) = l[b..].find(')').map(|c| b + c)
        {
            let shown = l[a + 1..b].to_string();
            let url = l[b + 2..c].to_string();
            l.replace_range(a..=c, &if shown == url { url.clone() } else { format!("{shown} ({url})") });
        }
        out.push(l);
    }
    out.join("\n")
}

/// The words of spans, without their looks.
fn plain(spans: &[Span]) -> String {
    spans
        .iter()
        .map(|s| match s {
            Span::Text(t) | Span::Strong(t) | Span::Emphasis(t) | Span::Strike(t) | Span::Code(t) => t.as_str(),
            Span::Link { text, .. } => text.as_str(),
        })
        .collect()
}

fn hash_of(x: impl std::hash::Hash) -> u64 {
    use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
    BuildHasherDefault::<DefaultHasher>::default().hash_one(x)
}

thread_local! {
    /// Messages already read, by a hash of their text, so a frame doesn't read them again.
    static PARSED: std::cell::RefCell<ByteCache<u64, Arc<Vec<Block>>>> = std::cell::RefCell::new(ByteCache::new(4 << 20));
    /// Code already coloured, by a hash of the code, its language, colours and font.
    static CODE: std::cell::RefCell<ByteCache<u64, Arc<LayoutJob>>> = std::cell::RefCell::new(ByteCache::new(4 << 20));
}

fn parsed(key: u64, text: &str) -> Arc<Vec<Block>> {
    PARSED.with_borrow_mut(|cache| {
        if let Some(b) = cache.get(&key) {
            return b.clone();
        }
        let blocks = Arc::new(parse(text));
        cache.insert(key, blocks.clone(), text.len() * 3 + 64);
        blocks
    })
}

/// Only addresses a browser or mail program should open; anything else stays text.
fn openable(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    ["http://", "https://", "mailto:"].iter().any(|s| lower.starts_with(s))
}

struct Ink {
    text: Color32,
    strong: Color32,
    weak: Color32,
    link: Color32,
    code_bg: Color32,
}

/// Monospaced text runs a little larger than the interface font at the same size; this evens
/// them out.
const MONO: f32 = 0.92;

/// Spans as one layout, wrapped at `width`, and where each link is in it (in characters).
fn layout(spans: &[Span], font: &FontId, color: Color32, ink: &Ink, width: f32) -> (LayoutJob, Vec<(Range<usize>, String)>) {
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    let mut links = Vec::new();
    let mut at = 0;
    let base = TextFormat { font_id: font.clone(), color, ..Default::default() };
    for s in spans {
        let (text, fmt) = match s {
            Span::Text(t) => (t, base.clone()),
            Span::Strong(t) => (t, TextFormat { color: if color == ink.text { ink.strong } else { color }, ..base.clone() }),
            Span::Emphasis(t) => (t, TextFormat { italics: true, ..base.clone() }),
            Span::Strike(t) => (t, TextFormat { strikethrough: Stroke::new(1.0, color), ..base.clone() }),
            Span::Code(t) => (t, TextFormat { font_id: FontId::monospace(font.size * MONO), background: ink.code_bg, ..base.clone() }),
            Span::Link { text, url } if openable(url) => {
                let n = text.chars().count();
                links.push((at..at + n, url.clone()));
                (text, TextFormat { color: ink.link, underline: Stroke::new(1.0, ink.link.gamma_multiply(0.5)), ..base.clone() })
            }
            Span::Link { text, .. } => (text, base.clone()),
        };
        at += text.chars().count();
        if matches!(s, Span::Text(_)) {
            // @names in the accent, underlined too where the text is already the accent's color.
            let underline = if ink.link == color { Stroke::new(1.0, color) } else { Stroke::NONE };
            let at_name = TextFormat { color: ink.link, underline, ..fmt.clone() };
            let mut from = 0;
            for r in mentions(text) {
                job.append(&text[from..r.start], 0.0, fmt.clone());
                job.append(&text[r.clone()], 0.0, at_name.clone());
                from = r.end;
            }
            job.append(&text[from..], 0.0, fmt);
            continue;
        }
        job.append(text, 0.0, fmt);
    }
    if job.text.is_empty() {
        job.append(" ", 0.0, base);
    }
    (job, links)
}

/// Where the @names are in some text, by byte: an @ at the start or after a space or
/// punctuation, then letters, digits, - or _. Not the @ inside an email address.
fn mentions(text: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut prev: Option<char> = None;
    for (i, c) in text.char_indices() {
        if c == '@' && prev.is_none_or(|p| !p.is_alphanumeric() && p != '_' && p != '.') {
            let end = text[i + 1..].char_indices().find(|(_, c)| !(c.is_alphanumeric() || *c == '-' || *c == '_')).map(|(k, _)| i + 1 + k).unwrap_or(text.len());
            if end > i + 1 {
                found.push(i..end);
            }
        }
        prev = Some(c);
    }
    found
}

/// Spans drawn as one selectable label filling the width left; links open on a click.
fn rich(ui: &mut egui::Ui, spans: &[Span], font: &FontId, color: Color32, ink: &Ink) {
    let (job, links) = layout(spans, font, color, ink, ui.available_width());
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let resp = ui.add(egui::Label::new(galley.clone()).selectable(true));
    if links.is_empty() {
        return;
    }
    let Some(pos) = resp.hover_pos() else { return };
    let rel = pos - resp.rect.min;
    let cursor = galley.cursor_from_pos(rel);
    // The cursor falls between characters: the one under the pointer is on the pointer's side.
    let index = if rel.x < galley.pos_from_cursor(cursor).min.x { cursor.index.0.saturating_sub(1) } else { cursor.index.0 };
    let Some((_, url)) = links.iter().find(|(r, _)| r.contains(&index)) else { return };
    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
    }
    resp.on_hover_text_at_pointer(url.as_str());
}

/// Code or a table in a box of its own that scrolls sideways; code has its language and a
/// Copy button above it.
fn boxed(ui: &mut egui::Ui, id: egui::Id, job: LayoutJob, size: f32, ink: &Ink, code: Option<(&str, &str)>) {
    let v = ui.visuals();
    let bg = palette::mix(v.panel_fill, v.extreme_bg_color, 0.55);
    egui::Frame::new().fill(bg).corner_radius(theme::r_sm()).inner_margin(egui::Margin::symmetric(10, 8)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        if let Some((lang, body)) = code {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lang).font(fonts::ui_font(size * 0.8)).color(ink.weak));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let copied = id.with("copied");
                    let now = ui.input(|i| i.time);
                    let recent = ui.ctx().data(|d| d.get_temp::<f64>(copied)).is_some_and(|t| now - t < 1.5);
                    let label = if recent { "Copied" } else { "Copy" };
                    if ui.add(egui::Button::new(egui::RichText::new(label).font(fonts::ui_font(size * 0.8))).small()).on_hover_text("Copy the code").clicked() {
                        ui.ctx().copy_text(body.to_string());
                        ui.ctx().data_mut(|d| d.insert_temp(copied, now));
                    }
                    if recent {
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
                    }
                });
            });
        }
        egui::ScrollArea::horizontal().id_salt(id).auto_shrink([false, true]).show(ui, |ui| {
            let galley = ui.fonts_mut(|f| f.layout_job(job));
            ui.add(egui::Label::new(galley).selectable(true));
        });
    });
}

/// The coloured layout of a code block, kept until the code, its colours or its font change.
fn code_job(text: &str, lang: &str, colors: &highlight::Colors, font: FontId) -> LayoutJob {
    let key = hash_of((text, lang, colors, font.size.to_bits(), &font.family));
    CODE.with_borrow_mut(|cache| {
        if let Some(job) = cache.get(&key) {
            return (**job).clone();
        }
        let mut job = highlight::layout(text, lang, colors, font);
        job.wrap.max_width = f32::INFINITY;
        cache.insert(key, Arc::new(job.clone()), text.len() * 2 + job.sections.len() * 64);
        job
    })
}

/// The bullet, number or task box before a list item, on its first line.
fn marker(ui: &mut egui::Ui, depth: usize, marker: Marker, task: Option<bool>, font: &FontId, ink: &Ink) {
    let row = ui.fonts_mut(|f| f.row_height(font));
    let (rect, _) = ui.allocate_exact_size(Vec2::new(font.size * 1.6, row), egui::Sense::hover());
    let p = ui.painter();
    let mid = Pos2::new(rect.right() - font.size * 0.55, rect.center().y);
    if let Some(done) = task {
        let r = Rect::from_center_size(mid, Vec2::splat(font.size * 0.8));
        if done {
            let accent = ui.visuals().selection.bg_fill;
            p.rect_filled(r, theme::r_xs(), accent);
            let s = r.width();
            p.line(vec![r.min + Vec2::new(s * 0.22, s * 0.52), r.min + Vec2::new(s * 0.42, s * 0.72), r.min + Vec2::new(s * 0.78, s * 0.3)], Stroke::new(1.6, theme::StatusColors::on(accent)));
        } else {
            p.rect_stroke(r, theme::r_xs(), Stroke::new(1.2, ink.weak), egui::StrokeKind::Inside);
        }
        return;
    }
    match marker {
        Marker::Bullet if depth % 2 == 1 => {
            p.circle_stroke(mid, font.size * 0.16, Stroke::new(1.0, ink.weak));
        }
        Marker::Bullet => {
            p.circle_filled(mid, font.size * 0.17, ink.weak);
        }
        Marker::Number(n) => {
            p.text(Pos2::new(rect.right() - font.size * 0.3, mid.y), egui::Align2::RIGHT_CENTER, format!("{n}."), font.clone(), ink.weak);
        }
    }
}

/// Draw a message's Markdown at the width left in `ui`, its text `size` points (scaled with the
/// text size, as everywhere in Rivet) in `color`, or the theme's text colour. Bold text takes the
/// theme's strong colour unless a colour is given. Everything can be selected and copied.
pub fn show(ui: &mut egui::Ui, text: &str, size: f32, color: Option<Color32>) {
    let key = hash_of(text);
    let blocks = parsed(key, text);
    let id = ui.next_auto_id().with(key);
    let v = ui.visuals().clone();
    let base = color.unwrap_or(v.text_color());
    let ink = Ink { text: v.text_color(), strong: v.strong_text_color(), weak: v.weak_text_color(), link: v.hyperlink_color, code_bg: v.code_bg_color };
    let font = fonts::ui_font(size);
    let mono = FontId::monospace(font.size * MONO);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = size * 0.4;
        for (n, block) in blocks.iter().enumerate() {
            match block {
                Block::Paragraph(spans) => rich(ui, spans, &font, base, &ink),
                Block::Heading(level, spans) => {
                    if n > 0 {
                        ui.add_space(size * 0.3);
                    }
                    let scale = [1.45, 1.3, 1.15, 1.05, 1.0, 1.0][(*level as usize).clamp(1, 6) - 1];
                    let strong = if color.is_some() { base } else { ink.strong };
                    rich(ui, spans, &fonts::ui_font(size * scale), strong, &ink);
                }
                Block::Item { depth, marker: m, task, spans } => {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = font.size * 0.35;
                        ui.add_space(*depth as f32 * font.size * 1.4);
                        marker(ui, *depth, *m, *task, &font, &ink);
                        rich(ui, spans, &font, if *task == Some(true) { ink.weak } else { base }, &ink);
                    });
                }
                Block::Quote(spans) => {
                    let r = ui.horizontal_top(|ui| {
                        ui.add_space(font.size * 0.9);
                        rich(ui, spans, &font, ink.weak, &ink);
                    });
                    let rect = r.response.rect;
                    ui.painter().line_segment([rect.left_top() + Vec2::new(2.0, 0.0), rect.left_bottom() + Vec2::new(2.0, 0.0)], Stroke::new(3.0, ink.weak.gamma_multiply(0.5)));
                }
                Block::Code { lang, text: body } => {
                    let bg = palette::mix(v.panel_fill, v.extreme_bg_color, 0.55);
                    let accent = v.selection.bg_fill;
                    let colors = highlight::colors(v.text_color(), bg, accent, builtin_icons::derive_secondary(accent), builtin_icons::derive_tertiary(accent));
                    let job = code_job(body, lang, &colors, mono.clone());
                    boxed(ui, id.with(n), job, size, &ink, Some((lang, body)));
                }
                Block::Table(body) => {
                    let job = LayoutJob::simple(body.clone(), mono.clone(), base, f32::INFINITY);
                    boxed(ui, id.with(n), job, size, &ink, None);
                }
                Block::Rule => {
                    ui.separator();
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn at_names_are_found_but_not_email_addresses() {
        let t = "@Ada, write it. Ask @Milo-2 or @everyone; mail sam@example.com, not @ alone.";
        let got: Vec<&str> = super::mentions(t).into_iter().map(|r| &t[r]).collect();
        assert_eq!(got, ["@Ada", "@Milo-2", "@everyone"]);
    }

    use super::*;

    fn t(s: &str) -> Span {
        Span::Text(s.into())
    }

    fn link(text: &str, url: &str) -> Span {
        Span::Link { text: text.into(), url: url.into() }
    }

    fn para(s: &str) -> Vec<Span> {
        match parse(s).as_slice() {
            [Block::Paragraph(spans)] => spans.clone(),
            other => panic!("not one paragraph: {other:?}"),
        }
    }

    #[test]
    fn paragraphs_keep_their_line_breaks() {
        assert_eq!(parse("one\ntwo\n\nthree"), vec![Block::Paragraph(vec![t("one\ntwo")]), Block::Paragraph(vec![t("three")])]);
    }

    #[test]
    fn headings_rules_and_quotes() {
        assert_eq!(parse("# Title\n### Small ##\n#hashtag"), vec![Block::Heading(1, vec![t("Title")]), Block::Heading(3, vec![t("Small")]), Block::Paragraph(vec![t("#hashtag")])]);
        assert_eq!(parse("a\n\n---\n\n* * *\nb"), vec![Block::Paragraph(vec![t("a")]), Block::Rule, Block::Rule, Block::Paragraph(vec![t("b")])]);
        assert_eq!(parse("> said **this**\n> and that\n\nme"), vec![Block::Quote(vec![t("said "), Span::Strong("this".into()), t("\nand that")]), Block::Paragraph(vec![t("me")])]);
    }

    #[test]
    fn lists_nest_and_hold_tasks() {
        let md = "- one\n  - inner\n    - deeper\n  - back\n- two\n1. first\n2) second\n- [ ] todo\n- [x] done";
        let items: Vec<(usize, Marker, Option<bool>, String)> = parse(md)
            .into_iter()
            .map(|b| match b {
                Block::Item { depth, marker, task, spans } => (depth, marker, task, plain(&spans)),
                other => panic!("not an item: {other:?}"),
            })
            .collect();
        let b = Marker::Bullet;
        assert_eq!(
            items,
            vec![
                (0, b, None, "one".into()),
                (1, b, None, "inner".into()),
                (2, b, None, "deeper".into()),
                (1, b, None, "back".into()),
                (0, b, None, "two".into()),
                (0, Marker::Number(1), None, "first".into()),
                (0, Marker::Number(2), None, "second".into()),
                (0, b, Some(false), "todo".into()),
                (0, b, Some(true), "done".into()),
            ]
        );
        // A line under an item continues it; a heading ends the list.
        assert_eq!(parse("- a\n  more\n# H\n  - b")[0], Block::Item { depth: 0, marker: b, task: None, spans: vec![t("a\nmore")] });
        assert!(matches!(parse("- a\n# H\n  - b")[2], Block::Item { depth: 0, .. }));
    }

    #[test]
    fn fenced_code() {
        let md = "Run:\n```rust title\nfn main() {\n    println!(\"*hi*\");\n}\n```\nDone.";
        assert_eq!(parse(md), vec![Block::Paragraph(vec![t("Run:")]), Block::Code { lang: "rust".into(), text: "fn main() {\n    println!(\"*hi*\");\n}".into() }, Block::Paragraph(vec![t("Done.")])]);
        assert_eq!(parse("~~~\n```\nx\n~~~\n"), vec![Block::Code { lang: "".into(), text: "```\nx".into() }]);
        // Indented under a list item, the code loses the item's indentation.
        assert_eq!(parse("- step\n  ```sh\n  ls -l\n  ```")[1], Block::Code { lang: "sh".into(), text: "ls -l".into() });
    }

    #[test]
    fn a_fence_still_arriving_is_code_already() {
        let code = |text: &str| Block::Code { lang: "py".into(), text: text.into() };
        assert_eq!(parse("Here:\n```py\nprint(1)\nfor x"), vec![Block::Paragraph(vec![t("Here:")]), code("print(1)\nfor x")]);
        assert_eq!(parse("Here:\n```py\n"), vec![Block::Paragraph(vec![t("Here:")]), code("")]);
        // The first backticks of a fence, or of the one closing it, never show as text.
        assert_eq!(parse("Here:\n`"), vec![Block::Paragraph(vec![t("Here:")])]);
        assert_eq!(parse("Here:\n``"), vec![Block::Paragraph(vec![t("Here:")])]);
        assert_eq!(parse("```py\nprint(1)\n``"), vec![code("print(1)")]);
        assert_eq!(parse("```py\nprint(1)\n```\nAfter"), vec![code("print(1)"), Block::Paragraph(vec![t("After")])]);
    }

    #[test]
    fn tables_line_up() {
        let md = "| Name | Size |\n|---|---:|\n| **a.txt** | 12 |\n| long name | 3 |\nafter";
        assert_eq!(parse(md), vec![Block::Table("Name      │ Size\n──────────┼─────\na.txt     │ 12\nlong name │ 3".into()), Block::Paragraph(vec![t("after")])]);
    }

    #[test]
    fn inline_marks() {
        assert_eq!(para("**bold** and *it* and _it_ and ~~gone~~ and `code`"), vec![Span::Strong("bold".into()), t(" and "), Span::Emphasis("it".into()), t(" and "), Span::Emphasis("it".into()), t(" and "), Span::Strike("gone".into()), t(" and "), Span::Code("code".into())]);
        assert_eq!(para("__strong__ ***both***"), vec![Span::Strong("strong".into()), t(" "), Span::Strong("both".into())]);
        assert_eq!(para("**bold *inner* bold**"), vec![Span::Strong("bold ".into()), Span::Emphasis("inner".into()), Span::Strong(" bold".into())]);
        assert_eq!(para("``a ` b`` and `*not*`"), vec![Span::Code("a ` b".into()), t(" and "), Span::Code("*not*".into())]);
        assert_eq!(para(r"\*not\* a \_mark\_"), vec![t("*not* a _mark_")]);
        // Marks with nothing to close them stay as they are.
        assert_eq!(para("**open and `half"), vec![t("**open and `half")]);
    }

    #[test]
    fn words_and_math_are_not_emphasis() {
        assert_eq!(para("call snake_case_name or __init__ here"), vec![t("call snake_case_name or "), Span::Strong("init".into()), t(" here")]);
        assert_eq!(para("my_var_name and _x_"), vec![t("my_var_name and "), Span::Emphasis("x".into())]);
        assert_eq!(para("2*3*4 = 24"), vec![t("2*3*4 = 24")]);
        assert_eq!(para("a * b * c"), vec![t("a * b * c")]);
        assert_eq!(para("about ~5 min, 3~4"), vec![t("about ~5 min, 3~4")]);
    }

    #[test]
    fn links_and_addresses() {
        assert_eq!(para("[a](b)"), vec![link("a", "b")]);
        assert_eq!(para("see [the **docs**](https://x.org/a_b \"Title\") now"), vec![t("see "), link("the docs", "https://x.org/a_b"), t(" now")]);
        assert_eq!(para("![logo](img.png)"), vec![link("logo", "img.png")]);
        assert_eq!(para("go to https://example.com/some_path_here/x_y."), vec![t("go to "), link("https://example.com/some_path_here/x_y", "https://example.com/some_path_here/x_y"), t(".")]);
        assert_eq!(para("(https://en.wikipedia.org/wiki/Rust_(language))"), vec![t("("), link("https://en.wikipedia.org/wiki/Rust_(language)", "https://en.wikipedia.org/wiki/Rust_(language)"), t(")")]);
        assert_eq!(para("**https://a.io**"), vec![link("https://a.io", "https://a.io")]);
        assert_eq!(para("<https://a.io/x>"), vec![link("https://a.io/x", "https://a.io/x")]);
        assert_eq!(para("[not a link] and [x]"), vec![t("[not a link] and [x]")]);
    }

    #[test]
    fn html_passes_through_as_text() {
        assert_eq!(para("<div class=\"x\">hi</div> &amp; <br> a < b > c"), vec![t("<div class=\"x\">hi</div> &amp; <br> a < b > c")]);
        assert_eq!(para("<script>alert(1)</script>"), vec![t("<script>alert(1)</script>")]);
    }

    #[test]
    fn only_web_and_mail_addresses_open() {
        assert!(openable("https://a.io") && openable("HTTP://a.io") && openable("mailto:me@a.io"));
        assert!(!openable("file:///etc/passwd") && !openable("javascript:alert(1)") && !openable("b"));
    }

    const SAMPLES: &[&str] = &[
        "",
        "Plain text.",
        "# Plan\n\nWe'll do **three** things, see https://example.com/a_b:\n\n1. Read *it*\n2. Write `code`\n   - nested [link](https://x.org)\n   - [x] done\n   - [ ] todo\n\n> A quote\n> over lines\n\n---\n\n| a | b |\n|---|---|\n| 1 | 2 |",
        "```rust\nfn main() {\n    println!(\"a very long line that has to scroll sideways because it does not fit in the box at all\");\n}\n```",
        "Streaming:\n```python\ndef f():\n    return",
        "``",
        "<b>html</b> 2*3*4 snake_case ~~x~~",
    ];

    #[test]
    fn draws_every_sample() {
        let ctx = egui::Context::default();
        for color in [None, Some(Color32::from_rgb(250, 250, 250))] {
            for width in [120.0, 600.0] {
                let tree = rivet_kit::access::tree(&ctx, Vec2::new(width, 900.0), |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for md in SAMPLES {
                            show(ui, md, 14.0, color);
                        }
                    });
                });
                // egui's own scroll bar under wide code has no name to give it.
                let unnamed: Vec<String> = rivet_kit::access::unlabeled(&tree).into_iter().filter(|u| !u.contains("ScrollBar")).collect();
                assert!(unnamed.is_empty(), "{unnamed:?}");
            }
        }
        // The code samples have a Copy button each.
        let tree = rivet_kit::access::tree(&ctx, Vec2::new(600.0, 900.0), |ui| show(ui, SAMPLES[3], 14.0, None));
        assert!(rivet_kit::access::describe(&tree).contains("Copy"));
    }
}
