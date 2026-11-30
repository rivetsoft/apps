//! Messages grouped into conversations by the ids they carry: each message's Message-ID, and
//! the ones it answers (In-Reply-To and References). Two messages are in one conversation when a
//! chain of those ids joins them, even through a message that isn't here.

use std::collections::HashMap;

fn root(p: &mut [usize], mut i: usize) -> usize {
    while p[i] != i {
        p[i] = p[p[i]];
        i = p[i];
    }
    i
}

fn join(p: &mut [usize], a: usize, b: usize) {
    let (a, b) = (root(p, a), root(p, b));
    if a != b {
        p[a.max(b)] = a.min(b);
    }
}

/// For each message (its own id, and the ids it answers), the number of its conversation:
/// messages with the same number are one conversation. Numbers count from 0 in the order the
/// conversations are first met.
pub fn group(messages: &[(&str, &[String])]) -> Vec<usize> {
    let n = messages.len();
    let mut parent: Vec<usize> = (0..n).collect();
    let mut by_id: HashMap<&str, usize> = HashMap::new();
    for (i, (own, parents)) in messages.iter().enumerate() {
        for id in std::iter::once(*own).chain(parents.iter().map(String::as_str)) {
            if id.is_empty() {
                continue;
            }
            match by_id.get(id) {
                Some(&j) => join(&mut parent, i, j),
                None => {
                    by_id.insert(id, i);
                }
            }
        }
    }
    let mut numbers: HashMap<usize, usize> = HashMap::new();
    (0..n)
        .map(|i| {
            let r = root(&mut parent, i);
            let next = numbers.len();
            *numbers.entry(r).or_insert(next)
        })
        .collect()
}

/// A subject without its `Re:`, `Fwd:` and list tags, for showing a conversation's.
pub fn base_subject(s: &str) -> &str {
    let mut s = s.trim();
    loop {
        let lower = s.to_ascii_lowercase();
        let cut = ["re:", "fwd:", "fw:", "aw:", "sv:", "wg:"].iter().find(|p| lower.starts_with(*p)).map(|p| p.len());
        match cut {
            Some(n) => s = s[n..].trim_start(),
            None => return s,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_join_their_conversation() {
        let none: Vec<String> = vec![];
        let r1 = vec!["a".to_string()];
        let r2 = vec!["a".to_string(), "b".to_string()];
        let lost = vec!["missing".to_string()];
        let msgs: Vec<(&str, &[String])> = vec![("a", &none), ("x", &none), ("b", &r1), ("c", &r2), ("y", &lost), ("z", &lost), ("", &none)];
        let g = group(&msgs);
        assert_eq!(g, [0, 1, 0, 0, 2, 2, 3]);
        assert_eq!(base_subject("Re: FWD: re:  Lunch"), "Lunch");
    }
}
