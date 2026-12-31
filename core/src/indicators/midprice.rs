use crate::utils::{for_each_rolling_block, map_window_chunks, WindowValue};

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

composite_stream!(
    Midprice,
    use super::super::momentum::RangeWindow;
    (highs, lows), (period: usize = 14 => DEFAULT_PERIOD), 1,
    { window: RangeWindow = RangeWindow::default() },
    |s| {
        if s.period < 2 {
            return None;
        }
        let (h, l) = s.window.range(highs.filter(|x| x.is_finite()), lows.filter(|x| x.is_finite()), s.period)?;
        Some((h + l) * 0.5)
    }
);

#[cfg(test)]
mod tests {
    use super::*;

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
        let high = [Some(4.), Some(9.), None, Some(4.), Some(0.)];
        let low = [Some(2.), Some(8.), Some(2.), Some(2.), Some(0.)];

        assert_eq!(
            midprice(&high, &low, 2),
            [None, Some(5.5), None, None, Some(2.)]
        );
    }
}
