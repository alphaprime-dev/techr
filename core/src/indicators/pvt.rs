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
    let mut previous = 0.0;
    closes.iter().zip(volumes).map(move |(&c, &v)| {
        let current = c.into().filter(|x| x.is_finite());
        // Missing and zero closes both skip the next return.
        let prev = std::mem::replace(&mut previous, current.unwrap_or(0.0));
        let close = current?;
        let volume = v.into().filter(|x| x.is_finite())?;
        if prev != 0.0 {
            total += ((close - prev) / prev) * volume;
        }
        Some(total)
    })
}
