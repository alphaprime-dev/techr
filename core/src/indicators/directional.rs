pub fn plus_dm(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, None, period, |plus, _| plus)
}

pub fn minus_dm(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, None, period, |_, minus| minus)
}

pub fn dx(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    movement(highs, lows, Some(closes), period, dx_value)
}

pub fn plus_dm_dense(highs: &[f64], lows: &[f64], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, None, period, |plus, _| plus)
}

pub fn minus_dm_dense(highs: &[f64], lows: &[f64], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, None, period, |_, minus| minus)
}

pub fn dx_dense(highs: &[f64], lows: &[f64], closes: &[f64], period: usize) -> Vec<Option<f64>> {
    movement(highs, lows, Some(closes), period, dx_value)
}

fn dx_value(plus: f64, minus: f64) -> f64 {
    // The common true-range denominator cancels in the ratio of the two DIs.
    if plus + minus == 0.0 {
        0.0
    } else {
        100.0 * (plus - minus).abs() / (plus + minus)
    }
}

fn movement<T: Copy + Into<Option<f64>>>(
    highs: &[T],
    lows: &[T],
    closes: Option<&[T]>,
    period: usize,
    output: impl Fn(f64, f64) -> f64,
) -> Vec<Option<f64>> {
    let mut out = vec![None; highs.len()];
    if period == 0
        || period > highs.len()
        || highs.len() != lows.len()
        || closes.is_some_and(|s| period < 2 || s.len() != highs.len())
    {
        return out;
    }
    let decay = 1.0 - 1.0 / period as f64;
    let mut prev: Option<(f64, f64)> = None;
    let (mut plus, mut minus, mut count) = (0.0, 0.0, 0);
    for i in 0..highs.len() {
        let bar = highs[i].into().zip(lows[i].into()).filter(|(h, l)| {
            h.is_finite()
                && l.is_finite()
                && closes.is_none_or(|s| s[i].into().is_some_and(f64::is_finite))
        });
        let before = prev;
        prev = bar;
        let (Some((h, l)), Some((ph, pl))) = (bar, before) else {
            (plus, minus, count) = (0.0, 0.0, 0);
            continue;
        };
        count += 1;
        if count >= period {
            plus *= decay;
            minus *= decay;
        }
        let (up, down) = (h - ph, pl - l);
        let rising = up > down && up > 0.0;
        let falling = down > up && down > 0.0;
        if closes.is_none() {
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
        if count >= period - 1 + usize::from(closes.is_some()) {
            out[i] = Some(output(plus, minus));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dx_holds_its_ratio_through_a_long_flat_run() {
        let mut x = vec![Some(2.0); 1200];
        x[0] = Some(1.0);
        assert_eq!(dx(&x, &x, &x, 2)[1199], Some(100.0));
    }

    #[test]
    fn equal_up_and_down_moves_cancel_and_a_gap_restarts_smoothing() {
        let h = [
            Some(3.0),
            Some(4.0),
            Some(5.0),
            None,
            Some(3.0),
            Some(3.0),
            Some(3.0),
        ];
        let l = [
            Some(2.0),
            Some(1.0),
            Some(1.0),
            None,
            Some(2.0),
            Some(1.0),
            Some(1.0),
        ];
        assert_eq!(
            plus_dm(&h, &l, 2),
            [None, Some(0.0), Some(1.0), None, None, Some(0.0), Some(0.0)]
        );
        assert_eq!(
            minus_dm(&h, &l, 1),
            [None, Some(0.0), Some(0.0), None, None, Some(1.0), Some(0.0)]
        );
        assert_eq!(
            dx(&h, &l, &h, 2),
            [None, None, Some(100.0), None, None, None, Some(100.0)]
        );
    }
}
