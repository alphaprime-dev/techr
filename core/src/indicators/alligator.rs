use super::{
    study::{studies, Line},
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
        let low = low.0;
        if low.len() != high.len() {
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
        let [a, b, c] = averages(high, low, len - 1, periods, [0; 3]);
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
    high: &'a [f64],
    low: &'a [f64],
    first: usize,
    periods: [usize; N],
    lags: [usize; N],
) -> [impl Iterator<Item = f64> + 'a; N] {
    std::array::from_fn(|k| {
        let n = periods[k];
        let i = first - lags[k];
        let mid = move |i: usize| (high[i] + low[i]) * 0.5;
        let mut avg = (i + 1 - n..=i).map(mid).sum::<f64>() / n as f64;
        let beta = (n - 1) as f64 / n as f64;
        let end = high.len() - lags[k];
        std::iter::once(avg).chain(high[i + 1..end].iter().zip(&low[i + 1..end]).map(
            move |(&h, &l)| {
                avg = beta.mul_add(avg, (1. - beta) * ((h + l) * 0.5));
                avg
            },
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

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
