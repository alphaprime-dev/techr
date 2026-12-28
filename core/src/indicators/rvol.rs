/// Return volume divided by the preceding window's mean volume, excluding the current bar.
pub fn rvol(volumes: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; volumes.len()];
    if period == 0 || period >= volumes.len() {
        return out;
    }
    let (mut sum, mut count) = (0.0, 0);
    for (i, result) in out.iter_mut().enumerate() {
        let Some(volume) = volumes[i].filter(|v| v.is_finite()) else {
            (sum, count) = (0.0, 0);
            continue;
        };
        if count >= period {
            if sum != 0.0 {
                *result = Some(volume / (sum / period as f64));
            }
            sum -= volumes[i - period].unwrap();
        }
        sum += volume;
        count += 1;
    }
    out
}
