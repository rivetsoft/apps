//! An open file's syntax tree, for folding and for Expand Selection.
//!
//! The highlighter (`syntax.rs`) parses on its own and keeps no tree, so each tab in a language
//! tree-sitter knows has a thread here that keeps one. Every edit is parsed again starting from
//! the last tree, which takes milliseconds even in a large file, and the places the code folds
//! are worked out on that thread too, so a frame never waits on either.
//!
//! Folded code is kept as character ranges of the text and moved along with every edit as it
//! happens (`Text::take_change`), so typing above a fold never shows the wrong lines, even for
//! the frame before the new tree arrives. When it arrives, each fold takes the new tree's range
//! for its first line, so a fold grows and shrinks with the code in it.

use std::collections::BTreeMap;
use std::ops::{ControlFlow, Range};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use tree_sitter::{InputEdit, ParseOptions, Parser, Point, Tree};

use crate::ops::Sel;
use crate::syntax::{self, Lang, Pick};
use crate::text::{Change, Text};

/// Files bigger than this get no tree, as they get no colors.
pub const MAX_TREE: usize = 1_500_000;

/// The folds are worked out this long after the last edit: they take a walk over the whole
/// tree (most of this thread's work in a file of 20,000 lines), and only show beside the text
/// when the pointer is there.
const FOLDS_AFTER: Duration = Duration::from_millis(120);

/// A place the code folds: line `header` (from 0) stays, and lines `header + 1..=last` hide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fold {
    pub header: usize,
    pub last: usize,
}

struct Job {
    generation: u64,
    lang: Lang,
    text: String,
}

/// A tree, sent as soon as it's parsed (for the colors), and again with its folds.
struct Parsed {
    generation: u64,
    tree: Tree,
    folds: Option<Vec<Fold>>,
}

/// The thread parsing one tab; dropping it stops the thread.
struct Worker {
    tx: mpsc::Sender<Job>,
    rx: mpsc::Receiver<Parsed>,
    stop: Arc<AtomicBool>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[derive(Default)]
pub struct Structure {
    worker: Option<Worker>,
    /// The language and file name the text was last sent with, and the edit it was.
    lang: Option<Lang>,
    pick: Pick,
    name: String,
    sent: u64,
    /// The newest tree, and the edit of the text it was parsed from.
    tree: Option<(u64, Tree)>,
    /// Where the code folds, in the newest tree, in order, and the edit it was parsed from.
    pub folds: Vec<Fold>,
    folds_of: Option<u64>,
    /// Folded code: for each fold, the characters of the lines it hides, from the start of the
    /// first to the start of the line after the last. Folds inside folds stay folded when the
    /// outer one opens.
    pub folded: Vec<Range<usize>>,
    /// Expand Selection's steps, for Shrink Selection to go back through, and the selection
    /// the last step made (any other selection starts over).
    expanded: Vec<Sel>,
    expanded_to: Option<Sel>,
    /// Where the cursor was last frame, to tell which way it moved into folded lines.
    pub caret: usize,
}

impl Structure {
    /// Keep the tree up to date with `text`: move the folds along with what changed, send a new
    /// edit to be parsed, and take the newest tree when it's in.
    pub fn sync(&mut self, text: &Text, name: &str, pick: Pick, ctx: &eframe::egui::Context) {
        if let Some(c) = text.take_change() {
            self.folded = shift(&self.folded, &c);
            self.expanded_to = None;
        }
        let generation = text.generation();
        if generation == self.sent && pick == self.pick && name == self.name {
            self.receive(text);
            return;
        }
        let lang = match pick {
            Pick::Plain => None,
            Pick::Lang(l) => Some(l),
            Pick::Auto => syntax::detect(name, text),
        }
        .filter(|_| text.len() <= MAX_TREE);
        (self.pick, self.name) = (pick, name.to_string());
        if lang != self.lang {
            self.worker = None;
            self.tree = None;
            self.folds.clear();
            self.folds_of = None;
            self.lang = lang;
        }
        let Some(lang) = lang else {
            self.sent = generation;
            return;
        };
        if self.worker.is_none() {
            self.worker = spawn(ctx.clone());
        }
        if let Some(w) = &self.worker
            && w.tx.send(Job { generation, lang, text: text.to_string() }).is_ok()
        {
            self.sent = generation;
        }
        self.receive(text);
    }

    /// The newest tree and the edit of the text it was parsed from.
    pub fn tree(&self) -> Option<(u64, &Tree)> {
        self.tree.as_ref().map(|(g, t)| (*g, t))
    }

    /// Whether the tab has a tree (folding and Expand Selection work).
    pub fn active(&self) -> bool {
        self.lang.is_some()
    }

    fn receive(&mut self, text: &Text) {
        let Some(w) = &self.worker else { return };
        let arrived: Vec<Parsed> = w.rx.try_iter().collect();
        for p in arrived {
            self.take(p, text);
        }
    }

    fn take(&mut self, p: Parsed, text: &Text) {
        self.tree = Some((p.generation, p.tree));
        let Some(folds) = p.folds else { return };
        (self.folds, self.folds_of) = (folds, Some(p.generation));
        if p.generation != text.generation() {
            return;
        }
        // Each fold takes the new tree's range for its first line (the code in it may have
        // grown or shrunk); a fold whose line no longer starts one stays as it was.
        let mut folded: Vec<Range<usize>> = self
            .folded
            .iter()
            .map(|r| match self.folds.binary_search_by_key(&header_of(text, r), |f| f.header) {
                Ok(i) => range_of(text, self.folds[i]),
                Err(_) => r.clone(),
            })
            .filter(|r| r.start < r.end)
            .collect();
        folded.sort_by_key(|r| (r.start, r.end));
        folded.dedup();
        self.folded = folded;
    }

    /// The tree for the text as it is now, and its folds, waiting up to `limit` for them.
    pub fn wait(&mut self, text: &Text, name: &str, pick: Pick, ctx: &eframe::egui::Context, limit: Duration) -> Option<&Tree> {
        self.sync(text, name, pick, ctx);
        let generation = text.generation();
        let until = Instant::now() + limit;
        while self.folds_of != Some(generation) {
            let Some(left) = until.checked_duration_since(Instant::now()) else { break };
            let Some(p) = self.worker.as_ref().and_then(|w| w.rx.recv_timeout(left).ok()) else { break };
            self.take(p, text);
        }
        self.tree.as_ref().filter(|(g, _)| *g == generation).map(|(_, t)| t)
    }

    /// The folded lines, joined where they overlap (a fold inside a folded one), in order.
    pub fn hidden(&self) -> Vec<Range<usize>> {
        merged(&self.folded)
    }

    /// The folded lines moved along with what changed since `sync`, for laying out the text
    /// while the text box holds it.
    pub fn hidden_now(&self, change: Option<Change>) -> Vec<Range<usize>> {
        match change {
            Some(c) if !self.folded.is_empty() => merged(&shift(&self.folded, &c)),
            _ => self.hidden(),
        }
    }

    /// Fold or unfold the code that starts on line `header` (from 0).
    pub fn toggle(&mut self, text: &Text, header: usize) {
        let before = self.folded.len();
        self.folded.retain(|r| header_of(text, r) != header);
        if self.folded.len() == before
            && let Ok(i) = self.folds.binary_search_by_key(&header, |f| f.header)
        {
            self.fold(range_of(text, self.folds[i]));
        }
    }

    fn fold(&mut self, r: Range<usize>) {
        if r.start < r.end && !self.folded.contains(&r) {
            let at = self.folded.partition_point(|x| (x.start, x.end) < (r.start, r.end));
            self.folded.insert(at, r);
        }
    }

    /// Fold the innermost code around character `caret` that isn't folded yet.
    pub fn fold_at(&mut self, text: &Text, caret: usize) {
        let line = text.line_col(caret).0 - 1;
        let open = self.folds.iter().filter(|f| f.header <= line && line <= f.last).map(|f| range_of(text, *f)).rfind(|r| !self.folded.contains(r));
        if let Some(r) = open {
            self.fold(r);
        }
    }

    /// Unfold the code folded under the line with character `caret`.
    pub fn unfold_at(&mut self, text: &Text, caret: usize) {
        let line = text.line_col(caret).0 - 1;
        self.folded.retain(|r| header_of(text, r) != line);
    }

    pub fn fold_all(&mut self, text: &Text) {
        let all: Vec<Range<usize>> = self.folds.iter().map(|f| range_of(text, *f)).collect();
        for r in all {
            self.fold(r);
        }
    }

    pub fn unfold_all(&mut self) {
        self.folded.clear();
    }

    /// Unfold whatever hides character `c` (a search result, a definition, a line gone to).
    pub fn reveal(&mut self, c: usize) {
        self.folded.retain(|r| !r.contains(&c));
    }

    /// Where the cursor goes when it moved from `from` into folded lines at `to`: past them
    /// when it moved down or right, to the end of the line above them when it moved up or left.
    /// `column` places it on that line as far across as it was (for Up and Down). None when `to`
    /// isn't folded.
    pub fn step_over(&self, from: usize, to: usize, chars: usize, column: impl Fn(usize) -> usize) -> Option<usize> {
        let hidden = self.hidden();
        let r = hidden.iter().find(|r| r.contains(&to))?;
        let down = to > from && r.end < chars;
        let next = if down { r.end } else { r.start.saturating_sub(1) };
        // One character along (Left or Right) lands at the very edge; further is Up or Down.
        Some(if from.abs_diff(to) <= 1 { next } else { column(next) })
    }

    /// Expand Selection: from `sel` to the smallest piece of code around it.
    pub fn expand(&mut self, text: &Text, name: &str, pick: Pick, ctx: &eframe::egui::Context, sel: Sel) -> Option<Sel> {
        if self.expanded_to != Some(sel) {
            self.expanded.clear();
        }
        let tree = self.wait(text, name, pick, ctx, Duration::from_millis(400))?;
        let (lo, hi) = (byte_of(text, sel.lo()), byte_of(text, sel.hi()));
        let mut node = tree.root_node().descendant_for_byte_range(lo, hi)?;
        while node.start_byte() == lo && node.end_byte() == hi {
            node = node.parent()?;
        }
        let next = Sel::new(char_of(text, node.start_byte()), char_of(text, node.end_byte()));
        self.expanded.push(sel);
        self.expanded_to = Some(next);
        Some(next)
    }

    /// Shrink Selection: back to the selection before the last Expand Selection.
    pub fn shrink(&mut self, sel: Sel) -> Option<Sel> {
        if self.expanded_to != Some(sel) {
            self.expanded.clear();
            self.expanded_to = None;
            return None;
        }
        let back = self.expanded.pop()?;
        self.expanded_to = (!self.expanded.is_empty()).then_some(back);
        Some(back)
    }
}

/// The line (from 0) a folded range hangs from: the one before its first.
fn header_of(text: &Text, r: &Range<usize>) -> usize {
    text.line_col(r.start.saturating_sub(1)).0 - 1
}

/// The characters a fold hides.
fn range_of(text: &Text, f: Fold) -> Range<usize> {
    text.line_start(f.header + 2)..text.line_start(f.last + 2)
}

fn byte_of(text: &str, c: usize) -> usize {
    text.char_indices().nth(c).map(|(i, _)| i).unwrap_or(text.len())
}

fn char_of(text: &str, b: usize) -> usize {
    text[..b.min(text.len())].chars().count()
}

/// Folded ranges after a change: those before it stay, those after it move with it, and those
/// it touched open (their lines aren't what was folded any more). Typing at the very start of
/// a fold's first line moves the fold along; deleting up to it (the line break above) opens it.
fn shift(folded: &[Range<usize>], c: &Change) -> Vec<Range<usize>> {
    let end = c.old_end();
    folded
        .iter()
        .filter_map(|r| {
            if r.end <= c.prefix {
                Some(r.clone())
            } else if end < r.start || (end == r.start && c.prefix == end) {
                Some(r.start + c.new_len - c.old_len..r.end + c.new_len - c.old_len)
            } else {
                None
            }
        })
        .collect()
}

/// Ranges in order with the overlapping ones joined.
fn merged(ranges: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut v: Vec<Range<usize>> = ranges.to_vec();
    v.sort_by_key(|r| r.start);
    let mut out: Vec<Range<usize>> = Vec::with_capacity(v.len());
    for r in v {
        match out.last_mut() {
            Some(last) if r.start <= last.end => last.end = last.end.max(r.end),
            _ => out.push(r),
        }
    }
    out
}

fn spawn(ctx: eframe::egui::Context) -> Option<Worker> {
    let (tx, jobs) = mpsc::channel::<Job>();
    let (done, rx) = mpsc::channel();
    let stop = Arc::new(AtomicBool::new(false));
    let halt = stop.clone();
    std::thread::Builder::new()
        .name("rivet-edit-tree".into())
        .spawn(move || {
            let mut parser = Parser::new();
            let mut last: Option<(Lang, String, Tree)> = None;
            // An edit that came in while the last one's folds were waiting their turn.
            let mut next: Option<Job> = None;
            loop {
                let mut job = match next.take() {
                    Some(job) => job,
                    None => match jobs.recv() {
                        Ok(job) => job,
                        Err(_) => return,
                    },
                };
                // Only the newest text matters.
                while let Ok(newer) = jobs.try_recv() {
                    job = newer;
                }
                let old = match last.take() {
                    Some((lang, text, mut tree)) if lang == job.lang => {
                        tree.edit(&edit_between(&text, &job.text));
                        Some(tree)
                    }
                    _ => {
                        if parser.set_language(&job.lang.grammar()).is_err() {
                            continue;
                        }
                        None
                    }
                };
                let bytes = job.text.as_bytes();
                let mut halted = |_: &tree_sitter::ParseState| if halt.load(Ordering::Relaxed) { ControlFlow::Break(()) } else { ControlFlow::Continue(()) };
                let Some(tree) = parser.parse_with_options(&mut |i, _| &bytes[i.min(bytes.len())..], old.as_ref(), Some(ParseOptions::new().progress_callback(&mut halted))) else {
                    if halt.load(Ordering::Relaxed) {
                        return;
                    }
                    parser.reset();
                    continue;
                };
                // The tree first, for the colors; the folds take a pass over the whole text.
                if done.send(Parsed { generation: job.generation, tree: tree.clone(), folds: None }).is_err() {
                    return;
                }
                ctx.request_repaint();
                // So not after every key while someone types: once the typing pauses.
                match jobs.recv_timeout(FOLDS_AFTER) {
                    Ok(newer) => {
                        next = Some(newer);
                        last = Some((job.lang, job.text, tree));
                        continue;
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                }
                let folds = fold_points(&tree, &job.text);
                if done.send(Parsed { generation: job.generation, tree: tree.clone(), folds: Some(folds) }).is_err() {
                    return;
                }
                ctx.request_repaint();
                last = Some((job.lang, job.text, tree));
            }
        })
        .ok()?;
    Some(Worker { tx, rx, stop })
}

/// The one edit that turns `old` into `new`: what differs between what's the same at the start
/// and what's the same at the end.
fn edit_between(old: &str, new: &str) -> InputEdit {
    let (a, b) = (old.as_bytes(), new.as_bytes());
    let pre = crate::text::same_start(a, b);
    let suf = crate::text::same_end(a, b, a.len().min(b.len()) - pre);
    let point = |s: &[u8], at: usize| {
        let row = s[..at].iter().filter(|c| **c == b'\n').count();
        let column = at - s[..at].iter().rposition(|c| *c == b'\n').map(|i| i + 1).unwrap_or(0);
        Point { row, column }
    };
    InputEdit { start_byte: pre, old_end_byte: a.len() - suf, new_end_byte: b.len() - suf, start_position: point(a, pre), old_end_position: point(a, a.len() - suf), new_end_position: point(b, b.len() - suf) }
}

/// Where the code folds: every piece of code over more than one line folds from its first
/// line. The lines it hides stop before the code comes back to the first line's indentation
/// (a closing brace, `} else {`, Python's `else:`). When that's the very next line and the first
/// line opens a bracket (a C or Go `switch` with its `case`s level with it, a namespace), they
/// run to the end, short of a closing line. Where several pieces start on one line, the one
/// hiding the most wins.
pub fn fold_points(tree: &Tree, text: &str) -> Vec<Fold> {
    let bytes = text.as_bytes();
    let mut starts = vec![0];
    starts.extend(bytes.iter().enumerate().filter(|(_, c)| **c == b'\n').map(|(i, _)| i + 1));
    // Each line's indentation (None for a blank line), and whether it ends opening a bracket.
    let lines: Vec<(Option<usize>, bool)> = (0..starts.len())
        .map(|row| {
            let end = starts.get(row + 1).map(|e| e - 1).unwrap_or(bytes.len());
            let line = &bytes[starts[row]..end];
            let width = line.iter().take_while(|c| **c == b' ' || **c == b'\t').map(|c| if *c == b'\t' { 4 } else { 1 }).sum();
            let opens = line.iter().rev().find(|c| !c.is_ascii_whitespace()).is_some_and(|c| matches!(c, b'{' | b'[' | b'('));
            (line.iter().any(|c| !c.is_ascii_whitespace()).then_some(width), opens)
        })
        .collect();
    let indent = |r: usize| lines[r].0;
    let mut best: BTreeMap<usize, usize> = BTreeMap::new();
    let mut cursor = tree.walk();
    let mut depth = 0usize;
    'walk: loop {
        let node = cursor.node();
        let (s, e) = (node.start_position(), node.end_position());
        let multi = e.row > s.row;
        if multi && depth > 0 {
            let h = s.row;
            let end = if e.column == 0 { e.row - 1 } else { e.row }.min(lines.len() - 1);
            let level = indent(h).unwrap_or(0);
            let back = |r: usize| indent(r).is_some_and(|i| i <= level);
            let mut last = (h + 1..=end).find(|r| back(*r)).map(|r| r - 1).unwrap_or(end);
            while last > h && indent(last).is_none() {
                last -= 1;
            }
            if last == h && lines[h].1 {
                last = if back(end) { end - 1 } else { end };
                while last > h && indent(last).is_none() {
                    last -= 1;
                }
            }
            if last > h {
                let b = best.entry(h).or_insert(last);
                *b = (*b).max(last);
            }
        }
        if multi && cursor.goto_first_child() {
            depth += 1;
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                continue 'walk;
            }
            if !cursor.goto_parent() {
                break 'walk;
            }
            depth -= 1;
        }
    }
    best.into_iter().map(|(header, last)| Fold { header, last }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(lang: Lang, text: &str) -> Tree {
        let mut p = Parser::new();
        p.set_language(&lang.grammar()).unwrap();
        p.parse(text, None).unwrap()
    }

    fn folds(lang: Lang, text: &str) -> Vec<(usize, usize)> {
        fold_points(&parse(lang, text), text).into_iter().map(|f| (f.header, f.last)).collect()
    }

    #[test]
    fn folds_from_the_tree() {
        let rust = "fn main() {\n    if a {\n        b();\n    } else {\n        c();\n    }\n}\n\nfn f(\n    x: i32,\n) -> i32 {\n    x\n}\n";
        // The body (the closing brace stays), the if's branch and the else's, the parameters and
        // the second body.
        assert_eq!(folds(Lang::Rust, rust), vec![(0, 5), (1, 2), (3, 4), (8, 9), (10, 11)]);
        let python = "def f(a,\n      b):\n    x = 1\n    if x:\n        y()\n    else:\n        z()\n";
        assert_eq!(folds(Lang::Python, python), vec![(0, 6), (3, 4), (5, 6)]);
        let go = "package main\n\nfunc f(x int) {\n\tswitch x {\n\tcase 1:\n\t\tg()\n\t}\n}\n";
        assert_eq!(folds(Lang::Go, go), vec![(2, 6), (3, 5), (4, 5)]);
        let cpp = "namespace a {\n\nclass B {\npublic:\n  int f() const {\n    return 0;\n  }\n};\n\n}\n";
        assert_eq!(folds(Lang::Cpp, cpp), vec![(0, 7), (2, 6), (4, 5)]);
        assert_eq!(folds(Lang::Json, "{\n  \"a\": [\n    1\n  ]\n}\n"), vec![(0, 3), (1, 2)]);
    }

    #[test]
    fn folds_move_with_edits_and_open_when_touched() {
        let folded = vec![10..20, 30..40];
        let c = |prefix, suffix, old_len, new_len| Change { prefix, suffix, old_len, new_len };
        // Typing above both moves them; inside the first opens it; after both leaves them.
        assert_eq!(shift(&folded, &c(2, 48, 50, 53)), vec![13..23, 33..43]);
        assert_eq!(shift(&folded, &c(12, 37, 50, 51)), vec![31..41]);
        assert_eq!(shift(&folded, &c(45, 5, 50, 49)), folded);
        // At the end of the line above: moves. Deleting that line break: opens.
        assert_eq!(shift(&folded, &c(9, 41, 50, 52)), vec![12..22, 32..42]);
        assert_eq!(shift(&folded, &c(9, 40, 50, 49)), vec![29..39]);
        assert_eq!(merged(&[5..9, 0..3, 2..4, 6..7]), vec![0..4, 5..9]);
    }

    #[test]
    fn edits_tell_the_tree_where_the_text_changed() {
        let e = edit_between("ab\ncd\nef", "ab\ncXYd\nef");
        assert_eq!((e.start_byte, e.old_end_byte, e.new_end_byte), (4, 4, 6));
        assert_eq!((e.start_position, e.new_end_position), (Point { row: 1, column: 1 }, Point { row: 1, column: 3 }));
        let old = "fn a() {}\n";
        let new = "fn a() {\n    b();\n}\n";
        let mut tree = parse(Lang::Rust, old);
        tree.edit(&edit_between(old, new));
        let mut p = Parser::new();
        p.set_language(&Lang::Rust.grammar()).unwrap();
        let again = p.parse(new, Some(&tree)).unwrap();
        assert_eq!(again.root_node().to_sexp(), parse(Lang::Rust, new).root_node().to_sexp());
    }
}
