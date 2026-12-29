use super::ema::smooth;

/// Return Wilder's moving average seeded with the first full period of valid prices.
pub fn rma(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    smooth(
        0,
        data.iter().copied().map(|v| v.filter(|x| x.is_finite())),
        period,
        1.0 / period as f64,
    )
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`rma`].
    pub fn rma(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        if period < 2 || period > self.0.len() {
            return None;
        }
        Some((
            smooth(
                0,
                self.0.iter().copied().map(Some),
                period,
                1. / period as f64,
            ),
            period - 1,
        ))
    }
}
