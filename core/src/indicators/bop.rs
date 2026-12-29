/// Return Balance of Power as the signed candle body divided by its range, or zero for a
/// nonpositive range.
pub fn bop(
    opens: &[Option<f64>],
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    if [highs, lows, closes].iter().any(|s| s.len() != opens.len()) {
        return vec![None; opens.len()];
    }
    crate::utils::map_bars(opens.len(), |i| {
        calc_bop(opens[i]?, highs[i]?, lows[i]?, closes[i]?)
    })
}

/// Compute one [`bop`] value.
#[inline]
pub fn calc_bop(open: f64, high: f64, low: f64, close: f64) -> Option<f64> {
    let range = high - low;
    let body = close - open;
    if !range.is_finite() || !body.is_finite() {
        return None;
    }
    Some(if range <= 0.0 { 0.0 } else { body / range })
}
composite_stream!(Bop, (opens, highs, lows, closes), (), 1, {}, |_state| {
    super::calc_bop(opens?, highs?, lows?, closes?)
});
