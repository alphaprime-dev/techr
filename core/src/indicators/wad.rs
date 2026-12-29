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
    highs
        .iter()
        .zip(lows)
        .zip(closes)
        .map(move |((&h, &l), &c)| {
            let current = c.into().filter(|x| x.is_finite());
            let before = std::mem::replace(&mut previous, current);
            let close = current?;
            let high = h.into().filter(|x| x.is_finite())?;
            let low = l.into().filter(|x| x.is_finite())?;
            let prev = before.unwrap_or(close);
            if close > prev {
                total += close - low.min(prev);
            } else if close < prev {
                total += close - high.max(prev);
            }
            Some(total)
        })
}
