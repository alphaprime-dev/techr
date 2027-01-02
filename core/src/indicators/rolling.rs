use super::history::History;
use std::sync::Arc;

// Preserve for_each_rolling_block's exact merge order, including missing rows.
// A completed block supplies all suffixes for the next period of updates.
// Each row enters one prefix and one suffix, so the work is amortized O(1).
#[derive(Clone, Default)]
pub(super) struct Block<T> {
    rows: History<Option<T>>,
    prefix: Option<T>,
    suffixes: Arc<Vec<Option<T>>>,
}

impl<T: Copy> Block<T> {
    /// Whether the next row completes this block, even if its value is missing.
    pub(super) fn will_rollover(&self, period: usize) -> bool {
        self.rows.len() + 1 == period
    }

    pub(super) fn update(
        &mut self,
        period: usize,
        value: Option<T>,
        combine: impl Fn(T, T) -> T,
    ) -> Option<T> {
        if period == 0 {
            return None;
        }
        if period == 1 {
            return value;
        }
        let rollover = self.will_rollover(period);
        self.rows.push_back(value);
        if rollover {
            // A preview still shares the old block. No suffix survives the rollover.
            if Arc::strong_count(&self.suffixes) > 1 {
                self.suffixes = Arc::new(Vec::with_capacity(period - 1));
            }
            let suffixes = Arc::make_mut(&mut self.suffixes);
            suffixes.clear();
            let mut suffix = value;
            for &left in self.rows.iter().rev().skip(1) {
                suffixes.push(suffix);
                suffix = left.zip(suffix).map(|(a, b)| combine(a, b));
            }
            self.rows.clear();
            self.prefix = None;
            return suffix;
        }
        if self.suffixes.is_empty() {
            return None;
        }
        self.prefix = if self.rows.len() == 1 {
            value
        } else {
            self.prefix.zip(value).map(|(a, b)| combine(a, b))
        };
        let left = self.suffixes[period - 1 - self.rows.len()];
        left.zip(self.prefix).map(|(a, b)| combine(a, b))
    }
}

// Each extreme candidate enters and leaves its monotone queue at most once.
#[derive(Clone, Default)]
pub(super) struct RangeWindow {
    highs: History<(usize, f64)>,
    lows: History<(usize, f64)>,
    count: usize,
}

impl RangeWindow {
    pub(super) fn update(&mut self, high: f64, low: f64, period: usize) -> Option<(f64, f64)> {
        self.push(high, low, period, false)?;
        Some((self.highs[0].1, self.lows[0].1))
    }

    pub(super) fn range(
        &mut self,
        high: Option<f64>,
        low: Option<f64>,
        period: usize,
    ) -> Option<(f64, f64)> {
        let Some((high, low)) = high.zip(low) else {
            *self = Self::default();
            return None;
        };
        self.update(high, low, period)
    }

    pub(super) fn ages(&self) -> (usize, usize) {
        (
            self.count - 1 - self.highs[0].0,
            self.count - 1 - self.lows[0].0,
        )
    }

    pub(super) fn pivots(
        &mut self,
        high: f64,
        low: f64,
        left: usize,
        right: usize,
    ) -> Option<(bool, bool)> {
        // Preserve equal prices here: a strict pivot must be the only extreme.
        self.push(high, low, left + right + 1, true)?;
        let unique = |q: &History<(usize, f64)>| {
            q[0].0 == self.count - 1 - right && (q.len() == 1 || q[1].1 != q[0].1)
        };
        Some((unique(&self.highs), unique(&self.lows)))
    }

    fn push(&mut self, high: f64, low: f64, period: usize, keep_ties: bool) -> Option<()> {
        if period == 0 {
            return None;
        }
        let i = self.count;
        self.count += 1;
        let first = self.count.saturating_sub(period);
        let advance = |q: &mut History<(usize, f64)>, value: f64, max: bool| {
            if q.front().is_some_and(|&(row, _)| row < first) {
                q.pop_front();
            }
            let superseded = |&(_, v): &(usize, f64)| {
                (!keep_ties && v == value) || if max { v < value } else { v > value }
            };
            // Repeated previews of a new extreme can discard every candidate at once.
            if q.front().is_some_and(superseded) {
                q.clear();
            } else {
                while q.back().is_some_and(superseded) {
                    q.pop_back();
                }
            }
            q.push_back((i, value));
        };
        advance(&mut self.highs, high, true);
        advance(&mut self.lows, low, false);
        (self.count >= period).then_some(())
    }
}

// For contiguous inputs, emit the mean before dropping the oldest value.
#[derive(Clone, Default)]
pub(super) struct Mean {
    sum: f64,
    values: History<f64>,
}
impl Mean {
    pub(super) fn update(&mut self, x: f64, period: usize) -> Option<f64> {
        self.sum += x;
        self.values.push_back(x);
        if self.values.len() < period {
            return None;
        }
        let avg = self.sum / period as f64;
        let old = self.values.pop_front()?;
        self.sum = crate::utils::drop_term(self.sum, old, || self.values.iter().copied());
        Some(avg)
    }
}

// Preserve rolling_mean_strict's add-then-remove order and exact flat windows.
#[derive(Clone, Default)]
pub(super) struct StrictMean {
    values: History<Option<f64>>,
    sum: f64,
    run: usize,
    same: usize,
}

impl StrictMean {
    pub(super) fn update(&mut self, value: Option<f64>, period: usize) -> Option<f64> {
        if period <= 1 {
            return value.filter(|_| period == 1);
        }
        if let Some(v) = value {
            self.run += 1;
            self.same = if self.values.back() == Some(&value) {
                self.same + 1
            } else {
                1
            };
            self.sum += v;
        } else {
            self.run = 0;
            self.same = 0;
        }
        if let Some(old) = self.values.lag(value, period).flatten() {
            self.sum -= old;
        }
        if self.run < period {
            return None;
        }
        if self.same >= period {
            self.sum = value? * period as f64;
            return value;
        }
        Some(self.sum / period as f64)
    }
}

// Opposite signs can cancel to exactly zero in one summation order but not
// another. Keep the original bars to replay just those windows in batch order.
#[derive(Clone, Default)]
pub(super) struct SignedWindow {
    values: History<f64>,
    positive: usize,
    negative: usize,
}

impl SignedWindow {
    pub(super) fn update(
        &mut self,
        value: Option<f64>,
        period: usize,
    ) -> Option<impl DoubleEndedIterator<Item = f64> + '_> {
        let Some(value) = value else {
            self.values.clear();
            self.positive = 0;
            self.negative = 0;
            return None;
        };
        if let Some(old) = self.values.lag(value, period) {
            self.positive -= usize::from(old > 0.);
            self.negative -= usize::from(old < 0.);
        }
        self.positive += usize::from(value > 0.);
        self.negative += usize::from(value < 0.);
        (self.values.len() == period && self.positive > 0 && self.negative > 0)
            .then(|| self.values.iter().copied())
    }
}

#[derive(Clone, Default)]
pub(super) struct PriceMean {
    window: SignedWindow,
    sums: Block<f64>,
}

impl PriceMean {
    pub(super) fn update(&mut self, data: Option<f64>, period: usize) -> Option<f64> {
        if period == 0 {
            return None;
        }
        let mixed = self.window.update(data, period);
        let sum = self.sums.update(period, data, |a, b| a + b)?;
        Some(mixed.map_or(sum, |rows| rows.sum()) / period as f64)
    }
}
