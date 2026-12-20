use super::atr;

/// ATR as a percentage of close, using Techr's ATR warm-up and gap rules.
/// A zero close produces zero, as in TA-Lib.
pub fn natr(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    if high.len() != low.len() || high.len() != close.len() {
        return vec![None; high.len()];
    }
    atr(high, low, close, period)
        .into_iter()
        .zip(close)
        .map(|(a, c)| {
            let a = a.filter(|v| v.is_finite())?;
            let c = c.filter(|v| v.is_finite())?;
            Some(if c == 0.0 { 0.0 } else { 100.0 * a / c })
        })
        .collect()
}
