//! Splitting text into the words worth checking.
//!
//! A word is a run of letters, with apostrophes inside it ("don't", "l’été"); a hyphen splits
//! words, as Hunspell does. Left out: web and mail addresses, paths and file names, anything
//! with a digit or an underscore, single letters, words in capitals ("HTML") and words with a
//! capital inside ("camelCase", "iPhone"), which are names more often than mistakes.

use std::ops::Range;

/// The words in `text` to check, as byte ranges in order, leaving out any that touch a range
/// in `skip` (the parts of the text that aren't prose: code, links, tags).
pub fn words(text: &str, skip: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut skip: Vec<Range<usize>> = skip.iter().filter(|r| r.start < r.end).cloned().collect();
    skip.sort_by_key(|r| r.start);
    let mut si = 0;
    let mut out = Vec::new();
    let mut chunk_start = None;
    let mut chunks: Vec<Range<usize>> = Vec::new();
    for (i, c) in text.char_indices() {
        if c.is_whitespace() {
            if let Some(s) = chunk_start.take() {
                chunks.push(s..i);
            }
        } else if chunk_start.is_none() {
            chunk_start = Some(i);
        }
    }
    if let Some(s) = chunk_start {
        chunks.push(s..text.len());
    }
    for chunk in chunks {
        if is_address(&text[chunk.clone()]) {
            continue;
        }
        for w in tokens(&text[chunk.clone()]) {
            let w = (w.start + chunk.start)..(w.end + chunk.start);
            while si < skip.len() && skip[si].end <= w.start {
                si += 1;
            }
            // Ranges are sorted by start, so only those starting before the word's end can touch it.
            let touches = skip[si..].iter().take_while(|r| r.start < w.end).any(|r| r.end > w.start);
            if !touches && worth_checking(&text[w.clone()]) {
                out.push(w);
            }
        }
    }
    out
}

/// Whether a run of text between spaces is an address, a path or a file name rather than words.
fn is_address(chunk: &str) -> bool {
    let t = chunk.trim_start_matches(['(', '[', '<', '"', '\'', '“', '‘']).trim_end_matches(|c: char| !c.is_alphanumeric() && c != '/');
    if t.contains("://") || t.starts_with("www.") || t.starts_with("mailto:") {
        return true;
    }
    if t.starts_with('/') || t.starts_with("~/") || t.starts_with("./") || t.starts_with("../") || t.contains('\\') {
        return true;
    }
    if let Some(at) = t.find('@')
        && at > 0
        && t[at..].contains('.')
    {
        return true;
    }
    // A dot or a slash between two letters or digits: example.com, main.rs, src/lib.
    let cs: Vec<char> = t.chars().collect();
    cs.windows(3).any(|w| matches!(w[1], '.' | '/') && w[0].is_alphanumeric() && w[2].is_alphanumeric() && !(w[1] == '/' && w[0].is_alphabetic() && w[2].is_alphabetic() && !t.contains('.')))
}

/// The runs of letters in a chunk, with apostrophes kept when they sit between letters.
fn tokens(chunk: &str) -> Vec<Range<usize>> {
    let cs: Vec<(usize, char)> = chunk.char_indices().collect();
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for (k, &(i, c)) in cs.iter().enumerate() {
        let inner_apostrophe = is_apostrophe(c) && start.is_some() && cs.get(k + 1).is_some_and(|(_, n)| n.is_alphabetic());
        let part = c.is_alphanumeric() || c == '_' || is_mark(c) || inner_apostrophe;
        match (part, start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                out.push(s..i);
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push(s..chunk.len());
    }
    out
}

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\'' | '’' | 'ʼ')
}

/// Combining marks, which belong to the letter before them.
fn is_mark(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05BD | 0x0610..=0x061A | 0x064B..=0x065F | 0x0900..=0x0903 | 0x093A..=0x094F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}

/// Whether a word is one to check: two letters or more, no digits or underscores, and not in
/// capitals or with a capital inside.
fn worth_checking(w: &str) -> bool {
    if w.chars().filter(|c| c.is_alphabetic()).count() < 2 || w.chars().any(|c| c.is_numeric() || c == '_') {
        return false;
    }
    let mut cs = w.chars().filter(|c| c.is_alphabetic());
    cs.next();
    !cs.any(|c| c.is_uppercase())
}

/// A word as a dictionary spells it: typographic apostrophes as plain ones.
pub fn normal(word: &str) -> std::borrow::Cow<'_, str> {
    if word.contains(['’', 'ʼ']) { word.replace(['’', 'ʼ'], "'").into() } else { word.into() }
}

#[cfg(test)]
#[allow(clippy::single_range_in_vec_init)]
mod tests {
    use super::*;

    fn list<'a>(text: &'a str, skip: &[Range<usize>]) -> Vec<&'a str> {
        words(text, skip).into_iter().map(|r| &text[r]).collect()
    }

    #[test]
    fn splits_prose_into_words() {
        assert_eq!(list("Don't stop, it’s well-known.", &[]), ["Don't", "stop", "it’s", "well", "known"]);
        assert_eq!(list("Café crème brûlée", &[]), ["Café", "crème", "brûlée"]);
        assert_eq!(list("'quoted' words", &[]), ["quoted", "words"]);
    }

    #[test]
    fn leaves_out_what_isnt_prose() {
        assert_eq!(list("See https://example.org/teh-page and www.exmaple.com now", &[]), ["See", "and", "now"]);
        assert_eq!(list("Mail sam@exmaple.org or open /usr/share/hunspel or main.rs", &[]), ["Mail", "or", "open", "or"]);
        assert_eq!(list("HTML and iPhone and camelCase and h264 and snake_case and a", &[]), ["and", "and", "and", "and", "and"]);
        assert_eq!(list("this and/or that", &[]), ["this", "and", "or", "that"]);
    }

    #[test]
    fn skips_ranges_given() {
        let t = "one `twoo` three";
        assert_eq!(list(t, &[4..10]), ["one", "three"]);
        assert_eq!(list(t, &[0..2, 11..12]), ["twoo"]);
    }

    #[test]
    fn typographic_apostrophes_become_plain() {
        assert_eq!(normal("it’s"), "it's");
        assert_eq!(normal("plain"), "plain");
    }
}
