/// Return the Intraday Momentum Index as the percentage of total body length from rising candles.
pub fn imi(opens: &[Option<f64>], closes: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    imi_slices(opens, closes, period)
}

/// Compute [`imi`] on dense or nullable price slices.
pub fn imi_slices<T: Copy + Into<Option<f64>>>(
    opens: &[T],
    closes: &[T],
    period: usize,
) -> Vec<Option<f64>> {
    let mut out = vec![None; opens.len()];
    if opens.len() != closes.len() || period < 2 || period > opens.len() {
        return out;
    }
    let (mut gains, mut losses, mut count) = (0.0, 0.0, 0);
    let (mut last_gain, mut last_loss) = (0, 0);
    for (i, result) in out.iter_mut().enumerate() {
        let Some(body) = closes[i]
            .into()
            .zip(opens[i].into())
            .map(|(c, o)| c - o)
            .filter(|x| x.is_finite())
        else {
            (gains, losses, count) = (0.0, 0.0, 0);
            continue;
        };
        gains += body.max(0.0);
        losses += (-body).max(0.0);
        if body > 0. {
            last_gain = i + 1;
        }
        if body < 0. {
            last_loss = i + 1;
        }
        count += 1;
        if count >= period {
            let start = i + 1 - period;
            *result = Some(ratio(gains, losses, last_gain > start, last_loss > start));
            let old = closes[start].into().unwrap() - opens[start].into().unwrap();
            let bodies =
                || (start + 1..=i).map(|j| closes[j].into().unwrap() - opens[j].into().unwrap());
            if old > 0. {
                gains = crate::utils::remaining_sum(gains, old, last_gain == start + 1, || {
                    bodies().map(|v| v.max(0.))
                });
            } else if old < 0. {
                losses = crate::utils::remaining_sum(losses, -old, last_loss == start + 1, || {
                    bodies().map(|v| (-v).max(0.))
                });
            }
        }
    }
    out
}

fn ratio(gains: f64, losses: f64, positive: bool, negative: bool) -> f64 {
    match (positive, negative) {
        (true, true) => 100. * gains / (gains + losses),
        (false, true) => 0.,
        (true, false) => 100.,
        (false, false) => 50.,
    }
}

#[test]
fn imi_clears_expired_fractional_gains_and_losses() {
    let bodies = [0.1, 0.2, -1e-30, -1e-30];
    for (sign, expected) in [(1., 0.), (-1., 100.)] {
        let close = bodies.map(|x| Some(x * sign));
        assert_eq!(imi(&[Some(0.); 4], &close, 2)[3], Some(expected));
        let mixed = [0.1, 0.2, -1e-30, 1e-30].map(|x| Some(x * sign));
        assert_eq!(imi(&[Some(0.); 4], &mixed, 2)[3], Some(50.));
    }
}

#[test]
fn imi_balances_small_opposing_bodies_after_a_large_gain_expires() {
    let close = [0.3, 0.4, 1e-17, -1e-17].map(Some);
    let opens = [Some(0.); 4];
    assert_eq!(imi(&opens, &close, 2)[3], Some(50.));
    let mut state = stream::Imi::new(2);
    state.initialize(&opens[..3], &close[..3]);
    assert_eq!(state.preview(0., -1e-17), Some(50.));
    assert_eq!(state.commit(0., -1e-17), Some(50.));
}
composite_stream!(
    Imi,
    use super::super::history::History;
    (opens, closes), (period: usize = 14 => DEFAULT_PERIOD), 1,
    {
        bodies: History<f64> = History::new(),
        gains: f64 = 0.,
        losses: f64 = 0.,
        positive: usize = 0,
        negative: usize = 0,
    },
    |s| {
        if s.period < 2 {
            return None;
        }
        let Some(body) = closes.zip(opens).map(|(c, o)| c - o).filter(|x| x.is_finite()) else {
            s.reset();
            return None;
        };
        s.gains += body.max(0.);
        s.losses += (-body).max(0.);
        s.positive += usize::from(body > 0.);
        s.negative += usize::from(body < 0.);
        s.bodies.push_back(body);
        if s.bodies.len() < s.period {
            return None;
        }
        let value = super::ratio(s.gains, s.losses, s.positive > 0, s.negative > 0);
        let old = s.bodies.pop_front()?;
        if old > 0. {
            s.positive -= 1;
            s.gains = crate::utils::remaining_sum(s.gains, old, s.positive == 0, || {
                s.bodies.iter().map(|v| v.max(0.))
            });
        } else if old < 0. {
            s.negative -= 1;
            s.losses = crate::utils::remaining_sum(s.losses, -old, s.negative == 0, || {
                s.bodies.iter().map(|v| (-v).max(0.))
            });
        }
        Some(value)
    }
);
