use crate::utils::for_each_finite_run;

/// Return the MESA Adaptive Moving Average (MAMA) and its Following Adaptive Moving Average (FAMA),
/// in that order.
pub fn mama(
    data: &[Option<f64>],
    fast_limit: f64,
    slow_limit: f64,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let mut main = vec![None; data.len()];
    let mut following = vec![None; data.len()];
    if !(0.01..=0.99).contains(&fast_limit) || !(0.01..=0.99).contains(&slow_limit) {
        return (main, following);
    }
    for_each_finite_run(data, 33, |offset, x| {
        run(
            &super::FinitePrices::from_finite(x),
            fast_limit,
            slow_limit,
            |i, m, f| {
                main[offset + i] = Some(m);
                following[offset + i] = Some(f);
            },
        );
    });
    (main, following)
}

impl super::FinitePrices<'_> {
    /// Return FAMA when `following` is true and MAMA otherwise, together with the warm-up length.
    pub fn mama(&self, fast: f64, slow: f64, following: bool) -> Option<(Vec<f64>, usize)> {
        if self.0.len() < 33 || !(0.01..=0.99).contains(&fast) || !(0.01..=0.99).contains(&slow) {
            return None;
        }
        let mut out = vec![0.; self.0.len()];
        run(self, fast, slow, |i, m, f| {
            out[i] = if following { f } else { m }
        });
        Some((out, 32))
    }
}

fn run(
    x: &super::FinitePrices,
    fast_limit: f64,
    slow_limit: f64,
    mut emit: impl FnMut(usize, f64, f64),
) {
    with_hilbert_prices(x, 32, |x, first, scale| {
        let (mut phase, mut mama, mut fama) = (0.0, 0.0, 0.0);
        hilbert(x, 12, |i, _, in_phase, quadrature, _| {
            let angle = if in_phase == 0.0 {
                0.0
            } else {
                (quadrature / in_phase).atan().to_degrees()
            };
            let delta = (phase - angle).max(1.0);
            phase = angle;
            let alpha = if delta == 1.0 {
                fast_limit
            } else {
                (fast_limit / delta).max(slow_limit)
            };
            mama = alpha.mul_add(x[i], (1.0 - alpha) * mama);
            fama = (0.5 * alpha).mul_add(mama, (1.0 - 0.5 * alpha) * fama);
            if i >= first {
                emit(i, mama * scale, fama * scale);
            }
        });
    });
}

// Large prices can overflow Hilbert products. Keep the unscaled prefix so a
// future spike cannot change earlier signals through underflow.
#[inline(always)]
pub(super) fn with_hilbert_prices(
    prices: &super::FinitePrices,
    warmup: usize,
    mut scan: impl FnMut(&[f64], usize, f64),
) {
    let x = prices.0;
    if prices.has_large_prices() {
        let i = x.iter().position(|v| v.abs() > super::LARGE_PRICE).unwrap();
        if i > warmup {
            scan(&x[..i], warmup, 1.);
        }
        let scale = 2_f64.powi(544);
        let scaled: Vec<_> = x.iter().map(|v| v / scale).collect();
        scan(&scaled, i.max(warmup), scale);
    } else {
        scan(x, warmup, 1.);
    }
}

#[inline(always)]
pub(super) fn hilbert(x: &[f64], start: usize, mut emit: impl FnMut(usize, f64, f64, f64, f64)) {
    let mut sum = x[0] + x[1] + x[2];
    let mut weighted = x[0] + 2.0 * x[1] + 3.0 * x[2];
    let mut trailing = 0.0;
    let mut filters = [Hilbert::default(); 4];
    let (mut period, mut re, mut im) = (0.0, 0.0, 0.0);
    let (mut prev_i, mut prev_q) = (0.0, 0.0);
    for i in 3..x.len() {
        sum += x[i];
        sum -= trailing;
        weighted += 4.0 * x[i];
        // Rebuild only when cancellation costs at least half the significand.
        // Reordering ordinary sums can change the phase on a price plateau.
        if crate::utils::needs_rebuild(sum, trailing * f64::EPSILON.sqrt()) || !weighted.is_finite()
        {
            sum = x[i - 3] + x[i - 2] + x[i - 1] + x[i];
            weighted = x[i - 3] + 2. * x[i - 2] + 3. * x[i - 1] + 4. * x[i];
        }
        trailing = x[i - 3];
        let smooth = weighted * 0.1;
        weighted -= sum;
        if i < start {
            continue;
        }
        let gain = 0.075_f64.mul_add(period, 0.54);
        let detrended = filters[0].apply(smooth, gain);
        let in_phase = filters[1].lag_three();
        let quadrature = filters[1].apply(detrended, gain);
        let ji = filters[2].apply(in_phase, gain);
        let jq = filters[3].apply(quadrature, gain);
        let next_i = 0.2_f64.mul_add(in_phase - jq, 0.8 * prev_i);
        let next_q = 0.2_f64.mul_add(quadrature + ji, 0.8 * prev_q);
        re = 0.2 * (next_i * prev_i + next_q * prev_q) + 0.8 * re;
        im = 0.2 * (next_i * prev_q - next_q * prev_i) + 0.8 * im;
        prev_i = next_i;
        prev_q = next_q;
        let estimate = if re != 0.0 && im != 0.0 {
            let ratio = im / re;
            // Negative estimates (including division by -0) hit the lower bound.
            // For positive r, atan(r) <= r, so r * period <= 4 guarantees
            // 2π / atan(r) >= 1.5 * period before the final clamp.
            if ratio.is_sign_negative() {
                0.0
            } else if ratio * period <= 4.0 {
                50.0
            } else {
                360.0 / ratio.atan().to_degrees()
            }
        } else {
            period
        };
        period = 0.2
            * estimate
                .max(0.67 * period)
                .min(1.5 * period)
                .clamp(6.0, 50.0)
            + 0.8 * period;
        emit(i, smooth, in_phase, quadrature, period);
    }
}

#[derive(Default, Clone, Copy)]
struct Hilbert {
    raw: [f64; 3],
    low: [f64; 6],
    high: [f64; 4],
}

impl Hilbert {
    fn lag_three(&self) -> f64 {
        self.raw[2]
    }

    fn apply(&mut self, x: f64, gain: f64) -> f64 {
        let low = self.low;
        let high = self.high;
        let next_low = 0.0962 * x;
        let next_high = 0.5769 * x;
        self.raw = [x, self.raw[0], self.raw[1]];
        self.low = [next_low, low[0], low[1], low[2], low[3], low[4]];
        self.high = [next_high, high[0], high[1], high[2]];
        (next_low - low[5] - high[3] + high[1]) * gain
    }
}

#[test]
fn prefilter_discards_an_extreme_price_before_hilbert_warmup() {
    let mut x: Vec<_> = (0..80).map(|i| Some((i % 7) as f64)).collect();
    let expected = mama(&x, 0.5, 0.05);
    x[0] = Some(1e20);
    assert_eq!(mama(&x, 0.5, 0.05), expected);
}

pub mod stream {
    #[derive(Clone)]
    pub struct Mama {
        fast_limit: f64,
        slow_limit: f64,
        count: usize,
        prices: [f64; 4],
        sum: f64,
        weighted: f64,
        filters: [super::Hilbert; 4],
        period: f64,
        phase: f64,
        re: f64,
        im: f64,
        prev_i: f64,
        prev_q: f64,
        mama: f64,
        fama: f64,
    }

    impl Default for Mama {
        fn default() -> Self {
            Self::new(Self::DEFAULT_FAST_LIMIT, Self::DEFAULT_SLOW_LIMIT)
        }
    }

    impl Mama {
        pub const DEFAULT_FAST_LIMIT: f64 = 0.5;
        pub const DEFAULT_SLOW_LIMIT: f64 = 0.05;
        pub fn new(fast_limit: f64, slow_limit: f64) -> Self {
            Self {
                fast_limit,
                slow_limit,
                count: 0,
                prices: [0.; 4],
                sum: 0.,
                weighted: 0.,
                filters: Default::default(),
                period: 0.,
                phase: 0.,
                re: 0.,
                im: 0.,
                prev_i: 0.,
                prev_q: 0.,
                mama: 0.,
                fama: 0.,
            }
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.fast_limit, self.slow_limit);
        }

        pub fn initialize(&mut self, data: &[Option<f64>]) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
            self.reset();
            data.iter().map(|&v| self.commit(v)).unzip()
        }

        pub fn preview(&self, value: impl Into<Option<f64>>) -> (Option<f64>, Option<f64>) {
            self.clone().commit(value)
        }

        pub fn commit(&mut self, value: impl Into<Option<f64>>) -> (Option<f64>, Option<f64>) {
            if !(0.01..=0.99).contains(&self.fast_limit)
                || !(0.01..=0.99).contains(&self.slow_limit)
            {
                return (None, None);
            }
            let Some(price) = value.into().filter(|v| v.is_finite()) else {
                self.reset();
                return (None, None);
            };
            let i = self.count;
            self.count += 1;
            let trailing = std::mem::replace(&mut self.prices[i % 4], price);
            self.sum += price;
            if i < 3 {
                self.weighted += (i + 1) as f64 * price;
                return (None, None);
            }
            self.sum -= trailing;
            self.weighted += 4. * price;
            let smooth = self.weighted * 0.1;
            self.weighted -= self.sum;
            if i < 12 {
                return (None, None);
            }
            let gain = 0.075_f64.mul_add(self.period, 0.54);
            let detrended = self.filters[0].apply(smooth, gain);
            let in_phase = self.filters[1].lag_three();
            let quadrature = self.filters[1].apply(detrended, gain);
            let ji = self.filters[2].apply(in_phase, gain);
            let jq = self.filters[3].apply(quadrature, gain);
            let next_i = 0.2_f64.mul_add(in_phase - jq, 0.8 * self.prev_i);
            let next_q = 0.2_f64.mul_add(quadrature + ji, 0.8 * self.prev_q);
            let angle = if in_phase == 0.0 {
                0.0
            } else {
                (quadrature / in_phase).atan().to_degrees()
            };
            let delta = (self.phase - angle).max(1.0);
            self.phase = angle;
            let alpha = if delta == 1.0 {
                self.fast_limit
            } else {
                (self.fast_limit / delta).max(self.slow_limit)
            };
            self.mama = alpha.mul_add(price, (1.0 - alpha) * self.mama);
            self.fama = (0.5 * alpha).mul_add(self.mama, (1.0 - 0.5 * alpha) * self.fama);

            self.re = 0.2 * (next_i * self.prev_i + next_q * self.prev_q) + 0.8 * self.re;
            self.im = 0.2 * (next_i * self.prev_q - next_q * self.prev_i) + 0.8 * self.im;
            self.prev_i = next_i;
            self.prev_q = next_q;
            let estimate = if self.re != 0.0 && self.im != 0.0 {
                let ratio = self.im / self.re;
                // Negative estimates (including division by -0) hit the lower bound.
                // For positive r, atan(r) <= r, so r * self.period <= 4 guarantees
                // 2π / atan(r) >= 1.5 * self.period before the final clamp.
                if ratio.is_sign_negative() {
                    0.0
                } else if ratio * self.period <= 4.0 {
                    50.0
                } else {
                    360.0 / ratio.atan().to_degrees()
                }
            } else {
                self.period
            };
            self.period = 0.2
                * estimate
                    .max(0.67 * self.period)
                    .min(1.5 * self.period)
                    .clamp(6.0, 50.0)
                + 0.8 * self.period;
            if i >= 32 {
                (Some(self.mama), Some(self.fama))
            } else {
                (None, None)
            }
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn stream_tracks_changes_across_gaps_and_reinitialization() {
        let mut data: Vec<_> = (0..100)
            .map(|i| Some(((i * 13) % 29) as f64 / 5.))
            .collect();
        data[48] = None;
        let expected = super::mama(&data, 0.5, 0.05);
        let mut state = super::stream::Mama::default();
        for (i, &v) in data.iter().enumerate() {
            state.preview(999.);
            let point = (expected.0[i], expected.1[i]);
            assert_eq!(state.preview(v), point);
            assert_eq!(state.commit(v), point);
        }
        assert_eq!(state.initialize(&data), expected);
    }
}
