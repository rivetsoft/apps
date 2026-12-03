//! The line merge for a note changed on two devices since they last synced. Each side's changes
//! to the version both started from are kept unless they change the same lines differently;
//! then there's no merge, and the device keeps both copies.

use crate::{holds, key, lines, matches, push, same_lines};
use std::ops::Range;

/// A stretch of the base one side changed: the base's lines, and that side's lines in their place.
struct Hunk {
    was: Range<usize>,
    now: Range<usize>,
}

/// The stretches of `o` that `a` changed, in order, from how their lines match.
fn hunks(o: usize, a: usize, m: &[Option<usize>]) -> Vec<Hunk> {
    let mut out = Vec::new();
    let (mut i, mut j) = (0, 0);
    for (k, at) in m.iter().enumerate().filter_map(|(k, at)| at.map(|at| (k, at))).chain([(o, a)]) {
        if k > i || at > j {
            out.push(Hunk { was: i..k, now: j..at });
        }
        (i, j) = (k + 1, at + 1);
    }
    out
}

/// Merges `ours` and `theirs`, both made from `base`, or None when they changed the same
/// lines differently. Changes to lines next to each other both stay. Lines both added at the
/// same place both stay, ours first, unless one side's lines hold the other's, which are kept
/// once. A line that differs only in its ending or trailing spaces isn't a change to merge: it
/// stays as ours has it, or as theirs when only theirs touched it.
pub fn merge3<'a>(base: &'a str, ours: &'a str, theirs: &'a str) -> Option<String> {
    let (o, a, b) = (lines(base), lines(ours), lines(theirs));
    let (ma, mb) = (matches(&o, &a)?, matches(&o, &b)?);
    let (ha, hb) = (hunks(o.len(), a.len(), &ma), hunks(o.len(), b.len(), &mb));
    let (mut ha, mut hb) = (ha.into_iter().peekable(), hb.into_iter().peekable());
    let mut out = String::with_capacity(ours.len().max(theirs.len()));
    let mut at = 0;
    // The base's lines neither side changed, up to a stretch one did.
    let kept = |out: &mut String, from: usize, to: usize| {
        for i in from..to {
            let (la, lb) = (a[ma[i].expect("a line ours kept")], b[mb[i].expect("a line theirs kept")]);
            let text = |l: &'a str| l.trim_end_matches(['\n', '\r']);
            push(out, if la == o[i] && text(la) != text(lb) { lb } else { la });
        }
    };
    loop {
        let (x, y) = match (ha.peek(), hb.peek()) {
            (None, None) => break,
            (Some(_), None) => (ha.next(), None),
            (None, Some(_)) => (None, hb.next()),
            (Some(x), Some(y)) if x.was == y.was => (ha.next(), hb.next()),
            (Some(x), Some(y)) if x.was.end <= y.was.start => (ha.next(), None),
            (Some(x), Some(y)) if y.was.end <= x.was.start => (None, hb.next()),
            // They overlap without being the same stretch.
            _ => return None,
        };
        let was = x.as_ref().or(y.as_ref()).expect("a stretch").was.clone();
        kept(&mut out, at, was.start);
        at = was.end;
        let (mine, other) = (x.map(|h| &a[h.now]), y.map(|h| &b[h.now]));
        match (mine, other) {
            (Some(l), None) | (None, Some(l)) => l.iter().for_each(|l| push(&mut out, l)),
            (Some(mine), Some(other)) => {
                let same = mine.len() == other.len() && mine.iter().zip(other).all(|(p, q)| key(p) == key(q));
                if same || (was.is_empty() && holds(mine, other)) {
                    mine.iter().for_each(|l| push(&mut out, l));
                } else if was.is_empty() && holds(other, mine) {
                    other.iter().for_each(|l| push(&mut out, l));
                } else if was.is_empty() {
                    mine.iter().chain(other).for_each(|l| push(&mut out, l));
                } else {
                    return None;
                }
            }
            (None, None) => unreachable!("a stretch"),
        }
    }
    kept(&mut out, at, o.len());
    Some(out)
}

/// For two texts with no version both started from: ours when they read the same, or the one
/// that holds every line of the other. None when each has lines the other doesn't.
pub fn merge2<'a>(ours: &'a str, theirs: &'a str) -> Option<&'a str> {
    let (a, b) = (lines(ours), lines(theirs));
    if same_lines(&a, &b) || holds(&a, &b) {
        Some(ours)
    } else if holds(&b, &a) {
        Some(theirs)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{merge2, merge3};

    const BASE: &str = "# Trip\n\nFlights\n- Book seats\n\nHotel\n- Find one near the station\n\nPacking\n- Charger\n";

    #[test]
    fn edits_to_different_paragraphs_both_stay() {
        let laptop = BASE.replace("- Book seats\n", "- Book seats by the window\n");
        let phone = BASE.replace("- Charger\n", "- Charger\n- Passport\n");
        let merged = BASE.replace("- Book seats\n", "- Book seats by the window\n").replace("- Charger\n", "- Charger\n- Passport\n");
        assert_eq!(merge3(BASE, &laptop, &phone).as_deref(), Some(merged.as_str()));
        assert_eq!(merge3(BASE, &phone, &laptop).as_deref(), Some(merged.as_str()));
        // A paragraph removed on one side while another changes on the other.
        let cut = BASE.replace("Hotel\n- Find one near the station\n\n", "");
        assert_eq!(merge3(BASE, &cut, &laptop).as_deref(), Some(cut.replace("- Book seats\n", "- Book seats by the window\n").as_str()));
    }

    #[test]
    fn the_same_line_changed_two_ways_doesnt_merge() {
        let a = BASE.replace("- Book seats\n", "- Book seats by the window\n");
        let b = BASE.replace("- Book seats\n", "- Book an aisle seat\n");
        assert_eq!(merge3(BASE, &a, &b), None);
        // One side changes a line the other removed with its paragraph.
        let cut = BASE.replace("Flights\n- Book seats\n\n", "");
        assert_eq!(merge3(BASE, &a, &cut), None);
        assert_eq!(merge3(BASE, &cut, &a), None);
        // Both write the whole note again, differently.
        assert_eq!(merge3("old\n", "one\n", "two\n"), None);
    }

    #[test]
    fn changes_to_lines_next_to_each_other_both_stay() {
        let a = BASE.replace("- Book seats\n", "- Book seats by the window\n");
        let c = BASE.replace("Flights\n", "Flights (Friday)\n");
        let both = "# Trip\n\nFlights (Friday)\n- Book seats by the window\n\nHotel\n- Find one near the station\n\nPacking\n- Charger\n";
        assert_eq!(merge3(BASE, &a, &c).as_deref(), Some(both));
        assert_eq!(merge3(BASE, &c, &a).as_deref(), Some(both));
        // A line added right after a line the other changed.
        let d = BASE.replace("- Book seats\n", "- Book seats\n- Check in online\n");
        assert_eq!(merge3(BASE, &c, &d).as_deref(), Some(BASE.replace("Flights\n- Book seats\n", "Flights (Friday)\n- Book seats\n- Check in online\n").as_str()));
    }

    #[test]
    fn lines_both_added_at_the_same_place_both_stay() {
        // Two devices add to the end of a daily note: ours first, then theirs.
        assert_eq!(merge3(BASE, &format!("{BASE}- Socks\n"), &format!("{BASE}- Hat\n")).as_deref(), Some(format!("{BASE}- Socks\n- Hat\n").as_str()));
        // The same line added on both is there once, and a longer run that holds the other's too.
        assert_eq!(merge3(BASE, &format!("{BASE}- Socks\n"), &format!("{BASE}- Socks\n- Hat\n")).as_deref(), Some(format!("{BASE}- Socks\n- Hat\n").as_str()));
        assert_eq!(merge3(BASE, &format!("{BASE}- Socks\n- Hat\n"), &format!("{BASE}- Hat\n")).as_deref(), Some(format!("{BASE}- Socks\n- Hat\n").as_str()));
        // Both start a note that was empty.
        assert_eq!(merge3("", "one\n", "two\n").as_deref(), Some("one\ntwo\n"));
        // A last line with no ending gets one when lines follow it.
        assert_eq!(merge3("a\n", "a\nb", "a\nc").as_deref(), Some("a\nb\nc"));
        // In the middle of a note too.
        let (a, b) = (BASE.replace("Hotel\n", "Hotel\n- Ask about parking\n"), BASE.replace("Hotel\n", "Hotel\n- Late checkout\n"));
        assert_eq!(merge3(BASE, &a, &b).as_deref(), Some(BASE.replace("Hotel\n", "Hotel\n- Ask about parking\n- Late checkout\n").as_str()));
    }

    #[test]
    fn the_same_change_on_both_and_changes_on_one_side_only() {
        let a = BASE.replace("Packing", "To pack");
        assert_eq!(merge3(BASE, &a, &a).as_deref(), Some(a.as_str()));
        assert_eq!(merge3(BASE, BASE, &a).as_deref(), Some(a.as_str()));
        assert_eq!(merge3(BASE, &a, BASE).as_deref(), Some(a.as_str()));
        // A last line with no line ending, and empty notes.
        assert_eq!(merge3("a\nm\nb", "A\nm\nb", "a\nm\nb!").as_deref(), Some("A\nm\nb!"));
        assert_eq!(merge3("", "one\n", "").as_deref(), Some("one\n"));
    }

    #[test]
    fn line_endings_and_trailing_spaces_arent_changes() {
        // A device that writes Windows line endings changed one line: only that line merges in.
        let windows = BASE.replace("- Charger\n", "- Charger and cable\n").replace('\n', "\r\n");
        let ours = BASE.replace("Flights\n", "Flights (Friday)\n");
        assert_eq!(merge3(BASE, &ours, &windows).as_deref(), Some(ours.replace("- Charger\n", "- Charger and cable\r\n").as_str()));
        // Trailing spaces only theirs added are kept, as a Markdown line break.
        assert_eq!(merge3("a\nb\n", "a\nb\nc\n", "a  \nb\n").as_deref(), Some("a  \nb\nc\n"));
        assert_eq!(merge3("a\nb\n", "a \nb\n", "a\nb\n").as_deref(), Some("a \nb\n"));
    }

    #[test]
    fn with_nothing_both_started_from_the_fuller_one_is_kept() {
        assert_eq!(merge2("a\nb\n", "a\r\nb  \n\n"), Some("a\nb\n"), "the same but for endings and spaces: ours");
        assert_eq!(merge2("a\nb\n", "a\nx\nb\ny\n"), Some("a\nx\nb\ny\n"), "theirs has every line of ours");
        assert_eq!(merge2("a\nx\nb\n", "a\n\nb\n"), Some("a\nx\nb\n"), "ours has every line of theirs");
        assert_eq!(merge2("", "a\n"), Some("a\n"));
        assert_eq!(merge2("a\nb\n", "b\na\n"), None, "the same lines in another order");
        assert_eq!(merge2("- [ ] Call\n", "- [x] Call\n"), None);
    }
}
