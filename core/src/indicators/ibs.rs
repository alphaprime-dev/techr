/// Return Internal Bar Strength as the close's position in the high-low range, or 0.5 for a flat
/// bar.
pub fn ibs(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    if highs.len() != lows.len() || highs.len() != closes.len() {
        return vec![None; highs.len()];
    }
    crate::utils::map_bars(highs.len(), |i| calc_ibs(highs[i]?, lows[i]?, closes[i]?))
}

/// Compute one [`ibs`] value.
#[inline]
pub fn calc_ibs(high: f64, low: f64, close: f64) -> Option<f64> {
    if !(high.is_finite() & low.is_finite() & close.is_finite()) {
        return None;
    }
    Some(ibs_finite([high, low, close]))
}

/// Compute [`ibs`] for finite high, low and close inputs.
#[inline]
pub fn ibs_finite([high, low, close]: [f64; 3]) -> f64 {
    if high == low {
        0.5
    } else {
        (close - low) / (high - low)
    }
}
composite_stream!(Ibs, (highs, lows, closes), (), 1, {}, |_state| {
    super::calc_ibs(highs?, lows?, closes?)
});
