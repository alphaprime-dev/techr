use crate::utils::for_each_finite_run;
#[cfg(feature = "parallel")]
use rayon::prelude::*;

/// Return the fitted value at the last observation of each rolling linear regression.
pub fn linearreg(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    Regression::Value.nullable(data, period)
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
    pub(super) fn nullable(self, data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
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
        // Two points define the line exactly, even if their difference overflows.
        if period == 2 && matches!(self, Self::Value | Self::Intercept) {
            let offset = usize::from(matches!(self, Self::Value));
            for (dst, &v) in out.iter_mut().zip(&x[offset..]) {
                *dst = O::from(v);
            }
            return;
        }
        let block_size = regression_block_size(period);
        let compute_block = |(block, rows): (usize, &mut [O])| {
            let start = block * block_size;
            let seed = |i| Fit::seed(x[i], x[i..i + period].iter().copied(), period);
            let mut fit = seed(start);
            rows[0] = O::from(fit.project(self));
            for (j, row) in rows.iter_mut().enumerate().skip(1) {
                let i = start + j;
                if fit.slide(x[i - 1], x[i + period - 1]) {
                    fit = seed(i);
                }
                *row = O::from(fit.project(self));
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
fn recovers_after_dominant_value_expires() {
    let x = [1e20, 1., 2., 3., 4., 5.].map(Some);
    let values = linearreg(&x, 3);
    let x = &x[1..];
    let fresh = linearreg(x, 3);
    assert_eq!(&values[3..], &fresh[2..]);
}

#[test]
fn falling_alternating_values_recover_after_a_pair_of_outliers() {
    let mut prices = vec![Some(1e20), Some(-1e20)];
    prices.extend(
        (1..=3000)
            .rev()
            .map(|v| Some((-1.0_f64).powi(v) * v as f64)),
    );
    let values = linearreg(&prices, 1000);
    let fresh = linearreg(&prices[2..], 1000);
    assert_eq!(&values[1001..], &fresh[999..]);
    assert!((values.last().unwrap().unwrap() + 1.).abs() < 1e-10);
}
#[derive(Clone, Default)]
pub(super) struct RollingFit {
    prices: crate::indicators::history::History<f64>,
    offset: usize,
    fit: Fit,
}

impl RollingFit {
    pub(super) fn update(
        &mut self,
        price: Option<f64>,
        period: usize,
        kind: Regression,
    ) -> Option<f64> {
        let Some(price) = price.filter(|p| p.is_finite()) else {
            self.prices.clear();
            self.offset = 0;
            return None;
        };
        if period < 2 {
            return None;
        }
        self.prices.push_back(price);
        if self.prices.len() < period {
            return None;
        }
        let old = self.prices[0];
        if self.prices.len() > period {
            self.prices.pop_front();
        }
        if period == 2 {
            match kind {
                Regression::Value => return Some(price),
                Regression::Intercept => return Some(self.prices[0]),
                _ => {}
            }
        }
        if self.offset == 0 || self.fit.slide(old, price) {
            self.fit = Fit::seed(self.prices[0], self.prices.iter().copied(), period);
        }
        self.offset = (self.offset + 1) % regression_block_size(period);
        Some(self.fit.project(kind))
    }
}

#[derive(Clone, Default)]
struct Fit {
    n: f64,
    mid: f64,
    scale: f64,
    base: f64,
    sum: f64,
    cov: f64,
    magnitude: f64,
    magnitude_scale: f64,
}

impl Fit {
    fn seed(base: f64, prices: impl Iterator<Item = f64>, period: usize) -> Self {
        let n = period as f64;
        let mid = (n - 1.) / 2.;
        let scale = 12. / (n * (n * n - 1.));
        // Scale both sides of the dominance check by the same power of two.
        let magnitude_scale = 0.5 / period.next_power_of_two() as f64;
        let mut magnitude = 0.;
        let (mut sum, mut cov) = (0., 0.);
        for (j, v) in prices.enumerate() {
            magnitude += v.abs() * magnitude_scale;
            sum += v - base;
            cov += (j as f64 - mid) * (v - base);
        }
        Self {
            n,
            mid,
            scale,
            base,
            sum,
            cov,
            magnitude,
            magnitude_scale,
        }
    }

    fn slide(&mut self, old: f64, new: f64) -> bool {
        let expired = old.abs() * self.magnitude_scale;
        self.magnitude += new.abs() * self.magnitude_scale - expired;
        let old = old - self.base;
        let new = new - self.base;
        self.cov += self.mid * (old + new) - (self.sum - old);
        self.sum += new - old;
        crate::utils::needs_rebuild(self.magnitude, expired) || !self.sum.is_finite()
    }

    fn project(&self, kind: Regression) -> f64 {
        let mean = self.base + self.sum / self.n;
        let slope = self.cov * self.scale;
        match kind {
            Regression::Value => mean + slope * self.mid,
            Regression::Slope => slope,
            Regression::Angle => slope.atan().to_degrees(),
            Regression::Intercept => mean - slope * self.mid,
            Regression::Forecast => mean + slope * (self.mid + 1.),
        }
    }
}

composite_stream!(
    Linearreg,
    use super::super::linearreg::RollingFit;
    use crate::Regression;
    (data), (period: usize = 14 => DEFAULT_PERIOD), 1,
    { fit: RollingFit = RollingFit::default() },
    |s| {
        s.fit.update(data, s.period, Regression::Value)
    }
);
