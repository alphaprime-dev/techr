use std::{
    collections::VecDeque,
    ops::{Index, Range},
    sync::Arc,
};

/// A stream preview shares the committed bars and stages just its incoming bar.
/// A second append to an independently advanced clone detaches its history.
#[derive(Clone, Debug)]
pub(super) struct History<T> {
    bars: Arc<VecDeque<T>>,
    start: usize,
    end: usize,
    pending: Option<T>,
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self {
            bars: Arc::default(),
            start: 0,
            end: 0,
            pending: None,
        }
    }
}

impl<T> Index<usize> for History<T> {
    type Output = T;
    fn index(&self, i: usize) -> &T {
        if i == self.end - self.start {
            return self.pending.as_ref().unwrap();
        }
        assert!(i < self.end - self.start);
        &self.bars[self.start + i]
    }
}

impl<T: Copy> History<T> {
    // Preserve physical ring order when rebuilding a cancelled rolling sum.
    pub fn remaining(&self, slot: usize) -> impl Iterator<Item = &T> {
        let split = self.len() - slot;
        self.range(split..self.len()).chain(self.range(0..split))
    }

    pub fn lag(&mut self, value: T, period: usize) -> Option<T> {
        if period == 0 {
            return None;
        }
        let old = if self.len() == period {
            self.pop_front()
        } else {
            None
        };
        self.push_back(value);
        old
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.end - self.start + usize::from(self.pending.is_some())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn front(&self) -> Option<&T> {
        (!self.is_empty()).then(|| &self[0])
    }

    pub fn back(&self) -> Option<&T> {
        self.len().checked_sub(1).map(|i| &self[i])
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> + ExactSizeIterator + Clone {
        (0..self.len()).map(|i| &self[i])
    }

    pub fn range(
        &self,
        bounds: Range<usize>,
    ) -> impl DoubleEndedIterator<Item = &T> + ExactSizeIterator + Clone {
        bounds.map(|i| &self[i])
    }

    pub fn clear(&mut self) {
        if let Some(q) = Arc::get_mut(&mut self.bars) {
            q.clear();
        } else {
            self.bars = Arc::default();
        }
        self.pending = None;
        self.start = 0;
        self.end = 0;
    }

    pub fn push_back(&mut self, v: T) {
        if self.pending.is_some() {
            self.bars = Arc::new(self.iter().copied().collect());
            self.pending = None;
            self.start = 0;
            self.end = self.bars.len();
        }
        if let Some(q) = Arc::get_mut(&mut self.bars) {
            q.truncate(self.end);
            q.drain(..self.start);
            self.start = 0;
            q.push_back(v);
            self.end = q.len();
        } else {
            self.pending = Some(v);
        }
    }

    pub fn pop_front(&mut self) -> Option<T> {
        if self.start == self.end {
            return self.pending.take();
        }
        let v = self.bars[self.start];
        self.start += 1;
        Some(v)
    }

    pub fn pop_back(&mut self) -> Option<T> {
        if self.pending.is_some() {
            return self.pending.take();
        }
        if self.start == self.end {
            return None;
        }
        self.end -= 1;
        Some(self.bars[self.end])
    }
}

#[cfg(test)]
mod tests {
    use super::History;

    #[test]
    fn remaining_restores_ring_order_with_a_pending_preview() {
        let mut history = History::new();
        for price in [30, 40, 50, 60] {
            history.push_back(price);
        }
        // After slot 2 expires, slots 3, 4, 0, 1 remain in time order.
        assert!(history.remaining(2).copied().eq([50, 60, 30, 40]));

        let mut preview = history.clone();
        preview.push_back(70);
        assert_eq!(preview.pop_front(), Some(30));
        assert!(preview.remaining(3).copied().eq([50, 60, 70, 40]));
        assert!(history.remaining(2).copied().eq([50, 60, 30, 40]));
    }
}
