/// Bill Williams' Market Facilitation Index.
pub fn marketfi(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    volumes: &[Option<f64>],
) -> Vec<Option<f64>> {
    if highs.len() != lows.len() || highs.len() != volumes.len() {
        return vec![None; highs.len()];
    }
    (0..highs.len())
        .map(|i| calc_marketfi(highs[i]?, lows[i]?, volumes[i]?))
        .collect()
}

#[inline]
pub fn calc_marketfi(high: f64, low: f64, volume: f64) -> Option<f64> {
    if !(high.is_finite() & low.is_finite() & volume.is_finite()) {
        return None;
    }
    Some(if volume == 0.0 {
        0.0
    } else {
        (high - low) / volume
    })
}
