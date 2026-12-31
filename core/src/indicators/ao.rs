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
    let mut sums = Sums::default();
    for i in 0..len {
        let Some(price) = median(i) else {
            sums = Sums::default();
            continue;
        };
        if let Some(value) = sums.push(price, fast_period, slow_period, |lag| expired(i - lag)) {
            emit(i, value);
        }
    }
}

#[derive(Clone, Default)]
struct Sums {
    fast: f64,
    slow: f64,
    count: usize,
}

impl Sums {
    fn push(
        &mut self,
        price: f64,
        fast: usize,
        slow: usize,
        expired: impl Fn(usize) -> f64,
    ) -> Option<f64> {
        if self.count >= fast {
            self.fast -= expired(fast);
        }
        if self.count >= slow {
            self.slow -= expired(slow);
        }
        self.fast += price;
        self.slow += price;
        let longest = fast.max(slow);
        self.count = (self.count + 1).min(longest);
        (self.count == longest).then(|| self.fast / fast as f64 - self.slow / slow as f64)
    }
}

composite_stream!(
    Ao,
    use super::Sums;
    use crate::indicators::history::History;
    (high, low),
    (fast_period: usize = 5 => DEFAULT_FAST_PERIOD, slow_period: usize = 34 => DEFAULT_SLOW_PERIOD),
    1,
    {
        sums: Sums = Sums::default(),
        prices: History<f64> = History::new(),
    },
    |s| {
        if s.fast_period.min(s.slow_period) < 2 {
            return None;
        }
        let Some((h, l)) = high.zip(low).filter(|(h, l)| h.is_finite() && l.is_finite()) else {
            s.sums = Sums::default();
            s.prices.clear();
            return None;
        };
        let price = (h + l) * 0.5;
        let result = s.sums.push(price, s.fast_period, s.slow_period, |lag| {
            s.prices[s.prices.len() - lag]
        });
        if s.prices.len() == s.fast_period.max(s.slow_period) {
            s.prices.pop_front();
        }
        s.prices.push_back(price);
        result
    }
);
