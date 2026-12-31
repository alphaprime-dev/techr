use super::{
    study::{midpoint, studies, Line},
    FinitePrices,
};

/// Williams Alligator jaw, teeth and lips in calculation order, before chart shifts.
pub fn alligator(
    high: &[Option<f64>],
    low: &[Option<f64>],
    periods: [usize; 3],
) -> (Line, Line, Line) {
    let [jaw, teeth, lips] = studies([high, low], |_, [high, low]| high.alligator(&low, periods));
    (jaw, teeth, lips)
}

impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`alligator`].
    pub fn alligator(&self, low: &Self, periods: [usize; 3]) -> Option<([Vec<f64>; 3], usize)> {
        let high = self.0;
        if low.0.len() != high.len() {
            return None;
        }
        if !(periods.iter().all(|p| (1..=100000).contains(p))) {
            return None;
        }
        let len = *periods.iter().max().unwrap();
        let len_rows = high.len();
        if len_rows < len {
            return None;
        }
        let mut jaw = vec![0.; len_rows];
        let mut teeth = vec![0.; len_rows];
        let mut lips = vec![0.; len_rows];
        let [a, b, c] = averages(self, low, len - 1, periods, [0; 3]);
        for (j, ((u, v), w)) in a.zip(b).zip(c).enumerate() {
            let i = len - 1 + j;
            jaw[i] = u;
            teeth[i] = v;
            lips[i] = w;
        }
        Some(([jaw, teeth, lips], len - 1))
    }
}

pub(super) fn averages<'a, const N: usize>(
    high: &FinitePrices<'a>,
    low: &FinitePrices<'a>,
    first: usize,
    periods: [usize; N],
    lags: [usize; N],
) -> [impl Iterator<Item = f64> + 'a; N] {
    let large = high.has_large_prices() || low.has_large_prices();
    let (high, low) = (high.0, low.0);
    std::array::from_fn(|k| {
        let n = periods[k];
        let i = first - lags[k];
        let seed = (i + 1 - n..=i).map(|j| midpoint(high[j], low[j]));
        let mut avg = seed_average(seed, n);
        let beta = (n - 1) as f64 / n as f64;
        let end = high.len() - lags[k];
        std::iter::once(avg).chain(high[i + 1..end].iter().zip(&low[i + 1..end]).map(
            move |(&h, &l)| {
                let price = if large { midpoint(h, l) } else { (h + l) * 0.5 };
                avg = beta.mul_add(avg, (1. - beta) * price);
                avg
            },
        ))
    })
}

#[derive(Clone, Default)]
pub(super) struct Jaws<const N: usize> {
    prices: crate::indicators::history::History<f64>,
    averages: Option<[f64; N]>,
}
impl<const N: usize> Jaws<N> {
    pub(super) fn next(
        &mut self,
        h: Option<f64>,
        l: Option<f64>,
        periods: [usize; N],
        lags: [usize; N],
    ) -> Option<[f64; N]> {
        let Some((h, l)) = h.zip(l).filter(|(h, l)| h.is_finite() && l.is_finite()) else {
            *self = Self::default();
            return None;
        };
        if periods.iter().any(|p| !(1..=100000).contains(p)) {
            return None;
        }
        self.prices.push_back(midpoint(h, l));
        let len = periods.iter().zip(lags).map(|(p, b)| p + b).max()?;
        if self.prices.len() < len {
            return None;
        }
        let values = std::array::from_fn(|k| {
            let n = periods[k];
            let end = len - lags[k];
            if let Some(prev) = self.averages {
                let beta = (n - 1) as f64 / n as f64;
                beta.mul_add(prev[k], (1. - beta) * self.prices[end - 1])
            } else {
                seed_average(self.prices.range(end - n..end).copied(), n)
            }
        });
        self.averages = Some(values);
        self.prices.pop_front();
        Some(values)
    }
}

fn seed_average(seed: impl Iterator<Item = f64> + Clone, n: usize) -> f64 {
    let mut avg = seed.clone().sum::<f64>() / n as f64;
    if !avg.is_finite() {
        let scale = seed.clone().map(f64::abs).fold(0., f64::max);
        avg = seed.map(|v| v / scale).sum::<f64>() / n as f64 * scale;
    }
    avg
}

composite_stream!(
    Alligator,
    use super::Jaws;
    (high, low),
    (periods: [usize; 3] = [13, 8, 5] => DEFAULT_PERIODS), 3,
    { jaws: Jaws<3> = Jaws::default() },
    |s| {
        s.jaws
            .next(high, low, s.periods, [0; 3])
            .map(|[a, b, c]| (Some(a), Some(b), Some(c)))
            .unwrap_or_default()
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn a_large_midpoint_does_not_poison_later_bars() {
        let x = [1e308, 1., f64::from_bits(1), 3.].map(Some);
        let (jaw, teeth, lips) = alligator(&x, &x, [1; 3]);
        for line in [jaw, teeth, lips] {
            assert_eq!(line, x);
        }
    }

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let load = |field: &str| load_data_nullable(&format!("../data/{symbol}.json"), field);
            let h = load("h");
            let l = load("l");
            let scores = alligator(&h, &l, [13, 8, 5]);
            assert_indicator("alligator_jaw", symbol, &scores.0);
            assert_indicator("alligator_teeth", symbol, &scores.1);
            assert_indicator("alligator_lips", symbol, &scores.2);
        }
    }

    #[test]
    fn flat_midpoints() {
        let x = [Some(3.); 17];
        let (j, t, l) = alligator(&x, &x, [13, 8, 5]);
        assert_eq!((j[12], t[12], l[12]), (Some(3.), Some(3.), Some(3.)));
    }
}
