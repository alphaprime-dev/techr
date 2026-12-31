use crate::utils::{for_each_rolling_block, map_window_chunks, WindowValue};

/// Return the Correlation Trend Indicator as the rolling Pearson correlation of price with time.
pub fn cti(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    time_correlation(data, period)
}

fn time_correlation<T: WindowValue>(data: &[T], period: usize) -> Vec<T> {
    if period < 2 {
        return vec![T::default(); data.len()];
    }
    map_window_chunks(data, period, |_, data, out| {
        let time_ss = time_variance(period);
        for_each_rolling_block(
            data.len(),
            period,
            |i| Some((1.0, data[i].finite()?, 0.0, 0.0)),
            merge,
            |i, values| out[i + 1 - period] = T::from(correlation(values, time_ss)),
        );
    })
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`cti`].
    pub fn cti(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        (period >= 2 && period <= self.0.len())
            .then(|| (time_correlation(self.0, period), period - 1))
    }
}

type Summary = (f64, f64, f64, f64);

fn merge((n, a, aa, at): Summary, (m, b, bb, bt): Summary) -> Summary {
    let d = b - a;
    (
        n + m,
        a + d * m / (n + m),
        aa + bb + d * d * n * m / (n + m),
        at + bt + d * n * m / 2.0,
    )
}

fn time_variance(period: usize) -> f64 {
    let n = period as f64;
    n * (n * n - 1.0) / 12.0
}

fn correlation((_, _, ss, cov): Summary, time_ss: f64) -> f64 {
    if ss == 0.0 {
        0.0
    } else {
        cov / (ss * time_ss).sqrt()
    }
}

composite_stream!(
    Cti,
    use super::super::statistics::Block;
    (data),
    (period: usize = 20 => DEFAULT_PERIOD), 1,
    { values: Block<super::Summary> = Block::default() },
    |s| {
        if s.period < 2 {
            return None;
        }
        let item = data.filter(|v| v.is_finite()).map(|v| (1., v, 0., 0.));
        let summary = s.values.update(s.period, item, super::merge)?;
        Some(super::correlation(summary, super::time_variance(s.period)))
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{coppock, fosc};

    #[test]
    fn long_linear_prices_keep_window_alignment_after_a_gap() {
        let mut prices: Vec<_> = (1..=40_000).map(|i| Some(i as f64)).collect();
        prices[20_000] = None;

        let correlation = cti(&prices, 20);
        let curve = coppock(&prices, 10, 11, 14);
        let forecast = fosc(&prices, 5);

        assert_eq!(&forecast[20_000..20_006], &[None; 6]);
        assert_eq!(forecast[20_006], Some(0.0));
        assert_eq!(&correlation[20_000..20_020], &[None; 20]);
        assert_eq!(correlation[20_020], Some(1.0));
        assert_eq!(correlation[39_999], Some(1.0));
        assert_eq!(curve[20_023], None);
        assert_eq!(
            curve[20_024],
            coppock(&prices[20_001..20_025], 10, 11, 14)[23]
        );
        assert_eq!(curve[39_999], coppock(&prices[39_976..], 10, 11, 14)[23]);
    }

    #[test]
    fn cti_restarts_after_a_gap_and_handles_flat_prices() {
        let prices = [
            Some(1.),
            Some(2.),
            Some(4.),
            None,
            Some(2.),
            Some(2.),
            Some(2.),
        ];

        let values = cti(&prices, 3);
        assert_eq!(&values[..2], &[None; 2]);
        assert!((values[2].unwrap() - (3.0_f64.sqrt() * 1.5 / 7.0_f64.sqrt())).abs() < 1e-10);
        assert_eq!(&values[3..], &[None, None, None, Some(0.)]);
    }
}
