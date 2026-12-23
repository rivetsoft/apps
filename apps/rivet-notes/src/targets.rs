//! What a link can point at inside a note, offered while `[[Note#` is typed: its headings, and
//! (after `#^`, or with words that match one) its blocks and bullets by their words.

use crate::outline::{self, Kind};

/// A heading or block of a note a link can lead to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    /// Its words, as the list shows them.
    pub label: String,
    /// What it is: Heading, Bullet, Paragraph, Quote, Code or Table.
    pub kind: &'static str,
    /// The line it's on (in the note's body, after any properties).
    pub line: usize,
    /// What goes after `#`: a heading's words, or the block's `^id` when it has one. None for
    /// a block with no ID yet (it gets one when picked).
    pub section: Option<String>,
}

/// A `[[Note#` being typed at the cursor: where the part after `#` starts, the note's name,
/// and what's typed after `#` so far.
pub fn typing(body: &str, cursor: usize) -> Option<(usize, String, String)> {
    let cursor = cursor.min(body.len());
    if !body.is_char_boundary(cursor) {
        return None;
    }
    let line_start = body[..cursor].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let before = &body[line_start..cursor];
    let open = before.rfind("[[")?;
    let inside = &before[open + 2..];
    let (name, typed) = inside.split_once('#')?;
    if name.trim().is_empty() || inside.contains("]]") || inside.contains('|') || typed.len() > 80 {
        return None;
    }
    Some((line_start + open + 2 + name.len() + 1, name.to_string(), typed.to_string()))
}

const MAX: usize = 30;

/// A block's words, for the list: a bullet's own words, a paragraph or quote run together,
/// a code block's first line of code, a table's first row.
fn label(ls: &[&str], all: &[outline::Bullet], b: &outline::Block) -> String {
    let strip = |l: &str| {
        let t = l.trim().trim_start_matches('>').trim();
        rivet_md::block_id(t).map(|(w, _)| w).unwrap_or(t).trim().to_string()
    };
    let words = match b.kind {
        Kind::Item => outline::at_line(all, b.first).map(|x| strip(outline::words(ls[b.first], x))).unwrap_or_default(),
        Kind::Paragraph | Kind::Quote => (b.first..=b.last).map(|k| strip(ls[k])).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "),
        Kind::Code => ls[b.first + 1..b.last.max(b.first + 1)].iter().map(|l| l.trim()).find(|l| !l.is_empty()).unwrap_or("").to_string(),
        Kind::Table => ls[b.first].trim().trim_matches('|').split('|').map(str::trim).collect::<Vec<_>>().join(" · "),
        Kind::Heading => ls[b.first].trim().trim_start_matches('#').trim().trim_end_matches('#').trim().to_string(),
    };
    let words: String = words.chars().take(90).collect();
    words
}

/// The block's own ID, if it has one.
fn id_of(ls: &[&str], all: &[outline::Bullet], b: &outline::Block) -> Option<String> {
    match b.kind {
        Kind::Heading => None,
        Kind::Code | Kind::Table => {
            let n = if ls.get(b.last + 1).is_some_and(|l| l.trim().is_empty()) { b.last + 2 } else { b.last + 1 };
            ls.get(n).and_then(|l| outline::id_line(l)).map(str::to_string)
        }
        Kind::Item => outline::at_line(all, b.first).and_then(|x| x.id.clone()),
        _ => rivet_md::block_id(ls[b.last].trim_end()).map(|(_, id)| id.to_string()),
    }
}

/// The headings and blocks of `body` a link typed as `#typed` could mean, best first. Nothing
/// typed lists the headings (the blocks when there are none); `^` lists the blocks (filtered by what follows it); words list
/// the headings and blocks they match.
pub fn find(body: &str, typed: &str) -> Vec<Target> {
    let ls: Vec<&str> = body.split('\n').collect();
    let all = outline::bullets(body);
    let (want_headings, want_blocks, query) = match typed.strip_prefix('^') {
        Some(q) => (false, true, q.trim()),
        None => (true, !typed.trim().is_empty(), typed.trim()),
    };
    let mut out: Vec<(i32, Target)> = Vec::new();
    let mut n = 0;
    while n < ls.len() {
        let Some(b) = outline::block_at(body, n) else {
            n += 1;
            continue;
        };
        // A bullet is its own line; anything under it is its own block.
        let next = if b.kind == Kind::Item { n + 1 } else { b.last.max(n) + 1 };
        let heading = b.kind == Kind::Heading;
        if (heading && want_headings) || (!heading && want_blocks) {
            let label = label(&ls, &all, &b);
            let id = id_of(&ls, &all, &b);
            let score = rivet_look::quick::fuzzy_score(&label, query).or_else(|| id.as_deref().and_then(|i| rivet_look::quick::fuzzy_score(i, query)).map(|s| s - 100));
            if let Some(score) = score.filter(|_| !label.is_empty())
                && !out.iter().any(|(_, t)| t.line == b.first)
            {
                let kind = match b.kind {
                    Kind::Heading => rivet_i18n::t!("target-heading"),
                    Kind::Item => rivet_i18n::t!("target-bullet"),
                    Kind::Paragraph => rivet_i18n::t!("target-paragraph"),
                    Kind::Quote => rivet_i18n::t!("target-quote"),
                    Kind::Code => rivet_i18n::t!("target-code"),
                    Kind::Table => rivet_i18n::t!("target-table"),
                };
                let section = if heading { Some(label.clone()) } else { id.map(|i| format!("^{i}")) };
                // Headings come first when words match both.
                out.push((score + if heading { 50 } else { 0 }, Target { label, kind, line: b.first, section }));
            }
        }
        n = next;
    }
    // A note with no headings: its blocks, rather than nothing.
    if out.is_empty() && typed.is_empty() {
        return find(body, "^");
    }
    if !query.is_empty() {
        out.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.line.cmp(&b.1.line)));
    }
    out.into_iter().take(MAX).map(|(_, t)| t).collect()
}

/// `text` (a whole note, properties and all) with the block on body line `line` given an ID,
/// and the section to link to. None when there's no such block.
pub fn with_id(text: &str, line: usize, seed: u64) -> Option<(String, String)> {
    let (_, body) = crate::vault::split(text);
    let head = &text[..text.len() - body.len()];
    let (new_body, id) = outline::ensure_block_id(body, line, seed)?;
    Some((format!("{head}{new_body}"), format!("^{id}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTE: &str = "# Launch\n\nShip the fix soon,\nthen rest.\n\n## Monday\n\n- Call the bank ^bank01\n\t- Ask about fees\n\n> Ship small.\n\n```sh\ncargo run\n```\n";

    #[test]
    fn typing_after_a_hash() {
        assert_eq!(typing("See [[Launch#Mon", 16), Some((13, "Launch".into(), "Mon".into())));
        assert_eq!(typing("See [[Launch#^", 14), Some((13, "Launch".into(), "^".into())));
        assert_eq!(typing("See [[Launch", 12), None);
        assert_eq!(typing("See [[#x", 8), None);
        assert_eq!(typing("[[Launch#x]] y", 14), None);
    }

    #[test]
    fn lists_headings_then_blocks() {
        // Nothing typed: the headings.
        let h: Vec<_> = find(NOTE, "").into_iter().map(|t| (t.label, t.kind, t.section)).collect();
        assert_eq!(h, [("Launch".into(), "Heading", Some("Launch".into())), ("Monday".into(), "Heading", Some("Monday".into()))]);
        // `^`: the blocks and bullets, in order, with their IDs where they have one.
        let b: Vec<_> = find(NOTE, "^").into_iter().map(|t| (t.label, t.kind, t.line, t.section)).collect();
        assert_eq!(b, [("Ship the fix soon, then rest.".to_string(), "Paragraph", 2, None), ("Call the bank".into(), "Bullet", 7, Some("^bank01".into())), ("Ask about fees".into(), "Bullet", 8, None), ("Ship small.".into(), "Quote", 10, None), ("cargo run".into(), "Code", 12, None),]);
        // Words: fuzzy, through the shared matcher; headings and blocks alike.
        assert_eq!(find(NOTE, "^fees")[0].label, "Ask about fees");
        assert_eq!(find(NOTE, "abtfees")[0].label, "Ask about fees");
        assert_eq!(find(NOTE, "mon")[0].label, "Monday");
        assert_eq!(find(NOTE, "^bank01")[0].label, "Call the bank");
        assert!(find(NOTE, "^zzzq").is_empty());
        // No headings: the blocks; a quote bullet's words without its mark.
        let plain = "- > Ship small.\n- Call\n";
        assert_eq!(find(plain, "").into_iter().map(|t| t.label).collect::<Vec<_>>(), ["Ship small.", "Call"]);
    }

    #[test]
    fn a_picked_block_gets_its_id_in_the_notes_body() {
        let text = format!("---\ntags: [x]\n---\n{NOTE}");
        let (t, s) = with_id(&text, 8, 9).unwrap();
        assert!(t.starts_with("---\ntags: [x]\n---\n# Launch\n"));
        assert!(t.contains(&format!("\t- Ask about fees {s}\n")), "{t}");
        let (_, body) = crate::vault::split(&t);
        assert_eq!(crate::outline::find(body, &s), Some(8));
    }
}
