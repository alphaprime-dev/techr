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
    let mut state = Movement::new(period);
    (0..len)
        .map(|i| {
            state
                .step(read(i), dx, &output)
                .map(O::from)
                .unwrap_or_default()
        })
        .collect()
}

#[derive(Clone)]
pub(super) struct Movement {
    pub(super) period: usize,
    decay: f64,
    previous: Option<(f64, f64)>,
    plus: f64,
    minus: f64,
    count: usize,
    last: Option<f64>,
}

impl Movement {
    pub(super) fn new(period: usize) -> Self {
        Self {
            period,
            decay: 1.0 - 1.0 / period as f64,
            previous: None,
            plus: 0.,
            minus: 0.,
            count: 0,
            last: None,
        }
    }

    pub(super) fn step(
        &mut self,
        bar: Option<(f64, f64)>,
        dx: bool,
        output: impl Fn(f64, f64) -> f64,
    ) -> Option<f64> {
        let previous = std::mem::replace(&mut self.previous, bar);
        let (Some((h, l)), Some((ph, pl))) = (bar, previous) else {
            self.plus = 0.;
            self.minus = 0.;
            self.count = 0;
            self.last = None;
            return None;
        };
        if self.period <= usize::from(dx) {
            return None;
        }
        self.count += 1;
        if self.count >= self.period {
            self.plus *= self.decay;
            self.minus *= self.decay;
        }
        let (up, down) = (h - ph, pl - l);
        if up > down && up > 0.0 {
            self.plus += up;
        } else if down > up && down > 0.0 {
            self.minus += down;
        } else if dx && self.count > self.period {
            // Equal decay preserves DX even when both movements underflow.
            return self.last;
        }
        if self.count >= self.period - 1 + usize::from(dx) {
            self.last = Some(output(self.plus, self.minus));
        }
        self.last
    }
}
