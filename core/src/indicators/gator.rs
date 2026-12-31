use super::{
    alligator::averages,
    study::{studies, Line},
    FinitePrices,
};

/// Gator upper and lower histogram distances for displaced Alligator lines.
pub fn gator(
    high: &[Option<f64>],
    low: &[Option<f64>],
    periods: [usize; 3],
    shifts: [usize; 3],
) -> (Line, Line) {
    let [top, bottom] = studies([high, low], |_, [high, low]| {
        high.gator(&low, periods, shifts)
    });
    (top, bottom)
}

impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`gator`].
    pub fn gator(
        &self,
        low: &Self,
        periods: [usize; 3],
        shifts: [usize; 3],
    ) -> Option<([Vec<f64>; 2], usize)> {
        let high = self.0;
        if low.0.len() != high.len() {
            return None;
        }
        if !(periods.iter().all(|p| (1..=100000).contains(p))
            && shifts.iter().all(|&s| s <= 100000))
        {
            return None;
        }
        let (ps, back) = distances(periods, shifts);
        let len = ps.iter().zip(back).map(|(p, b)| p + b).max().unwrap();
        let len_rows = high.len();
        if len_rows < len {
            return None;
        }
        let mut top = vec![0.; len_rows];
        let mut bottom = vec![0.; len_rows];
        let [a, b, c, d] = averages(self, low, len - 1, ps, back);
        for (j, ((u, v), (w, z))) in a.zip(b).zip(c.zip(d)).enumerate() {
            let i = len - 1 + j;
            top[i] = (u - v).abs();
            bottom[i] = -(w - z).abs();
        }
        Some(([top, bottom], len - 1))
    }
}

fn distances(periods: [usize; 3], shifts: [usize; 3]) -> ([usize; 4], [usize; 4]) {
    let [j, t, l] = shifts;
    let back = [
        j.saturating_sub(t),
        t.saturating_sub(j),
        t.saturating_sub(l),
        l.saturating_sub(t),
    ];
    let [a, b, c] = periods;
    let ps = [a, b, b, c];
    (ps, back)
}

composite_stream!(
    Gator,
    use super::super::alligator::Jaws;
    (high, low),
    (periods: [usize; 3] = [13, 8, 5] => DEFAULT_PERIODS,
     shifts: [usize; 3] = [8, 5, 3] => DEFAULT_SHIFTS), 2,
    { jaws: Jaws<4> = Jaws::default() },
    |s| {
        if s.shifts.iter().any(|v| *v > 100000) {
            return (None, None);
        }
        let (ps, back) = super::distances(s.periods, s.shifts);
        s.jaws
            .next(high, low, ps, back)
            .map(|[u, v, w, z]| (Some((u - v).abs()), Some(-(w - z).abs())))
            .unwrap_or_default()
    }
);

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
            let scores = gator(&h, &l, [13, 8, 5], [8, 5, 3]);
            assert_indicator("gator_upper", symbol, &scores.0);
            assert_indicator("gator_lower", symbol, &scores.1);
        }
    }

    #[test]
    fn flat_midpoints() {
        for price in [3., 1e308] {
            let x = [Some(price); 40];
            let (u, d) = gator(&x, &x, [13, 8, 5], [8, 5, 3]);
            assert_eq!(&u[15..], &[Some(0.); 25]);
            assert_eq!(&d[15..], &[Some(0.); 25]);
        }
    }
}
