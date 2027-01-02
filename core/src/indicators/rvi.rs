use crate::utils::{finite_window, map_window_chunks, WindowValue};

/// Relative volatility index from Wilder-smoothed directional deviations.
pub fn rvi(data: &[Option<f64>], period: usize, stddev_period: usize) -> Vec<Option<f64>> {
    rvi_impl(data, period, stddev_period)
}

/// Compute [`rvi`] on finite prices and return its warm-up length.
pub fn rvi_dense(data: &[f64], period: usize, stddev_period: usize) -> Option<(Vec<f64>, usize)> {
    let warmup = rvi_warmup(&[data], period, stddev_period)?;
    Some((rvi_impl(data, period, stddev_period), warmup))
}

pub(super) fn rvi_warmup(data: &[&[f64]], period: usize, stddev_period: usize) -> Option<usize> {
    if !(1..=100_000).contains(&period) || !(2..=100_000).contains(&stddev_period) {
        return None;
    }
    let warmup = period.checked_add(stddev_period - 2)?;
    finite_window(data, warmup.checked_add(1)?).then_some(warmup)
}

fn rvi_deviations<T: WindowValue>(data: &[T], stddev_period: usize) -> Vec<T> {
    // All windows in a block include its first window's last price. Center both
    // halves on it to retain small spreads and avoid subtracting expired outliers.
    let n = stddev_period as f64;
    map_window_chunks(data, stddev_period, |_, prices, out| {
        let mut suffixes = vec![(0., 0.); stddev_period];
        for (index, rows) in out.chunks_mut(stddev_period).enumerate() {
            let block = &prices[index * stddev_period..];
            let Some(base) = block[stddev_period - 1].finite() else {
                continue;
            };
            let (mut sum, mut squares) = (0., 0.);
            let mut start = 0;
            for j in (0..stddev_period - 1).rev() {
                let Some(price) = block[j].finite() else {
                    start = j + 1;
                    break;
                };
                let d = price - base;
                sum += d;
                squares += d * d;
                suffixes[j] = (sum, squares);
            }
            let (mut sum, mut squares) = (0., 0.);
            for (j, (slot, &price)) in rows.iter_mut().zip(&block[stddev_period - 1..]).enumerate()
            {
                let Some(price) = price.finite() else {
                    break;
                };
                let d = price - base;
                sum += d;
                squares += d * d;
                if j >= start {
                    let (a, b) = suffixes[j];
                    let s = sum + a;
                    *slot = T::from(((squares + b - s * s / n) / n).max(0.).sqrt());
                }
            }
        }
    })
}

pub(super) fn rvi_impl<T: WindowValue>(data: &[T], period: usize, stddev_period: usize) -> Vec<T> {
    if !(1..=100_000).contains(&period)
        || !(2..=100_000).contains(&stddev_period)
        || period > data.len()
        || stddev_period > data.len()
    {
        return vec![T::default(); data.len()];
    }
    let mut out = rvi_deviations(data, stddev_period);
    let (mut up, mut down, mut count, mut last) = (0., 0., 0, 0);
    let beta = (period - 1) as f64 / period as f64;
    for (i, slot) in out.iter_mut().enumerate().skip(stddev_period - 1) {
        let Some(dev) = (*slot).into() else {
            continue;
        };
        if i != last + 1 {
            up = 0.;
            down = 0.;
            count = 0;
        }
        last = i;
        let delta = data[i].into().unwrap() - data[i - 1].into().unwrap();
        let u = if delta > 0. { dev } else { 0. };
        let d = if delta < 0. { dev } else { 0. };
        count += 1;
        if count <= period {
            up += u;
            down += d;
            if count == period {
                up /= period as f64;
                down /= period as f64;
            }
        } else {
            up = beta.mul_add(up, (1. - beta) * u);
            down = beta.mul_add(down, (1. - beta) * d);
        }
        if count >= period {
            *slot = T::from(if up + down == 0. {
                50.
            } else {
                100. * (up / (up + down))
            });
        } else {
            *slot = T::default();
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let c = load_data_nullable(&path, "c");
            assert_indicator("rvi", symbol, &rvi(&c, 14, 10));
        }
    }

    #[test]
    fn rvi_preserves_small_price_changes_on_a_large_base() {
        let prices: Vec<_> = (0..120)
            .map(|i| Some(100. + ((i * 17) % 23) as f64 * 1e-8))
            .collect();
        let centered: Vec<_> = prices.iter().map(|v| v.map(|p| p - 100.)).collect();
        assert_eq!(rvi(&prices, 14, 10), rvi(&centered, 14, 10));
    }

    #[test]
    fn rvi_recovers_after_a_gap_and_an_expired_outlier() {
        let mut prices = [1., 2., 3., 4., 0., 1e40, 1., 2., 1., 2., 3., 4.].map(Some);
        prices[4] = None;
        let result = rvi(&prices, 2, 3);
        assert_eq!(&result[4..8], &[None; 4]);
        assert_eq!(&result[5..], rvi(&prices[5..], 2, 3));
        assert_eq!(rvi(&prices, 1, 3)[8], Some(0.));
    }

    #[test]
    fn stream_preserves_centering_across_rollovers_and_gaps() {
        let mut prices: Vec<_> = (0..80)
            .map(|i| Some(100. + ((i * 17) % 23) as f64 * 1e-8))
            .collect();
        prices[19] = None; // Missing center on a five-bar block boundary.
        prices[31] = Some(1e40);
        prices[43] = None;
        let expected = rvi(&prices, 3, 5);
        let mut state = stream::Rvi::new(3, 5);
        assert_eq!(state.initialize(&prices), expected);

        // Resume one bar before a rollover with a valid directional average.
        assert_eq!(state.initialize(&prices[..9]), expected[..9]);
        for i in 9..prices.len() {
            assert_eq!(state.preview(None), None, "gap preview at {i}");
            assert_eq!(state.preview(prices[i]), expected[i], "preview at {i}");
            assert_eq!(state.commit(prices[i]), expected[i], "commit at {i}");
        }
    }

    #[test]
    fn one_bar_rvi_tracks_the_current_direction() {
        let x = [1., 2., 1., 1.].map(Some);
        assert_eq!(rvi(&x, 1, 2), [None, Some(100.), Some(0.), Some(50.)]);
    }

    #[test]
    fn rvi_is_neutral_when_both_directional_deviations_vanish() {
        assert_eq!(rvi(&[Some(2.); 3], 2, 2), [None, None, Some(50.)]);
    }
}

composite_stream!(
    Rvi,
    use super::super::momentum::Average;
    (close),
    (period: usize = 14 => DEFAULT_PERIOD,
     stddev_period: usize = 10 => DEFAULT_STDDEV_PERIOD), 1,
    {
        previous: Option<f64> = None,
        base: f64 = 0.,
        position: usize = 0,
        block: super::super::rolling::Block<(f64, f64, f64)> = Default::default(),
        up: Average = Average::new(period),
        down: Average = Average::new(period),
    },
    |s| {
        if !((1..=100_000).contains(&s.period) && (2..=100_000).contains(&s.stddev_period)) {
            return None;
        }

        let close = close.filter(|x| x.is_finite());
        let prev = std::mem::replace(&mut s.previous, close);
        let period = s.stddev_period;
        s.position = (s.position + 1) % period;
        let rollover = s.position == 0;
        if rollover {
            s.base = close.unwrap_or_default();
        }
        // Keep raw prices for the next reverse scan. The forward prefix
        // and reverse suffix must both use the batch block's last price.
        let base = s.base;
        let row = close.map(|x| {
            let d = x - base;
            (x, d, d * d)
        });
        let dev = s.block.update(period, row, |(x, sum, squares), (_, a, b)| {
            if rollover {
                let d = x - base;
                (x, a + d, b + d * d)
            } else {
                (x, sum + a, squares + b)
            }
        }).map(|(_, sum, squares)| {
            let n = period as f64;
            ((squares - sum * sum / n) / n).max(0.).sqrt()
        });
        let Some(dev) = dev else {
            s.up = Average::new(s.period);
            s.down = Average::new(s.period);
            return None;
        };
        let beta = (s.period - 1) as f64 / s.period as f64;
        let delta = close? - prev?;
        let u =
            s.up.update_with_beta(if delta > 0. { dev } else { 0. }, beta);
        let d = s
            .down
            .update_with_beta(if delta < 0. { dev } else { 0. }, beta);
        let (u, d) = u.zip(d)?;
        Some(if u + d == 0. {
            50.
        } else {
            100. * (u / (u + d))
        })
    }
);
