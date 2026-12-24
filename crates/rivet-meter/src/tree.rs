//! Processes as a tree: each under the one that started it.

use std::collections::HashMap;

use crate::Task;

/// The order to show `tasks` as a tree: each entry is an index into `tasks` and its depth.
/// Children keep the order they have in `tasks` (sort first), and a process whose parent isn't
/// in the list (init's children, or a filtered list) is at the top.
pub fn tree(tasks: &[Task]) -> Vec<(usize, usize)> {
    let at: HashMap<u32, usize> = tasks.iter().enumerate().map(|(i, t)| (t.pid, i)).collect();
    let mut kids: HashMap<u32, Vec<usize>> = HashMap::new();
    let mut roots = Vec::new();
    for (i, t) in tasks.iter().enumerate() {
        if t.ppid != t.pid && at.contains_key(&t.ppid) {
            kids.entry(t.ppid).or_default().push(i);
        } else {
            roots.push(i);
        }
    }
    let mut out = Vec::with_capacity(tasks.len());
    let mut stack: Vec<(usize, usize)> = roots.into_iter().rev().map(|i| (i, 0)).collect();
    let mut seen = vec![false; tasks.len()];
    while let Some((i, depth)) = stack.pop() {
        if std::mem::replace(&mut seen[i], true) {
            continue;
        }
        out.push((i, depth));
        if let Some(k) = kids.get(&tasks[i].pid) {
            stack.extend(k.iter().rev().map(|c| (*c, depth + 1)));
        }
    }
    // A loop of parents (a pid used again mid-reading) never reached from a root: at the top.
    out.extend((0..tasks.len()).filter(|i| !seen[*i]).map(|i| (i, 0)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(pid: u32, ppid: u32) -> Task {
        Task { pid, ppid, ..Task::default() }
    }

    #[test]
    fn children_under_parents_in_order() {
        let tasks = [t(10, 1), t(12, 10), t(11, 10), t(20, 1), t(13, 12)];
        let shown: Vec<(u32, usize)> = tree(&tasks).into_iter().map(|(i, d)| (tasks[i].pid, d)).collect();
        assert_eq!(shown, vec![(10, 0), (12, 1), (13, 2), (11, 1), (20, 0)]);
    }

    #[test]
    fn a_loop_still_shows_everyone() {
        let tasks = [t(5, 6), t(6, 5)];
        assert_eq!(tree(&tasks).len(), 2);
    }
}
