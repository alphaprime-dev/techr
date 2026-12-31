use crate::utils::for_each_finite_run;

/// Return the Detrended Price Oscillator as the lagged price minus the current simple moving
/// average.
pub fn dpo(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 {
        return out;
    }
    for_each_finite_run(data, period.max(period / 2 + 2), |offset, x| {
        run(x, period, |i, v| out[offset + i] = Some(v))
    });
    out
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`dpo`].
    pub fn dpo(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        let window = period.max(period / 2 + 2);
        if period < 2 || window > self.0.len() {
            return None;
        }
        let mut out = vec![0.; self.0.len()];
        run(self.0, period, |i, v| out[i] = v);
        Some((out, window - 1))
    }
}

fn run(x: &[f64], period: usize, mut emit: impl FnMut(usize, f64)) {
    let lag = period / 2 + 1;
    let mut sum = crate::utils::RollingSum::new(period);
    for &v in &x[..period - 1] {
        sum.add(v);
    }
    for i in period - 1..x.len() {
        sum.add(x[i]);
        if i >= lag {
            emit(i, x[i - lag] - sum.mean(period));
        }
        sum.remove(x[i + 1 - period], || x[i + 2 - period..=i].iter().copied());
    }
}

#[test]
fn recovers_after_dominant_value_expires() {
    let x = [1e20, 1., 2., 3., 4., 5.].map(Some);
    let values = dpo(&x, 3);
    let x = &x[1..];
    let fresh = dpo(x, 3);
    assert_eq!(&values[3..], &fresh[2..]);
}

#[test]
fn flat_large_prices_have_zero_detrended_value() {
    let x = [Some(1e307); 35];
    assert_eq!(&dpo(&x, 34)[33..], &[Some(0.); 2]);
}
