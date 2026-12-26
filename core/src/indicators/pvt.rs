pub fn pvt(closes: &[Option<f64>], volumes: &[Option<f64>]) -> Vec<Option<f64>> {
    if closes.len() != volumes.len() {
        return vec![None; closes.len()];
    }
    let mut total = 0.0;
    let mut previous = None;
    closes
        .iter()
        .zip(volumes)
        .map(|(c, v)| {
            let current = c.filter(|x| x.is_finite());
            let before = previous;
            previous = current;
            let close = current?;
            let volume = v.filter(|x| x.is_finite())?;
            if let Some(prev) = before.filter(|p| *p != 0.0) {
                total += ((close - prev) / prev) * volume;
            }
            Some(total)
        })
        .collect()
}
