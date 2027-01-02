use crate::utils::finite_window;

/// Wilder's swing index relative to the daily limit move.
pub fn si(
    o: &[Option<f64>],
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    limit_move: f64,
) -> Vec<Option<f64>> {
    swings::<false>(o, h, l, c, limit_move)
}

/// Return [`si`] values and their warm-up length, or `None` to use the nullable path.
pub fn si_dense(
    o: &[f64],
    h: &[f64],
    l: &[f64],
    c: &[f64],
    limit_move: f64,
) -> Option<(Vec<f64>, usize)> {
    dense_swings::<false>(o, h, l, c, limit_move)
}

pub(super) fn swings<const ACCUMULATE: bool>(
    o: &[Option<f64>],
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    limit: f64,
) -> Vec<Option<f64>> {
    let len = o.len();
    if !(1e-8..=3e37).contains(&limit) || [h, l, c].iter().any(|x| x.len() != len) {
        return vec![None; len];
    }
    let mut state = Swing::default();
    (0..len)
        .map(|i| state.next(o[i], h[i], l[i], c[i], limit, ACCUMULATE))
        .collect()
}

#[inline]
fn swing_index(
    high: f64,
    low: f64,
    close: f64,
    prev: f64,
    current: f64,
    body: f64,
    limit: f64,
) -> f64 {
    let up = (high - prev).abs();
    let down = (low - prev).abs();
    let k = up.max(down);
    let range = (up - 0.5 * down)
        .max(down - 0.5 * up)
        .max((high - low).abs())
        + 0.25 * body.abs();

    let n = close - prev + 0.5 * current + 0.25 * body;
    if range == 0. {
        0.
    } else {
        50. * (n / range) * (k / limit)
    }
}

pub(super) fn dense_swings<const ACCUMULATE: bool>(
    o: &[f64],
    h: &[f64],
    l: &[f64],
    c: &[f64],
    limit: f64,
) -> Option<(Vec<f64>, usize)> {
    if !(1e-8..=3e37).contains(&limit) || !finite_window(&[o, h, l, c], 1) {
        return None;
    }
    // SI depends only on adjacent bars. ASI must still add each swing in time order.
    let mut values = crate::utils::map_window_chunks(c, 2, |offset, prices, rows| {
        for (j, row) in rows.iter_mut().enumerate() {
            let i = offset + j + 1;
            *row = swing_index(
                h[i],
                l[i],
                prices[j + 1],
                prices[j],
                prices[j + 1] - o[i],
                prices[j] - o[i - 1],
                limit,
            );
        }
    });
    if ACCUMULATE {
        let mut total = 0.;
        for value in &mut values {
            total += *value;
            *value = total;
        }
    }
    Some((values, usize::from(!ACCUMULATE)))
}

composite_stream!(
    Si,
    use super::super::si::Swing;
    (open, high, low, close),
    (limit_move: f64 = 3.0 => DEFAULT_LIMIT_MOVE), 1,
    { swing: Swing = Swing::default() },
    |s| {
        s.swing.next(open, high, low, close, s.limit_move, false)
    }
);

#[derive(Default, Clone)]
pub(super) struct Swing {
    previous: Option<(f64, f64)>,
    sum: f64,
}
impl Swing {
    pub(super) fn next(
        &mut self,
        open: Option<f64>,
        high: Option<f64>,
        low: Option<f64>,
        close: Option<f64>,
        limit: f64,
        accumulate: bool,
    ) -> Option<f64> {
        if !(1e-8..=3e37).contains(&limit) {
            return None;
        }
        let (Some(open), Some(high), Some(low), Some(close)) = (open, high, low, close) else {
            self.previous = None;
            return None;
        };
        if ![open, high, low, close].into_iter().all(f64::is_finite) {
            self.previous = None;
            return None;
        }
        let current = close - open;
        let Some((prev, body)) = self.previous.replace((close, current)) else {
            self.sum = 0.;
            return accumulate.then_some(0.);
        };
        let swing = swing_index(high, low, close, prev, current, body, limit);
        self.sum += swing;
        Some(if accumulate { self.sum } else { swing })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{asi, asi_dense};
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [o, h, l, c] = ["o", "h", "l", "c"].map(|field| load_data_nullable(&path, field));
            assert_indicator("si", symbol, &si(&o, &h, &l, &c, 3.0));
        }
    }

    #[test]
    fn swing_chunks_keep_the_previous_bar_and_accumulate_in_order() {
        let prices: Vec<_> = (0..40_001)
            .map(|i| 2.0 + ((i * 173) % 419) as f64 / 7.0)
            .collect();
        let shifted: Vec<_> = prices.iter().map(|v| v + 0.25).collect();
        let a: Vec<_> = prices.iter().copied().map(Some).collect();
        let b: Vec<_> = shifted.iter().copied().map(Some).collect();
        let (swing, warmup) = si_dense(&prices, &shifted, &prices, &shifted, 3.).unwrap();
        let (total, first) = asi_dense(&prices, &shifted, &prices, &shifted, 3.).unwrap();
        assert_eq!((warmup, first), (1, 0));
        let expected = si(&a, &b, &a, &b, 3.);
        let cumulative = asi(&a, &b, &a, &b, 3.);
        for i in 1..prices.len() {
            assert_eq!(Some(swing[i]), expected[i]);
            assert_eq!(Some(total[i]), cumulative[i]);
        }
    }

    super::super::momentum::flat_after_gap!(si_is_zero_after_two_flat_bars, 1, 0., |x| si(
        &x, &x, &x, &x, 3.
    ));
}
