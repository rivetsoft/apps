//! Answering a query: every word of it must be in a file's name or its text, capitals and
//! line ends aside. Files whose names hold the words come first, then the ones that hold them
//! as typed, newest first; each comes with a few words from around the first match.

use memchr::memmem::Finder;

use crate::store::Store;

/// A file a query found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hit {
    pub path: String,
    /// Words from the file around the first match, or empty when only its name matched.
    pub snippet: String,
    /// The matches in the snippet, as byte ranges.
    pub marks: Vec<(usize, usize)>,
    /// The matches in the file's name, as byte ranges.
    pub name_marks: Vec<(usize, usize)>,
}

/// Letters before and after a match in its snippet.
const BEFORE: usize = 28;
const AFTER: usize = 96;

/// The shortest query answered: two letters, or one that isn't ASCII (a Chinese word).
pub fn worth_asking(query: &str) -> bool {
    let q = query.trim();
    q.chars().count() >= 2 || !q.is_ascii()
}

/// The `limit` best files for `query`. `stop` is asked now and then whether to give up (a
/// newer query is waiting).
pub fn search(store: &Store, query: &str, limit: usize, stop: &dyn Fn() -> bool) -> Vec<Hit> {
    let words = crate::fold::words(query);
    if words.is_empty() || !worth_asking(query) {
        return Vec::new();
    }
    let whole = words.join(" ");
    let finders: Vec<Finder> = words.iter().map(|w| Finder::new(w.as_bytes())).collect();
    let phrase = Finder::new(whole.as_bytes());
    // (score, mtime, index among the docs, where the first match is in the text)
    let mut found: Vec<(u32, i64, usize, Option<usize>)> = Vec::new();
    let mut name = String::new();
    for (k, (doc, text, _)) in store.docs().enumerate() {
        if k % 512 == 511 && stop() {
            return Vec::new();
        }
        name.clear();
        name.push_str(&crate::fold::fold(file_name(&doc.path), usize::MAX).0);
        let (mut in_name, mut all) = (0, true);
        for f in &finders {
            if f.find(name.as_bytes()).is_some() {
                in_name += 1;
            } else if f.find(text.as_bytes()).is_none() {
                all = false;
                break;
            }
        }
        if !all {
            continue;
        }
        let at = phrase.find(text.as_bytes());
        let score = if in_name == words.len() {
            3 + u32::from(name.starts_with(&whole))
        } else if at.is_some() {
            2
        } else {
            1
        };
        found.push((score, doc.mtime, k, at.or_else(|| finders.iter().find_map(|f| f.find(text.as_bytes())))));
    }
    found.sort_by_key(|a| std::cmp::Reverse((a.0, a.1)));
    found.truncate(limit);
    let mut hits: Vec<(usize, Hit)> = Vec::new();
    let wanted: std::collections::HashMap<usize, Option<usize>> = found.iter().map(|f| (f.2, f.3)).collect();
    for (k, (doc, text, caps)) in store.docs().enumerate() {
        let Some(at) = wanted.get(&k) else { continue };
        let folded_name = crate::fold::fold(file_name(&doc.path), usize::MAX).0;
        let name_marks = marks(&folded_name, &finders, &words);
        let (snippet, marks) = match at {
            Some(at) => snippet(text, caps, *at, &finders, &words),
            None => (String::new(), Vec::new()),
        };
        hits.push((k, Hit { path: doc.path.to_string(), snippet, marks, name_marks }));
    }
    found.iter().filter_map(|f| hits.iter().find(|(k, _)| *k == f.2).map(|(_, h)| h.clone())).collect()
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Where the words are in `text`, in order, without overlaps.
fn marks(text: &str, finders: &[Finder], words: &[String]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (f, w) in finders.iter().zip(words) {
        out.extend(f.find_iter(text.as_bytes()).map(|a| (a, a + w.len())));
    }
    out.sort();
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (a, b) in out {
        match merged.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => merged.push((a, b)),
        }
    }
    merged
}

/// The words around the match at `at`, with their capitals back, cut at word ends where it
/// can be, and where the query's words are in them.
fn snippet(text: &str, caps: &[u8], at: usize, finders: &[Finder], words: &[String]) -> (String, Vec<(usize, usize)>) {
    let back = |n: usize, mut i: usize| {
        let mut left = n;
        while i > 0 && left > 0 {
            i -= 1;
            while !text.is_char_boundary(i) {
                i -= 1;
            }
            left -= 1;
        }
        i
    };
    let forth = |n: usize, i: usize| text[i..].char_indices().nth(n).map_or(text.len(), |(k, _)| i + k);
    let (mut from, mut to) = (back(BEFORE, at), forth(AFTER, at));
    // Start after a space and end before one, when there is one near.
    if from > 0
        && let Some(sp) = text[from..at].find(' ')
    {
        from += sp + 1;
    }
    if to < text.len()
        && let Some(sp) = text[at..to].rfind(' ').filter(|sp| *sp > (to - at) / 2)
    {
        to = at + sp;
    }
    let part = &text[from..to];
    let found = marks(part, finders, words);
    let shown = crate::fold::restore(text, caps, from, to);
    let lead = if from > 0 { "…" } else { "" };
    let tail = if to < text.len() { "…" } else { "" };
    // Restoring capitals keeps every letter's length, so the marks still fit.
    let marks = found.into_iter().map(|(a, b)| (a + lead.len(), b + lead.len())).collect();
    (format!("{lead}{shown}{tail}"), marks)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(name: &str, files: &[(&str, i64, &str)]) -> (Store, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("rivet-search-query-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut s = Store::open(&dir).unwrap();
        for (path, mtime, text) in files {
            let (f, caps) = crate::fold::fold(text, usize::MAX);
            s.put(path, *mtime, text.len() as u64, &f, &caps).unwrap();
        }
        s.remap();
        (s, dir)
    }

    #[test]
    fn finds_by_name_and_by_what_is_inside() {
        let (s, dir) = store(
            "find",
            &[
                ("/d/Budget 2026.ods", 5, "Rent Groceries Savings"),
                ("/d/minutes.md", 9, "The committee met on Tuesday.\nThe Quarterly BUDGET was approved after a long talk about the roof and the cost of mending it before the winter comes."),
                ("/d/old minutes.md", 3, "budget, then quarterly figures"),
                ("/d/東京.txt", 1, "東京タワーの写真をまとめる"),
                ("/d/recipe.txt", 2, "flour, sugar, eggs"),
            ],
        );
        let never = || false;
        let hits = search(&s, "budget", 10, &never);
        assert_eq!(hits.iter().map(|h| h.path.as_str()).collect::<Vec<_>>(), ["/d/Budget 2026.ods", "/d/minutes.md", "/d/old minutes.md"]);
        assert_eq!(hits[0].name_marks, [(0, 6)]);
        assert!(hits[0].snippet.is_empty());
        let h = &hits[1];
        assert!(h.snippet.starts_with('…') && h.snippet.contains("The Quarterly BUDGET was approved"), "{}", h.snippet);
        assert_eq!(h.marks.len(), 1);
        assert_eq!(&h.snippet[h.marks[0].0..h.marks[0].1], "BUDGET");
        // The words as typed before the same words apart, whatever their dates.
        let hits = search(&s, "Quarterly budget", 10, &never);
        assert_eq!(hits.iter().map(|h| h.path.as_str()).collect::<Vec<_>>(), ["/d/minutes.md", "/d/old minutes.md"]);
        assert_eq!(hits[0].marks.iter().map(|(a, b)| &hits[0].snippet[*a..*b]).collect::<Vec<_>>(), ["Quarterly", "BUDGET"]);
        // A word in the name and another inside.
        assert_eq!(search(&s, "2026 savings", 10, &never).len(), 1);
        assert_eq!(search(&s, "タワー", 10, &never)[0].path, "/d/東京.txt");
        assert_eq!(search(&s, "京", 10, &never).len(), 1);
        assert!(search(&s, "b", 10, &never).is_empty());
        assert!(search(&s, "zebra", 10, &never).is_empty());
        assert!(search(&s, "budget", 10, &|| true).len() == 3, "too few files to be asked");
        assert_eq!(search(&s, "budget", 1, &never).len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }
}
