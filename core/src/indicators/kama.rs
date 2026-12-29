use super::efficiency::with_efficiency;

/// Return Kaufman's adaptive moving average, with smoothing driven by price efficiency.
pub fn kama(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period == 1 {
        return crate::ema(data, 1);
    }
    with_efficiency(data, period, kama_step)
}

fn kama_step(current: f64, prev: f64, ratio: f64, _: f64) -> f64 {
    let slow = 2.0 / 31.0;
    let alpha = (ratio * (2.0 / 3.0 - slow) + slow).powi(2);
    alpha.mul_add(current - prev, prev)
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`kama`].
    pub fn kama(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        self.efficiency(period, kama_step)
    }
}
