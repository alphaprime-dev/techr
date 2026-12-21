/// Choppiness over complete true-range windows, including the preceding close.
/// Flat ranges and periods below two are unavailable.
pub fn chop(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let mut result = vec![None; high.len()];
    if high.len() != low.len() || high.len() != close.len() || period < 2 || period >= high.len() {
        return result;
    }
    for i in period..high.len() {
        let mut highest = f64::NEG_INFINITY;
        let mut lowest = f64::INFINITY;
        let mut total = 0.0;
        let mut valid = true;
        for j in i + 1 - period..=i {
            match (high[j], low[j], close[j - 1], close[j]) {
                (Some(h), Some(l), Some(p), Some(c))
                    if h.is_finite() && l.is_finite() && p.is_finite() && c.is_finite() =>
                {
                    highest = highest.max(h);
                    lowest = lowest.min(l);
                    total += h.max(p) - l.min(p);
                }
                _ => {
                    valid = false;
                    break;
                }
            }
        }
        if valid && highest > lowest && total > 0.0 {
            result[i] = Some(100.0 * (total / (highest - lowest)).ln() / (period as f64).ln());
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_chop() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let high = load_data_nullable(&path, "h");
            let low = load_data_nullable(&path, "l");
            let close = load_data_nullable(&path, "c");
            assert_indicator("chop", symbol, &chop(&high, &low, &close, 20));
        }
    }

    #[test]
    fn test_chop_recovers_only_after_complete_true_range_windows() {
        let price = [
            Some(1.),
            Some(2.),
            Some(3.),
            None,
            Some(5.),
            Some(6.),
            Some(7.),
        ];
        assert_eq!(
            chop(&price, &price, &price, 2),
            vec![None, None, Some(100.), None, None, None, Some(100.)]
        );
    }

    #[test]
    fn test_chop_flat_range_is_unavailable() {
        // TA-Lib returns 100 for a flat window.
        let data = [Some(1.); 3];
        for period in [1, 2] {
            assert_eq!(chop(&data, &data, &data, period), vec![None; 3]);
        }
    }
}
