/// Cumulative typical-price VWAP anchored at the first row of the input.
/// Gaps preserve totals; slice or group the input to start a new session.
/// Negative volumes are unavailable; zero volume carries an existing average.
pub fn vwap(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    volume: &[Option<f64>],
) -> Vec<Option<f64>> {
    let mut result = vec![None; high.len()];
    if high.len() != low.len() || high.len() != close.len() || high.len() != volume.len() {
        return result;
    }
    let mut total = 0.0;
    let mut weighted = 0.0;
    for i in 0..high.len() {
        if let (Some(h), Some(l), Some(c), Some(v)) = (high[i], low[i], close[i], volume[i]) {
            if h.is_finite() && l.is_finite() && c.is_finite() && v.is_finite() && v >= 0.0 {
                total += v;
                weighted += (h / 3.0 + l / 3.0 + c / 3.0) * v;
                if total > 0.0 {
                    result[i] = Some(weighted / total);
                }
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_vwap() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let high = load_data_nullable(&path, "h");
            let low = load_data_nullable(&path, "l");
            let close = load_data_nullable(&path, "c");
            let volume = load_data_nullable(&path, "v");
            assert_indicator("vwap", symbol, &vwap(&high, &low, &close, &volume));
        }
    }

    #[test]
    fn test_vwap_anchors_to_input_and_preserves_totals_across_gaps() {
        // TA-Lib carries 0 before the first trade. Techr leaves it unavailable.
        let price = [Some(2.), Some(4.), None, Some(8.), Some(10.)];
        let volume = [Some(0.), Some(2.), Some(3.), Some(0.), Some(2.)];
        assert_eq!(vwap(&price, &price, &price, &[]), vec![None; 5]);
        assert_eq!(
            vwap(&price, &price, &price, &volume),
            vec![None, Some(4.), None, Some(4.), Some(7.)]
        );
        assert_eq!(
            vwap(&price[4..], &price[4..], &price[4..], &volume[4..]),
            vec![Some(10.)]
        );
    }
}
