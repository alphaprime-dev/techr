use super::atr;

/// Supertrend seeded bullish at the first available Techr ATR.
/// Switches only when close strictly crosses the current final band;
/// equality keeps the trend. Gaps preserve bands and the last valid close.
pub fn supertrend(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
    sigma: f64,
) -> Vec<Option<f64>> {
    let mut result = vec![None; high.len()];
    if high.len() != low.len() || high.len() != close.len() || !sigma.is_finite() || sigma < 0.0 {
        return result;
    }
    let ranges = atr(high, low, close, period);
    let mut state: Option<(f64, f64, f64, bool)> = None;
    for i in 0..high.len() {
        let (Some(h), Some(l), Some(c), Some(a)) = (high[i], low[i], close[i], ranges[i]) else {
            continue;
        };
        if !h.is_finite() || !l.is_finite() || !c.is_finite() || !a.is_finite() {
            continue;
        }
        let mut upper = h / 2.0 + l / 2.0 + sigma * a;
        let mut lower = h / 2.0 + l / 2.0 - sigma * a;
        let bullish = if let Some((u, l, p, bullish)) = state {
            if upper >= u && p <= u {
                upper = u;
            }
            if lower <= l && p >= l {
                lower = l;
            }
            if bullish {
                c >= lower
            } else {
                c > upper
            }
        } else {
            true
        };
        state = Some((upper, lower, c, bullish));
        result[i] = Some(if bullish { lower } else { upper });
    }
    result
}
