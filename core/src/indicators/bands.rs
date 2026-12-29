use super::stddev::for_each_mean_stddev;
use crate::utils::{finite_window, map_window_chunks, WindowValue};

pub(super) fn bands_with_ma(
    data: &[Option<f64>],
    period: usize,
    up: f64,
    down: f64,
    ma: super::MaType,
    project: fn(f64, f64, f64) -> f64,
) -> Vec<Option<f64>> {
    if matches!(ma, super::MaType::Sma | super::MaType::Default) {
        return bands(data, period, up, down, project, |_| true);
    }
    if period < 2 || period > data.len() || !up.is_finite() || !down.is_finite() {
        return vec![None; data.len()];
    }
    let prices: Vec<_> = data.iter().map(|p| p.filter(|v| v.is_finite())).collect();
    let center = ma.apply(&prices, period);
    let mut out = vec![None; data.len()];
    // The selected MA sets the center, while dispersion uses the raw price window.
    for_each_mean_stddev(&prices, period, |i, _, dev| {
        if let (Some(x), Some(mean)) = (prices[i], center[i]) {
            out[i] = Some(project(x - mean + down * dev, mean, (up + down) * dev));
        }
    });
    out
}

pub(super) fn bands_dense(
    data: &[f64],
    period: usize,
    up: f64,
    down: f64,
    project: impl Fn(f64, f64, f64) -> f64 + Sync,
) -> Option<(Vec<f64>, usize)> {
    use std::sync::atomic::{AtomicBool, Ordering};
    if period < 2 || period > data.len() || !up.is_finite() || !down.is_finite() {
        return None;
    }
    let invalid = AtomicBool::new(false);
    let values = bands(data, period, up, down, project, |chunk| {
        let valid = finite_window(&[chunk], period);
        if !valid {
            invalid.store(true, Ordering::Relaxed);
        }
        valid
    });
    (!invalid.into_inner()).then_some((values, period - 1))
}

pub(super) fn bands<T: WindowValue>(
    data: &[T],
    period: usize,
    up: f64,
    down: f64,
    project: impl Fn(f64, f64, f64) -> f64 + Sync,
    valid: impl Fn(&[T]) -> bool + Sync,
) -> Vec<T> {
    if period < 2 || !up.is_finite() || !down.is_finite() {
        return vec![T::default(); data.len()];
    }
    map_window_chunks(data, period, |_, data, out| {
        if !valid(data) {
            return;
        }
        for_each_mean_stddev(data, period, |i, mean, dev| {
            out[i + 1 - period] = T::from(project(
                data[i].into().unwrap() - mean + down * dev,
                mean,
                (up + down) * dev,
            ));
        });
    })
}

#[cfg(test)]
mod tests {
    use crate::{bbw, bbw_dense, bbw_with_ma, percentb_dense, percentb_with_ma, MaType};

    #[test]
    fn band_center_respects_the_selected_average_warmup() {
        let x = [1., 2., 4., 8.].map(Some);
        let width = bbw_with_ma(&x, 3, 2., 2., MaType::Ema);
        assert_eq!(width[..2], [None, None]);
        assert_ne!(width[3], bbw(&x, 3, 2., 2.)[3]);
        assert_eq!(percentb_with_ma(&x, 3, 2., 2., MaType::Dema), [None; 4]);
    }

    #[test]
    fn dense_bands_reject_a_nonfinite_price_at_the_end_of_a_long_series() {
        let mut prices = vec![2.; 40_013];
        assert_eq!(bbw_dense(&prices, 20, 2., 2.).unwrap().0.last(), Some(&0.));
        assert_eq!(
            percentb_dense(&prices, 20, 2., 2.).unwrap().0.last(),
            Some(&0.5)
        );
        *prices.last_mut().unwrap() = f64::INFINITY;
        assert!(bbw_dense(&prices, 20, 2., 2.).is_none());
        assert!(percentb_dense(&prices, 20, 2., 2.).is_none());
    }
}
