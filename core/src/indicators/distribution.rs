use crate::utils::{for_each_finite_run, map_window_chunks, WindowValue};

pub(super) trait Samples: WindowValue {
    fn runs(input: &[Self], window: usize, visit: impl FnMut(usize, &[f64]));
}

impl Samples for Option<f64> {
    fn runs(input: &[Self], window: usize, visit: impl FnMut(usize, &[f64])) {
        for_each_finite_run(input, window, visit);
    }
}

impl Samples for f64 {
    fn runs(input: &[Self], _: usize, mut visit: impl FnMut(usize, &[f64])) {
        visit(0, input);
    }
}

pub(super) fn distribution<T: Samples>(
    data: &[T],
    window: usize,
    compute: impl Fn(&[f64], &mut [T]) + Sync,
) -> Vec<T> {
    if window < 2 {
        return vec![T::default(); data.len()];
    }
    map_window_chunks(data, window, |_, input, rows| {
        T::runs(input, window, |start, x| {
            compute(x, &mut rows[start..start + x.len() + 1 - window]);
        });
    })
}

fn quantile_rank(period: usize, p: Option<f64>) -> usize {
    p.map_or(period / 2, |v| {
        ((v * period as f64 / 100.0).ceil() as usize).saturating_sub(1)
    })
}

pub(super) fn quantile<T: Samples>(data: &[T], period: usize, p: Option<f64>) -> Vec<T> {
    if p.is_some_and(|v| !(0.0..=100.0).contains(&v)) {
        return vec![T::default(); data.len()];
    }
    let rank = quantile_rank(period, p);
    let average = p.is_none() && period.is_multiple_of(2);
    distribution(data, period, |x, rows| {
        let mut sorted = x[..period].to_vec();
        sorted.sort_unstable_by(f64::total_cmp);
        for (j, row) in rows.iter_mut().enumerate() {
            let i = j + period - 1;
            if i >= period {
                let old = x[i - period];
                let new = x[i];
                if new != old {
                    // For short windows the two counts vectorize together in a
                    // single pass. Keep logarithmic searches for long windows.
                    let (from, to) = if period <= 128 {
                        let (mut from, mut to) = (0, 0);
                        for &v in &sorted {
                            from += usize::from(v < old);
                            to += usize::from(v < new);
                        }
                        (from, to)
                    } else {
                        (
                            sorted.partition_point(|&v| v < old),
                            sorted.partition_point(|&v| v < new),
                        )
                    };
                    if new > old {
                        sorted.copy_within(from + 1..to, from);
                        sorted[to - 1] = new;
                    } else {
                        sorted.copy_within(to..from, to + 1);
                        sorted[to] = new;
                    }
                }
            }
            *row = T::from(if average {
                (sorted[rank] + sorted[rank - 1]) * 0.5
            } else {
                sorted[rank]
            });
        }
    })
}

// A compressed binary radix tree orders finite prices by their IEEE-754 keys.
// Each branch resolves a distinct bit, so even a sorted run takes at most 64
// steps per lookup. Previews copy only the two paths they modify.
use super::history::History;
use std::sync::Arc;

#[derive(Clone, Default)]
pub(super) struct OrderWindow {
    prices: History<f64>,
    root: Option<Node>,
}

#[derive(Clone)]
struct Node {
    min: f64,
    max: f64,
    count: usize,
    sum: f64,
    children: Option<Arc<[Node; 2]>>,
}

fn key(x: f64) -> u64 {
    let bits = x.to_bits();
    if x.is_sign_negative() {
        !bits
    } else {
        bits ^ (1 << 63)
    }
}

impl Node {
    fn leaf(value: f64) -> Self {
        Self {
            min: value,
            max: value,
            count: 1,
            sum: value,
            children: None,
        }
    }

    fn branch(children: Arc<[Node; 2]>) -> Self {
        let [a, b] = children.as_ref();
        Self {
            min: a.min,
            max: b.max,
            count: a.count + b.count,
            sum: a.sum + b.sum,
            children: Some(children),
        }
    }

    fn insert(&mut self, value: f64) {
        let prefix = (key(self.min) ^ key(self.max)).leading_zeros();
        let common = (key(self.min) ^ key(value)).leading_zeros();
        if common < prefix {
            let other = Self::leaf(value);
            let pair = if value < self.min {
                [other, self.clone()]
            } else {
                [self.clone(), other]
            };
            *self = Self::branch(Arc::new(pair));
        } else if let Some(pair) = &mut self.children {
            let side = ((key(value) >> (63 - prefix)) & 1) as usize;
            Arc::make_mut(pair)[side].insert(value);
            *self = Self::branch(pair.clone());
        } else {
            self.count += 1;
            self.sum = self.min * self.count as f64;
        }
    }

    fn remove(&mut self, value: f64) {
        if let Some(pair) = &mut self.children {
            let side = usize::from(value >= pair[1].min);
            let children = Arc::make_mut(pair);
            if children[side].count == 1 {
                *self = children[1 - side].clone();
            } else {
                children[side].remove(value);
                *self = Self::branch(pair.clone());
            }
        } else {
            self.count -= 1;
            self.sum = self.min * self.count as f64;
        }
    }

    fn select(&self, rank: usize) -> f64 {
        match self.children.as_deref() {
            None => self.min,
            Some([left, right]) => {
                if rank < left.count {
                    left.select(rank)
                } else {
                    right.select(rank - left.count)
                }
            }
        }
    }

    fn below(&self, x: f64) -> (usize, f64) {
        if x <= self.min {
            return (0, 0.);
        }
        if x > self.max {
            return (self.count, self.sum);
        }
        let [left, right] = self.children.as_deref().unwrap();
        if x <= right.min {
            return left.below(x);
        }
        let (count, sum) = right.below(x);
        (left.count + count, left.sum + sum)
    }
}

impl OrderWindow {
    fn push(&mut self, price: Option<f64>, period: usize) -> Option<&Node> {
        let Some(x) = price.filter(|v| v.is_finite() && period >= 2) else {
            *self = Self::default();
            return None;
        };
        // The two representations of zero compare equal in a price window.
        let x = if x == 0. { 0. } else { x };
        let expired = self.prices.lag(x, period);
        if expired == Some(x) {
            return self.root.as_ref();
        }
        if let Some(root) = &mut self.root {
            if let Some(old) = expired {
                root.remove(old);
            }
            root.insert(x);
        } else {
            self.root = Some(Node::leaf(x));
        }
        self.root.as_ref().filter(|r| r.count == period)
    }

    pub(super) fn quantile(
        &mut self,
        price: Option<f64>,
        period: usize,
        p: Option<f64>,
    ) -> Option<f64> {
        if p.is_some_and(|v| !(0.0..=100.).contains(&v)) {
            return None;
        }
        let root = self.push(price, period)?;
        let rank = quantile_rank(period, p);
        let value = root.select(rank);
        Some(if p.is_none() && period.is_multiple_of(2) {
            (root.select(rank - 1) + value) * 0.5
        } else {
            value
        })
    }

    pub(super) fn rank(&mut self, price: Option<f64>, period: usize) -> Option<f64> {
        if period < 2 {
            return None;
        }
        let root = self.push(price, period.checked_add(1)?)?;
        Some(100. * root.below(price?).0 as f64 / period as f64)
    }

    pub(super) fn deviation(
        &mut self,
        price: Option<f64>,
        period: usize,
        on_flat: impl FnOnce(f64) -> Option<(f64, f64)>,
    ) -> Option<(f64, f64)> {
        let root = self.push(price, period)?;
        if root.min == root.max {
            return on_flat(root.min);
        }
        let mean = root.sum / period as f64;
        if mean.is_finite() {
            let (count, below) = root.below(mean);
            let dev =
                (mean * count as f64 - below) + (root.sum - below - mean * (period - count) as f64);
            // Near-flat windows lose significant digits when subtracting the
            // two subtotals. Keep the batch addition order in that case.
            // Batch rounding error grows with the number of additions.
            let n = period as f64;
            let tolerance = 1e-4 * (n / 512.).max(1.);
            if dev.is_finite() && dev > root.max.abs().max(root.min.abs()) * n * tolerance {
                return Some((mean, dev));
            }
        }
        let mean = self.prices.iter().sum::<f64>() / period as f64;
        let dev = self.prices.iter().map(|v| (v - mean).abs()).sum();
        Some((mean, dev))
    }
}
