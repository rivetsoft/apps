//! Text as the index keeps it: lower case, with runs of white space as one space, so a query
//! finds it by plain substring search whatever its capitals and line ends were. The capitals
//! aren't lost: where they were is kept beside the text, a byte or two each, and a snippet
//! gets them back.
//!
//! A letter is lowered only when its lower-case form takes as many bytes and raises back to
//! it, so the folded text is the original's length letter for letter and the capitals are a
//! list of places. The few letters that don't (İ, ẞ) stay as they are, in documents and in
//! queries alike.

/// The lower-case letter kept for `c`, when it has one that goes back.
fn lower(c: char) -> Option<char> {
    if c.is_ascii() {
        return c.is_ascii_uppercase().then(|| c.to_ascii_lowercase());
    }
    let mut l = c.to_lowercase();
    let (first, more) = (l.next()?, l.next());
    if more.is_some() || first == c || first.len_utf8() != c.len_utf8() {
        return None;
    }
    let mut u = first.to_uppercase();
    (u.next() == Some(c) && u.next().is_none()).then_some(first)
}

/// `text` folded, at most `limit` bytes of it, and where its capitals were: each as the
/// number of bytes since the one before, as a varint.
pub fn fold(text: &str, limit: usize) -> (String, Vec<u8>) {
    let mut out = String::with_capacity(text.len().min(limit));
    let mut caps = Vec::new();
    let (mut last_cap, mut space) = (0usize, true);
    for c in text.chars() {
        if out.len() + 4 > limit {
            break;
        }
        if c.is_whitespace() || c.is_control() {
            if !space {
                out.push(' ');
                space = true;
            }
            continue;
        }
        space = false;
        match lower(c) {
            Some(l) => {
                varint(&mut caps, (out.len() - last_cap) as u64);
                last_cap = out.len();
                out.push(l);
            }
            None => out.push(c),
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    (out, caps)
}

/// A query's words, folded as documents are.
pub fn words(query: &str) -> Vec<String> {
    query.split_whitespace().map(|w| fold(w, usize::MAX).0).filter(|w| !w.is_empty()).collect()
}

/// The part of a folded text from `from` to `to` (bytes, on letter boundaries) with its
/// capitals back.
pub fn restore(folded: &str, caps: &[u8], from: usize, to: usize) -> String {
    let mut out = String::with_capacity(to - from);
    let (mut at, mut i, mut next) = (0usize, 0usize, None);
    let step = |at: &mut usize, i: &mut usize| -> Option<usize> {
        let d = unvarint(caps, i)?;
        *at += d as usize;
        Some(*at)
    };
    // The first capital at or after `from`.
    while let Some(p) = step(&mut at, &mut i) {
        if p >= from {
            next = Some(p);
            break;
        }
    }
    for (k, c) in folded[from..to].char_indices() {
        if next == Some(from + k) {
            out.extend(c.to_uppercase());
            next = step(&mut at, &mut i);
        } else {
            out.push(c);
        }
    }
    out
}

fn varint(out: &mut Vec<u8>, mut n: u64) {
    while n >= 0x80 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

fn unvarint(b: &[u8], i: &mut usize) -> Option<u64> {
    let (mut n, mut shift) = (0u64, 0);
    loop {
        let byte = *b.get(*i)?;
        *i += 1;
        n |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(n);
        }
        shift += 7;
        if shift > 56 {
            return None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_and_gives_the_capitals_back() {
        let text = "Quarterly  Budget\n\tfor the École de Paris, ÜBER İstanbul 東京 Report";
        let (f, caps) = fold(text, usize::MAX);
        assert_eq!(f, "quarterly budget for the école de paris, über İstanbul 東京 report");
        assert_eq!(restore(&f, &caps, 0, f.len()), "Quarterly Budget for the École de Paris, ÜBER İstanbul 東京 Report");
        let at = f.find("école").unwrap();
        assert_eq!(restore(&f, &caps, at, at + "école de paris".len()), "École de Paris");
        assert_eq!(restore(&f, &caps, 10, 16), "Budget");
        assert_eq!(restore(&f, &caps, 11, 16), "udget");
    }

    #[test]
    fn keeps_to_the_limit_on_a_letter_boundary() {
        let (f, _) = fold("ééééééééé", 9);
        assert!(f.len() <= 9 && f.chars().all(|c| c == 'é'));
        let (f, caps) = fold("   ", 100);
        assert!(f.is_empty() && caps.is_empty());
    }

    #[test]
    fn queries_fold_the_same_way() {
        assert_eq!(words("  École   BUDGET "), vec!["école", "budget"]);
    }
}
