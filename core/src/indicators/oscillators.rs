use super::distribution::{distribution, Samples};
use crate::utils::{for_each_rolling_block, map_window_chunks, WindowValue};

/// Return the Center of Gravity oscillator using negative price-weighted bar positions, counting
/// the newest as one.
pub fn cg(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    center_gravity(data, period)
}

fn center_gravity<T: Samples>(data: &[T], period: usize) -> Vec<T> {
    distribution(data, period, |x, out| {
        const LANES: usize = 8;
        let project = |weighted: f64, sum: f64| {
            T::from(if sum == 0.0 {
                -(period as f64 + 1.0) / 2.0
            } else {
                -weighted / sum
            })
        };
        // Sum adjacent windows together, newest price first in every window.
        let full = out.len() / LANES * LANES;
        for (i, batch) in out[..full].chunks_exact_mut(LANES).enumerate() {
            let start = i * LANES;
            let mut sums = [0.; LANES];
            let mut weights = [0.; LANES];
            for (j, prices) in x[start..start + period - 1 + LANES]
                .windows(LANES)
                .rev()
                .enumerate()
            {
                for (k, &v) in prices.first_chunk::<LANES>().unwrap().iter().enumerate() {
                    sums[k] += v;
                    weights[k] += v * (j + 1) as f64;
                }
            }
            for (k, row) in batch.iter_mut().enumerate() {
                *row = project(weights[k], sums[k]);
            }
        }
        for (row, w) in out[full..].iter_mut().zip(x[full..].windows(period)) {
            let (mut weighted, mut sum) = (0.0, 0.0);
            for (j, &v) in w.iter().rev().enumerate() {
                sum += v;
                weighted += v * (j + 1) as f64;
            }
            *row = project(weighted, sum);
        }
    })
}

/// Return the Correlation Trend Indicator as the rolling Pearson correlation of price with time.
pub fn cti(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    time_correlation(data, period)
}

fn time_correlation<T: WindowValue>(data: &[T], period: usize) -> Vec<T> {
    if period < 2 {
        return vec![T::default(); data.len()];
    }
    map_window_chunks(data, period, |_, data, out| {
        let n = period as f64;
        let time_ss = n * (n * n - 1.0) / 12.0;
        for_each_rolling_block(
            data.len(),
            period,
            |i| Some((1.0, data[i].finite()?, 0.0, 0.0)),
            |(n, a, aa, at), (m, b, bb, bt)| {
                let d = b - a;
                (
                    n + m,
                    a + d * m / (n + m),
                    aa + bb + d * d * n * m / (n + m),
                    at + bt + d * n * m / 2.0,
                )
            },
            |i, (_, _, ss, cov)| {
                out[i + 1 - period] = T::from(if ss == 0.0 {
                    0.0
                } else {
                    cov / (ss * time_ss).sqrt()
                })
            },
        );
    })
}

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

/// Return the Vertical Horizontal Filter as the window's price range divided by total absolute
/// movement.
pub fn vhf(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    high_low_ratio(data, period)
}

fn high_low_ratio<T: WindowValue>(data: &[T], period: usize) -> Vec<T> {
    let mut out = vec![T::default(); data.len()];
    if period < 2 || period >= data.len() {
        return out;
    }
    for_each_rolling_block(
        data.len(),
        period,
        |i| {
            let x = data[i].finite()?;
            let prev = data[i.checked_sub(1)?].finite()?;
            Some((x, x, (x - prev).abs()))
        },
        |(a, b, c), (d, e, f)| (a.max(d), b.min(e), c + f),
        |i, (high, low, sum)| out[i] = T::from(if sum == 0.0 { 0.0 } else { (high - low) / sum }),
    );
    out
}

/// Return the Coppock Curve as a weighted moving average of two summed percentage rates of change.
pub fn coppock(
    data: &[Option<f64>],
    wma_period: usize,
    roc1_period: usize,
    roc2_period: usize,
) -> Vec<Option<f64>> {
    if wma_period == 0 {
        return vec![None; data.len()];
    }
    let width = wma_period.saturating_add(roc1_period.max(roc2_period));
    map_window_chunks(data, width, |_, data, out| {
        let mut sum = crate::rocp(data, roc1_period);
        for (a, b) in sum.iter_mut().zip(crate::rocp(data, roc2_period)) {
            *a = a.zip(b).map(|(x, y)| 100.0 * (x + y));
        }
        out.copy_from_slice(&crate::wma(&sum, wma_period)[width - 1..]);
    })
}

/// Return the Variable Index Dynamic Average with smoothing scaled by absolute price efficiency.
pub fn vidya(data: &[Option<f64>], period: usize, cmo_period: usize) -> Vec<Option<f64>> {
    vidya_values(data, period, cmo_period)
}

/// Compute [`vidya`] on contiguous inputs.
pub fn vidya_dense(data: &[f64], period: usize, cmo_period: usize) -> Vec<Option<f64>> {
    vidya_values(data, period, cmo_period)
}

fn vidya_values<T: Copy + Into<Option<f64>>>(
    data: &[T],
    period: usize,
    cmo_period: usize,
) -> Vec<Option<f64>> {
    if period == 1 && cmo_period >= 2 {
        return data
            .iter()
            .map(|&x| x.into().filter(|v| v.is_finite()))
            .collect();
    }
    let mut out = vec![None; data.len()];
    if period == 0 || cmo_period < 2 || cmo_period >= data.len() {
        return out;
    }
    let alpha = 2. / (period as f64 + 1.);
    vidya_run(
        data,
        cmo_period,
        alpha,
        |v| v.into().filter(|x| x.is_finite()),
        |i, v| out[i] = Some(v),
    );
    out
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`coppock`] with a short smoothing window.
    pub fn coppock(&self, wma: usize, first: usize, second: usize) -> Option<(Vec<f64>, usize)> {
        use crate::utils::WINDOW_BATCH_SIZE as LANES;
        let lag = first.max(second);
        let width = lag.checked_add(wma)?;
        if first == 0 || second == 0 || !(1..=LANES).contains(&wma) || width > self.0.len() {
            return None;
        }
        let divisor = (wma * (wma + 1) / 2) as f64;
        let out = map_window_chunks(self.0, width, |_, x, rows| {
            let rate = |i: usize| {
                100.0
                    * (crate::calc_rocp([x[i], x[i - first]])
                        + crate::calc_rocp([x[i], x[i - second]]))
            };
            // Retain the overlap so each bar's rate is evaluated once per chunk.
            let mut rates = [0.; LANES * 2];
            for (j, value) in rates[..wma - 1].iter_mut().enumerate() {
                *value = rate(lag + j);
            }
            for (batch, chunk) in rows.chunks_mut(LANES).enumerate() {
                for j in 0..chunk.len() {
                    rates[wma - 1 + j] = rate(width - 1 + batch * LANES + j);
                }
                // Each lane sums one window in the same order as WMA.
                let mut sums = [0.; LANES];
                for (j, row) in rates[..LANES + wma - 1].windows(LANES).enumerate() {
                    for (sum, &v) in sums.iter_mut().zip(row.first_chunk::<LANES>().unwrap()) {
                        *sum += v * (j + 1) as f64;
                    }
                }
                for (value, sum) in chunk.iter_mut().zip(sums) {
                    *value = sum / divisor;
                }
                rates.copy_within(LANES..LANES + wma - 1, 0);
            }
        });
        Some((out, width - 1))
    }

    /// Return the values and warm-up length for [`cg`].
    pub fn cg(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        (period >= 2 && period <= self.0.len())
            .then(|| (center_gravity(self.0, period), period - 1))
    }

    /// Return the values and warm-up length for [`cti`].
    pub fn cti(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        (period >= 2 && period <= self.0.len())
            .then(|| (time_correlation(self.0, period), period - 1))
    }

    /// Return the values and warm-up length for [`vhf`].
    pub fn vhf(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        (period >= 2 && period < self.0.len()).then(|| (high_low_ratio(self.0, period), period))
    }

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

    /// Return the values and warm-up length for [`vidya`].
    pub fn vidya(&self, period: usize, cmo_period: usize) -> Option<(Vec<f64>, usize)> {
        if period < 2 || cmo_period < 2 || cmo_period >= self.0.len() {
            return None;
        }
        let mut out = vec![0.; self.0.len()];
        vidya_run(
            self.0,
            cmo_period,
            2.0 / (period as f64 + 1.0),
            Some,
            |i, v| out[i] = v,
        );
        Some((out, cmo_period))
    }
}

fn vidya_run<T: Copy + Into<Option<f64>>>(
    data: &[T],
    cmo_period: usize,
    alpha: f64,
    price: impl Fn(T) -> Option<f64>,
    mut emit: impl FnMut(usize, f64),
) {
    let (mut avg, mut total, mut prev) = (0., 0., 0.);
    let (mut start, mut last_change) = (0, 0);
    for (i, &value) in data.iter().enumerate() {
        let Some(x) = price(value) else {
            start = i + 1;
            continue;
        };
        if i == start {
            avg = x;
            total = 0.;
            prev = x;
            continue;
        }
        let change = (x - prev).abs();
        prev = x;
        if change != 0. {
            last_change = i;
        }
        let base = i.saturating_sub(cmo_period).max(start);
        total += change;
        if last_change <= base {
            total = 0.;
        }
        let old = data[base].into().unwrap();
        if total > 0. {
            let weight = alpha * ((x - old).abs() / total).min(1.);
            avg += weight * (x - avg);
        }
        if i - start >= cmo_period {
            emit(i, avg);
            total -= (data[base + 1].into().unwrap() - old).abs();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coppock_preserves_warmup_and_weight_order_across_partial_batches() {
        let x: Vec<_> = (0..40_013).map(|i| (i % 71) as f64 / 7.).collect();
        let nullable: Vec<_> = x.iter().copied().map(Some).collect();
        let prices = crate::FinitePrices::new(&x).unwrap();
        for wma in [1, 10, 16] {
            let (values, start) = prices.coppock(wma, 14, 11).unwrap();
            let expected = coppock(&nullable, wma, 14, 11);
            assert_eq!(start, 14 + wma - 1);
            assert!(expected[..start].iter().all(Option::is_none));
            assert!(values[start..]
                .iter()
                .zip(&expected[start..])
                .all(|(v, e)| v.to_bits() == e.unwrap().to_bits()));
        }
    }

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

    const PRICES: [Option<f64>; 7] = [
        Some(1.),
        Some(2.),
        Some(4.),
        None,
        Some(2.),
        Some(2.),
        Some(2.),
    ];
    #[test]
    fn cg_restarts_after_a_gap_and_handles_flat_prices() {
        let values = cg(&PRICES, 3);
        assert_eq!(&values[..2], &[None; 2]);
        assert!((values[2].unwrap() - (-11. / 7.)).abs() < 1e-10);
        assert_eq!(&values[3..], &[None, None, None, Some(-2.)]);
        assert_eq!(cg(&[Some(0.); 3], 3)[2], Some(-2.));
    }

    #[test]
    fn cti_restarts_after_a_gap_and_handles_flat_prices() {
        let values = cti(&PRICES, 3);
        assert_eq!(&values[..2], &[None; 2]);
        assert!((values[2].unwrap() - (3.0_f64.sqrt() * 1.5 / 7.0_f64.sqrt())).abs() < 1e-10);
        assert_eq!(&values[3..], &[None, None, None, Some(0.)]);
    }

    #[test]
    fn fosc_restarts_after_a_gap_and_handles_flat_prices() {
        let values = fosc(&PRICES, 2);
        assert_eq!(&values[..2], &[None; 2]);
        assert!((values[2].unwrap() - (25.)).abs() < 1e-10);
        assert_eq!(&values[3..], &[None, None, None, Some(0.)]);
        assert_eq!(fosc(&[Some(1.), Some(2.), Some(0.)], 2)[2], Some(0.));
    }

    #[test]
    fn vhf_restarts_after_a_gap_and_handles_flat_prices() {
        let values = vhf(&PRICES, 2);
        assert_eq!(&values[..2], &[None; 2]);
        assert!((values[2].unwrap() - (2. / 3.)).abs() < 1e-10);
        assert_eq!(&values[3..], &[None, None, None, Some(0.)]);
    }

    #[test]
    fn coppock_restarts_after_a_gap_and_handles_flat_prices() {
        let values = coppock(&PRICES, 1, 1, 2);
        assert_eq!(&values[..2], &[None; 2]);
        assert!((values[2].unwrap() - (400.)).abs() < 1e-10);
        assert_eq!(&values[3..], &[None, None, None, Some(0.)]);
    }

    #[test]
    fn vidya_restarts_after_a_gap_and_handles_flat_prices() {
        let values = vidya(&PRICES, 3, 2);
        assert_eq!(&values[..2], &[None; 2]);
        assert!((values[2].unwrap() - (2.75)).abs() < 1e-10);
        assert_eq!(&values[3..], &[None, None, None, Some(2.)]);
    }
}
