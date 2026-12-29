use super::distribution::{distribution, Samples};

/// Return the Center of Gravity oscillator using negative price-weighted bar positions, counting
/// the newest as one.
pub fn cg(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    center_gravity(data, period)
}

fn center_gravity<T: Samples>(data: &[T], period: usize) -> Vec<T> {
    distribution(data, period, |x, out| {
        const LANES: usize = 8;
        let project = |weighted: f64, sum: f64| {
            T::from(if sum == 0.0 {
                -(period as f64 + 1.0) / 2.0
            } else {
                -weighted / sum
            })
        };
        // Sum adjacent windows together, newest price first in every window.
        let full = out.len() / LANES * LANES;
        for (i, batch) in out[..full].chunks_exact_mut(LANES).enumerate() {
            let start = i * LANES;
            let mut sums = [0.; LANES];
            let mut weights = [0.; LANES];
            for (j, prices) in x[start..start + period - 1 + LANES]
                .windows(LANES)
                .rev()
                .enumerate()
            {
                for (k, &v) in prices.first_chunk::<LANES>().unwrap().iter().enumerate() {
                    sums[k] += v;
                    weights[k] += v * (j + 1) as f64;
                }
            }
            for (k, row) in batch.iter_mut().enumerate() {
                *row = project(weights[k], sums[k]);
            }
        }
        for (row, w) in out[full..].iter_mut().zip(x[full..].windows(period)) {
            let (mut weighted, mut sum) = (0.0, 0.0);
            for (j, &v) in w.iter().rev().enumerate() {
                sum += v;
                weighted += v * (j + 1) as f64;
            }
            *row = project(weighted, sum);
        }
    })
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`cg`].
    pub fn cg(&self, period: usize) -> Option<(Vec<f64>, usize)> {
        (period >= 2 && period <= self.0.len())
            .then(|| (center_gravity(self.0, period), period - 1))
    }
}

window_stream!(Cg, cg, (data), (period: usize = 10 => DEFAULT_PERIOD), period, 1);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cg_restarts_after_a_gap_and_handles_flat_prices() {
        let prices = [
            Some(1.),
            Some(2.),
            Some(4.),
            None,
            Some(2.),
            Some(2.),
            Some(2.),
        ];

        let values = cg(&prices, 3);
        assert_eq!(&values[..2], &[None; 2]);
        assert!((values[2].unwrap() - (-11. / 7.)).abs() < 1e-10);
        assert_eq!(&values[3..], &[None, None, None, Some(-2.)]);
        assert_eq!(cg(&[Some(0.); 3], 3)[2], Some(-2.));
    }
}
