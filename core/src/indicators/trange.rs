use super::price::transform;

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

composite_stream!(
    Trange, (high, low, close), (), 1,
    { previous: Option<f64> = None },
    |s| {
        let previous = std::mem::replace(&mut s.previous, close);
        let values = [high?, low?, previous?];
        values
            .into_iter()
            .all(f64::is_finite)
            .then(|| super::calc_trange(values))
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_preserves_previous_close_and_recovers_after_gaps() {
        let high = [
            Some(4.),
            Some(9.),
            None,
            Some(4.),
            Some(0.),
            Some(4.),
            Some(1.),
            Some(10.),
        ];
        let low = [
            Some(2.),
            Some(8.),
            Some(2.),
            Some(2.),
            Some(0.),
            None,
            Some(0.),
            Some(8.),
        ];
        let close = [3., 8.5, 3., 2.5, 0., 3., 0.5, 9.].map(Some);
        let mut state = super::stream::Trange::new();
        let expected = super::trange(&high, &low, &close);
        for i in 0..high.len() {
            state.preview(100., 0., 22.);
            assert_eq!(state.preview(high[i], low[i], close[i]), expected[i]);
            assert_eq!(state.commit(high[i], low[i], close[i]), expected[i]);
        }
        assert_eq!(state.initialize(&high, &low, &close), expected);
    }

    #[test]
    fn trange_includes_overnight_moves_and_uses_the_previous_close() {
        let high = [Some(4.), Some(9.), None, Some(4.), Some(0.)];
        let low = [Some(2.), Some(8.), Some(2.), Some(2.), Some(0.)];

        assert_eq!(
            trange(&high, &low, &low),
            [None, Some(7.), None, Some(2.), Some(2.)]
        );
    }
}
