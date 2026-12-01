//! An open file's text, with a number that changes on every edit and where each line starts.
//!
//! Everything that used to compare the whole text with a copy to learn whether it changed (undo,
//! the Git gutter, the colors, the language server) compares the number instead, and the status
//! bar and gutter read the line starts rather than counting through the text every frame.

use std::ops::{Deref, Range};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use eframe::egui::{TextBuffer, text::CharIndex};

/// Edit numbers are unique across every text in the program, so a number seen for one tab is
/// never mistaken for another's, even after a tab with the same file is closed and reopened.
static NEXT: AtomicU64 = AtomicU64::new(1);

fn next() -> u64 {
    NEXT.fetch_add(1, Ordering::Relaxed)
}

pub struct Text {
    s: String,
    /// Shared so the layout code can read it while the text box holds the text.
    generation: Arc<AtomicU64>,
    /// The character index each line starts at; the first is always 0.
    starts: Vec<usize>,
    chars: usize,
    /// What changed since [`Text::take_change`] last asked, shared so the layout code can move
    /// folded lines along before the change is taken.
    change: Arc<Mutex<Option<Change>>>,
}

/// The part of a text that changed, in characters: everything before `prefix` and the last
/// `suffix` characters are as they were. Several edits merge into one span that covers them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    pub prefix: usize,
    pub suffix: usize,
    pub old_len: usize,
    pub new_len: usize,
}

impl Change {
    /// Where the changed span ended in the text before it.
    pub fn old_end(&self) -> usize {
        self.old_len - self.suffix
    }
}

impl Default for Text {
    fn default() -> Self {
        Text::new(String::new())
    }
}

impl Deref for Text {
    type Target = String;
    fn deref(&self) -> &String {
        &self.s
    }
}

impl Text {
    pub fn new(s: String) -> Text {
        let (starts, chars) = line_starts(&s);
        Text { s, generation: Arc::new(AtomicU64::new(next())), starts, chars, change: Default::default() }
    }

    /// What changed since this was last asked (None when nothing did).
    pub fn take_change(&self) -> Option<Change> {
        self.change.lock().ok()?.take()
    }

    /// What has changed and not been taken yet, as it is when read.
    pub fn change_handle(&self) -> Arc<Mutex<Option<Change>>> {
        self.change.clone()
    }

    /// Note that `removed` characters at `at` became `inserted` ones (`len` is the count before).
    fn note(&self, at: usize, removed: usize, inserted: usize, len: usize) {
        let Ok(mut c) = self.change.lock() else { return };
        let (prefix, suffix) = (at, len - at - removed);
        *c = Some(match *c {
            Some(old) => Change { prefix: old.prefix.min(prefix), suffix: old.suffix.min(suffix), old_len: old.old_len, new_len: len - removed + inserted },
            None => Change { prefix, suffix, old_len: len, new_len: len - removed + inserted },
        });
    }

    /// Note the change from `old` to the text as it is now.
    fn note_from(&self, old: &str, old_chars: usize) {
        let (at, removed, inserted) = diff(old, &self.s);
        if removed + inserted > 0 {
            self.note(at, removed, inserted, old_chars);
        }
    }

    /// The edit number: different after every change.
    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Relaxed)
    }

    /// The edit number as it is when read, for code that can't borrow the text then.
    pub fn generation_handle(&self) -> Arc<AtomicU64> {
        self.generation.clone()
    }

    pub fn set(&mut self, s: String) {
        let old = std::mem::replace(&mut self.s, s);
        let old_chars = self.chars;
        (self.starts, self.chars) = line_starts(&self.s);
        self.note_from(&old, old_chars);
        self.bump();
    }

    /// Change the text in place (the line starts are counted again afterwards).
    pub fn edit<R>(&mut self, f: impl FnOnce(&mut String) -> R) -> R {
        let (old, old_chars) = (self.s.clone(), self.chars);
        let r = f(&mut self.s);
        (self.starts, self.chars) = line_starts(&self.s);
        self.note_from(&old, old_chars);
        self.bump();
        r
    }

    pub fn replace_range(&mut self, bytes: Range<usize>, with: &str) {
        let at = self.s[..bytes.start].chars().count();
        let removed = self.s[bytes.clone()].chars().count();
        let inserted = with.chars().count();
        self.note(at, removed, inserted, self.chars);
        self.s.replace_range(bytes, with);
        // The line starts in what was replaced go; those after it move along by the difference;
        // the line breaks put in add theirs.
        let end = at + removed;
        self.starts.retain(|&s| s <= at || s > end);
        let line = self.starts.partition_point(|&s| s <= at);
        let mut tail = self.starts.split_off(line);
        tail.iter_mut().for_each(|s| *s = *s - removed + inserted);
        self.starts.extend(with.chars().enumerate().filter(|(_, ch)| *ch == '\n').map(|(i, _)| at + i + 1));
        self.starts.append(&mut tail);
        self.chars = self.chars - removed + inserted;
        self.bump();
    }

    fn bump(&mut self) {
        self.generation.store(next(), Ordering::Relaxed);
    }

    pub fn char_count(&self) -> usize {
        self.chars
    }

    pub fn line_count(&self) -> usize {
        self.starts.len()
    }

    /// The character index line `n` (from 1) starts at; the end of the text past the last line.
    pub fn line_start(&self, n: usize) -> usize {
        match n.checked_sub(1).and_then(|i| self.starts.get(i)) {
            Some(&c) => c,
            None => self.chars,
        }
    }

    /// The line and column (from 1) of character index `c`.
    pub fn line_col(&self, c: usize) -> (usize, usize) {
        let line = self.starts.partition_point(|&s| s <= c).max(1);
        (line, c - self.starts[line - 1] + 1)
    }
}

/// Where `old` and `new` differ, in characters: where the difference starts, how many
/// characters of `old` it covers and how many of `new`.
fn diff(old: &str, new: &str) -> (usize, usize, usize) {
    let (a, b) = (old.as_bytes(), new.as_bytes());
    let mut pre = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    while !old.is_char_boundary(pre) {
        pre -= 1;
    }
    let room = a.len().min(b.len()) - pre;
    let mut suf = a.iter().rev().zip(b.iter().rev()).take(room).take_while(|(x, y)| x == y).count();
    while !old.is_char_boundary(a.len() - suf) || !new.is_char_boundary(b.len() - suf) {
        suf -= 1;
    }
    (old[..pre].chars().count(), old[pre..a.len() - suf].chars().count(), new[pre..b.len() - suf].chars().count())
}

/// How many bytes `a` and `b` have the same at the start. Compared a block at a time, which is
/// many times quicker than a byte at a time on a large file.
pub fn same_start(a: &[u8], b: &[u8]) -> usize {
    let n = a.len().min(b.len());
    let mut i = 0;
    while i + 64 <= n && a[i..i + 64] == b[i..i + 64] {
        i += 64;
    }
    i + a[i..n].iter().zip(&b[i..n]).take_while(|(x, y)| x == y).count()
}

/// How many bytes `a` and `b` have the same at the end, up to `room`.
pub fn same_end(a: &[u8], b: &[u8], room: usize) -> usize {
    let n = room.min(a.len()).min(b.len());
    let (a, b) = (&a[a.len() - n..], &b[b.len() - n..]);
    let mut i = 0;
    while i + 64 <= n && a[n - i - 64..n - i] == b[n - i - 64..n - i] {
        i += 64;
    }
    i + a[..n - i].iter().rev().zip(b[..n - i].iter().rev()).take_while(|(x, y)| x == y).count()
}

/// The byte character `c` of `s` starts at (the end when there are fewer), counting a block
/// of bytes at a time.
pub fn byte_at(s: &str, c: usize) -> usize {
    let b = s.as_bytes();
    let (mut i, mut seen) = (0, 0);
    while i + 64 <= b.len() {
        // Every byte but a continuation byte (0b10xxxxxx) starts a character.
        let n = b[i..i + 64].iter().filter(|&&x| (x as i8) >= -0x40).count();
        if seen + n > c {
            break;
        }
        (i, seen) = (i + 64, seen + n);
    }
    s[i..].char_indices().nth(c - seen).map_or(s.len(), |(j, _)| i + j)
}

/// Where each line starts, and how many characters there are.
fn line_starts(s: &str) -> (Vec<usize>, usize) {
    let mut v = vec![0];
    let mut n = 0;
    for ch in s.chars() {
        n += 1;
        if ch == '\n' {
            v.push(n);
        }
    }
    (v, n)
}

/// The text box types and deletes through these, so its edits keep the line starts up to date
/// without counting the whole text again.
impl TextBuffer for Text {
    fn is_mutable(&self) -> bool {
        true
    }

    fn as_str(&self) -> &str {
        &self.s
    }

    fn insert_text(&mut self, text: &str, char_index: CharIndex) -> usize {
        let at = char_index.0.min(self.chars);
        let len = self.chars;
        let n = self.s.insert_text(text, CharIndex(at));
        self.note(at, 0, n, len);
        let line = self.starts.partition_point(|&s| s <= at);
        let mut tail = self.starts.split_off(line);
        tail.iter_mut().for_each(|s| *s += n);
        self.starts.extend(text.chars().enumerate().filter(|(_, ch)| *ch == '\n').map(|(i, _)| at + i + 1));
        self.starts.append(&mut tail);
        self.chars += n;
        self.bump();
        n
    }

    fn delete_char_range(&mut self, char_range: Range<CharIndex>) {
        let (a, b) = (char_range.start.0.min(self.chars), char_range.end.0.min(self.chars));
        self.note(a, b.saturating_sub(a), 0, self.chars);
        self.s.delete_char_range(char_range);
        let gone = b - a;
        self.starts.retain(|&s| s <= a || s > b);
        self.starts.iter_mut().filter(|s| **s > b).for_each(|s| *s -= gone);
        self.chars -= gone;
        self.bump();
    }

    fn clear(&mut self) {
        self.set(String::new());
    }

    fn replace_with(&mut self, text: &str) {
        self.set(text.to_string());
    }

    fn take(&mut self) -> String {
        let s = std::mem::take(&mut self.s);
        self.set(String::new());
        s
    }

    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<Self>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_and_deleting_keep_the_line_starts() {
        let mut t = Text::new("ab\ncd\né\n".into());
        let check = |t: &Text| assert_eq!((t.starts.clone(), t.chars), line_starts(&t.s), "{:?}", t.s);
        let g = t.generation();
        t.insert_text("x\ny", CharIndex(1));
        assert_ne!(t.generation(), g);
        check(&t);
        t.insert_text("\n\n", CharIndex(0));
        check(&t);
        t.insert_text("z", CharIndex(t.char_count()));
        check(&t);
        t.delete_char_range(CharIndex(0)..CharIndex(3));
        check(&t);
        t.delete_char_range(CharIndex(2)..CharIndex(6));
        check(&t);
        let len = t.char_count();
        t.delete_char_range(CharIndex(0)..CharIndex(len));
        check(&t);
        assert_eq!(t.line_count(), 1);
    }

    #[test]
    fn replacing_keeps_the_line_starts() {
        let mut t = Text::new("ab\ncd\né\nfg".into());
        let check = |t: &Text| assert_eq!((t.starts.clone(), t.chars), line_starts(&t.s), "{:?}", t.s);
        for (r, with) in [(1..4, "x\ny\n"), (0..0, "\n"), (3..3, "é\n"), (0..2, ""), (4..9, "z"), (0..1, "\n\n\n")] {
            let snap = |mut b: usize| {
                b = b.min(t.len());
                while !t.is_char_boundary(b) {
                    b -= 1;
                }
                b
            };
            t.replace_range(snap(r.start)..snap(r.end).max(snap(r.start)), with);
            check(&t);
        }
        let all = 0..t.len();
        t.replace_range(all, "");
        check(&t);
    }

    #[test]
    fn line_and_column() {
        let t = Text::new("ab\nçd\n".into());
        assert_eq!(t.line_col(0), (1, 1));
        assert_eq!(t.line_col(2), (1, 3));
        assert_eq!(t.line_col(3), (2, 1));
        assert_eq!(t.line_col(5), (2, 3));
        assert_eq!(t.line_col(6), (3, 1));
        assert_eq!(t.line_start(2), 3);
        assert_eq!(t.line_start(9), 6);
        assert_eq!(t.line_count(), 3);
    }

    #[test]
    fn changes_merge_into_one_span() {
        let mut t = Text::new("abc\ndef\nghi\n".into());
        assert_eq!(t.take_change(), None);
        t.insert_text("X", CharIndex(5));
        t.delete_char_range(CharIndex(9)..CharIndex(10));
        assert_eq!(t.take_change(), Some(Change { prefix: 5, suffix: 3, old_len: 12, new_len: 12 }));
        t.replace_range(0..1, "zz");
        assert_eq!(t.take_change(), Some(Change { prefix: 0, suffix: 11, old_len: 12, new_len: 13 }));
        t.set("zzbc\ndXef\ngi\n!".into());
        assert_eq!(t.take_change(), Some(Change { prefix: 10, suffix: 0, old_len: 13, new_len: 14 }));
        t.set(t.s.clone());
        assert_eq!(t.take_change(), None);
        t.edit(|s| s.insert(0, 'é'));
        assert_eq!(t.take_change(), Some(Change { prefix: 0, suffix: 14, old_len: 14, new_len: 15 }));
    }

    #[test]
    fn every_change_has_a_new_number() {
        let mut t = Text::new("a".into());
        let mut seen = vec![t.generation()];
        t.set("b".into());
        seen.push(t.generation());
        t.edit(|s| s.push('c'));
        seen.push(t.generation());
        t.replace_range(0..1, "d");
        seen.push(t.generation());
        t.replace_with("e");
        seen.push(t.generation());
        seen.dedup();
        assert_eq!(seen.len(), 5);
        assert_ne!(Text::new("a".into()).generation(), Text::new("a".into()).generation());
    }
}
