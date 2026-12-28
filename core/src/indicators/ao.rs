/// Return the Awesome Oscillator as the fast minus slow average of high-low midpoints.
pub fn ao(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    fast_period: usize,
    slow_period: usize,
) -> Vec<Option<f64>> {
    ao_slices(highs, lows, fast_period, slow_period)
}

/// Compute [`ao`] on dense or nullable price slices.
pub fn ao_slices<T: Copy + Into<Option<f64>>>(
    highs: &[T],
    lows: &[T],
    fast_period: usize,
    slow_period: usize,
) -> Vec<Option<f64>> {
    let mut out = vec![None; highs.len()];
    let longest = fast_period.max(slow_period);
    if highs.len() != lows.len() || fast_period.min(slow_period) < 2 || longest > highs.len() {
        return out;
    }
    scan(
        highs.len(),
        fast_period,
        slow_period,
        |i| {
            let h = highs[i].into().filter(|x| x.is_finite())?;
            let l = lows[i].into().filter(|x| x.is_finite())?;
            Some((h + l) * 0.5)
        },
        |i| (highs[i].into().unwrap() + lows[i].into().unwrap()) * 0.5,
        |i, v| out[i] = Some(v),
    );
    out
}

impl super::FinitePrices<'_> {
    /// Return [`ao`] and the number of leading slots to mask.
    pub fn ao(&self, lows: &Self, fast: usize, slow: usize) -> Option<(Vec<f64>, usize)> {
        let period = fast.max(slow);
        if self.0.len() != lows.0.len() || fast.min(slow) < 2 || period > self.0.len() {
            return None;
        }
        let mut out = vec![0.; self.0.len()];
        let midpoint = |i: usize| (self.0[i] + lows.0[i]) * 0.5;
        scan(
            self.0.len(),
            fast,
            slow,
            |i| Some(midpoint(i)),
            midpoint,
            |i, v| out[i] = v,
        );
        Some((out, period - 1))
    }

    /// Return [`ac`] and the number of leading slots to mask.
    pub fn ac(
        &self,
        lows: &Self,
        fast: usize,
        slow: usize,
        signal: usize,
    ) -> Option<(Vec<f64>, usize)> {
        if signal < 2 || signal > self.0.len() {
            return None;
        }
        let (mut out, start) = self.ao(lows, fast, slow)?;
        let values = &mut out[start..];
        if signal > values.len() {
            return None;
        }
        // Store each result in the expired oscillator's slot, then realign.
        let mut sum = 0.;
        for &value in &values[..signal - 1] {
            sum += value;
        }
        for i in signal - 1..values.len() {
            sum += values[i];
            let j = i + 1 - signal;
            let old = values[j];
            values[j] = values[i] - sum / signal as f64;
            sum -= old;
        }
        values.copy_within(..values.len() + 1 - signal, signal - 1);
        Some((out, start + signal - 1))
    }
}

fn scan(
    len: usize,
    fast_period: usize,
    slow_period: usize,
    median: impl Fn(usize) -> Option<f64>,
    expired: impl Fn(usize) -> f64,
    mut emit: impl FnMut(usize, f64),
) {
    let longest = fast_period.max(slow_period);
    let (mut fast, mut slow, mut count) = (0., 0., 0);
    for i in 0..len {
        let Some(price) = median(i) else {
            (fast, slow, count) = (0., 0., 0);
            continue;
        };
        if count >= fast_period {
            fast -= expired(i - fast_period);
        }
        if count >= slow_period {
            slow -= expired(i - slow_period);
        }
        fast += price;
        slow += price;
        count += 1;
        if count >= longest {
            emit(i, fast / fast_period as f64 - slow / slow_period as f64);
        }
    }
}

/// Return the Accelerator Oscillator as the Awesome Oscillator minus its signal average.
pub fn ac(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> Vec<Option<f64>> {
    ac_slices(highs, lows, fast_period, slow_period, signal_period)
}

/// Compute [`ac`] on dense or nullable price slices.
pub fn ac_slices<T: Copy + Into<Option<f64>>>(
    highs: &[T],
    lows: &[T],
    fast_period: usize,
    slow_period: usize,
    signal_period: usize,
) -> Vec<Option<f64>> {
    if signal_period < 2 || signal_period > highs.len() {
        return vec![None; highs.len()];
    }
    let values = ao_slices(highs, lows, fast_period, slow_period);
    let mut out = crate::sma(&values, signal_period);
    for (signal, oscillator) in out.iter_mut().zip(values) {
        *signal = oscillator.zip(*signal).map(|(value, avg)| value - avg);
    }
    out
}
