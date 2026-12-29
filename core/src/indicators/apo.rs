/// Return the Absolute Price Oscillator as the shorter EMA minus the longer EMA.
pub fn apo(data: &[Option<f64>], fast_period: usize, slow_period: usize) -> Vec<Option<f64>> {
    apo_from_iter(data.iter().copied(), fast_period, slow_period)
}

/// Return the shorter moving average minus the longer one. The default is EMA.
pub fn apo_with_ma(
    data: &[Option<f64>],
    fast_period: usize,
    slow_period: usize,
    ma_type: super::MaType,
) -> Vec<Option<f64>> {
    if matches!(ma_type, super::MaType::Default | super::MaType::Ema) {
        return apo(data, fast_period, slow_period);
    }
    let (fast, slow) = (fast_period.min(slow_period), fast_period.max(slow_period));
    if fast < 2
        || (slow > data.len()
            && !matches!(
                ma_type,
                super::MaType::Identity | super::MaType::Mama | super::MaType::Vidya
            ))
    {
        return vec![None; data.len()];
    }
    let prices: Vec<_> = data.iter().map(|p| p.filter(|v| v.is_finite())).collect();
    ma_type
        .apply(&prices, fast)
        .into_iter()
        .zip(ma_type.apply(&prices, slow))
        .map(|(a, b)| Some(a? - b?))
        .collect()
}

/// Compute [`apo`] from a stream of nullable prices.
pub fn apo_from_iter(
    rows: impl ExactSizeIterator<Item = Option<f64>>,
    fast_period: usize,
    slow_period: usize,
) -> Vec<Option<f64>> {
    compute(
        rows.map(|v| v.filter(|x| x.is_finite())),
        fast_period,
        slow_period,
    )
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`apo`].
    pub fn apo(&self, fast_period: usize, slow_period: usize) -> Option<(Vec<f64>, usize)> {
        if !(fast_period.min(slow_period) >= 2 && fast_period.max(slow_period) <= self.0.len()) {
            return None;
        }
        Some((
            compute(self.0.iter().copied().map(Some), fast_period, slow_period),
            fast_period.max(slow_period) - 1,
        ))
    }
}

fn compute<O: From<f64> + Default + Clone>(
    mut rows: impl ExactSizeIterator<Item = Option<f64>>,
    fast_period: usize,
    slow_period: usize,
) -> Vec<O> {
    let len = rows.len();
    let mut consumed = 0;
    let (fast, slow) = (fast_period.min(slow_period), fast_period.max(slow_period));
    if fast < 2 || slow > len {
        return vec![O::default(); len];
    }
    let fast_alpha = 2.0 / (fast as f64 + 1.0);
    let slow_alpha = 2.0 / (slow as f64 + 1.0);
    let mut short: f64 = 0.0;
    let mut long = 0.0;
    for count in 1..=slow {
        let Some(price) = rows.find_map(|v| {
            consumed += 1;
            v
        }) else {
            return vec![O::default(); len];
        };
        long += price;
        if count <= fast {
            short += price;
            if count == fast {
                short /= fast as f64;
            }
        } else {
            short = blend(short, price, fast_alpha);
        }
    }
    long /= slow as f64;
    let first = O::from(short - long);
    std::iter::repeat_n(O::default(), consumed - 1)
        .chain([first])
        .chain(rows.map(move |v| {
            let Some(price) = v else {
                return O::default();
            };
            short = blend(short, price, fast_alpha);
            long = blend(long, price, slow_alpha);
            O::from(short - long)
        }))
        .collect()
}

// Keep the fused rounding of the historical APO when subtracting nearby prices.
fn blend(previous: f64, price: f64, alpha: f64) -> f64 {
    previous.mul_add(1.0 - alpha, price * alpha)
}

composite_stream!(
    Apo,
    use crate::stream::Ema;
    (data),
    (fast_period: usize = 12 => DEFAULT_FAST_PERIOD, slow_period: usize = 26 => DEFAULT_SLOW_PERIOD),
    1,
    {
        fast: Ema = Ema::new(fast_period.min(slow_period)),
        slow: Ema = Ema::new(fast_period.max(slow_period)),
    },
    |s| {
        if s.fast_period.min(s.slow_period) < 2 {
            return None;
        }
        let a = s.fast.commit_with(data, super::blend);
        let b = s.slow.commit_with(data, super::blend);
        Some(a? - b?)
    }
);

#[test]
fn apo_uses_the_selected_average_and_its_warmup() {
    use super::MaType;
    let x = [1., 2., 4., 8.].map(Some);
    assert_eq!(
        apo_with_ma(&x, 3, 2, MaType::Sma),
        [None, None, Some(3. - 7. / 3.), Some(6. - 14. / 3.)]
    );
    assert_eq!(apo_with_ma(&x, 2, 3, MaType::Default), apo(&x, 2, 3));
    assert_eq!(apo_with_ma(&x, 2, 3, MaType::Identity), [Some(0.); 4]);
}

#[test]
fn small_price_changes_keep_the_same_apo_at_large_price_levels() {
    let prices = [100_000_000., 100_000_000., 100_000_001.].map(Some);
    let expected = apo(&prices, 2, 3);
    let mut state = stream::Apo::new(2, 3);
    state.initialize(&prices[..2]);
    assert_eq!(state.preview(prices[2]), expected[2]);
    assert_eq!(state.commit(prices[2]), expected[2]);
    assert_eq!(state.initialize(&prices), expected);
}
