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
    average_difference_iter(a, b, period).collect()
}

/// Stream the rolling difference mean, restarting on missing or non-finite differences.
pub fn average_difference_iter<'a, T: Copy + Into<Option<f64>> + 'a>(
    a: &'a [T],
    b: &'a [T],
    period: usize,
) -> impl Iterator<Item = Option<f64>> + 'a {
    let valid = a.len() == b.len() && (1..=a.len()).contains(&period);
    let (mut sum, mut count) = (0.0, 0);
    (0..a.len()).map(move |i| {
        if !valid {
            return None;
        }
        let Some(diff) = a[i]
            .into()
            .zip(b[i].into())
            .map(|(x, y)| x - y)
            .filter(|x| x.is_finite())
        else {
            (sum, count) = (0.0, 0);
            return None;
        };
        sum += diff;
        count += 1;
        if count < period {
            return None;
        }
        let mean = sum / period as f64;
        let start = i + 1 - period;
        sum -= a[start].into().unwrap() - b[start].into().unwrap();
        Some(mean)
    })
}
