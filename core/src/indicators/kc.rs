use super::{atr, ema};

/// Keltner channels around the close EMA, using Techr ATR.
pub fn kc(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
    sigma: f64,
) -> (Vec<Option<f64>>, Vec<Option<f64>>, Vec<Option<f64>>) {
    if high.len() != low.len() || high.len() != close.len() || !sigma.is_finite() || sigma < 0.0 {
        return (
            vec![None; high.len()],
            vec![None; high.len()],
            vec![None; high.len()],
        );
    }
    let middle = ema(close, period);
    let ranges = atr(high, low, close, period);
    let upper = middle
        .iter()
        .zip(&ranges)
        .map(|(m, a)| Some((*m)? + sigma * (*a)?))
        .collect();
    let lower = middle
        .iter()
        .zip(&ranges)
        .map(|(m, a)| Some((*m)? - sigma * (*a)?))
        .collect();
    (upper, middle, lower)
}
pub fn kc_upper(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
    sigma: f64,
) -> Vec<Option<f64>> {
    kc(high, low, close, period, sigma).0
}
pub fn kc_middle(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
    sigma: f64,
) -> Vec<Option<f64>> {
    kc(high, low, close, period, sigma).1
}
pub fn kc_lower(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
    sigma: f64,
) -> Vec<Option<f64>> {
    kc(high, low, close, period, sigma).2
}
