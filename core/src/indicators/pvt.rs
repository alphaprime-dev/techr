/// Return Price Volume Trend by accumulating volume times the fractional change in close.
pub fn pvt(closes: &[Option<f64>], volumes: &[Option<f64>]) -> Vec<Option<f64>> {
    if closes.len() != volumes.len() {
        return vec![None; closes.len()];
    }
    pvt_iter(closes, volumes).collect()
}

/// Yield [`pvt`] values up to the shortest input length.
pub fn pvt_iter<'a, T: Copy + Into<Option<f64>>>(
    closes: &'a [T],
    volumes: &'a [T],
) -> impl Iterator<Item = Option<f64>> + 'a {
    let mut total = 0.0;
    let mut previous = None;
    (0..closes.len().min(volumes.len())).map(move |i| {
        let current = closes[i].into().filter(|x| x.is_finite());
        let before = previous;
        previous = current;
        let close = current?;
        let volume = volumes[i].into().filter(|x| x.is_finite())?;
        if let Some(prev) = before.filter(|p| *p != 0.0) {
            total += ((close - prev) / prev) * volume;
        }
        Some(total)
    })
}
