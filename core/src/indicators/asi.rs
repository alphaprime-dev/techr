use super::si::{dense_swings, swings};

/// Accumulate the swing index from zero at each continuous run of bars.
pub fn asi(
    o: &[Option<f64>],
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    limit_move: f64,
) -> Vec<Option<f64>> {
    swings::<true>(o, h, l, c, limit_move)
}

/// Return [`asi`] values and their warm-up length, or `None` to use the nullable path.
pub fn asi_dense(
    o: &[f64],
    h: &[f64],
    l: &[f64],
    c: &[f64],
    limit_move: f64,
) -> Option<(Vec<f64>, usize)> {
    dense_swings::<true>(o, h, l, c, limit_move)
}

composite_stream!(
    Asi,
    use super::super::si::Swing;
    (open, high, low, close),
    (limit_move: f64 = 3.0 => DEFAULT_LIMIT_MOVE), 1,
    { swing: Swing = Swing::default() },
    |s| {
        s.swing.next(open, high, low, close, s.limit_move, true)
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [o, h, l, c] = ["o", "h", "l", "c"].map(|field| load_data_nullable(&path, field));
            assert_indicator("asi", symbol, &asi(&o, &h, &l, &c, 3.0));
        }
    }

    #[test]
    fn asi_starts_at_zero_and_discards_the_pre_gap_total() {
        let prices = [Some(1.), Some(3.), None, Some(2.)];
        assert_eq!(
            asi(&prices, &prices, &prices, &prices, 2.),
            [Some(0.), Some(100.), None, Some(0.)]
        );
    }
}
