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
        .map(|i| {
            let high = highs[i].filter(|v| v.is_finite())?;
            let low = lows[i].filter(|v| v.is_finite())?;
            let volume = volumes[i].filter(|v| v.is_finite())?;
            Some(if volume == 0.0 {
                0.0
            } else {
                (high - low) / volume
            })
        })
        .collect()
}
