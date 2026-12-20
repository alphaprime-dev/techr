use super::ema;

pub fn dema(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let first = ema(data, period);
    let second = ema(&first, period);
    first
        .into_iter()
        .zip(second)
        .map(|(a, b)| Some(2.0 * a? - b?))
        .collect()
}
