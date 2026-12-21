use super::atr;

/// ATR as a percentage of close, using Techr's ATR warm-up and gap rules.
/// A zero close produces zero, as in TA-Lib.
pub fn natr(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    if high.len() != low.len() || high.len() != close.len() {
        return vec![None; high.len()];
    }
    atr(high, low, close, period)
        .into_iter()
        .zip(close)
        .map(|(a, c)| {
            let a = a.filter(|v| v.is_finite())?;
            let c = c.filter(|v| v.is_finite())?;
            Some(if c == 0.0 { 0.0 } else { 100.0 * a / c })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_natr() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let high = load_data_nullable(&path, "h");
            let low = load_data_nullable(&path, "l");
            let close = load_data_nullable(&path, "c");
            assert_indicator("natr", symbol, &natr(&high, &low, &close, 20));
        }
    }

    #[test]
    fn test_natr_uses_techr_atr_seed_and_normalizes_period_one() {
        let high = [2., 5., 3.].map(Some);
        let low = [0., 3., 1.].map(Some);
        let close = [1., 4., 2.].map(Some);
        // TA-Lib starts at row 2 and returns raw TR for period 1.
        assert_eq!(
            natr(&high, &low, &close, 2),
            vec![None, Some(100.), Some(175.)]
        );
        assert_eq!(
            natr(&high, &low, &close, 1),
            vec![None, Some(100.), Some(150.)]
        );
        assert_eq!(
            natr(&high, &low, &[Some(0.); 3], 2),
            vec![None, Some(0.), Some(0.)]
        );
        assert_eq!(natr(&high, &[], &close, 2), vec![None; 3]);
    }
}
