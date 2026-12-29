impl super::FinitePrices<'_> {
    pub(super) fn directional(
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

pub(super) fn movement<T: Copy + Into<Option<f64>>>(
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
