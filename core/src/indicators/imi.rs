/// Return the Intraday Momentum Index as the percentage of total body length from rising candles.
pub fn imi(opens: &[Option<f64>], closes: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    imi_slices(opens, closes, period)
}

/// Compute [`imi`] on dense or nullable price slices.
pub fn imi_slices<T: Copy + Into<Option<f64>>>(
    opens: &[T],
    closes: &[T],
    period: usize,
) -> Vec<Option<f64>> {
    let mut out = vec![None; opens.len()];
    if opens.len() != closes.len() || period < 2 || period > opens.len() {
        return out;
    }
    let (mut gains, mut losses, mut count, mut flat) = (0.0, 0.0, 0, 0);
    for (i, result) in out.iter_mut().enumerate() {
        let Some(body) = closes[i]
            .into()
            .zip(opens[i].into())
            .map(|(c, o)| c - o)
            .filter(|x| x.is_finite())
        else {
            (gains, losses, count, flat) = (0.0, 0.0, 0, 0);
            continue;
        };
        gains += body.max(0.0);
        losses += (-body).max(0.0);
        flat = if body == 0.0 { flat + 1 } else { 0 };
        count += 1;
        if count >= period {
            if flat >= period {
                gains = 0.0;
                losses = 0.0;
                *result = Some(50.0);
            } else {
                *result = Some(100.0 * gains / (gains + losses));
            }
            let start = i + 1 - period;
            let old = closes[start].into().unwrap() - opens[start].into().unwrap();
            gains -= old.max(0.0);
            losses -= (-old).max(0.0);
        }
    }
    out
}
