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
    scan_slices(highs, lows, fast_period, slow_period, |i, v| {
        out[i] = Some(v)
    });
    out
}

fn scan_slices<T: Copy + Into<Option<f64>>>(
    highs: &[T],
    lows: &[T],
    fast_period: usize,
    slow_period: usize,
    emit: impl FnMut(usize, f64),
) {
    let longest = fast_period.max(slow_period);
    if highs.len() != lows.len() || fast_period.min(slow_period) < 2 || longest > highs.len() {
        return;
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
        emit,
    );
}

impl super::FinitePrices<'_> {
    /// Return [`ao`] and the number of leading slots to mask.
    pub fn ao(&self, lows: &Self, fast: usize, slow: usize) -> Option<(Vec<f64>, usize)> {
        self.oscillator(lows, fast, slow, None)
    }

    /// Return [`ac`] and the number of leading slots to mask.
    pub fn ac(
        &self,
        lows: &Self,
        fast: usize,
        slow: usize,
        signal: usize,
    ) -> Option<(Vec<f64>, usize)> {
        if signal < 2 {
            return None;
        }
        self.oscillator(lows, fast, slow, Some(signal))
    }

    fn oscillator(
        &self,
        lows: &Self,
        fast: usize,
        slow: usize,
        signal: Option<usize>,
    ) -> Option<(Vec<f64>, usize)> {
        let len = self.0.len();
        let period = fast.max(slow);
        if len != lows.0.len()
            || fast.min(slow) < 2
            || period > len
            || signal.is_some_and(|n| n > len - period + 1)
        {
            return None;
        }
        let mut out = vec![0.; len];
        let midpoint = |i: usize| (self.0[i] + lows.0[i]) * 0.5;
        if let Some(n) = signal {
            scan(
                len,
                fast,
                slow,
                |i| Some(midpoint(i)),
                midpoint,
                accelerator(n, &mut out),
            );
            Some((out, period - 1 + (n - 1)))
        } else {
            scan(
                len,
                fast,
                slow,
                |i| Some(midpoint(i)),
                midpoint,
                |i, v| out[i] = v,
            );
            Some((out, period - 1))
        }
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
        if count >= longest {
            fast -= expired(i - fast_period);
            slow -= expired(i - slow_period);
        } else {
            if count >= fast_period {
                fast -= expired(i - fast_period);
            }
            if count >= slow_period {
                slow -= expired(i - slow_period);
            }
            count += 1;
        }
        fast += price;
        slow += price;
        if count == longest {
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
    let mut out = vec![None; highs.len()];
    scan_slices(
        highs,
        lows,
        fast_period,
        slow_period,
        accelerator(signal_period, &mut out),
    );
    out
}

fn accelerator<O: From<f64>>(signal_period: usize, out: &mut [O]) -> impl FnMut(usize, f64) + '_ {
    let mut window = vec![0.; signal_period];
    let (mut sum, mut run, mut slot, mut next) = (0., 0, 0, 0);
    move |i, oscillator| {
        // AO skips gaps and warm-up rows, so a jump starts a new signal window.
        if next != i {
            (sum, run, slot) = (0., 0, 0);
        }
        next = i + 1;
        sum += oscillator;
        window[slot] = oscillator;
        slot += 1;
        if slot == signal_period {
            slot = 0;
        }
        run += 1;
        if run >= signal_period {
            out[i] = O::from(oscillator - sum / signal_period as f64);
            sum -= window[slot];
        }
    }
}
