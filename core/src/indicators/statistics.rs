use super::history::History;
use crate::utils::{for_each_rolling_block, map_window_chunks, WindowValue};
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
        self.rows.push_back(value);
        if self.rows.len() == period {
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

type ShapeSummary = (f64, f64, f64, f64, f64, f64);

fn valid_shape<const KURT: bool>(p: usize) -> bool {
    if KURT {
        (4..=10_000).contains(&p)
    } else {
        (3..=100_000).contains(&p)
    }
}

fn observation(x: f64) -> ShapeSummary {
    (1., x, 0., 0., 0., 0.)
}

fn combine_shape<const KURT: bool>(
    (n, a, x, x2, x3, x4): ShapeSummary,
    (m, b, y, y2, y3, y4): ShapeSummary,
) -> ShapeSummary {
    let d = b - a;
    let d2 = d * d;
    (
        n + m,
        a,
        x + y + m * d,
        x2 + y2 + d * (2. * y + m * d),
        x3 + y3 + d * (3. * y2 + d * (3. * y + m * d)),
        if KURT {
            x4 + y4 + 4. * d * y3 + d2 * (6. * y2 + d * (4. * y + m * d))
        } else {
            0.
        },
    )
}

fn project_shape<const KURT: bool>((n, _, s, s2, s3, s4): ShapeSummary) -> Option<f64> {
    let a = n * (n + 1.) / ((n - 1.) * (n - 2.) * (n - 3.));
    let b = 3. * (n - 1.).powi(2) / ((n - 2.) * (n - 3.));
    let scale = n * (n - 1.).sqrt() / (n - 2.);
    let d = s / n;
    let m2 = s2 - d * s;
    if m2 <= 0. {
        (!KURT).then_some(0.)
    } else if KURT {
        let m4 = s4 - 4. * d * s3 + d * d * (6. * s2 - 3. * d * s);
        Some(a * (m4 / (m2 / (n - 1.)).powi(2)) - b)
    } else {
        Some(scale * (s3 - d * (3. * s2 - 2. * d * s)) / (m2 * m2.sqrt()))
    }
}

#[derive(Clone, Default)]
pub(super) struct ShapeWindow(Block<ShapeSummary>);

impl ShapeWindow {
    pub(super) fn update<const KURT: bool>(&mut self, x: Option<f64>, p: usize) -> Option<f64> {
        if !valid_shape::<KURT>(p) {
            return None;
        }
        let values = self
            .0
            .update(p, x.finite().map(observation), combine_shape::<KURT>)?;
        project_shape::<KURT>(values)
    }
}

pub(super) fn shape<const KURT: bool, T: WindowValue>(data: &[T], p: usize) -> Vec<Option<f64>> {
    if !valid_shape::<KURT>(p) {
        return vec![None; data.len()];
    }
    // Keep the origin inside each partial window so large expired outliers
    // cannot leave cancellation errors in the next window.
    map_window_chunks(data, p, |_, data, out| {
        for_each_rolling_block(
            data.len(),
            p,
            |i| data[i].into().finite().map(observation),
            combine_shape::<KURT>,
            |i, values| out[i + 1 - p] = project_shape::<KURT>(values),
        );
    })
}

pub(super) fn relative(x: f64, prev: f64) -> f64 {
    if prev == 0. {
        0.
    } else {
        (x - prev) / prev
    }
}

type RatioSummary = (f64, f64, f64);

fn valid_ratio(p: usize, target: f64, annual: f64) -> bool {
    (2..=100_000).contains(&p) && (-3e37..=3e37).contains(&target) && (0.0..=3e37).contains(&annual)
}

fn excess<const DOWN: bool>(x: f64, prev: f64, target: f64) -> RatioSummary {
    let r = relative(x, prev);
    (
        1.,
        r,
        if DOWN {
            (r - target).min(0.).powi(2)
        } else {
            0.
        },
    )
}

fn combine_ratio<const DOWN: bool>(
    (n, a, s): RatioSummary,
    (m, b, t): RatioSummary,
) -> RatioSummary {
    let d = b - a;
    (
        n + m,
        a + d * (m / (n + m)),
        s + t + if DOWN { 0. } else { d * d * (n * m / (n + m)) },
    )
}

fn project_ratio<const DOWN: bool>(
    (n, mean, m2): RatioSummary,
    scale: f64,
    target: f64,
) -> Option<f64> {
    let std = (m2 / if DOWN { n } else { n - 1. }).sqrt();
    let result = scale * ((mean - target) / std);
    (!result.is_nan()).then_some(result)
}

#[derive(Clone, Default)]
pub(super) struct RatioWindow {
    previous: Option<Option<f64>>,
    values: Block<RatioSummary>,
}

impl RatioWindow {
    pub(super) fn update<const DOWN: bool>(
        &mut self,
        price: Option<f64>,
        p: usize,
        target: f64,
        annual: f64,
    ) -> Option<f64> {
        if !valid_ratio(p, target, annual) {
            return None;
        }
        let price = price.finite();
        // The first price precedes the first return block, even when it is missing.
        let prev = self.previous.replace(price)?;
        let item = price
            .zip(prev)
            .map(|(x, prev)| excess::<DOWN>(x, prev, target));
        let summary = self.values.update(p, item, combine_ratio::<DOWN>)?;
        project_ratio::<DOWN>(summary, annual.sqrt(), target)
    }
}

pub(super) fn ratio<const DOWN: bool, T: WindowValue>(
    data: &[T],
    p: usize,
    target: f64,
    annual: f64,
) -> Vec<Option<f64>> {
    if !valid_ratio(p, target, annual) || p >= data.len() {
        return vec![None; data.len()];
    }
    let scale = annual.sqrt();
    // Partition by return windows so merging stays aligned with the serial calculation.
    let mut out = vec![None; data.len()];
    crate::utils::fill_window_chunks(&data[1..], p, &mut out[1..], |offset, prices, rows| {
        for_each_rolling_block(
            prices.len(),
            p,
            |i| {
                Some(excess::<DOWN>(
                    prices[i].into().finite()?,
                    data[offset + i].into().finite()?,
                    target,
                ))
            },
            combine_ratio::<DOWN>,
            |i, values| rows[i + 1 - p] = project_ratio::<DOWN>(values, scale, target),
        );
    });
    out
}

#[cfg(test)]
mod tests {
    use super::super::{rogerssatchell, sharpe, sortino};
    #[test]
    fn zero_annualization_scales_defined_ratios_and_volatility_to_zero() {
        let x = [1., 2., 1., 2.].map(Some);
        let expected = [None, None, Some(0.), Some(0.)];
        assert_eq!(sharpe(&x, 2, 0., 0.), expected);
        assert_eq!(sortino(&x, 2, 0., 0.), expected);
        assert_eq!(
            rogerssatchell(&x, &[Some(3.); 4], &[Some(0.5); 4], &x, 2, 0.),
            [None, Some(0.), Some(0.), Some(0.)]
        );
    }
}
