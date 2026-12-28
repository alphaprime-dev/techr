/// Return the Absolute Price Oscillator as the shorter EMA minus the longer EMA.
pub fn apo(data: &[Option<f64>], fast_period: usize, slow_period: usize) -> Vec<Option<f64>> {
    apo_from_iter(data.iter().copied(), fast_period, slow_period)
}

/// Compute [`apo`] from a stream of nullable prices.
pub fn apo_from_iter(
    rows: impl ExactSizeIterator<Item = Option<f64>>,
    fast_period: usize,
    slow_period: usize,
) -> Vec<Option<f64>> {
    compute(
        rows.map(|v| v.filter(|x| x.is_finite())),
        fast_period,
        slow_period,
    )
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`apo`].
    pub fn apo(&self, fast_period: usize, slow_period: usize) -> Option<(Vec<f64>, usize)> {
        if !(fast_period.min(slow_period) >= 2 && fast_period.max(slow_period) <= self.0.len()) {
            return None;
        }
        Some((
            compute(self.0.iter().copied().map(Some), fast_period, slow_period),
            fast_period.max(slow_period) - 1,
        ))
    }
}

fn compute<O: From<f64> + Default + Clone>(
    mut rows: impl ExactSizeIterator<Item = Option<f64>>,
    fast_period: usize,
    slow_period: usize,
) -> Vec<O> {
    let len = rows.len();
    let mut consumed = 0;
    let (fast, slow) = (fast_period.min(slow_period), fast_period.max(slow_period));
    if fast < 2 || slow > len {
        return vec![O::default(); len];
    }
    let fast_alpha = 2.0 / (fast as f64 + 1.0);
    let slow_alpha = 2.0 / (slow as f64 + 1.0);
    let mut short: f64 = 0.0;
    let mut long = 0.0;
    for count in 1..=slow {
        let Some(price) = rows.find_map(|v| {
            consumed += 1;
            v
        }) else {
            return vec![O::default(); len];
        };
        long += price;
        if count <= fast {
            short += price;
            if count == fast {
                short /= fast as f64;
            }
        } else {
            short = short.mul_add(1.0 - fast_alpha, price * fast_alpha);
        }
    }
    long /= slow as f64;
    let first = O::from(short - long);
    std::iter::repeat_n(O::default(), consumed - 1)
        .chain([first])
        .chain(rows.map(move |v| {
            let Some(price) = v else {
                return O::default();
            };
            short = short.mul_add(1.0 - fast_alpha, price * fast_alpha);
            long = long.mul_add(1.0 - slow_alpha, price * slow_alpha);
            O::from(short - long)
        }))
        .collect()
}
