use super::efficiency::with_efficiency;

/// Return the unsmoothed Chande Momentum Oscillator using gains and losses over the current window.
pub fn cmou(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    with_efficiency(data, period, cmou_step)
}

fn cmou_step(_: f64, _: f64, ratio: f64, change: f64) -> f64 {
    if change == 0.0 {
        0.0
    } else {
        100.0 * ratio.copysign(change)
    }
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`cmou`].
    pub fn cmou(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        self.independent_efficiency(period, cmou_step)
    }
}
composite_stream!(
    Cmou,
    use super::super::efficiency::Efficiency;
    (data), (period: usize = 14 => DEFAULT_PERIOD), 1,
    {
        state: Efficiency = Efficiency::default(),
    },
    |s| {
        s.state.next(data, s.period, super::cmou_step)
    }
);
