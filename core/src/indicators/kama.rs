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

composite_stream!(
    Kama,
    use super::super::efficiency::Efficiency;
    (data), (period: usize = 30 => DEFAULT_PERIOD), 1,
    { state: Efficiency = Efficiency::default() },
    |s| {
        if s.period == 1 {
            return data.filter(|x| x.is_finite());
        }
        s.state.next(data, s.period, super::kama_step)
    }
);

#[cfg(test)]
mod tests {
    use super::{kama, stream::Kama};

    #[test]
    fn previews_preserve_kama_through_flat_windows_and_gaps() {
        let prices = [
            3.,
            1.,
            2.,
            4.,
            4.,
            4.,
            4.,
            5.,
            2.,
            f64::NAN,
            3.,
            4.,
            2.,
            8.,
            9.,
        ]
        .map(Some);
        for period in [0, 1, 2, 3, 4] {
            let expected = kama(&prices, period);
            let mut state = Kama::new(period);
            assert_eq!(state.initialize(&prices[..4]), expected[..4]);
            for (&price, &value) in prices[4..].iter().zip(&expected[4..]) {
                state.preview(123.);
                assert_eq!(state.preview(price), value);
                assert_eq!(state.commit(price), value);
            }
        }
    }
}
