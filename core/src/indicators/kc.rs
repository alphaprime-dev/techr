use super::{atr, ema};

/// Keltner channels around the typical-price EMA, using Techr ATR.
/// The same period controls both averages; gaps follow EMA and ATR rules.
pub fn kc(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
    multiplier: f64,
) -> (Vec<Option<f64>>, Vec<Option<f64>>, Vec<Option<f64>>) {
    if high.len() != low.len()
        || high.len() != close.len()
        || !multiplier.is_finite()
        || multiplier < 0.0
    {
        return (
            vec![None; high.len()],
            vec![None; high.len()],
            vec![None; high.len()],
        );
    }
    let middle = kc_middle(high, low, close, period);
    let ranges = atr(high, low, close, period);
    let upper = band(&middle, &ranges, multiplier);
    let lower = band(&middle, &ranges, -multiplier);
    (upper, middle, lower)
}

pub fn kc_upper(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
    multiplier: f64,
) -> Vec<Option<f64>> {
    kc_side(high, low, close, period, multiplier, 1.0)
}

pub fn kc_middle(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    if high.len() != low.len() || high.len() != close.len() {
        return vec![None; high.len()];
    }
    let typical: Vec<_> = high
        .iter()
        .zip(low)
        .zip(close)
        .map(|((h, l), c)| Some((*h)? / 3.0 + (*l)? / 3.0 + (*c)? / 3.0))
        .collect();
    ema(&typical, period)
}

pub fn kc_lower(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
    multiplier: f64,
) -> Vec<Option<f64>> {
    kc_side(high, low, close, period, multiplier, -1.0)
}

fn kc_side(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
    multiplier: f64,
    direction: f64,
) -> Vec<Option<f64>> {
    if !multiplier.is_finite() || multiplier < 0.0 {
        return vec![None; high.len()];
    }
    band(
        &kc_middle(high, low, close, period),
        &atr(high, low, close, period),
        direction * multiplier,
    )
}

fn band(middle: &[Option<f64>], ranges: &[Option<f64>], factor: f64) -> Vec<Option<f64>> {
    middle
        .iter()
        .zip(ranges)
        .map(|(&m, &a)| Some(m? + factor * a?))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_kc() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let high = load_data_nullable(&path, "h");
            let low = load_data_nullable(&path, "l");
            let close = load_data_nullable(&path, "c");
            let (upper, middle, lower) = kc(&high, &low, &close, 20, 2.0);
            assert_indicator("kc_upper", symbol, &upper);
            assert_indicator("kc_middle", symbol, &middle);
            assert_indicator("kc_lower", symbol, &lower);
        }
    }

    #[test]
    fn test_keltner_center_uses_typical_price_instead_of_close() {
        let high = [Some(8.); 3];
        let low = [Some(2.); 3];
        let close = [Some(2.); 3];
        assert_eq!(
            crate::round_vec(kc_middle(&high, &low, &close, 2), 8),
            vec![None, Some(4.), Some(4.)]
        );
    }

    #[test]
    fn test_kc_uses_full_history_ema_and_techr_atr_seed() {
        let high = [2., 5., 3.].map(Some);
        let low = [0., 3., 1.].map(Some);
        let close = [1., 4., 2.].map(Some);
        // TA-Lib rebases the EMA at the joint lookback, giving 3 at row 2.
        let (upper, middle, lower) = kc(&high, &low, &close, 2, 2.);
        assert_eq!(
            crate::round_vec(middle, 8),
            vec![None, Some(2.5), Some(2.16666667)]
        );
        assert_eq!(upper[1], Some(10.5));
        assert_eq!(lower[1], Some(-5.5));
    }
}
