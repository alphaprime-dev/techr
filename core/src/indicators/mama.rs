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
