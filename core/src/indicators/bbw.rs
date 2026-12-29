use super::bands::{bands, bands_dense, bands_with_ma};

/// Return Bollinger Band width as a percentage of the moving average, or zero for a zero mean.
pub fn bbw(data: &[Option<f64>], period: usize, dev_up: f64, dev_down: f64) -> Vec<Option<f64>> {
    bands(data, period, dev_up, dev_down, band_width, |_| true)
}

/// Compute [`bbw`] on contiguous inputs. Return values and warm-up length.
pub fn bbw_dense(data: &[f64], period: usize, up: f64, down: f64) -> Option<(Vec<f64>, usize)> {
    bands_dense(data, period, up, down, band_width)
}

fn band_width(_: f64, mean: f64, width: f64) -> f64 {
    if mean == 0.0 {
        0.0
    } else {
        100.0 * width / mean
    }
}

/// Return Bollinger Band width using a selected moving average for the center.
pub fn bbw_with_ma(
    data: &[Option<f64>],
    period: usize,
    up: f64,
    down: f64,
    ma: super::MaType,
) -> Vec<Option<f64>> {
    bands_with_ma(data, period, up, down, ma, band_width)
}

window_stream!(Bbw, bbw, (data), (period: usize = 20 => DEFAULT_PERIOD, dev_up: f64 = 2.0 => DEFAULT_DEV_UP, dev_down: f64 = 2.0 => DEFAULT_DEV_DOWN), period, 1);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bbw_returns_zero_for_a_zero_mean_or_flat_prices() {
        let x = [Some(-1.), Some(1.), None, Some(4.), Some(4.)];
        assert_eq!(bbw(&x, 2, 2., 2.), [None, Some(0.), None, None, Some(0.)]);
    }
}
