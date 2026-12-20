use super::wma;

/// Hull moving average; windows containing gaps are unavailable.
/// Half and square-root periods are floored, with a minimum of one.
pub fn hma(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period == 0 || period > data.len() {
        return vec![None; data.len()];
    }
    if period == 1 {
        return data.iter().map(|v| v.filter(|v| v.is_finite())).collect();
    }
    let half = wma(data, (period / 2).max(1));
    let full = wma(data, period);
    let difference: Vec<_> = half
        .iter()
        .zip(full)
        .map(|(a, b)| Some(2.0 * (*a)? - b?))
        .collect();
    wma(&difference, ((period as f64).sqrt() as usize).max(1))
        .into_iter()
        .map(|v| v.filter(|v| v.is_finite()))
        .collect()
}
