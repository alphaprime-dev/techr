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
            // Each side can expire independently, even when the window isn't flat.
            *result = Some(match (last_gain > start, last_loss > start) {
                (true, true) => 100. * gains / (gains + losses),
                (false, true) => {
                    gains = 0.;
                    0.
                }
                (true, false) => {
                    losses = 0.;
                    100.
                }
                (false, false) => {
                    gains = 0.;
                    losses = 0.;
                    50.
                }
            });
            let old = closes[start].into().unwrap() - opens[start].into().unwrap();
            gains -= old.max(0.0);
            losses -= (-old).max(0.0);
        }
    }
    out
}

#[test]
fn imi_clears_expired_fractional_gains_and_losses() {
    let bodies = [0.1, 0.2, -1e-30, -1e-30];
    for (sign, expected) in [(1., 0.), (-1., 100.)] {
        let close = bodies.map(|x| Some(x * sign));
        assert_eq!(imi(&[Some(0.); 4], &close, 2)[3], Some(expected));
    }
}
