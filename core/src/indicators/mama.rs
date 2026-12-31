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
        let mut state = Adaptive::default();
        hilbert(x, 12, |i, _, in_phase, quadrature, _| {
            let (mama, fama) = state.update(x[i], in_phase, quadrature, fast_limit, slow_limit);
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
    let mut state = Transform::default();
    for (i, &price) in x.iter().enumerate() {
        if let Some(row) = state.update(price, start) {
            emit(i, row.smooth, row.in_phase, row.quadrature, row.period);
        }
    }
}

#[derive(Clone, Default)]
struct Transform {
    count: usize,
    prices: [f64; 4],
    sum: f64,
    weighted: f64,
    filters: [Hilbert; 4],
    period: f64,
    re: f64,
    im: f64,
    prev_i: f64,
    prev_q: f64,
}

pub(super) struct Row {
    pub i: usize,
    pub smooth: f64,
    pub in_phase: f64,
    pub quadrature: f64,
    pub period: f64,
}

impl Transform {
    #[inline]
    fn update(&mut self, price: f64, start: usize) -> Option<Row> {
        let i = self.count;
        self.count += 1;
        let trailing = std::mem::replace(&mut self.prices[i % 4], price);
        self.sum += price;
        if i < 3 {
            self.weighted += (i + 1) as f64 * price;
            return None;
        }
        self.sum -= trailing;
        self.weighted += 4. * price;
        // Rebuild only when cancellation costs at least half the significand.
        // Reordering ordinary sums can change the phase on a price plateau.
        if crate::utils::needs_rebuild(self.sum, trailing * f64::EPSILON.sqrt())
            || !self.weighted.is_finite()
        {
            let a = self.prices[(i - 3) % 4];
            let b = self.prices[(i - 2) % 4];
            let c = self.prices[(i - 1) % 4];
            self.sum = a + b + c + price;
            self.weighted = a + 2. * b + 3. * c + 4. * price;
        }
        let smooth = self.weighted * 0.1;
        self.weighted -= self.sum;
        if i < start {
            return None;
        }
        let gain = 0.075_f64.mul_add(self.period, 0.54);
        let detrended = self.filters[0].apply(smooth, gain);
        let in_phase = self.filters[1].lag_three();
        let quadrature = self.filters[1].apply(detrended, gain);
        let ji = self.filters[2].apply(in_phase, gain);
        let jq = self.filters[3].apply(quadrature, gain);
        let next_i = 0.2_f64.mul_add(in_phase - jq, 0.8 * self.prev_i);
        let next_q = 0.2_f64.mul_add(quadrature + ji, 0.8 * self.prev_q);
        self.re = 0.2 * (next_i * self.prev_i + next_q * self.prev_q) + 0.8 * self.re;
        self.im = 0.2 * (next_i * self.prev_q - next_q * self.prev_i) + 0.8 * self.im;
        self.prev_i = next_i;
        self.prev_q = next_q;
        let estimate = if self.re != 0.0 && self.im != 0.0 {
            let ratio = self.im / self.re;
            // Negative estimates (including division by -0) hit the lower bound.
            // For positive r, atan(r) <= r, so r * period <= 4 guarantees
            // 2π / atan(r) >= 1.5 * period before the final clamp.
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

        Some(Row {
            i,
            smooth,
            in_phase,
            quadrature,
            period: self.period,
        })
    }
}

// Batch rescales a whole run when the first extreme price arrives. Maintain
// its scaled transform in parallel so streams never need the full history.
#[derive(Clone, Default)]
pub(super) struct Transforms<T> {
    ordinary: (Transform, T),
    scaled: (Transform, T),
    large: bool,
}

impl<T: Default> Transforms<T> {
    pub(super) fn update<R: Default>(
        &mut self,
        price: Option<f64>,
        start: usize,
        mut step: impl FnMut(&mut T, f64, Option<Row>, f64) -> R,
    ) -> R {
        let Some(price) = price.filter(|v| v.is_finite()) else {
            *self = Self::default();
            return R::default();
        };
        self.large |= price.abs() > super::LARGE_PRICE;
        let scale = 2_f64.powi(544);
        let scaled = price / scale;
        let result = step(
            &mut self.scaled.1,
            scaled,
            self.scaled.0.update(scaled, start),
            scale,
        );
        if self.large {
            return result;
        }
        step(
            &mut self.ordinary.1,
            price,
            self.ordinary.0.update(price, start),
            1.,
        )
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

#[derive(Default, Clone)]
struct Adaptive {
    phase: f64,
    mama: f64,
    fama: f64,
}

impl Adaptive {
    fn update(
        &mut self,
        price: f64,
        in_phase: f64,
        quadrature: f64,
        fast_limit: f64,
        slow_limit: f64,
    ) -> (f64, f64) {
        let angle = if in_phase == 0.0 {
            0.0
        } else {
            (quadrature / in_phase).atan().to_degrees()
        };
        let delta = (self.phase - angle).max(1.0);
        self.phase = angle;
        let alpha = if delta == 1.0 {
            fast_limit
        } else {
            (fast_limit / delta).max(slow_limit)
        };
        self.mama = alpha.mul_add(price, (1.0 - alpha) * self.mama);
        self.fama = (0.5 * alpha).mul_add(self.mama, (1.0 - 0.5 * alpha) * self.fama);

        (self.mama, self.fama)
    }
}

composite_stream!(
    Mama, (data), (fast_limit: f64 = 0.5 => DEFAULT_FAST_LIMIT, slow_limit: f64 = 0.05 => DEFAULT_SLOW_LIMIT), 2,
    { state: super::Transforms<super::Adaptive> = Default::default() },
    |s| {
        if !(0.01..=0.99).contains(&s.fast_limit) || !(0.01..=0.99).contains(&s.slow_limit) {
            return (None, None);
        }
        s.state.update(data, 12, |state, price, row, scale| {
            let Some(row) = row else {
                return (None, None);
            };
            let (mama, fama) = state.update(
                price,
                row.in_phase,
                row.quadrature,
                s.fast_limit,
                s.slow_limit,
            );
            if row.i < 32 {
                return (None, None);
            }
            (Some(mama * scale), Some(fama * scale))
        })
    }
);

#[cfg(test)]
mod tests {

    #[test]
    fn stream_tracks_changes_across_gaps_and_reinitialization() {
        let mut data: Vec<_> = (0..100)
            .map(|i| Some(((i * 13) % 29) as f64 / 5.))
            .collect();
        data[40] = Some(1e20);
        data[46] = Some(1e300);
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
