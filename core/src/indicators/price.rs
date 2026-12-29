use crate::utils::{for_each_rolling_block, map_window_chunks, WindowValue};

/// Return the arithmetic mean of open, high, low and close for each bar.
pub fn avgprice(
    opens: &[Option<f64>],
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([opens, highs, lows, closes], 0, calc_avgprice)
}

/// Compute [`avgprice`] from `[open, high, low, close]`.
#[inline]
pub fn calc_avgprice([o, h, l, c]: [f64; 4]) -> f64 {
    (o + h + l + c) / 4.0
}

/// Return the midpoint of each bar's high and low.
pub fn medprice(highs: &[Option<f64>], lows: &[Option<f64>]) -> Vec<Option<f64>> {
    transform([highs, lows], 0, calc_medprice)
}

/// Compute [`medprice`] from `[high, low]`.
#[inline]
pub fn calc_medprice([h, l]: [f64; 2]) -> f64 {
    (h + l) / 2.0
}

/// Return the typical price as the mean of high, low and close.
pub fn typprice(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([highs, lows, closes], 0, calc_typprice)
}

/// Compute [`typprice`] from `[high, low, close]`.
#[inline]
pub fn calc_typprice([h, l, c]: [f64; 3]) -> f64 {
    (h + l + c) / 3.0
}

/// Return the weighted close, giving the close twice the weight of the high or low.
pub fn wclprice(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([highs, lows, closes], 0, calc_wclprice)
}

/// Compute [`wclprice`] from `[high, low, close]`.
#[inline]
pub fn calc_wclprice([h, l, c]: [f64; 3]) -> f64 {
    (h + l + 2.0 * c) / 4.0
}

fn transform<const N: usize>(
    inputs: [&[Option<f64>]; N],
    lag: usize,
    price: impl Fn([f64; N]) -> f64 + Sync,
) -> Vec<Option<f64>> {
    let len = inputs[0].len();
    if inputs.iter().any(|s| s.len() != len) {
        return vec![None; len];
    }
    // Only the last column is lagged (previous close or ratio denominator).
    map_window_chunks(inputs[0], lag.saturating_add(1), |start, _, out| {
        let cols: [_; N] = std::array::from_fn(|i| {
            let offset = if i + 1 == N { start } else { start + lag };
            &inputs[i][offset..offset + out.len()]
        });
        for (i, row) in out.iter_mut().enumerate() {
            let mut values = [0.0; N];
            let mut valid = true;
            for (v, s) in values.iter_mut().zip(cols) {
                *v = s[i].unwrap_or(f64::NAN);
                valid &= v.is_finite();
            }
            *row = valid.then(|| price(values));
        }
    })
}

/// Return the true range spanning the current high, low and previous close.
pub fn trange(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([highs, lows, closes], 1, calc_trange)
}

/// Compute [`trange`] from `[high, low, previous close]`.
#[inline]
pub fn calc_trange([h, l, c]: [f64; 3]) -> f64 {
    h.max(c) - l.min(c)
}

/// Return the midpoint between the highest and lowest values in each window.
pub fn midpoint(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    midprice(data, data, period)
}

/// Return the midpoint between the highest high and lowest low in each window.
pub fn midprice(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if highs.len() != lows.len() || period < 2 {
        return vec![None; highs.len()];
    }
    map_window_chunks(highs, period, |start, high, out| {
        let low = &lows[start..start + high.len()];
        for_each_rolling_block(
            high.len(),
            period,
            |i| Some((high[i].finite()?, low[i].finite()?)),
            |(a, b), (c, d)| (a.max(c), b.min(d)),
            |i, (h, l)| out[i + 1 - period] = Some((h + l) * 0.5),
        );
    })
}

/// Compute [`midprice`] on contiguous inputs. Return values and warm-up length.
pub fn midprice_dense(highs: &[f64], lows: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    use std::sync::atomic::{AtomicBool, Ordering};
    if period < 2 || period > highs.len() || highs.len() != lows.len() {
        return None;
    }
    // Validate each overlapping chunk on its worker while the data is hot.
    let invalid = AtomicBool::new(false);
    let count = if std::ptr::eq(highs, lows) { 1 } else { 2 };
    let result = map_window_chunks(highs, period, |offset, high, out| {
        let low = &lows[offset..offset + high.len()];
        if !crate::utils::finite_window(&[high, low][..count], period) {
            invalid.store(true, Ordering::Relaxed);
            return;
        }
        // Each rolling window combines the suffix of one block and prefix of the next.
        let mut suffixes = vec![(0., 0.); period];
        for (block, rows) in out.chunks_mut(period).enumerate() {
            let start = block * period;
            let end = start + period - 1;
            let (mut h, mut l) = (high[end], low[end]);
            suffixes[period - 1] = (h, l);
            for j in (0..period - 1).rev() {
                h = high[start + j].max(h);
                l = low[start + j].min(l);
                suffixes[j] = (h, l);
            }
            rows[0] = (h + l) * 0.5;
            h = f64::NEG_INFINITY;
            l = f64::INFINITY;
            for (j, row) in rows.iter_mut().enumerate().skip(1) {
                h = h.max(high[end + j]);
                l = l.min(low[end + j]);
                let (ph, pl) = suffixes[j];
                *row = (ph.max(h) + pl.min(l)) * 0.5;
            }
        }
    });
    (!invalid.into_inner()).then_some((result, period - 1))
}

/// Return the fractional change from the price one period ago, or zero if that price was zero.
pub fn rocp(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    relative(data, period, calc_rocp)
}

/// Compute [`rocp`] from `[current price, lagged price]`.
#[inline]
pub fn calc_rocp([x, y]: [f64; 2]) -> f64 {
    if y == 0.0 {
        0.0
    } else {
        (x - y) / y
    }
}

/// Return the current price divided by the price one period ago, or zero for a zero denominator.
pub fn rocr(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    relative(data, period, calc_rocr)
}

/// Compute [`rocr`] from `[current price, lagged price]`.
#[inline]
pub fn calc_rocr([x, y]: [f64; 2]) -> f64 {
    if y == 0.0 {
        0.0
    } else {
        x / y
    }
}

/// Return the price ratio scaled to a base of 100, or zero for a zero denominator.
pub fn rocr100(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    relative(data, period, calc_rocr100)
}

/// Compute [`rocr100`] from `[current price, lagged price]`.
#[inline]
pub fn calc_rocr100(prices: [f64; 2]) -> f64 {
    calc_rocr(prices) * 100.0
}

fn relative(
    data: &[Option<f64>],
    period: usize,
    ratio: impl Fn([f64; 2]) -> f64 + Sync,
) -> Vec<Option<f64>> {
    if period == 0 {
        return vec![None; data.len()];
    }
    transform([data, data], period, ratio)
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: [Option<f64>; 5] = [Some(4.), Some(9.), None, Some(4.), Some(0.)];
    const L: [Option<f64>; 5] = [Some(2.), Some(8.), Some(2.), Some(2.), Some(0.)];

    #[test]
    fn avgprice_preserves_zero_and_skips_a_missing_high() {
        assert_eq!(
            avgprice(&L, &H, &L, &L),
            [Some(2.5), Some(8.25), None, Some(2.5), Some(0.)]
        );
    }

    #[test]
    fn medprice_preserves_zero_and_skips_a_missing_high() {
        assert_eq!(
            medprice(&H, &L),
            [Some(3.), Some(8.5), None, Some(3.), Some(0.)]
        );
    }

    #[test]
    fn typprice_preserves_zero_and_skips_a_missing_high() {
        assert_eq!(
            typprice(&H, &L, &L),
            [Some(8. / 3.), Some(25. / 3.), None, Some(8. / 3.), Some(0.)]
        );
    }

    #[test]
    fn wclprice_preserves_zero_and_skips_a_missing_high() {
        assert_eq!(
            wclprice(&H, &L, &L),
            [Some(2.5), Some(8.25), None, Some(2.5), Some(0.)]
        );
    }

    #[test]
    fn trange_includes_overnight_moves_and_uses_the_previous_close() {
        assert_eq!(
            trange(&H, &L, &L),
            [None, Some(7.), None, Some(2.), Some(2.)]
        );
    }

    #[test]
    fn midprice_dense_rejects_nonfinite_values_in_the_last_chunk() {
        let highs = vec![3.; 40_013];
        let mut lows = vec![1.; highs.len()];
        assert_eq!(
            midprice_dense(&highs, &lows, 14).unwrap().0[13..],
            vec![2.; highs.len() - 13]
        );
        *lows.last_mut().unwrap() = f64::INFINITY;
        assert!(midprice_dense(&highs, &lows, 14).is_none());
        assert!(midprice_dense(&lows, &lows, 14).is_none());
    }

    #[test]
    fn midprice_requires_a_full_pair_of_bars_after_a_gap() {
        assert_eq!(midprice(&H, &L, 2), [None, Some(5.5), None, None, Some(2.)]);
    }

    #[test]
    fn midpoint_discards_expired_extremes_and_restarts_after_a_gap() {
        let x = [Some(10.), Some(2.), Some(4.), None, Some(-2.), Some(2.)];
        assert_eq!(
            midpoint(&x, 2),
            [None, Some(6.), Some(3.), None, None, Some(0.)]
        );
    }
    const PRICES: [Option<f64>; 6] = [Some(0.), Some(2.), Some(3.), None, Some(6.), Some(8.)];

    #[test]
    fn rocp_uses_only_endpoints_and_returns_zero_for_a_zero_base() {
        assert_eq!(
            rocp(&PRICES, 2),
            [None, None, Some(0.), None, Some(1.), None]
        );
    }

    #[test]
    fn rocr_uses_only_endpoints_and_returns_zero_for_a_zero_base() {
        assert_eq!(
            rocr(&PRICES, 2),
            [None, None, Some(0.), None, Some(2.), None]
        );
    }

    #[test]
    fn rocr100_uses_only_endpoints_and_returns_zero_for_a_zero_base() {
        assert_eq!(
            rocr100(&PRICES, 2),
            [None, None, Some(0.), None, Some(200.), None]
        );
    }
}
