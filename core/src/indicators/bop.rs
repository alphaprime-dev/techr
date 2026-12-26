pub fn bop(
    opens: &[Option<f64>],
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    if [highs, lows, closes].iter().any(|s| s.len() != opens.len()) {
        return vec![None; opens.len()];
    }
    (0..opens.len())
        .map(|i| calc_bop(opens[i]?, highs[i]?, lows[i]?, closes[i]?))
        .collect()
}

#[inline]
pub fn calc_bop(open: f64, high: f64, low: f64, close: f64) -> Option<f64> {
    let range = high - low;
    let body = close - open;
    if !range.is_finite() || !body.is_finite() {
        return None;
    }
    Some(if range <= 0.0 { 0.0 } else { body / range })
}
