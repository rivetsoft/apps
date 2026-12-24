//! The last few readings of one number, for a graph.

use std::collections::VecDeque;

/// The last `len` values, oldest first.
#[derive(Clone, Debug, PartialEq)]
pub struct History {
    len: usize,
    values: VecDeque<f32>,
}

impl History {
    pub fn new(len: usize) -> History {
        History { len: len.max(1), values: VecDeque::with_capacity(len.max(1)) }
    }

    pub fn push(&mut self, v: f32) {
        if self.values.len() == self.len {
            self.values.pop_front();
        }
        self.values.push_back(v);
    }

    /// How many values it keeps at most.
    pub fn capacity(&self) -> usize {
        self.len
    }

    pub fn values(&self) -> impl ExactSizeIterator<Item = f32> + '_ {
        self.values.iter().copied()
    }

    pub fn last(&self) -> Option<f32> {
        self.values.back().copied()
    }

    /// The largest value kept (0 when empty).
    pub fn peak(&self) -> f32 {
        self.values.iter().copied().fold(0.0, f32::max)
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_last_few() {
        let mut h = History::new(3);
        for v in [1.0, 5.0, 2.0, 3.0] {
            h.push(v);
        }
        assert_eq!(h.values().collect::<Vec<_>>(), vec![5.0, 2.0, 3.0]);
        assert_eq!((h.peak(), h.last()), (5.0, Some(3.0)));
    }
}
