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
    let mut window = vec![0.; signal_period];
    let empty = crate::utils::RollingSum::new(signal_period);
    let (mut sum, mut run, mut slot, mut next) = (empty, 0, 0, 0);
    move |i, oscillator| {
        // AO skips gaps and warm-up rows, so a jump starts a new signal window.
        if next != i {
            (sum, run, slot) = (empty, 0, 0);
        }
        next = i + 1;
        sum.add(oscillator);
        window[slot] = oscillator;
        slot += 1;
        if slot == signal_period {
            slot = 0;
        }
        run += 1;
        if run >= signal_period {
            out[i] = O::from(oscillator - sum.mean(signal_period));
            sum.remove(window[slot], || {
                window[slot + 1..].iter().chain(&window[..slot]).copied()
            });
        }
    }
}

#[test]
fn recovers_after_dominant_value_expires() {
    let x = [1e20, 1., 2., 3., 4., 5.].map(Some);
    let values = ac(&x, &x, 2, 3, 2);
    let x = &x[1..];
    let fresh = ac(x, x, 2, 3, 2);
    assert_eq!(&values[4..], &fresh[3..]);
}
