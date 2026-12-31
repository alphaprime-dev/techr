// A block is built by prepending or appending one value, then combining
// complementary runs. Cache the three possible weights for each run length.
fn merge_weights(period: usize, len: usize) -> impl Fn(usize, usize) -> f64 {
    // Bound temporary storage and skip setup for short runs.
    let entries = if period <= len / 4 && period <= 1024 {
        period
    } else {
        0
    };
    let weights: Vec<_> = (0..entries)
        .map(|n| {
            let x = n as f64;
            [x / (x + 1.), 1. / (x + 1.), x / period as f64]
        })
        .collect();
    move |n, m| {
        if weights.is_empty() {
            return m as f64 / (n + m) as f64;
        }
        if n == 1 {
            weights[m][0]
        } else if m == 1 {
            weights[n][1]
        } else {
            debug_assert_eq!(n + m, period);
            weights[m][2]
        }
    }
}

/// Population standard deviation over complete windows.
pub fn stddev(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut result = vec![None; data.len()];
    for_each_mean_stddev(data, period, |i, _, dev| result[i] = Some(dev));
    result
}

pub(super) fn for_each_mean_stddev<T: crate::utils::WindowValue>(
    data: &[T],
    period: usize,
    mut write: impl FnMut(usize, f64, f64),
) {
    // Centered sums preserve small spreads. Keep the price sum separately
    // so rounding the running mean does not shift the Bollinger center line.
    let weight = merge_weights(period, data.len());
    crate::utils::for_each_rolling_block(
        data.len(),
        period,
        |i| data[i].finite().map(|v| (1usize, v, 0.0, v)),
        |a, b| merge(a, b, weight(a.0, b.0)),
        |i, values| {
            let (mean, dev) = finish(values);
            write(i, mean, dev);
        },
    );
}

type Summary = (usize, f64, f64, f64);

fn merge(
    (n, mean_a, ss_a, sum_a): Summary,
    (m, mean_b, ss_b, sum_b): Summary,
    weight: f64,
) -> Summary {
    let delta = mean_b - mean_a;
    (
        n + m,
        mean_a + delta * weight,
        ss_a + ss_b + delta * delta * (n as f64 * weight),
        sum_a + sum_b,
    )
}

fn finish((n, mean, squares, sum): Summary) -> (f64, f64) {
    let center = if squares == 0.0 || !sum.is_finite() {
        mean
    } else {
        sum / n as f64
    };
    (center, (squares / n as f64).sqrt())
}

#[derive(Clone, Default)]
pub(super) struct Dispersion(super::statistics::Block<Summary>);

impl Dispersion {
    pub(super) fn update(&mut self, value: Option<f64>, period: usize) -> Option<(f64, f64)> {
        let item = value.filter(|v| v.is_finite()).map(|v| (1, v, 0., v));
        self.0
            .update(period, item, |a, b| {
                merge(a, b, b.0 as f64 / (a.0 + b.0) as f64)
            })
            .map(finish)
    }
}

composite_stream!(
    Stddev,
    use super::super::stddev::Dispersion;
    (data),
    (period: usize = 5 => DEFAULT_PERIOD), 1,
    { bands: Dispersion = Dispersion::default() },
    |s| {
        s.bands.update(data, s.period).map(|(_, dev)| dev)
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn cached_merge_weights_match_direct_division() {
        for period in [3, 20, 257, 1025] {
            let weight = merge_weights(period, 8 * period);
            for i in 1..period {
                for (n, m) in [(1, i), (i, 1), (period - i, i)] {
                    assert_eq!(weight(n, m), m as f64 / (n + m) as f64);
                }
            }
        }
    }

    #[test]
    fn test_stddev() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let close = load_data_nullable(&path, "c");
            assert_indicator("stddev", symbol, &stddev(&close, 20));
        }
    }

    #[test]
    fn test_stddev_recovers_after_missing_or_nonfinite_prices() {
        for gap in [None, Some(f64::NAN)] {
            let data = [Some(1.), gap, Some(3.), Some(5.)];
            assert_eq!(stddev(&data, 2), vec![None, None, None, Some(1.)]);
            assert_eq!(stddev(&data, 1), vec![Some(0.), None, Some(0.), Some(0.)]);
            assert_eq!(stddev(&data, 0), vec![None; 4]);
        }
    }

    #[test]
    fn test_stddev_retains_small_spreads_after_an_outlier_expires() {
        let data = [0., 1e12, 1e12 + 2., 1e12 + 4., 1e12 + 4., 1e12 + 4.].map(Some);
        assert_eq!(
            &stddev(&data, 3)[3..],
            &[
                Some((8.0_f64 / 3.).sqrt()),
                Some((8.0_f64 / 9.).sqrt()),
                Some(0.)
            ]
        );
    }
}
