use super::directional::movement;

/// Return the Directional Movement Index as the absolute spread of the directional indicators
/// divided by their sum, in percent.
pub fn dx(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    movement(highs, lows, Some(closes), period, dx_value)
}

/// Compute [`dx`] on contiguous inputs.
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

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`dx`].
    pub fn dx(&self, lows: &Self, closes: &Self, period: usize) -> Option<(Vec<f64>, usize)> {
        self.directional(lows, Some(closes.0), period, dx_value)
    }
}

composite_stream!(
    Dx,
    use super::super::directional::Movement;
    (high, low, close), (period: usize = 14 => DEFAULT_PERIOD), 1,
    { movement: Movement = Movement::new(period) },
    |s| {
        let bar = high.zip(low).filter(|(h, l)| {
            h.is_finite() && l.is_finite() && close.is_some_and(f64::is_finite)
        });
        s.movement.step(bar, true, super::dx_value)
    }
);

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
    fn dx_requires_two_moves_after_a_gap() {
        let high = [
            Some(3.),
            Some(4.),
            Some(5.),
            None,
            Some(3.),
            Some(3.),
            Some(3.),
        ];
        let low = [
            Some(2.),
            Some(1.),
            Some(1.),
            None,
            Some(2.),
            Some(1.),
            Some(1.),
        ];

        assert_eq!(
            dx(&high, &low, &high, 2),
            [None, None, Some(100.), None, None, None, Some(100.)]
        );
    }
}
