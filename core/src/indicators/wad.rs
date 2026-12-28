/// Return Williams Accumulation/Distribution by accumulating signed moves from the true low or
/// high.
pub fn wad(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    if highs.len() != lows.len() || highs.len() != closes.len() {
        return vec![None; highs.len()];
    }
    wad_iter(highs, lows, closes).collect()
}

/// Yield [`wad`] values up to the shortest input length.
pub fn wad_iter<'a, T: Copy + Into<Option<f64>>>(
    highs: &'a [T],
    lows: &'a [T],
    closes: &'a [T],
) -> impl Iterator<Item = Option<f64>> + 'a {
    let mut total = 0.0;
    let mut previous = None;
    (0..highs.len().min(lows.len().min(closes.len()))).map(move |i| {
        let current = closes[i].into().filter(|x| x.is_finite());
        let before = previous;
        previous = current;
        let close = current?;
        let high = highs[i].into().filter(|x| x.is_finite())?;
        let low = lows[i].into().filter(|x| x.is_finite())?;
        if let Some(prev) = before {
            if close > prev {
                total += close - low.min(prev);
            } else if close < prev {
                total += close - high.max(prev);
            }
        }
        Some(total)
    })
}
