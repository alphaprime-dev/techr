use crate::utils::{finite_window, WindowValue};

/// Positive and negative vortex movement relative to total true range.
pub fn vortex(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    vortex_impl(h, l, c, period)
}

/// Return [`vortex`] values and their warm-up length, or `None` to use the nullable path.
pub fn vortex_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
) -> Option<([Vec<f64>; 2], usize)> {
    if !(1..=100_000).contains(&period) {
        return None;
    }
    let warmup = period;
    if !finite_window(&[h, l, c], warmup.checked_add(1)?) {
        return None;
    }
    let values = vortex_impl(h, l, c, period);
    Some(([values.0, values.1], warmup))
}

fn vortex_impl<T: WindowValue>(h: &[T], l: &[T], c: &[T], period: usize) -> (Vec<T>, Vec<T>) {
    let mut plus = vec![T::default(); h.len()];
    let mut minus = plus.clone();
    if !(1..=100_000).contains(&period) || period >= h.len() {
        return (plus, minus);
    }
    if h.len() != l.len() || h.len() != c.len() {
        return (plus, minus);
    }
    let mut state = stream::Vortex::new(period);
    for i in 0..h.len() {
        if let (Some(up), Some(down)) = state.commit(h[i].finite(), l[i].finite(), c[i].finite()) {
            plus[i] = T::from(up);
            minus[i] = T::from(down);
        }
    }
    (plus, minus)
}

composite_stream!(
    Vortex,
    use super::super::history::History;
    (high, low, close), (period: usize = 14 => DEFAULT_PERIOD), 2,
    {
        previous: Option<(f64, f64, f64)> = None,
        moves: History<(f64, f64, f64)> = History::default(),
        range: f64 = 0.,
        positive: f64 = 0.,
        negative: f64 = 0.,
        zeros: usize = 0,
    },
    |s| {
        if !(1..=100_000).contains(&s.period) {
            return (None, None);
        }
        let Some(((h, l), c)) = high.zip(low).zip(close)
            .filter(|((h, l), c)| h.is_finite() && l.is_finite() && c.is_finite())
        else {
            s.reset();
            return (None, None);
        };
        let Some((ph, pl, pc)) = s.previous.replace((h, l, c)) else {
            return (None, None);
        };
        let tr = (h - l).max((h - pc).abs()).max((l - pc).abs());
        let positive = (h - pl).abs();
        let negative = (l - ph).abs();
        s.range += tr;
        s.positive += positive;
        s.negative += negative;
        s.zeros = if tr == 0. { s.zeros + 1 } else { 0 };
        s.moves.push_back((tr, positive, negative));
        if s.moves.len() < s.period {
            return (None, None);
        }
        if s.zeros >= s.period {
            s.range = 0.;
        }
        let point = if s.range == 0. {
            (Some(0.), Some(0.))
        } else {
            (Some(s.positive / s.range), Some(s.negative / s.range))
        };
        let (t, p, n) = s.moves.pop_front().unwrap();
        s.range -= t;
        s.positive -= p;
        s.negative -= n;
        if crate::utils::needs_rebuild(s.range, t)
            | crate::utils::needs_rebuild(s.positive, p)
            | crate::utils::needs_rebuild(s.negative, n)
        {
            (s.range, s.positive, s.negative) = s.moves.iter().fold(
                (0., 0., 0.),
                |(tr, pos, neg), &(t, p, n)| (tr + t, pos + p, neg + n),
            );
        }
        point
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn recovers_after_dominant_value_expires() {
        let h = [1., 1e20, 3., 4., 5., 6.];
        let x = [1., 2., 3., 4., 5., 6.];
        let ([plus, minus], _) = vortex_dense(&h, &x, &x, 2).unwrap();
        assert_eq!(minus[3], 5e19);
        assert_eq!(&minus[4..], &[1., 1.]);
        assert_eq!(&plus[3..], &[1., 1., 1.]);
        let (p, m) = vortex(&h.map(Some), &x.map(Some), &x.map(Some), 2);
        assert_eq!(
            &p[2..],
            &plus[2..].iter().copied().map(Some).collect::<Vec<_>>()
        );
        assert_eq!(
            &m[2..],
            &minus[2..].iter().copied().map(Some).collect::<Vec<_>>()
        );
    }

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [h, l, c] = ["h", "l", "c"].map(|field| load_data_nullable(&path, field));
            let (plusvi, minusvi) = vortex(&h, &l, &c, 14);
            assert_indicator("vortex_plusvi", symbol, &plusvi);
            assert_indicator("vortex_minusvi", symbol, &minusvi);
        }
    }

    super::super::momentum::flat_after_gap!(vortex_returns_zero_for_zero_true_range, 2, 0., |x| {
        vortex(&x, &x, &x, 2).0
    });
}
