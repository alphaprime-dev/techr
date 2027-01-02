/// Return Bill Williams' Market Facilitation Index as range divided by volume, or zero for zero
/// volume.
pub fn marketfi(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    volumes: &[Option<f64>],
) -> Vec<Option<f64>> {
    if highs.len() != lows.len() || highs.len() != volumes.len() {
        return vec![None; highs.len()];
    }
    crate::utils::map_bars(highs.len(), |i| {
        calc_marketfi(highs[i]?, lows[i]?, volumes[i]?)
    })
}

/// Compute one [`marketfi`] value.
#[inline]
pub fn calc_marketfi(high: f64, low: f64, volume: f64) -> Option<f64> {
    if !(high.is_finite() & low.is_finite() & volume.is_finite()) {
        return None;
    }
    Some(marketfi_finite([high, low, volume]))
}

/// Compute [`marketfi`] for finite high, low and volume inputs.
#[inline]
pub fn marketfi_finite([high, low, volume]: [f64; 3]) -> f64 {
    if volume == 0.0 {
        0.0
    } else {
        (high - low) / volume
    }
}
composite_stream!(Marketfi, (highs, lows, volumes), (), 1, {}, |_state| {
    super::calc_marketfi(highs?, lows?, volumes?)
});
