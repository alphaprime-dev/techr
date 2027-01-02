use super::distribution::{distribution, Samples};

/// Return the Center of Gravity oscillator using negative price-weighted bar positions, counting
/// the newest as one.
pub fn cg(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    center_gravity(data, period)
}

fn center_gravity<T: Samples>(data: &[T], period: usize) -> Vec<T> {
    distribution(data, period, |x, out| {
        const LANES: usize = 8;
        let project = |weighted: f64, sum: f64| T::from(oscillator(weighted, sum, period));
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
            *row = T::from(from_newest(w.iter().rev().copied(), period));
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

fn from_newest(prices: impl Iterator<Item = f64>, period: usize) -> f64 {
    let (mut weighted, mut sum) = (0.0, 0.0);
    for (j, v) in prices.enumerate() {
        sum += v;
        weighted += v * (j + 1) as f64;
    }
    oscillator(weighted, sum, period)
}

fn oscillator(weighted: f64, sum: f64, period: usize) -> f64 {
    if sum == 0.0 {
        -(period as f64 + 1.0) / 2.0
    } else {
        -weighted / sum
    }
}

composite_stream!(
    Cg,
    use super::super::rolling::SignedWindow;
    use super::super::rolling::Block;
    (data), (period: usize = 10 => DEFAULT_PERIOD), 1,
    {
        window: SignedWindow = SignedWindow::default(),
        sums: Block<(f64, f64, usize)> = Block::default(),
    },
    |s| {
        if s.period < 2 {
            return None;
        }
        let price = data.filter(|x| x.is_finite());
        let mixed = s.window.update(price, s.period);
        let item = price.map(|v| (v, v, 1));
        // Each newer bar increases the weight of every older bar by one.
        let (sum, weighted, _) = s.sums.update(s.period, item, |(a, x, n), (b, y, m)| {
            (a + b, x + a * m as f64 + y, n + m)
        })?;
        Some(match mixed {
            Some(prices) => super::from_newest(prices.rev(), s.period),
            None => super::oscillator(weighted, sum, s.period),
        })
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gravity_weights_newest_first_after_a_gap_and_signed_cancellation() {
        let prices = [
            Some(1.),
            None,
            Some(3.),
            Some(-1e20),
            Some(1e20),
            Some(4.),
            Some(5.),
        ];
        let expected = cg(&prices, 3);
        let mut state = stream::Cg::new(3);
        for (&price, value) in prices.iter().zip(expected) {
            assert_eq!(state.preview(price), value);
            assert_eq!(state.commit(price), value);
        }
    }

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
