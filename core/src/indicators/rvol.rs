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
    let (mut sum, mut count, mut zeros) = (0.0, 0, 0);
    volumes.iter().enumerate().map(move |(i, &v)| {
        let Some(volume) = v.into().filter(|v| v.is_finite()) else {
            (sum, count, zeros) = (0.0, 0, 0);
            return None;
        };
        let mut value = None;
        if count >= warmup {
            let mean = sum / period as f64;
            if mean != 0.0 {
                value = Some(volume / mean);
            }
            let start = i - period;
            sum = crate::utils::remaining_sum(
                sum,
                volumes[start].into().unwrap(),
                zeros >= period - 1,
                || volumes[start + 1..i].iter().map(|&x| x.into().unwrap()),
            );
        }
        sum += volume;
        zeros = if volume == 0. { zeros + 1 } else { 0 };
        count += 1;
        value
    })
}

/// Compute dense relative volume when chunk sums agree exactly.
/// Return values and warm-up length. Use [`rvol_iter`] on `None`.
pub fn rvol_dense(volumes: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    if period == 0 {
        return None;
    }
    crate::utils::parallel_rolling_sum(
        volumes.len(),
        period,
        period,
        |i| volumes[i],
        |i, sum| {
            let mean = sum / period as f64;
            (mean != 0. && volumes[i].is_finite()).then(|| volumes[i] / mean)
        },
    )
    .map(|values| (values, period))
}

#[test]
fn fractional_volume_expires_before_a_zero_window() {
    let v = [0.1, 0.2, 0., 0., 1e-30, 1e-30];
    let expected = [None, None, Some(0.), Some(0.), None, Some(2.)];
    assert_eq!(rvol(&v.map(Some), 2), expected);
    let mut long = vec![1.; 40_000];
    long[100..106].copy_from_slice(&v);
    assert!(rvol_dense(&long, 2).is_none());
    assert_eq!(rvol_iter(&long, 2).nth(104), Some(None));
}

#[test]
fn rvol_recovers_after_successive_drops_in_volume() {
    let v = [1e9, 15.00000005, 3e-7, 3e-7, 3e-7, 3e-7].map(Some);
    assert_eq!(rvol(&v, 2)[4], Some(1.));
    assert_eq!(rvol(&v, 3)[5], Some(1.));
}
composite_stream!(
    Rvol,
    use crate::stream::Sma;
    (volumes), (period: usize = 20 => DEFAULT_PERIOD), 1,
    {
        mean: Sma = Sma::new(period),
        previous: Option<f64> = None,
    },
    |s| {
        let volume = volumes.filter(|v| v.is_finite());
        let mean = s.previous;
        s.previous = s.mean.commit(volume);
        Some(volume? / mean.filter(|&v| v != 0.)?)
    }
);
