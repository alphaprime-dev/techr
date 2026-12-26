pub fn wad(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    if highs.len() != lows.len() || highs.len() != closes.len() {
        return vec![None; highs.len()];
    }
    let mut total = 0.0;
    let mut previous = None;
    (0..highs.len())
        .map(|i| {
            let current = closes[i].filter(|x| x.is_finite());
            let before = previous;
            previous = current;
            let close = current?;
            let high = highs[i].filter(|x| x.is_finite())?;
            let low = lows[i].filter(|x| x.is_finite())?;
            if let Some(prev) = before {
                if close > prev {
                    total += close - low.min(prev);
                } else if close < prev {
                    total += close - high.max(prev);
                }
            }
            Some(total)
        })
        .collect()
}
