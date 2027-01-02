use super::bands::{bands, bands_dense, bands_with_ma};

/// Return the price's fractional position between the Bollinger Bands, or 0.5 when they coincide.
pub fn percentb(
    data: &[Option<f64>],
    period: usize,
    dev_up: f64,
    dev_down: f64,
) -> Vec<Option<f64>> {
    bands(data, period, dev_up, dev_down, band_position, |_| true)
}

/// Compute [`percentb`] on contiguous inputs. Return values and warm-up length.
pub fn percentb_dense(
    data: &[f64],
    period: usize,
    up: f64,
    down: f64,
) -> Option<(Vec<f64>, usize)> {
    bands_dense(data, period, up, down, band_position)
}

fn band_position(distance: f64, _: f64, width: f64) -> f64 {
    if width == 0.0 {
        0.5
    } else {
        distance / width
    }
}

/// Return the fractional band position using a selected moving average for the center.
pub fn percentb_with_ma(
    data: &[Option<f64>],
    period: usize,
    up: f64,
    down: f64,
    ma: super::MaType,
) -> Vec<Option<f64>> {
    bands_with_ma(data, period, up, down, ma, band_position)
}

composite_stream!(
    Percentb,
    use super::super::stddev::Dispersion;
    (data),
    (period: usize = 20 => DEFAULT_PERIOD,
     dev_up: f64 = 2.0 => DEFAULT_DEV_UP,
     dev_down: f64 = 2.0 => DEFAULT_DEV_DOWN), 1,
    { bands: Dispersion = Dispersion::default() },
    |s| {
        if s.period < 2 || !s.dev_up.is_finite() || !s.dev_down.is_finite() {
            return None;
        }
        let (mean, dev) = s.bands.update(data, s.period)?;
        Some(super::band_position(
            data? - mean + s.dev_down * dev,
            mean,
            (s.dev_up + s.dev_down) * dev,
        ))
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentb_returns_the_midpoint_for_coincident_bands() {
        let prices = [
            Some(1.),
            Some(2.),
            Some(2.),
            None,
            Some(4.),
            Some(4.),
            Some(4.),
        ];

        assert_eq!(
            percentb(&prices, 2, 2., 2.),
            [
                None,
                Some(0.75),
                Some(0.5),
                None,
                None,
                Some(0.5),
                Some(0.5)
            ]
        );
    }
}
