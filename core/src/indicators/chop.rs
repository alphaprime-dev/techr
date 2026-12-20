/// Choppiness over complete true-range windows, including the preceding close.
/// Flat ranges and periods below two are unavailable.
pub fn chop(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let mut result = vec![None; high.len()];
    if high.len() != low.len() || high.len() != close.len() || period < 2 || period >= high.len() {
        return result;
    }
    for i in period..high.len() {
        let mut highest = f64::NEG_INFINITY;
        let mut lowest = f64::INFINITY;
        let mut total = 0.0;
        let mut valid = true;
        for j in i + 1 - period..=i {
            match (high[j], low[j], close[j - 1], close[j]) {
                (Some(h), Some(l), Some(p), Some(c))
                    if h.is_finite() && l.is_finite() && p.is_finite() && c.is_finite() =>
                {
                    highest = highest.max(h);
                    lowest = lowest.min(l);
                    total += h.max(p) - l.min(p);
                }
                _ => {
                    valid = false;
                    break;
                }
            }
        }
        if valid && highest > lowest && total > 0.0 {
            result[i] = Some(100.0 * (total / (highest - lowest)).ln() / (period as f64).ln());
        }
    }
    result
}
