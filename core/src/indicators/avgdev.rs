use super::distribution::{distribution, Samples};
use crate::utils::finite_window;

/// Return the mean absolute deviation from the arithmetic mean of each window.
pub fn avgdev(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    mean_deviation(data, period)
}

/// Compute [`avgdev`] on contiguous inputs. Return values and warm-up length.
pub fn avgdev_dense(data: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    (period >= 2 && finite_window(&[data], period))
        .then(|| (mean_deviation(data, period), period - 1))
}

fn mean_deviation<T: Samples>(data: &[T], period: usize) -> Vec<T> {
    distribution(data, period, |x, rows| {
        use crate::utils::{sum_window_batch, WINDOW_BATCH_SIZE as LANES};
        let full = rows.len() / LANES * LANES;
        for (i, batch) in rows[..full].chunks_exact_mut(LANES).enumerate() {
            let start = i * LANES;
            let prices = &x[start..start + period - 1 + LANES];
            let means = sum_window_batch(prices, -0., |_, v| v).map(|v| v / period as f64);
            let deviations = sum_window_batch(prices, -0., |j, v| (v - means[j]).abs());
            for (row, sum) in batch.iter_mut().zip(deviations) {
                *row = T::from(sum / period as f64);
            }
        }
        for (row, w) in rows[full..].iter_mut().zip(x[full..].windows(period)) {
            let mean = w.iter().sum::<f64>() / period as f64;
            *row = T::from(w.iter().map(|v| (v - mean).abs()).sum::<f64>() / period as f64);
        }
    })
}

composite_stream!(
    Avgdev,
    use super::super::distribution::OrderWindow;
    (data), (period: usize = 14 => DEFAULT_PERIOD), 1,
    {
        prices: OrderWindow = OrderWindow::default(),
        flat: Option<(f64, f64)> = None,
    },
    |s| {
        let period = s.period;
        let (_, dev) = s.prices.deviation(data, period, |price| {
            // Reuse the batch rounding residual while the window stays flat.
            if let Some((cached, dev)) = s.flat {
                if cached == price { return Some((price, dev)); }
            }
            let mean = (0..period).map(|_| price).sum::<f64>() / period as f64;
            let dev = (0..period).map(|_| (price - mean).abs()).sum();
            s.flat = Some((price, dev));
            Some((price, dev))
        })?;
        Some(dev / period as f64)
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batched_windows_keep_the_scalar_order_across_gaps_and_tails() {
        let mut data: Vec<_> = (0..131).map(|i| Some((i % 17) as f64 / 7.)).collect();
        data[56] = None;
        for indicator in [avgdev, crate::cg] {
            let values = indicator(&data, 11);
            for (w, value) in data.windows(11).zip(&values[10..]) {
                assert_eq!(*value, indicator(w, 11)[10]);
            }
        }
    }

    #[test]
    fn avgdev_recomputes_the_mean_after_a_gap() {
        let prices = [
            Some(8.),
            Some(2.),
            Some(2.),
            Some(4.),
            None,
            Some(1.),
            Some(3.),
            Some(2.),
            Some(4.),
        ];

        assert_eq!(
            avgdev(&prices, 4),
            [None, None, None, Some(2.), None, None, None, None, Some(1.)]
        );
    }
}
