pub fn ibs(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    if highs.len() != lows.len() || highs.len() != closes.len() {
        return vec![None; highs.len()];
    }
    (0..highs.len())
        .map(|i| {
            let high = highs[i].filter(|x| x.is_finite())?;
            let low = lows[i].filter(|x| x.is_finite())?;
            let close = closes[i].filter(|x| x.is_finite())?;
            Some(if high == low {
                0.5
            } else {
                (close - low) / (high - low)
            })
        })
        .collect()
}
