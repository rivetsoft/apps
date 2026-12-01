//! The words of a file, for suggestions when there's no language server (or it has none). Each
//! edit updates them from the few words around it, so a suggestion never reads through the
//! whole file. A large file's words are first counted on another thread.

use std::collections::BTreeMap;
use std::sync::mpsc;

/// Files up to this size have their words counted at once, on the frame that first asks.
const COUNT_NOW: usize = 256 << 10;

/// Every word, keyed by its lowercase form (to match what's typed in any case) and then by
/// itself, with how many times it's in the file.
type Counts = BTreeMap<(Box<str>, Box<str>), u32>;

#[derive(Default)]
pub struct Words {
    counts: Counts,
    state: State,
}

#[derive(Default)]
enum State {
    /// Not counted, or counted for a text that has since changed in ways not followed.
    #[default]
    Stale,
    /// Being counted on another thread from the text as it was; the edits since wait here as
    /// the words they took away and put in.
    Counting(mpsc::Receiver<Counts>, Vec<(String, String)>),
    Ready,
}

pub fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn each_word(s: &str, mut f: impl FnMut(&str)) {
    for w in s.split(|c: char| !is_word(c)).filter(|w| !w.is_empty()) {
        f(w);
    }
}

fn key(w: &str) -> (Box<str>, Box<str>) {
    (w.chars().flat_map(char::to_lowercase).collect::<String>().into(), w.into())
}

fn count(s: &str) -> Counts {
    let mut c = Counts::new();
    each_word(s, |w| *c.entry(key(w)).or_default() += 1);
    c
}

impl Words {
    /// The text changed at byte `at`: `removed` gave way to what's now `text[at..at + inserted]`.
    pub fn edit(&mut self, text: &str, at: usize, removed: &str, inserted: usize) {
        if matches!(self.state, State::Stale) {
            return;
        }
        // Out to the edges of the words the edit touches, which may have grown, shrunk, split
        // or joined.
        let end = at + inserted;
        let ws = text[..at].char_indices().rev().take_while(|(_, c)| is_word(*c)).last().map_or(at, |(i, _)| i);
        let we = text[end..].char_indices().find(|(_, c)| !is_word(*c)).map_or(text.len(), |(i, _)| end + i);
        let old = format!("{}{removed}{}", &text[ws..at], &text[end..we]);
        let new = text[ws..we].to_string();
        match &mut self.state {
            State::Counting(_, queued) => queued.push((old, new)),
            _ => self.apply(&old, &new),
        }
    }

    fn apply(&mut self, old: &str, new: &str) {
        each_word(old, |w| {
            let k = key(w);
            if let Some(n) = self.counts.get_mut(&k) {
                *n -= 1;
                if *n == 0 {
                    self.counts.remove(&k);
                }
            }
        });
        each_word(new, |w| *self.counts.entry(key(w)).or_default() += 1);
    }

    /// The text changed in ways not followed (an undo, a reload): count again when next asked.
    pub fn forget(&mut self) {
        (self.counts, self.state) = (Counts::new(), State::Stale);
    }

    /// Whether the words are counted, starting the count (with `text` as it is now) if not.
    fn ready(&mut self, text: &str) -> bool {
        if let State::Counting(rx, _) = &self.state {
            let Ok(counts) = rx.try_recv() else { return false };
            let State::Counting(_, queued) = std::mem::replace(&mut self.state, State::Ready) else { unreachable!() };
            self.counts = counts;
            for (old, new) in queued {
                self.apply(&old, &new);
            }
        }
        if matches!(self.state, State::Stale) {
            if text.len() <= COUNT_NOW {
                (self.counts, self.state) = (count(text), State::Ready);
            } else {
                let (tx, rx) = mpsc::channel();
                let text = text.to_string();
                let started = std::thread::Builder::new().name("rivet-edit-words".into()).spawn(move || {
                    let _ = tx.send(count(&text));
                });
                if started.is_ok() {
                    self.state = State::Counting(rx, Vec::new());
                }
                return false;
            }
        }
        matches!(self.state, State::Ready)
    }

    /// Whether the words are being counted on another thread, so suggestions from them are
    /// still to come.
    pub fn counting(&self) -> bool {
        matches!(self.state, State::Counting(..))
    }

    /// The words that start with `prefix` (in any case) and are longer than it, not counting
    /// `typing` (the word at the cursor) once; at most `max`. None while a large file's words
    /// are still being counted (`text` is the file as it is now).
    pub fn starting(&mut self, text: &str, prefix: &str, typing: &str, max: usize) -> Option<Vec<String>> {
        if !self.ready(text) {
            return None;
        }
        let lower: String = prefix.chars().flat_map(char::to_lowercase).collect();
        let from: (Box<str>, Box<str>) = (lower.as_str().into(), "".into());
        let out = self.counts.range(from..).take_while(|((l, _), _)| l.starts_with(lower.as_str())).filter(|((_, w), n)| w.len() > prefix.len() && !w.starts_with(|c: char| c.is_ascii_digit()) && (**n > 1 || &**w != typing)).take(max).map(|((_, w), _)| w.to_string()).collect();
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn starting(w: &mut Words, text: &str, prefix: &str, typing: &str) -> Vec<String> {
        w.starting(text, prefix, typing, 200).unwrap()
    }

    #[test]
    fn words_that_start_with_what_is_typed() {
        let mut w = Words::default();
        assert_eq!(starting(&mut w, "counts count_words cou counts Countdown 2cool", "cou", "cou"), ["count_words", "Countdown", "counts"]);
        // The word being typed is left out unless it's somewhere else too.
        let mut w = Words::default();
        assert_eq!(starting(&mut w, "abcd xy", "ab", "abcd"), Vec::<String>::new());
        let mut w = Words::default();
        assert_eq!(starting(&mut w, "abcd abcd", "ab", "abcd"), ["abcd"]);
    }

    /// After any edit the words are what counting the new text from scratch gives.
    #[test]
    fn edits_keep_the_words_in_step() {
        let mut text = String::from("let alpha = beta;\nfn gamma() { alpha }\n");
        let mut w = Words::default();
        assert!(w.ready(&text));
        for (at, removed, with) in [(4, 5, "alphabet"), (0, 0, "x"), (10, 3, ""), (13, 2, "e d"), (5, 0, "\n"), (0, 6, "omega_"), (12, 0, " "), (0, 1, "")] {
            let at = at.min(text.len());
            let end = (at + removed).min(text.len());
            let gone = text[at..end].to_string();
            text.replace_range(at..end, with);
            w.edit(&text, at, &gone, with.len());
            assert_eq!(w.counts, count(&text), "after putting {with:?} at {at}: {text:?}");
        }
    }

    #[test]
    fn a_large_file_is_counted_on_another_thread() {
        let mut text = "word_one word_two\n".repeat(COUNT_NOW / 10);
        let mut w = Words::default();
        assert_eq!(w.starting(&text, "wo", "", 10), None);
        // An edit made while it's counted is applied once the count is in.
        text.insert_str(0, "wonder ");
        w.edit(&text, 0, "", 7);
        let found = loop {
            if let Some(v) = w.starting(&text, "wo", "", 10) {
                break v;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        assert_eq!(found, ["wonder", "word_one", "word_two"]);
    }
}
