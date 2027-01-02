/// Return the average daily range as the rolling mean of high minus low.
pub fn adr(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    average_difference(highs, lows, period)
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
    let (mut sum, mut count, mut zeros) = (0.0, 0, 0);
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
            (sum, count, zeros) = (0.0, 0, 0);
            return None;
        };
        sum += diff;
        zeros = if diff == 0. { zeros + 1 } else { 0 };
        count += 1;
        if count < period {
            return None;
        }
        let mean = sum / period as f64;
        let start = i + 1 - period;
        let difference = |j: usize| a[j].into().unwrap() - b[j].into().unwrap();
        sum = crate::utils::remaining_sum(sum, difference(start), zeros >= period - 1, || {
            (start + 1..=i).map(difference)
        });
        Some(mean)
    })
}

/// Compute a dense rolling mean of differences when chunk sums agree exactly.
/// Return values and warm-up length. Use [`average_difference_iter`] on `None`.
pub fn average_difference_dense(a: &[f64], b: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    if a.len() != b.len() || period == 0 {
        return None;
    }
    crate::utils::parallel_rolling_sum(
        a.len(),
        period,
        period - 1,
        |i| a[i] - b[i],
        |_, sum| Some(sum / period as f64),
    )
    .map(|values| (values, period - 1))
}
composite_stream!(
    Adr,
    use crate::stream::Sma;
    (highs, lows), (period: usize = 14 => DEFAULT_PERIOD), 1,
    {
        mean: Sma = Sma::new(period),
    },
    |s| {
        let diff = highs.zip(lows).map(|(h, l)| h - l).filter(|x| x.is_finite());
        s.mean.commit(diff)
    }
);
