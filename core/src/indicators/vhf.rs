use crate::utils::{for_each_rolling_block, WindowValue};

/// Return the Vertical Horizontal Filter as the window's price range divided by total absolute
/// movement.
pub fn vhf(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    high_low_ratio(data, period)
}

fn high_low_ratio<T: WindowValue>(data: &[T], period: usize) -> Vec<T> {
    let mut out = vec![T::default(); data.len()];
    if period < 2 || period >= data.len() {
        return out;
    }
    for_each_rolling_block(
        data.len(),
        period,
        |i| {
            let x = data[i].finite()?;
            let prev = data[i.checked_sub(1)?].finite()?;
            Some((x, x, (x - prev).abs()))
        },
        |(a, b, c), (d, e, f)| (a.max(d), b.min(e), c + f),
        |i, (high, low, sum)| out[i] = T::from(if sum == 0.0 { 0.0 } else { (high - low) / sum }),
    );
    out
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`vhf`].
    pub fn vhf(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        (period >= 2 && period < self.0.len()).then(|| (high_low_ratio(self.0, period), period))
    }
}

window_stream!(Vhf, vhf, (data), (period: usize = 14 => DEFAULT_PERIOD), period, 1);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vhf_restarts_after_a_gap_and_handles_flat_prices() {
        let prices = [
            Some(1.),
            Some(2.),
            Some(4.),
            None,
            Some(2.),
            Some(2.),
            Some(2.),
        ];

        let values = vhf(&prices, 2);
        assert_eq!(&values[..2], &[None; 2]);
        assert!((values[2].unwrap() - (2. / 3.)).abs() < 1e-10);
        assert_eq!(&values[3..], &[None, None, None, Some(0.)]);
    }
}
