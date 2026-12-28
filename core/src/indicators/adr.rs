/// Return the average daily range as the rolling mean of high minus low.
pub fn adr(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    average_difference(highs, lows, period)
}

/// Return the Qstick indicator as the rolling mean of close minus open.
pub fn qstick(opens: &[Option<f64>], closes: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    average_difference(closes, opens, period)
}

/// Return the rolling mean of the first series minus the second.
pub fn average_difference<T: Copy + Into<Option<f64>>>(
    a: &[T],
    b: &[T],
    period: usize,
) -> Vec<Option<f64>> {
    let mut out = vec![None; a.len()];
    if a.len() != b.len() || period == 0 || period > a.len() {
        return out;
    }
    let (mut sum, mut count) = (0.0, 0);
    for (i, result) in out.iter_mut().enumerate() {
        let Some(diff) = a[i]
            .into()
            .zip(b[i].into())
            .map(|(x, y)| x - y)
            .filter(|x| x.is_finite())
        else {
            (sum, count) = (0.0, 0);
            continue;
        };
        sum += diff;
        count += 1;
        if count >= period {
            *result = Some(sum / period as f64);
            let start = i + 1 - period;
            sum -= a[start].into().unwrap() - b[start].into().unwrap();
        }
    }
    out
}
