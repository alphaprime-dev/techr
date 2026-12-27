use crate::utils::for_each_rolling_block;

pub fn avgprice(
    opens: &[Option<f64>],
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([opens, highs, lows, closes], |[o, h, l, c]| {
        (o + h + l + c) / 4.0
    })
}

pub fn medprice(highs: &[Option<f64>], lows: &[Option<f64>]) -> Vec<Option<f64>> {
    transform([highs, lows], |[h, l]| (h + l) / 2.0)
}

pub fn typprice(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([highs, lows, closes], |[h, l, c]| (h + l + c) / 3.0)
}

pub fn wclprice(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([highs, lows, closes], |[h, l, c]| (h + l + 2.0 * c) / 4.0)
}

fn transform<const N: usize>(
    inputs: [&[Option<f64>]; N],
    price: impl Fn([f64; N]) -> f64,
) -> Vec<Option<f64>> {
    let len = inputs[0].len();
    if inputs.iter().any(|s| s.len() != len) {
        return vec![None; len];
    }
    (0..len)
        .map(|i| {
            let mut values = [0.0; N];
            for (v, s) in values.iter_mut().zip(inputs) {
                *v = s[i].filter(|x| x.is_finite())?;
            }
            Some(price(values))
        })
        .collect()
}

pub fn trange(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    let mut out = vec![None; highs.len()];
    if highs.len() != lows.len() || closes.len() != highs.len() {
        return out;
    }
    for i in 1..highs.len() {
        if let (Some(h), Some(l), Some(c)) = (highs[i], lows[i], closes[i - 1]) {
            if h.is_finite() && l.is_finite() && c.is_finite() {
                out[i] = Some(h.max(c) - l.min(c));
            }
        }
    }
    out
}

pub fn midpoint(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    midprice(data, data, period)
}

pub fn midprice(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; highs.len()];
    if highs.len() != lows.len() || period < 2 {
        return out;
    }
    for_each_rolling_block(
        highs.len(),
        period,
        |i| {
            Some((
                highs[i].filter(|v| v.is_finite())?,
                lows[i].filter(|v| v.is_finite())?,
            ))
        },
        |(a, b), (c, d)| (a.max(c), b.min(d)),
        |i, (h, l)| out[i] = Some((h + l) * 0.5),
    );
    out
}

pub fn rocp(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    relative(data, period, |x, y| (x - y) / y)
}

pub fn rocr(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    relative(data, period, |x, y| x / y)
}

pub fn rocr100(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    relative(data, period, |x, y| x / y * 100.0)
}

fn relative(
    data: &[Option<f64>],
    period: usize,
    ratio: impl Fn(f64, f64) -> f64,
) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period == 0 {
        return out;
    }
    for i in period..data.len() {
        let (Some(x), Some(y)) = (data[i], data[i - period]) else {
            continue;
        };
        if x.is_finite() && y.is_finite() {
            out[i] = Some(if y == 0.0 { 0.0 } else { ratio(x, y) });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn price_transforms_preserve_missing_bars_and_true_range_includes_overnight_moves() {
        let h = [Some(4.0), Some(9.0), None, Some(4.0)];
        let l = [Some(2.0), Some(8.0), Some(2.0), Some(2.0)];
        assert_eq!(trange(&h, &l, &l), [None, Some(7.0), None, Some(2.0)]);
        assert_eq!(midprice(&h, &l, 2), [None, Some(5.5), None, None]);
        for values in [
            avgprice(&l, &h, &l, &l),
            medprice(&h, &l),
            typprice(&h, &l, &l),
            wclprice(&h, &l, &l),
        ] {
            assert_eq!(values[2], None);
            assert_eq!(values[0], values[3]);
        }
    }

    #[test]
    fn ratios_use_only_the_two_endpoints_and_return_zero_for_a_zero_base() {
        let data = [Some(0.0), Some(2.0), None, Some(4.0), Some(3.0)];
        assert_eq!(rocp(&data, 2), [None, None, None, Some(1.0), None]);
        assert_eq!(rocr(&data, 1)[1], Some(0.0));
        assert_eq!(rocr100(&data, 2)[3], Some(200.0));
    }
}
