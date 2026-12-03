//! How a note and its conflict copy compare, for resolving one: whether nothing would be lost
//! by keeping one of them, and otherwise the blocks where they differ, to choose from.

use crate::{holds, lines, matches, push, same_lines};
use std::ops::Range;

/// How two texts stand to each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    /// They read the same, line endings and trailing spaces aside.
    Same,
    /// The first has every line of the second, and more.
    FirstHasAll,
    /// The second has every line of the first, and more.
    SecondHasAll,
    /// Each has lines the other doesn't.
    Differ,
}

pub fn relation(first: &str, second: &str) -> Relation {
    let (a, b) = (lines(first), lines(second));
    if same_lines(&a, &b) {
        Relation::Same
    } else if holds(&a, &b) {
        Relation::FirstHasAll
    } else if holds(&b, &a) {
        Relation::SecondHasAll
    } else {
        Relation::Differ
    }
}

/// A run of lines the two texts share, or a run where they differ: the lines of each, by their
/// place in `lines` of the text. Either side of a differing block can be empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub same: bool,
    pub first: Range<usize>,
    pub second: Range<usize>,
}

/// The two texts as blocks, in order. Texts too long to line up are one differing block.
pub fn blocks(first: &str, second: &str) -> Vec<Block> {
    let (a, b) = (lines(first), lines(second));
    let Some(m) = matches(&a, &b) else { return vec![Block { same: false, first: 0..a.len(), second: 0..b.len() }] };
    let mut out: Vec<Block> = Vec::new();
    let (mut i, mut j) = (0, 0);
    for (k, at) in m.iter().enumerate().filter_map(|(k, at)| at.map(|at| (k, at))).chain([(a.len(), b.len())]) {
        if k > i || at > j {
            out.push(Block { same: false, first: i..k, second: j..at });
        }
        if k < a.len() {
            match out.last_mut().filter(|l| l.same) {
                Some(l) => (l.first.end, l.second.end) = (k + 1, at + 1),
                None => out.push(Block { same: true, first: k..k + 1, second: at..at + 1 }),
            }
        }
        (i, j) = (k + 1, at + 1);
    }
    out
}

/// Which side of a differing block to keep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    First,
    Second,
    /// The first's lines, then the second's.
    Both,
}

/// The text made by keeping a side of each differing block, in order; shared lines are the
/// first's. `picks` has one choice per differing block.
pub fn picked(first: &str, second: &str, blocks: &[Block], picks: &[Pick]) -> String {
    let (a, b) = (lines(first), lines(second));
    let mut out = String::with_capacity(first.len().max(second.len()));
    let mut picks = picks.iter();
    for block in blocks {
        let pick = if block.same { Pick::First } else { picks.next().copied().unwrap_or(Pick::First) };
        if pick != Pick::Second {
            a[block.first.clone()].iter().for_each(|l| push(&mut out, l));
        }
        if pick != Pick::First {
            b[block.second.clone()].iter().for_each(|l| push(&mut out, l));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_texts_are_the_same_or_one_has_all_of_the_other_or_they_differ() {
        assert_eq!(relation("a\nb\n", "a\r\nb \n\n"), Relation::Same);
        assert_eq!(relation("a\nb\nc\n", "a\nc\n"), Relation::FirstHasAll);
        assert_eq!(relation("a\nc\n", "a\nb\nc\n"), Relation::SecondHasAll);
        assert_eq!(relation("a\nb\n", "a\nB\n"), Relation::Differ);
        assert_eq!(relation("", "a\n"), Relation::SecondHasAll);
    }

    #[test]
    fn differing_blocks_sit_between_the_shared_lines() {
        let (a, b) = ("# Q1\nShip sync\nThen the merge\n", "# Q1\nShip sync by Friday\nThen the merge\nThen settings\n");
        let got = blocks(a, b);
        let block = |same, first, second| Block { same, first, second };
        assert_eq!(got, vec![block(true, 0..1, 0..1), block(false, 1..2, 1..2), block(true, 2..3, 2..3), block(false, 3..3, 3..4)]);
        assert_eq!(picked(a, b, &got, &[Pick::First, Pick::First]), a);
        assert_eq!(picked(a, b, &got, &[Pick::Second, Pick::Second]), b);
        assert_eq!(picked(a, b, &got, &[Pick::First, Pick::Second]), "# Q1\nShip sync\nThen the merge\nThen settings\n");
        assert_eq!(picked(a, b, &got, &[Pick::Both, Pick::First]), "# Q1\nShip sync\nShip sync by Friday\nThen the merge\n");
        // Nothing shared, and nothing at all.
        assert_eq!(blocks("a\n", "b\n"), vec![block(false, 0..1, 0..1)]);
        assert_eq!(blocks("", ""), vec![]);
        assert_eq!(blocks("a\nb\n", "a\nb\n"), vec![block(true, 0..2, 0..2)]);
    }
}
