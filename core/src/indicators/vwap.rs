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
