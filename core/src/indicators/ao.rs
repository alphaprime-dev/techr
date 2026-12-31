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

pub(super) fn scan_slices<T: Copy + Into<Option<f64>>>(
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
    pub(super) fn oscillator(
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
                super::ac::accelerator(n, &mut out),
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
        if count >= fast_period {
            fast = deduct(fast, i, fast_period, &expired);
        }
        if count >= slow_period {
            slow = deduct(slow, i, slow_period, &expired);
        }
        count = (count + 1).min(longest);
        fast += price;
        slow += price;
        if count == longest {
            emit(i, fast / fast_period as f64 - slow / slow_period as f64);
        }
    }
}

#[inline(always)]
fn deduct(sum: f64, i: usize, period: usize, expired: &impl Fn(usize) -> f64) -> f64 {
    let old = expired(i - period);
    let rest = sum - old;
    if crate::utils::needs_rebuild(rest, old) {
        return rebuild(sum, old, i, period, expired);
    }
    rest
}

#[cold]
fn rebuild(sum: f64, old: f64, i: usize, period: usize, expired: &impl Fn(usize) -> f64) -> f64 {
    crate::utils::drop_term(sum, old, || (i + 1 - period..i).map(expired))
}

#[test]
fn recovers_after_dominant_value_expires() {
    let x = [1e20, 1., 2., 3., 4., 5.].map(Some);
    let values = ao(&x, &x, 2, 3);
    let x = &x[1..];
    let fresh = ao(x, x, 2, 3);
    assert_eq!(&values[3..], &fresh[2..]);
}
