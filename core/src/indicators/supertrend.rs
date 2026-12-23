use super::atr;

/// Supertrend seeded bullish at the first available Techr ATR.
/// Switches only when close strictly crosses the current final band;
/// equality keeps the trend. Gaps preserve bands and the last valid close.
pub fn supertrend(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
    multiplier: f64,
) -> Vec<Option<f64>> {
    let mut result = vec![None; high.len()];
    if high.len() != low.len()
        || high.len() != close.len()
        || !multiplier.is_finite()
        || multiplier < 0.0
    {
        return result;
    }
    let ranges = atr(high, low, close, period);
    let mut state: Option<(f64, f64, f64, bool)> = None;
    for i in 0..high.len() {
        let (Some(h), Some(l), Some(c), Some(a)) = (high[i], low[i], close[i], ranges[i]) else {
            continue;
        };
        if !h.is_finite() || !l.is_finite() || !c.is_finite() || !a.is_finite() {
            continue;
        }
        let mut upper = h / 2.0 + l / 2.0 + multiplier * a;
        let mut lower = h / 2.0 + l / 2.0 - multiplier * a;
        let bullish = if let Some((u, l, p, bullish)) = state {
            if upper >= u && p <= u {
                upper = u;
            }
            if lower <= l && p >= l {
                lower = l;
            }
            if bullish {
                c >= lower
            } else {
                c > upper
            }
        } else {
            true
        };
        state = Some((upper, lower, c, bullish));
        result[i] = Some(if bullish { lower } else { upper });
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_supertrend() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let high = load_data_nullable(&path, "h");
            let low = load_data_nullable(&path, "l");
            let close = load_data_nullable(&path, "c");
            assert_indicator(
                "supertrend",
                symbol,
                &supertrend(&high, &low, &close, 20, 3.0),
            );
        }
    }

    #[test]
    fn test_supertrend_preserves_state_across_gaps() {
        let close = [
            Some(10.),
            Some(10.),
            Some(8.),
            Some(7.),
            None,
            Some(7.),
            Some(7.),
        ];
        let high = close.map(|c| c.map(|v| v + 1.));
        let low = close.map(|c| c.map(|v| v - 1.));
        assert_eq!(
            supertrend(&high, &low, &close, 1, 1.),
            vec![None, Some(8.), Some(8.), Some(9.), None, None, Some(9.)]
        );
        assert_eq!(supertrend(&high, &low, &close, 0, 2.), vec![None; 7]);
    }

    #[test]
    fn test_supertrend_distinguishes_bands_and_preserves_trend_at_equality() {
        let high = [11., 11., 9., 8., 10., 11.].map(Some);
        let low = [9., 9., 7., 6., 8., 9.].map(Some);
        let close = [10., 10., 8., 7., 9., 10.].map(Some);
        assert_eq!(
            supertrend(&high, &low, &close, 1, 1.),
            vec![None, Some(8.), Some(8.), Some(9.), Some(9.), Some(8.)]
        );
    }

    #[test]
    fn test_supertrend_starts_bullish_at_techr_atr_seed() {
        let high = [2., 5., 3.].map(Some);
        let low = [0., 3., 1.].map(Some);
        let close = [1., 4., 2.].map(Some);
        // TA-Lib seeds at row 2 with a lower band of -1.5.
        assert_eq!(
            supertrend(&high, &low, &close, 2, 1.),
            vec![None, Some(0.), Some(0.)]
        );
        assert_eq!(supertrend(&high, &low, &close, 2, -1.), vec![None; 3]);
    }
}
