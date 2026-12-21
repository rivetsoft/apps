//! Spell checking a note: the parts of it that aren't prose, left out (frontmatter, code,
//! links' addresses, wiki links, tags, block IDs and HTML), and the misspelled words kept in
//! place while the note is typed in, until the checker's answer for the new text comes.

use std::ops::Range;

/// The byte ranges of a note that aren't checked: the frontmatter, code blocks and inline code,
/// `[[wiki links]]`, links' and pictures' addresses, autolinks and HTML tags, `#tags` and block
/// IDs (`^abc123`). A link's text is checked: it's read like the words around it.
pub fn skip(text: &str) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut at = 0;
    if let Some(end) = frontmatter_end(text) {
        out.push(0..end);
        at = end;
    }
    let mut fence: Option<(u8, usize, usize)> = None;
    while at < text.len() {
        let end = text[at..].find('\n').map(|i| at + i + 1).unwrap_or(text.len());
        let line = &text[at..end];
        let body = line.trim_end_matches(['\n', '\r']);
        let trimmed = body.trim_start_matches(' ');
        let indent = body.len() - trimmed.len();
        let run = |c: u8| trimmed.bytes().take_while(|b| *b == c).count();
        match fence {
            Some((c, n, start)) => {
                if indent < 4 && run(c) >= n && trimmed[run(c)..].trim().is_empty() {
                    out.push(start..end);
                    fence = None;
                }
            }
            None => {
                let opens = b"`~".iter().copied().find(|&c| indent < 4 && run(c) >= 3 && !(c == b'`' && trimmed[run(c)..].contains('`')));
                match opens {
                    Some(c) => fence = Some((c, run(c), at)),
                    None => inline(text, at, at + body.len(), &mut out),
                }
            }
        }
        at = end;
    }
    if let Some((_, _, start)) = fence {
        out.push(start..text.len());
    }
    out
}

/// Where a note's frontmatter ends (after its closing `---` line), if it starts with one.
fn frontmatter_end(text: &str) -> Option<usize> {
    let first = text.lines().next()?;
    if first.trim_end() != "---" {
        return None;
    }
    let mut at = text.find('\n')? + 1;
    while at < text.len() {
        let end = text[at..].find('\n').map(|i| at + i + 1).unwrap_or(text.len());
        if matches!(text[at..end].trim_end(), "---" | "...") {
            return Some(end);
        }
        at = end;
    }
    None
}

/// The skipped parts inside one line, `text[from..to]`.
fn inline(text: &str, from: usize, to: usize, out: &mut Vec<Range<usize>>) {
    let b = text.as_bytes();
    let mut i = from;
    let find = |pat: &str, at: usize| text[at..to].find(pat).map(|k| at + k);
    while i < to {
        match b[i] {
            b'`' => {
                let n = b[i..to].iter().take_while(|c| **c == b'`').count();
                // The closing run is the next one exactly as long.
                let mut j = i + n;
                let mut close = None;
                while j < to {
                    if b[j] == b'`' {
                        let m = b[j..to].iter().take_while(|c| **c == b'`').count();
                        if m == n {
                            close = Some(j + m);
                            break;
                        }
                        j += m;
                    } else {
                        j += 1;
                    }
                }
                match close {
                    Some(e) => {
                        out.push(i..e);
                        i = e;
                    }
                    None => i += n,
                }
            }
            b'[' if b.get(i + 1) == Some(&b'[') => match find("]]", i + 2) {
                Some(e) => {
                    let start = if i > from && b[i - 1] == b'!' { i - 1 } else { i };
                    out.push(start..e + 2);
                    i = e + 2;
                }
                None => i += 2,
            },
            b']' if b.get(i + 1) == Some(&b'(') => {
                let mut depth = 0usize;
                let mut j = i + 1;
                let mut end = None;
                while j < to {
                    match b[j] {
                        b'(' => depth += 1,
                        b')' => {
                            depth -= 1;
                            if depth == 0 {
                                end = Some(j + 1);
                                break;
                            }
                        }
                        _ => {}
                    }
                    j += 1;
                }
                match end {
                    Some(e) => {
                        out.push(i + 1..e);
                        i = e;
                    }
                    None => i += 2,
                }
            }
            b'<' if b.get(i + 1).is_some_and(|c| c.is_ascii_alphabetic() || *c == b'/' || *c == b'!') => match find(">", i + 1) {
                Some(e) => {
                    out.push(i..e + 1);
                    i = e + 1;
                }
                None => i += 1,
            },
            b'#' | b'^' if (i == from || !is_word_byte(b[i - 1])) && b.get(i + 1).is_some_and(|c| is_word_byte(*c) || *c >= 0x80) => {
                let mut e = i + 1;
                while e < to {
                    let c = text[e..].chars().next().unwrap_or(' ');
                    if c.is_alphanumeric() || matches!(c, '_' | '-' | '/') {
                        e += c.len_utf8();
                    } else {
                        break;
                    }
                }
                out.push(i..e);
                i = e;
            }
            _ => i += 1,
        }
    }
}

fn is_word_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Keeps misspelled words' ranges on their words after `old` became `new`: those before the
/// change stay, those after it move with it, and those in it go until the text is checked again.
pub fn shift(old: &str, new: &str, marks: &mut Vec<Range<usize>>) {
    if old == new {
        return;
    }
    let (a, b) = (old.as_bytes(), new.as_bytes());
    let prefix = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let room = a.len().min(b.len()) - prefix;
    let suffix = a.iter().rev().zip(b.iter().rev()).take(room).take_while(|(x, y)| x == y).count();
    let changed_end = a.len() - suffix;
    let grow = b.len() as isize - a.len() as isize;
    marks.retain_mut(|r| {
        if r.end <= prefix {
            true
        } else if r.start >= changed_end {
            r.start = (r.start as isize + grow) as usize;
            r.end = (r.end as isize + grow) as usize;
            true
        } else {
            false
        }
    });
    marks.retain(|r| new.is_char_boundary(r.start) && new.is_char_boundary(r.end) && r.end <= new.len());
}

#[cfg(test)]
#[allow(clippy::single_range_in_vec_init)]
mod tests {
    use super::*;

    fn skipped(text: &str) -> Vec<&str> {
        skip(text).into_iter().map(|r| &text[r]).collect()
    }

    #[test]
    fn leaves_out_frontmatter_and_code() {
        let t = "---\ntags: [wrk]\n---\nText `cdoe` here.\n\n```rust\nlet x = teh;\n```\nAfter.\n";
        assert_eq!(skipped(t), ["---\ntags: [wrk]\n---\n", "`cdoe`", "```rust\nlet x = teh;\n```\n"]);
        assert_eq!(skipped("~~~\nopen to the end"), ["~~~\nopen to the end"]);
        assert_eq!(skipped("``a ` b`` and `x`"), ["``a ` b``", "`x`"]);
    }

    #[test]
    fn leaves_out_links_tags_and_ids() {
        let t = "See [[Projcts/Rivet]] and ![[pic.png]] or [the docs](https://exmaple.org/a_(b)) #tagg #2026/plan";
        assert_eq!(skipped(t), ["[[Projcts/Rivet]]", "![[pic.png]]", "(https://exmaple.org/a_(b))", "#tagg", "#2026/plan"]);
        assert_eq!(skipped("A line ^blk12a\n<span class=x>wrd</span> <https://a.b>"), ["^blk12a", "<span class=x>", "</span>", "<https://a.b>"]);
    }

    #[test]
    fn headings_and_issue_numbers_are_prose() {
        assert!(skipped("# Heading\n## Another").is_empty());
        assert_eq!(skipped("Fixed in issue#12 today"), Vec::<&str>::new());
    }

    #[test]
    fn marks_follow_typing() {
        let old = "teh cat and teh dog";
        let mut m = vec![0..3, 12..15];
        shift(old, "A teh cat and teh dog", &mut m);
        assert_eq!(m, [2..5, 14..17]);
        let mut m = vec![0..3, 12..15];
        shift(old, "teh cat, and teh dog", &mut m);
        assert_eq!(m, [0..3, 13..16]);
        let mut m = vec![0..3, 12..15];
        shift(old, "teh cat and the dog", &mut m);
        assert_eq!(m, [0..3]);
    }
}
