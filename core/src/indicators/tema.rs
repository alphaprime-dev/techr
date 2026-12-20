use super::ema;

pub fn tema(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let first = ema(data, period);
    let second = ema(&first, period);
    let third = ema(&second, period);
    first
        .into_iter()
        .zip(second)
        .zip(third)
        .map(|((a, b), c)| Some(3.0 * a? - 3.0 * b? + c?))
        .collect()
}
