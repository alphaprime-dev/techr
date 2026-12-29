use crate::utils::for_each_finite_run;
#[cfg(feature = "parallel")]
use rayon::prelude::*;

/// Return the fitted value at the last observation of each rolling linear regression.
pub fn linearreg(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    Regression::Value.nullable(data, period)
}

/// Return the slope of the rolling regression line in price units per bar.
pub fn linearreg_slope(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    Regression::Slope.nullable(data, period)
}

/// Return the angle of the rolling regression line in degrees.
pub fn linearreg_angle(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    Regression::Angle.nullable(data, period)
}

/// Return the fitted value at the first observation of each rolling linear regression.
pub fn linearreg_intercept(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    Regression::Intercept.nullable(data, period)
}

/// Forecast the next bar by extending each rolling regression line one step.
pub fn tsf(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    Regression::Forecast.nullable(data, period)
}

pub(super) fn regression_block_size(period: usize) -> usize {
    period.max(256)
}

/// Output selected from a rolling least-squares regression on bar positions.
#[derive(Clone, Copy)]
pub enum Regression {
    /// Fitted value at the last bar.
    Value,
    /// Price change per bar.
    Slope,
    /// Slope angle in degrees.
    Angle,
    /// Fitted value at the first bar.
    Intercept,
    /// Predicted price one bar ahead.
    Forecast,
}

impl Regression {
    fn nullable(self, data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
        let mut out = vec![None; data.len()];
        if period >= 2 {
            for_each_finite_run(data, period, |offset, x| {
                self.compute(x, period, &mut out[offset + period - 1..offset + x.len()]);
            });
        }
        out
    }

    /// Fit the selected regression to finite prices. Return values and the number of leading slots to mask.
    pub fn dense(self, data: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
        if period < 2 || period > data.len() || !data.iter().fold(true, |ok, x| ok & x.is_finite())
        {
            return None;
        }
        let mut out = vec![0.; data.len()];
        self.compute(data, period, &mut out[period - 1..]);
        Some((out, period - 1))
    }

    pub(super) fn compute<O: From<f64> + Send>(self, x: &[f64], period: usize, out: &mut [O]) {
        let project = |mean: f64, slope: f64, mid: f64| match self {
            Self::Value => mean + slope * mid,
            Self::Slope => slope,
            Self::Angle => slope.atan().to_degrees(),
            Self::Intercept => mean - slope * mid,
            Self::Forecast => mean + slope * (mid + 1.),
        };
        let n = period as f64;
        let mid = (n - 1.0) / 2.0;
        let scale = 12.0 / (n * (n * n - 1.0));
        let block_size = regression_block_size(period);

        // Each block starts at the same recentering point as the serial scan.
        let compute_block = |(block, rows): (usize, &mut [O])| {
            let start = block * block_size;
            let base = x[start];
            let (mut sum, mut cov) = (0.0, 0.0);
            for (j, &v) in x[start..start + period].iter().enumerate() {
                sum += v - base;
                cov += (j as f64 - mid) * (v - base);
            }
            let end = start + period - 1;
            rows[0] = O::from(project(base + sum / n, cov * scale, mid));
            for (j, row) in rows.iter_mut().enumerate().skip(1) {
                let i = end + j;
                let old = x[i - period] - base;
                let new = x[i] - base;
                cov += mid * (old + new) - (sum - old);
                sum += new - old;
                *row = O::from(project(base + sum / n, cov * scale, mid));
            }
        };
        #[cfg(feature = "parallel")]
        if out.len() >= 32768
            && out.len() / block_size >= 8
            && rayon::current_thread_index().is_none()
        {
            out.par_chunks_mut(block_size)
                .enumerate()
                .for_each(compute_block);
            return;
        }
        out.chunks_mut(block_size)
            .enumerate()
            .for_each(compute_block);
    }
}

#[test]
fn dense_regression_preserves_recenter_boundaries() {
    let x: Vec<_> = (0..40_003).map(|i| 1e9 + (i % 37) as f64 / 7.).collect();
    let data: Vec<_> = x.iter().copied().map(Some).collect();
    for period in [14, 301] {
        let (actual, warmup) = Regression::Angle.dense(&x, period).unwrap();
        assert_eq!(warmup, period - 1);
        let mut expected = vec![None; period - 1];
        for start in (0..=x.len() - period).step_by(period.max(256)) {
            let end = (start + period.max(256) + period - 1).min(x.len());
            expected.extend(
                linearreg_angle(&data[start..end], period)
                    .into_iter()
                    .skip(period - 1),
            );
        }
        assert!(actual[period - 1..]
            .iter()
            .zip(&expected[period - 1..])
            .all(|(&a, b)| a.to_bits() == b.unwrap().to_bits()));
    }
}
