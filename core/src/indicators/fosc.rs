/// Return the Forecast Oscillator as the current price minus the prior forecast, in percent of the
/// current price.
pub fn fosc(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period < 2 || period >= data.len() {
        return vec![None; data.len()];
    }
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        // TSF recenters at fixed intervals from the start of each finite run.
        let block = super::linearreg::regression_block_size(period);
        let chunk = crate::utils::parallel_chunk_size(data.len() - period, block);
        if let Some(chunk) = chunk.filter(|_| data.iter().all(|x| x.is_some_and(f64::is_finite))) {
            let mut out = vec![None; data.len()];
            out[period..]
                .par_chunks_mut(chunk)
                .enumerate()
                .for_each(|(i, rows)| {
                    let start = i * chunk;
                    let prices = &data[start..start + rows.len() + period];
                    rows.copy_from_slice(&forecast_error(prices, period)[period..]);
                });
            return out;
        }
    }
    forecast_error(data, period)
}

fn forecast_error(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut forecast = crate::tsf(data, period);
    for i in (1..data.len()).rev() {
        forecast[i] = forecast[i - 1]
            .zip(data[i].filter(|x| x.is_finite()))
            .map(|(f, x)| forecast_percent(x, f));
    }
    forecast
}

fn forecast_percent(x: f64, f: f64) -> f64 {
    if x == 0.0 {
        0.0
    } else {
        100.0 * (x - f) / x
    }
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`fosc`].
    pub fn fosc(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        if period < 2 || period >= self.0.len() {
            return None;
        }
        let mut out = vec![0.; self.0.len()];
        // Align each forecast with the following price, leaving warm-up untouched.
        super::Regression::Forecast.compute(
            &self.0[..self.0.len() - 1],
            period,
            &mut out[period..],
        );
        for (f, &x) in out[period..].iter_mut().zip(&self.0[period..]) {
            *f = forecast_percent(x, *f);
        }
        Some((out, period))
    }
}

composite_stream!(
    Fosc,
    use super::super::linearreg::RollingFit;
    use crate::Regression;
    (data), (period: usize = 14 => DEFAULT_PERIOD), 1,
    { fit: RollingFit = RollingFit::default(), prior: Option<f64> = None },
    |s| {
        let prior=s.prior;
        s.prior = s.fit.update(data, s.period, Regression::Forecast);
        Some(super::forecast_percent(data.filter(|v|v.is_finite())?, prior?))
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_forecast_errors_use_the_previous_bars_prediction() {
        let prices: Vec<_> = (0..40_000)
            .map(|i| Some(10.0 + (i % 31) as f64 / 7.0))
            .collect();
        let forecasts = crate::tsf(&prices, 13);
        let errors = fosc(&prices, 13);
        for i in 13..prices.len() {
            let price = prices[i].unwrap();
            assert_eq!(
                errors[i],
                Some(100.0 * (price - forecasts[i - 1].unwrap()) / price)
            );
        }
    }

    #[test]
    fn fosc_restarts_after_a_gap_and_handles_flat_prices() {
        let prices = [
            Some(1.),
            Some(2.),
            Some(4.),
            None,
            Some(2.),
            Some(2.),
            Some(2.),
        ];

        let values = fosc(&prices, 2);
        assert_eq!(&values[..2], &[None; 2]);
        assert!((values[2].unwrap() - (25.)).abs() < 1e-10);
        assert_eq!(&values[3..], &[None, None, None, Some(0.)]);
        assert_eq!(fosc(&[Some(1.), Some(2.), Some(0.)], 2)[2], Some(0.));
    }
}
