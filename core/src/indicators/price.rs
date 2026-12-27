use crate::utils::{for_each_rolling_block, map_window_chunks};

pub fn avgprice(
    opens: &[Option<f64>],
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([opens, highs, lows, closes], 0, calc_avgprice)
}

#[inline]
pub fn calc_avgprice([o, h, l, c]: [f64; 4]) -> f64 {
    (o + h + l + c) / 4.0
}

pub fn medprice(highs: &[Option<f64>], lows: &[Option<f64>]) -> Vec<Option<f64>> {
    transform([highs, lows], 0, calc_medprice)
}

#[inline]
pub fn calc_medprice([h, l]: [f64; 2]) -> f64 {
    (h + l) / 2.0
}

pub fn typprice(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([highs, lows, closes], 0, calc_typprice)
}

#[inline]
pub fn calc_typprice([h, l, c]: [f64; 3]) -> f64 {
    (h + l + c) / 3.0
}

pub fn wclprice(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([highs, lows, closes], 0, calc_wclprice)
}

#[inline]
pub fn calc_wclprice([h, l, c]: [f64; 3]) -> f64 {
    (h + l + 2.0 * c) / 4.0
}

fn transform<const N: usize>(
    inputs: [&[Option<f64>]; N],
    lag: usize,
    price: impl Fn([f64; N]) -> f64 + Sync,
) -> Vec<Option<f64>> {
    let len = inputs[0].len();
    if inputs.iter().any(|s| s.len() != len) {
        return vec![None; len];
    }
    // Only the last column is lagged (previous close or ratio denominator).
    map_window_chunks(inputs[0], lag.saturating_add(1), |start, _, out| {
        let cols: [_; N] = std::array::from_fn(|i| {
            let offset = if i + 1 == N { start } else { start + lag };
            &inputs[i][offset..offset + out.len()]
        });
        for (i, row) in out.iter_mut().enumerate() {
            let mut values = [0.0; N];
            let mut valid = true;
            for (v, s) in values.iter_mut().zip(cols) {
                *v = s[i].unwrap_or(f64::NAN);
                valid &= v.is_finite();
            }
            *row = valid.then(|| price(values));
        }
    })
}

pub fn trange(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
) -> Vec<Option<f64>> {
    transform([highs, lows, closes], 1, calc_trange)
}

#[inline]
pub fn calc_trange([h, l, c]: [f64; 3]) -> f64 {
    h.max(c) - l.min(c)
}

pub fn midpoint(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    midprice(data, data, period)
}

pub fn midprice(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    midrange(highs, lows, period)
}

pub fn midprice_dense(highs: &[f64], lows: &[f64], period: usize) -> Option<Vec<f64>> {
    (period >= 2 && crate::utils::finite_window(&[highs, lows], period))
        .then(|| midrange(highs, lows, period))
}

fn midrange<T: crate::utils::WindowValue>(highs: &[T], lows: &[T], period: usize) -> Vec<T> {
    if highs.len() != lows.len() || period < 2 {
        return vec![T::default(); highs.len()];
    }
    map_window_chunks(highs, period, |start, high, out| {
        let low = &lows[start..start + high.len()];
        for_each_rolling_block(
            high.len(),
            period,
            |i| {
                Some((
                    high[i].into().filter(|v| v.is_finite())?,
                    low[i].into().filter(|v| v.is_finite())?,
                ))
            },
            |(a, b), (c, d)| (a.max(c), b.min(d)),
            |i, (h, l)| out[i + 1 - period] = T::from((h + l) * 0.5),
        );
    })
}

pub fn rocp(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    relative(data, period, calc_rocp)
}

#[inline]
pub fn calc_rocp([x, y]: [f64; 2]) -> f64 {
    if y == 0.0 {
        0.0
    } else {
        (x - y) / y
    }
}

pub fn rocr(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    relative(data, period, calc_rocr)
}

#[inline]
pub fn calc_rocr([x, y]: [f64; 2]) -> f64 {
    if y == 0.0 {
        0.0
    } else {
        x / y
    }
}

pub fn rocr100(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    relative(data, period, calc_rocr100)
}

#[inline]
pub fn calc_rocr100(prices: [f64; 2]) -> f64 {
    calc_rocr(prices) * 100.0
}

fn relative(
    data: &[Option<f64>],
    period: usize,
    ratio: impl Fn([f64; 2]) -> f64 + Sync,
) -> Vec<Option<f64>> {
    if period == 0 {
        return vec![None; data.len()];
    }
    transform([data, data], period, ratio)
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
