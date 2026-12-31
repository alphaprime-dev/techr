use super::ao::scan_slices;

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

impl super::FinitePrices<'_> {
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
}

pub(super) fn accelerator<O: From<f64>>(
    signal_period: usize,
    out: &mut [O],
) -> impl FnMut(usize, f64) + '_ {
    let mut signal = Signal::default();
    let mut next = 0;
    move |i, oscillator| {
        // AO skips gaps and warm-up rows, so a jump starts a new signal window.
        if next != i {
            signal.clear();
        }
        next = i + 1;
        if let Some(value) = signal.push(oscillator, signal_period) {
            out[i] = O::from(value);
        }
    }
}

#[derive(Clone, Default)]
struct Signal {
    window: crate::indicators::history::History<f64>,
    sum: f64,
}

impl Signal {
    fn clear(&mut self) {
        self.window.clear();
        self.sum = 0.;
    }

    fn push(&mut self, oscillator: f64, period: usize) -> Option<f64> {
        self.sum += oscillator;
        self.window.push_back(oscillator);
        if self.window.len() < period {
            return None;
        }
        let value = oscillator - self.sum / period as f64;
        self.sum -= self.window.pop_front()?;
        Some(value)
    }
}

composite_stream!(
    Ac,
    use crate::stream::Ao;
    use super::Signal;
    (high, low),
    (fast_period: usize = 5 => DEFAULT_FAST_PERIOD, slow_period: usize = 34 => DEFAULT_SLOW_PERIOD, signal_period: usize = 5 => DEFAULT_SIGNAL_PERIOD),
    1,
    {
        ao: Ao = Ao::new(fast_period, slow_period),
        signal: Signal = Signal::default(),
    },
    |s| {
        if s.signal_period < 2 {
            return None;
        }
        let Some(oscillator) = s.ao.commit(high, low) else {
            s.signal.clear();
            return None;
        };
        s.signal.push(oscillator, s.signal_period)
    }
);

#[test]
fn signal_preserves_accumulated_rounding_after_an_outlier_expires() {
    let prices = [1., 1e12, 2., 2., 3., 4., 5., 6., 7., 8.].map(Some);
    let expected = ac(&prices, &prices, 2, 3, 2);
    let mut stream = stream::Ac::new(2, 3, 2);
    stream.initialize(&prices[..9], &prices[..9]);
    assert_eq!(stream.preview(8., 8.), expected[9]);
    assert_eq!(stream.commit(8., 8.), expected[9]);
}
