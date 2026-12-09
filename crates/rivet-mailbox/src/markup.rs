//! What a person writes in Rivet Mail's composer: plain text with a little Markdown, the marks
//! any plain-text mail already uses. \`**bold**\`, \`*italic*\` (or \`_italic_\`), \`[words](address)\`
//! and bare web addresses, lines starting \`- \` or \`1. \` as lists, and \`> \` as a quote. It's
//! sent as HTML with a plain-text copy beside it (\`to_html\`, \`to_plain\`), and the composer
//! draws it from the same pieces (\`inline\`, \`line_kind\`).

use std::ops::Range;

/// A run of one line's text, in bytes, and how it looks. Marks (\`**\`, \`[\`, \`](address)\`) are
/// pieces of their own, so the composer can draw them faintly and the HTML can leave them out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Piece {
    pub range: Range<usize>,
    pub bold: bool,
    pub italic: bool,
    /// Where a link goes.
    pub link: Option<String>,
    pub mark: bool,
}

/// What a line of the text is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Blank,
    /// A bulleted list's item; the mark (\`- \`) runs to \`.0\` bytes.
    Bullet(usize),
    /// A numbered list's item, its number, and where the mark ends.
    Numbered(u32, usize),
    /// A quoted line; the mark (\`> \`) runs to \`.0\` bytes.
    Quote(usize),
}

pub fn line_kind(line: &str) -> Kind {
    let t = line.trim_start();
    let indent = line.len() - t.len();
    if t.is_empty() {
        return Kind::Blank;
    }
    if let Some(r) = t.strip_prefix('>') {
        return Kind::Quote(indent + 1 + usize::from(r.starts_with(' ')));
    }
    for m in ["- ", "* ", "+ ", "• "] {
        if t.starts_with(m) {
            return Kind::Bullet(indent + m.len());
        }
    }
    let digits = t.bytes().take_while(u8::is_ascii_digit).count();
    if (1..10).contains(&digits) && (t[digits..].starts_with(". ") || t[digits..].starts_with(") ")) {
        return Kind::Numbered(t[..digits].parse().unwrap_or(1), indent + digits + 2);
    }
    Kind::Text
}

fn word(c: Option<char>) -> bool {
    c.is_some_and(char::is_alphanumeric)
}

/// Where the closing \`m\` of an emphasis opened at \`from\` is: against text, not after a space.
fn closing(s: &str, from: usize, m: &str) -> Option<usize> {
    let mut at = from;
    while let Some(i) = s[at..].find(m).map(|i| i + at) {
        let before = s[..i].chars().next_back();
        let after = s[i + m.len()..].chars().next();
        let doubled = m == "*" && (after == Some('*') || before == Some('*'));
        if i > from && before.is_some_and(|c| !c.is_whitespace()) && !doubled && !(m == "_" && word(after)) {
            return Some(i);
        }
        at = i + m.len();
    }
    None
}

/// A web address starting at \`i\`: up to the next space, less the punctuation a sentence ends with.
fn bare_link(s: &str, i: usize) -> Option<usize> {
    let rest = &s[i..];
    if !(rest.starts_with("https://") || rest.starts_with("http://")) || word(s[..i].chars().next_back()) {
        return None;
    }
    let mut end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    while end > 0 && rest[..end].ends_with(['.', ',', ';', ':', '!', '?', ')', '\'', '"']) {
        end -= 1;
    }
    (end > 8).then_some(i + end)
}

/// The pieces of one line's text (after any list or quote mark), in order, covering all of it.
pub fn inline(s: &str) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    let (mut bold, mut italic) = (false, false);
    // Where an open emphasis closes, so a lone \`*\` stays text.
    let (mut bold_end, mut italic_end) = (0usize, 0usize);
    let mut italic_mark = "*";
    let mut i = 0;
    let push = |out: &mut Vec<Piece>, range: Range<usize>, bold: bool, italic: bool, link: Option<String>, mark: bool| {
        if range.is_empty() {
            return;
        }
        if let Some(last) = out.last_mut()
            && last.range.end == range.start
            && last.bold == bold
            && last.italic == italic
            && last.link == link
            && last.mark == mark
        {
            last.range.end = range.end;
            return;
        }
        out.push(Piece { range, bold, italic, link, mark });
    };
    while i < s.len() {
        let rest = &s[i..];
        let before = s[..i].chars().next_back();
        if rest.starts_with("**") {
            if bold && i == bold_end {
                push(&mut out, i..i + 2, bold, italic, None, true);
                bold = false;
                i += 2;
                continue;
            }
            if !bold
                && rest.strip_prefix("**").and_then(|r| r.chars().next()).is_some_and(|c| !c.is_whitespace())
                && let Some(end) = closing(s, i + 2, "**")
            {
                bold = true;
                bold_end = end;
                push(&mut out, i..i + 2, bold, italic, None, true);
                i += 2;
                continue;
            }
        }
        let mut took = false;
        for m in ["*", "_"] {
            if !rest.starts_with(m) || rest.starts_with("**") {
                continue;
            }
            if italic && i == italic_end && italic_mark == m {
                push(&mut out, i..i + 1, bold, italic, None, true);
                italic = false;
                i += 1;
                took = true;
                break;
            }
            if !italic
                && rest[1..].chars().next().is_some_and(|c| !c.is_whitespace())
                && !(m == "_" && word(before))
                && let Some(end) = closing(s, i + 1, m)
                && (!bold || end < bold_end)
            {
                italic = true;
                italic_end = end;
                italic_mark = m;
                push(&mut out, i..i + 1, bold, italic, None, true);
                i += 1;
                took = true;
                break;
            }
        }
        if took {
            continue;
        }
        if rest.starts_with('[')
            && let Some(mid) = rest.find("](")
            && mid > 1
            && !rest[1..mid].contains(['[', ']'])
            && let Some(close) = rest[mid + 2..].find(')')
            && !rest[mid + 2..mid + 2 + close].contains(char::is_whitespace)
            && close > 0
        {
            let url = rest[mid + 2..mid + 2 + close].to_string();
            push(&mut out, i..i + 1, bold, italic, None, true);
            push(&mut out, i + 1..i + mid, bold, italic, Some(url), false);
            push(&mut out, i + mid..i + mid + 3 + close, bold, italic, None, true);
            i += mid + 3 + close;
            continue;
        }
        if let Some(end) = bare_link(s, i) {
            push(&mut out, i..end, bold, italic, Some(s[i..end].to_string()), false);
            i = end;
            continue;
        }
        let n = rest.chars().next().map_or(1, char::len_utf8);
        push(&mut out, i..i + n, bold, italic, None, false);
        i += n;
    }
    out
}

pub(crate) fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// One line's text as HTML.
fn line_html(s: &str) -> String {
    let mut out = String::new();
    for p in inline(s).into_iter().filter(|p| !p.mark) {
        let mut t = esc(&s[p.range.clone()]);
        if p.italic {
            t = format!("<i>{t}</i>");
        }
        if p.bold {
            t = format!("<b>{t}</b>");
        }
        if let Some(url) = &p.link {
            t = format!("<a href=\"{}\">{t}</a>", esc(url));
        }
        out.push_str(&t);
    }
    out
}

/// One line's text as plain text: the marks gone, a link's address after its words.
pub fn line_plain(s: &str) -> String {
    let mut out = String::new();
    for p in inline(s).into_iter().filter(|p| !p.mark) {
        let t = &s[p.range.clone()];
        out.push_str(t);
        if let Some(url) = p.link.as_ref().filter(|u| u.as_str() != t) {
            out.push_str(&format!(" <{url}>"));
        }
    }
    out
}

/// The text as HTML: paragraphs with their line breaks, lists, quotes and the inline marks.
pub fn to_html(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < lines.len() {
        match line_kind(lines[i]) {
            Kind::Blank => i += 1,
            Kind::Quote(_) => {
                let mut inner = Vec::new();
                while let Some(&l) = lines.get(i) {
                    let Kind::Quote(at) = line_kind(l) else { break };
                    inner.push(&l[at..]);
                    i += 1;
                }
                out.push_str(&format!("<blockquote style=\"margin:0 0 0 0.8ex;border-left:2px solid #ccc;padding-left:1ex\">{}</blockquote>", to_html(&inner.join("\n"))));
            }
            Kind::Bullet(_) | Kind::Numbered(..) => {
                let numbered = matches!(line_kind(lines[i]), Kind::Numbered(..));
                let start = if let Kind::Numbered(n, _) = line_kind(lines[i]) { n } else { 1 };
                out.push_str(
                    match (numbered, start) {
                        (false, _) => "<ul>".to_string(),
                        (true, 1) => "<ol>".to_string(),
                        (true, n) => format!("<ol start=\"{n}\">"),
                    }
                    .as_str(),
                );
                while let Some(&l) = lines.get(i) {
                    let at = match (line_kind(l), numbered) {
                        (Kind::Bullet(at), false) | (Kind::Numbered(_, at), true) => at,
                        _ => break,
                    };
                    out.push_str(&format!("<li>{}</li>", line_html(&l[at..])));
                    i += 1;
                }
                out.push_str(if numbered { "</ol>" } else { "</ul>" });
            }
            Kind::Text => {
                let mut para = Vec::new();
                while let Some(&l) = lines.get(i).filter(|l| line_kind(l) == Kind::Text) {
                    para.push(line_html(l));
                    i += 1;
                }
                out.push_str(&format!("<p style=\"margin:0 0 1em 0\">{}</p>", para.join("<br>\n")));
            }
        }
    }
    out
}

/// The text as plain text, for the copy sent beside the HTML: lists and quotes keep their marks,
/// emphasis loses them, and a link's address follows its words.
pub fn to_plain(text: &str) -> String {
    text.lines()
        .map(|l| {
            let at = match line_kind(l) {
                Kind::Blank => return String::new(),
                Kind::Text => 0,
                Kind::Bullet(at) | Kind::Numbered(_, at) | Kind::Quote(at) => at,
            };
            format!("{}{}", &l[..at], line_plain(&l[at..]))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A quote or a forwarded message, which is plain text with \`>\` marks, as HTML: its first lines
/// (who wrote it and when) as they are, and each level of \`>\` as a quote in a quote.
pub fn quoted_html(text: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    let mut first = true;
    for l in text.lines() {
        let n = l.chars().take_while(|c| *c == '>' || *c == ' ').filter(|c| *c == '>').count();
        let words = l.trim_start_matches(['>', ' ']);
        while depth < n {
            out.push_str("<blockquote type=\"cite\" style=\"margin:0 0 0 0.8ex;border-left:2px solid #ccc;padding-left:1ex\">");
            depth += 1;
            first = true;
        }
        while depth > n {
            out.push_str("</blockquote>");
            depth -= 1;
            first = true;
        }
        if !first {
            out.push_str("<br>\n");
        }
        out.push_str(&esc(words));
        first = false;
    }
    while depth > 0 {
        out.push_str("</blockquote>");
        depth -= 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marks(s: &str) -> Vec<&str> {
        inline(s).into_iter().filter(|p| p.mark).map(|p| &s[p.range]).collect()
    }

    #[test]
    fn emphasis_and_links_are_found() {
        assert_eq!(marks("a **b** and *c* and _d_"), ["**", "**", "*", "*", "_", "_"]);
        assert_eq!(marks("2 * 3 * 4"), Vec::<&str>::new());
        assert_eq!(marks("snake_case_name and **open"), Vec::<&str>::new());
        assert_eq!(marks("**bold *both* bold**"), ["**", "*", "*", "**"]);
        assert_eq!(marks("see [the plan](https://example.org/p) now"), ["[", "](https://example.org/p)"]);
        let p = inline("go to https://example.org/a.");
        assert_eq!(p.iter().find_map(|p| p.link.clone()).as_deref(), Some("https://example.org/a"));
    }

    #[test]
    fn html_and_plain() {
        let t = "Hi **Sam**,\nsee [the plan](https://example.org/p).\n\n- one\n- *two*\n\n3. three\n4. four\n\n> said <this>\n> and & that";
        assert_eq!(
            to_html(t),
            "<p style=\"margin:0 0 1em 0\">Hi <b>Sam</b>,<br>\nsee <a href=\"https://example.org/p\">the plan</a>.</p><ul><li>one</li><li><i>two</i></li></ul><ol start=\"3\"><li>three</li><li>four</li></ol><blockquote style=\"margin:0 0 0 0.8ex;border-left:2px solid #ccc;padding-left:1ex\"><p style=\"margin:0 0 1em 0\">said &lt;this&gt;<br>\nand &amp; that</p></blockquote>"
        );
        assert_eq!(to_plain(t), "Hi Sam,\nsee the plan <https://example.org/p>.\n\n- one\n- two\n\n3. three\n4. four\n\n> said <this>\n> and & that");
        assert_eq!(to_plain("plain https://example.org stays"), "plain https://example.org stays");
    }

    #[test]
    fn quotes_nest() {
        assert_eq!(
            quoted_html("On Monday, Sam wrote:\n> Noon?\n>> Friday?\n> Yes"),
            "On Monday, Sam wrote:<blockquote type=\"cite\" style=\"margin:0 0 0 0.8ex;border-left:2px solid #ccc;padding-left:1ex\">Noon?<blockquote type=\"cite\" style=\"margin:0 0 0 0.8ex;border-left:2px solid #ccc;padding-left:1ex\">Friday?</blockquote>Yes</blockquote>"
        );
    }
}
