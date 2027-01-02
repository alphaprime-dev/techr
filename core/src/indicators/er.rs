use super::efficiency::with_efficiency;

/// Return Kaufman's efficiency ratio of absolute net movement to total price movement.
pub fn er(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    with_efficiency(data, period, er_step)
}

fn er_step(_: f64, _: f64, ratio: f64, _: f64) -> f64 {
    ratio
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`er`].
    pub fn er(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        self.independent_efficiency(period, er_step)
    }
}
composite_stream!(
    Er,
    use super::super::efficiency::Efficiency;
    (data), (period: usize = 10 => DEFAULT_PERIOD), 1,
    {
        state: Efficiency = Efficiency::default(),
    },
    |s| {
        s.state.next(data, s.period, super::er_step)
    }
);
