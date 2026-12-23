/// Prefer finite positive trading value, falling back to typical price times volume.
/// Each input slice represents one session. Skipped rows preserve the totals.
pub fn vwap(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    volume: &[Option<f64>],
    trading_value: Option<&[Option<f64>]>,
) -> Vec<Option<f64>> {
    let mut result = vec![None; high.len()];
    if high.len() != low.len()
        || high.len() != close.len()
        || high.len() != volume.len()
        || trading_value.is_some_and(|values| values.len() != high.len())
    {
        return result;
    }
    let mut total = 0.0;
    let mut weighted = 0.0;
    for i in 0..high.len() {
        let Some(v) = volume[i].filter(|v| v.is_finite() && *v > 0.0) else {
            continue;
        };
        let amount = trading_value
            .and_then(|values| values[i])
            .filter(|amount| amount.is_finite() && *amount > 0.0)
            .or_else(|| Some((high[i]? + low[i]? + close[i]?) / 3.0 * v));
        let Some(amount) = amount.filter(|amount| amount.is_finite()) else {
            continue;
        };
        total += v;
        weighted += amount;
        result[i] = Some(weighted / total);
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
            assert_indicator("vwap", symbol, &vwap(&high, &low, &close, &volume, None));
        }
    }

    #[test]
    fn test_vwap_anchors_to_input_and_preserves_totals_across_gaps() {
        // TA-Lib carries 0 before the first trade. Techr leaves it unavailable.
        let price = [Some(2.), Some(4.), None, Some(8.), Some(10.)];
        let volume = [Some(0.), Some(2.), Some(3.), Some(0.), Some(2.)];
        assert_eq!(vwap(&price, &price, &price, &[], None), vec![None; 5]);
        assert_eq!(
            vwap(&price, &price, &price, &volume, None),
            vec![None, Some(4.), None, None, Some(7.)]
        );
        assert_eq!(
            vwap(&price[4..], &price[4..], &price[4..], &volume[4..], None),
            vec![Some(10.)]
        );
    }

    #[test]
    fn test_vwap_falls_back_on_nonfinite_trading_value_and_skips_invalid_prices() {
        let price = [4., f64::NAN, f64::INFINITY, 8.].map(Some);
        let volume = [Some(1.); 4];
        let values = [Some(f64::NAN), None, None, Some(f64::INFINITY)];

        let result = vwap(&price, &price, &price, &volume, Some(&values));

        assert_eq!(result, [Some(4.), None, None, Some(6.)]);
    }

    #[test]
    fn test_vwap_uses_trading_value_and_skips_bars_without_volume() {
        let high = [None, Some(14.), Some(14.), Some(14.), Some(14.), Some(14.)];
        let low = [Some(9.); 6];
        let close = [Some(10.); 6];
        let volume = [Some(2.), Some(0.), None, Some(3.), Some(1.), Some(1.)];
        let values = [Some(28.), Some(100.), Some(200.), None, Some(0.), Some(-1.)];
        assert_eq!(
            vwap(&high, &low, &close, &volume, Some(&values)),
            vec![
                Some(14.),
                None,
                None,
                Some(61. / 5.),
                Some(12.),
                Some(83. / 7.)
            ]
        );
        assert_eq!(
            vwap(&high, &low, &close, &volume, Some(&values[..5])),
            vec![None; 6]
        );
    }
}
