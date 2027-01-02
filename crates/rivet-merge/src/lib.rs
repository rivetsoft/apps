//! What Rivet Notes and Burrow Bubble share about a note changed on two devices: the merge that
//! keeps both sides' changes when it safely can (`merge3`, `merge2`), the name of the copy kept
//! when it can't (`copy`), and how a note and its copy compare, for resolving one (`compare`).
//!
//! Lines are compared without their line ending and trailing spaces, so a device that writes
//! Windows line endings or trims lines doesn't make every line a change.

#![forbid(unsafe_code)]

pub mod compare;
pub mod copy;
mod merge;

pub use merge::{merge2, merge3};

/// The most cells compared for the changed middle of two texts (its lines on one side times
/// its lines on the other). A longer stretch isn't lined up.
const MAX_CELLS: usize = 4_000_000;

/// Lines with their endings, so what's put together again has the same bytes.
pub fn lines(s: &str) -> Vec<&str> {
    s.split_inclusive('\n').collect()
}

/// What a line is compared by: its text without the line ending and trailing spaces.
fn key(line: &str) -> &str {
    line.trim_end_matches(['\n', '\r', ' ', '\t'])
}

/// Adds a line to text being put together, ending the line before it first if it was a last
/// line with no ending.
fn push(out: &mut String, line: &str) {
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(line);
}

/// For each line of `a`, the line of `b` it matches in their longest common run of lines.
/// None when the changed middle is too long to line up.
fn matches(a: &[&str], b: &[&str]) -> Option<Vec<Option<usize>>> {
    let same = |x: &str, y: &str| key(x) == key(y);
    let mut out = vec![None; a.len()];
    let pre = a.iter().zip(b).take_while(|(x, y)| same(x, y)).count();
    let rest = (a.len() - pre).min(b.len() - pre);
    let post = a.iter().rev().zip(b.iter().rev()).take(rest).take_while(|(x, y)| same(x, y)).count();
    for (i, m) in out.iter_mut().enumerate().take(pre) {
        *m = Some(i);
    }
    for k in 0..post {
        out[a.len() - 1 - k] = Some(b.len() - 1 - k);
    }
    let (am, bm) = (&a[pre..a.len() - post], &b[pre..b.len() - post]);
    let (n, m) = (am.len(), bm.len());
    if n == 0 || m == 0 {
        return Some(out);
    }
    if (n + 1) * (m + 1) > MAX_CELLS {
        return None;
    }
    // run[i * w + j]: the longest common run of lines of am[i..] and bm[j..].
    let w = m + 1;
    let mut run = vec![0u32; (n + 1) * w];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            run[i * w + j] = if same(am[i], bm[j]) { run[(i + 1) * w + j + 1] + 1 } else { run[(i + 1) * w + j].max(run[i * w + j + 1]) };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if same(am[i], bm[j]) {
            out[pre + i] = Some(pre + j);
            i += 1;
            j += 1;
        } else if run[(i + 1) * w + j] >= run[i * w + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    Some(out)
}

/// Whether `big` has every line of `small` that isn't blank, in the same order.
fn holds(big: &[&str], small: &[&str]) -> bool {
    let mut rest = big.iter();
    small.iter().filter(|l| !key(l).is_empty()).all(|s| rest.any(|b| key(b) == key(s)))
}

/// Whether two runs of lines read the same, blank lines at the end aside.
fn same_lines(a: &[&str], b: &[&str]) -> bool {
    let cut = |l: &[&str]| l.len() - l.iter().rev().take_while(|x| key(x).is_empty()).count();
    let (a, b) = (&a[..cut(a)], &b[..cut(b)]);
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| key(x) == key(y))
}
