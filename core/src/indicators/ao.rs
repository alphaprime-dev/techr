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
    let median = |i: usize| (highs[i].into().unwrap() + lows[i].into().unwrap()) * 0.5;
    let (mut fast, mut slow, mut count) = (0.0, 0.0, 0usize);
    for (i, result) in out.iter_mut().enumerate() {
        let (Some(h), Some(l)) = (
            highs[i].into().filter(|x| x.is_finite()),
            lows[i].into().filter(|x| x.is_finite()),
        ) else {
            (fast, slow, count) = (0.0, 0.0, 0);
            continue;
        };
        let price = (h + l) * 0.5;
        if count >= fast_period {
            fast -= median(i - fast_period);
        }
        if count >= slow_period {
            slow -= median(i - slow_period);
        }
        fast += price;
        slow += price;
        count += 1;
        if count >= longest {
            *result = Some(fast / fast_period as f64 - slow / slow_period as f64);
        }
    }
    out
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
