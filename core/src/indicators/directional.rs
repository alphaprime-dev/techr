/// Return positive directional movement with Wilder smoothing.
pub fn plus_dm(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, None, period, |plus, _| plus)
}

/// Return negative directional movement as a nonnegative magnitude with Wilder smoothing.
pub fn minus_dm(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, None, period, |_, minus| minus)
}

/// Return the Directional Movement Index as the absolute spread of the directional indicators
/// divided by their sum, in percent.
pub fn dx(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    movement(highs, lows, Some(closes), period, dx_value)
}

/// Compute [`plus_dm`] on contiguous inputs.
pub fn plus_dm_dense(highs: &[f64], lows: &[f64], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, None, period, |plus, _| plus)
}

/// Compute [`minus_dm`] on contiguous inputs.
pub fn minus_dm_dense(highs: &[f64], lows: &[f64], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, None, period, |_, minus| minus)
}

/// Compute [`dx`] on contiguous inputs.
pub fn dx_dense(highs: &[f64], lows: &[f64], closes: &[f64], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, Some(closes), period, dx_value)
}

fn dx_value(plus: f64, minus: f64) -> f64 {
    // The common true-range denominator cancels in the ratio of the two DIs.
    if plus + minus == 0.0 {
        0.0
    } else {
        100.0 * (plus - minus).abs() / (plus + minus)
    }
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`plus_dm`].
    pub fn plus_dm(&self, lows: &Self, period: usize) -> Option<(Vec<f64>, usize)> {
        self.directional(lows, None, period, |plus, _| plus)
    }
    /// Return the values and warm-up length for [`minus_dm`].
    pub fn minus_dm(&self, lows: &Self, period: usize) -> Option<(Vec<f64>, usize)> {
        self.directional(lows, None, period, |_, minus| minus)
    }
    /// Return the values and warm-up length for [`dx`].
    pub fn dx(&self, lows: &Self, closes: &Self, period: usize) -> Option<(Vec<f64>, usize)> {
        self.directional(lows, Some(closes.0), period, dx_value)
    }
    fn directional(
        &self,
        lows: &Self,
        closes: Option<&[f64]>,
        period: usize,
        output: impl Fn(f64, f64) -> f64,
    ) -> Option<(Vec<f64>, usize)> {
        let n = self.0.len();
        if period == 0
            || period > n
            || lows.0.len() != n
            || closes.is_some_and(|c| period < 2 || c.len() != n)
        {
            return None;
        }
        let warmup = if closes.is_some() {
            period
        } else {
            (period - 1).max(1)
        };
        Some((
            accumulate(
                n,
                period,
                closes.is_some(),
                |i| Some((self.0[i], lows.0[i])),
                output,
            ),
            warmup,
        ))
    }
}

fn movement<T: Copy + Into<Option<f64>>>(
    highs: &[T],
    lows: &[T],
    closes: Option<&[T]>,
    period: usize,
    output: impl Fn(f64, f64) -> f64,
) -> Vec<Option<f64>> {
    if period == 0
        || period > highs.len()
        || highs.len() != lows.len()
        || closes.is_some_and(|s| period < 2 || s.len() != highs.len())
    {
        return vec![None; highs.len()];
    }
    accumulate(
        highs.len(),
        period,
        closes.is_some(),
        |i| {
            highs[i].into().zip(lows[i].into()).filter(|(h, l)| {
                h.is_finite()
                    && l.is_finite()
                    && closes.is_none_or(|s| s[i].into().is_some_and(f64::is_finite))
            })
        },
        output,
    )
}

fn accumulate<O: From<f64> + Default + Copy>(
    len: usize,
    period: usize,
    dx: bool,
    read: impl Fn(usize) -> Option<(f64, f64)>,
    output: impl Fn(f64, f64) -> f64,
) -> Vec<O> {
    let mut out = vec![O::default(); len];
    let decay = 1.0 - 1.0 / period as f64;
    let mut prev: Option<(f64, f64)> = None;
    let (mut plus, mut minus, mut count) = (0.0, 0.0, 0);
    for i in 0..len {
        let bar = read(i);
        let before = prev;
        prev = bar;
        let (Some((h, l)), Some((ph, pl))) = (bar, before) else {
            (plus, minus, count) = (0.0, 0.0, 0);
            continue;
        };
        count += 1;
        let factor = if count >= period { decay } else { 1. };
        plus *= factor;
        minus *= factor;
        let (up, down) = (h - ph, pl - l);
        let rising = (up > down) & (up > 0.0);
        let falling = (down > up) & (down > 0.0);
        if !dx {
            plus += if rising { up } else { 0.0 };
            minus += if falling { down } else { 0.0 };
        } else if rising {
            plus += up;
        } else if falling {
            minus += down;
        } else if count > period {
            // Equal decay preserves DX even when both movements underflow.
            out[i] = out[i - 1];
            continue;
        }
        if count >= period - 1 + usize::from(dx) {
            out[i] = O::from(output(plus, minus));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dx_holds_its_ratio_through_a_long_flat_run() {
        let mut x = vec![Some(2.0); 1200];
        x[0] = Some(1.0);
        assert_eq!(dx(&x, &x, &x, 2)[1199], Some(100.0));
    }

    const HIGH: [Option<f64>; 7] = [
        Some(3.),
        Some(4.),
        Some(5.),
        None,
        Some(3.),
        Some(3.),
        Some(3.),
    ];
    const LOW: [Option<f64>; 7] = [
        Some(2.),
        Some(1.),
        Some(1.),
        None,
        Some(2.),
        Some(1.),
        Some(1.),
    ];
    #[test]
    fn plus_dm_cancels_tied_moves_and_restarts_wilder_smoothing() {
        assert_eq!(
            plus_dm(&HIGH, &LOW, 2),
            [None, Some(0.), Some(1.), None, None, Some(0.), Some(0.)]
        );
    }

    #[test]
    fn minus_dm_cancels_tied_moves_and_returns_positive_magnitudes() {
        assert_eq!(
            minus_dm(&HIGH, &LOW, 1),
            [None, Some(0.), Some(0.), None, None, Some(1.), Some(0.)]
        );
    }

    #[test]
    fn dx_requires_two_moves_after_a_gap() {
        assert_eq!(
            dx(&HIGH, &LOW, &HIGH, 2),
            [None, None, Some(100.), None, None, None, Some(100.)]
        );
    }
}
