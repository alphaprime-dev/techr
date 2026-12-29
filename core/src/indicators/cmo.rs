/// Return the Chande Momentum Oscillator using Wilder-smoothed gains and losses.
pub fn cmo(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    compute(data.iter().map(|v| v.filter(|x| x.is_finite())), period)
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`cmo`].
    pub fn cmo(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        if period < 2 || period >= self.0.len() {
            return None;
        }
        Some((compute(self.0.iter().copied().map(Some), period), period))
    }
}

fn compute<T: Default + From<f64> + Copy>(
    rows: impl ExactSizeIterator<Item = Option<f64>>,
    period: usize,
) -> Vec<T> {
    let mut out = vec![T::default(); rows.len()];
    if period < 2 || period >= rows.len() {
        return out;
    }
    let inv = (period as f64).recip();
    let scale = period as f64 - 1.;
    let score = |up: f64, down: f64| {
        T::from(if up + down == 0. {
            0.
        } else {
            100. * ((up - down) / (up + down))
        })
    };
    let mut rows = rows.zip(&mut out);
    // Seed each uninterrupted run with the first period of price changes.
    'runs: while let Some(mut previous) = rows.find_map(|(price, _)| price) {
        let (mut up, mut down) = (0., 0.);
        for _ in 1..period {
            let Some((Some(price), _)) = rows.next() else {
                continue 'runs;
            };
            let delta = price - previous;
            previous = price;
            up += delta.max(0.);
            down += (-delta).max(0.);
        }
        for (price, value) in rows.by_ref() {
            let Some(price) = price else {
                break;
            };
            let delta = price - previous;
            previous = price;
            up = (up + delta.max(0.)) * inv;
            down = (down + (-delta).max(0.)) * inv;
            *value = score(up, down);
            up *= scale;
            down *= scale;
        }
    }
    out
}
