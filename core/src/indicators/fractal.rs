use super::momentum::runs;
use crate::utils::{finite_window, WindowValue};

/// Confirm strict high and low pivots on the last bar of the right-hand window.
pub fn fractal(
    h: &[Option<f64>],
    l: &[Option<f64>],
    left: usize,
    right: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    fractal_impl(h, l, left, right)
}

/// Return [`fractal`] values and their warm-up length, or `None` to use the nullable path.
pub fn fractal_dense(
    h: &[f64],
    l: &[f64],
    left: usize,
    right: usize,
) -> Option<([Vec<f64>; 2], usize)> {
    if !(1..=100_000).contains(&left) || !(1..=100_000).contains(&right) {
        return None;
    }
    let warmup = left.checked_add(right)?;
    if !finite_window(&[h, l], warmup.checked_add(1)?) {
        return None;
    }
    let values = fractal_impl(h, l, left, right);
    Some(([values.0, values.1], warmup))
}

fn fractal_impl<T: WindowValue>(h: &[T], l: &[T], left: usize, right: usize) -> (Vec<T>, Vec<T>) {
    let mut high = vec![T::default(); h.len()];
    let mut low = high.clone();
    let span = left.saturating_add(right);
    if !(1..=100_000).contains(&left) || !(1..=100_000).contains(&right) || span >= h.len() {
        return (high, low);
    }
    runs([h, l], |r| {
        if left == 2 && right == 2 {
            for i in r.skip(4) {
                let pivot = |x: &[T], high: bool| {
                    let center = x[i - 2].into().unwrap_or_default();
                    let test = |j: usize| {
                        let other = x[j].into().unwrap_or_default();
                        if high {
                            center > other
                        } else {
                            center < other
                        }
                    };
                    if test(i - 4) & test(i - 3) & test(i - 1) & test(i) {
                        100.
                    } else {
                        0.
                    }
                };
                high[i] = T::from(pivot(h, true));
                low[i] = T::from(pivot(l, false));
            }
            return;
        }
        for end in r.skip(span) {
            let pivot = end - right;
            let mut top = true;
            let mut bottom = true;
            for i in (end - span..pivot).chain(pivot + 1..=end) {
                top &= h[pivot].into() > h[i].into();
                bottom &= l[pivot].into() < l[i].into();
                if !(top | bottom) {
                    break;
                }
            }
            high[end] = T::from(if top { 100. } else { 0. });
            low[end] = T::from(if bottom { 100. } else { 0. });
        }
    });
    (high, low)
}

window_stream!(Fractal, fractal, (high,low), (left_bars: usize = 2 => DEFAULT_LEFT_BARS, right_bars: usize = 2 => DEFAULT_RIGHT_BARS), left_bars.saturating_add(right_bars).saturating_add(1), 2);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [h, l] = ["h", "l"].map(|field| load_data_nullable(&path, field));
            let (swinghigh, swinglow) = fractal(&h, &l, 2, 2);
            assert_indicator("fractal_swinghigh", symbol, &swinghigh);
            assert_indicator("fractal_swinglow", symbol, &swinglow);
        }
    }

    #[test]
    fn fractal_confirms_strict_extrema_only_after_the_right_bar() {
        let h = [1., 3., 1., 1., 1.].map(Some);
        let l = [1., 0., 1., 1., 1.].map(Some);
        let expected = [None, None, Some(100.), Some(0.), Some(0.)];
        let (upper, lower) = fractal(&h, &l, 1, 1);
        assert_eq!(upper, expected);
        assert_eq!(lower, expected);
    }
}
