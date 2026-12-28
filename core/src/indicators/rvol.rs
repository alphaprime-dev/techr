/// Return volume divided by the preceding window's mean volume, excluding the current bar.
pub fn rvol(volumes: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    rvol_iter(volumes, period).collect()
}

/// Yield [`rvol`] on dense or nullable volumes, leaving zero-mean windows unavailable.
pub fn rvol_iter<T: Copy + Into<Option<f64>>>(
    volumes: &[T],
    period: usize,
) -> impl Iterator<Item = Option<f64>> + '_ {
    let warmup = if period == 0 { volumes.len() } else { period };
    let (mut sum, mut count) = (0.0, 0);
    volumes.iter().enumerate().map(move |(i, &v)| {
        let Some(volume) = v.into().filter(|v| v.is_finite()) else {
            (sum, count) = (0.0, 0);
            return None;
        };
        let mut value = None;
        if count >= warmup {
            if sum != 0.0 {
                value = Some(volume / (sum / period as f64));
            }
            sum -= volumes[i - period].into().unwrap();
        }
        sum += volume;
        count += 1;
        value
    })
}

/// Compute dense relative volume when chunk sums agree exactly.
/// Mask the first `period` rows. Use [`rvol_iter`] on `None`.
pub fn rvol_dense(volumes: &[f64], period: usize) -> Option<Vec<f64>> {
    if period == 0 {
        return None;
    }
    crate::utils::parallel_rolling_sum(
        volumes.len(),
        period,
        period,
        |i| volumes[i],
        |i, sum| (sum != 0. && volumes[i].is_finite()).then(|| volumes[i] / (sum / period as f64)),
    )
}
