/// Return the True Strength Index from double-smoothed changes and their absolute magnitudes.
pub fn tsi(data: &[Option<f64>], first_period: usize, second_period: usize) -> Vec<Option<f64>> {
    tsi_iter(data, first_period, second_period).collect()
}

/// Yield [`tsi`] for dense or nullable prices, skipping non-finite changes.
pub fn tsi_iter<T: Copy + Into<Option<f64>>>(
    data: &[T],
    first_period: usize,
    second_period: usize,
) -> impl Iterator<Item = Option<f64>> + '_ {
    let valid = first_period >= 2
        && second_period >= 2
        && first_period <= data.len().saturating_sub(second_period);
    let mut first = MomentumEma::new(first_period);
    let mut second = MomentumEma::new(second_period);
    let mut previous = None;
    data.iter().map(move |&price| {
        if !valid {
            return None;
        }
        let current = price.into();
        let prev = previous;
        previous = current;
        let change: f64 = current? - prev?;
        if !change.is_finite() {
            return None;
        }
        let smoothed = first.update([change, change.abs()])?;
        let [momentum, magnitude] = second.update(smoothed)?;
        // A subnormal magnitude can persist after a long flat stretch.
        Some(if magnitude < f64::MIN_POSITIVE {
            0.0
        } else {
            100.0 * (momentum / magnitude)
        })
    })
}

struct MomentumEma {
    values: [f64; 2],
    period: usize,
    remaining: usize,
    alpha: f64,
}

impl MomentumEma {
    fn new(period: usize) -> Self {
        Self {
            values: [0.0; 2],
            period,
            remaining: period,
            alpha: 2.0 / (period as f64 + 1.0),
        }
    }

    fn update(&mut self, input: [f64; 2]) -> Option<[f64; 2]> {
        if self.remaining > 0 {
            for (sum, v) in self.values.iter_mut().zip(input) {
                *sum += v;
            }
            self.remaining -= 1;
            if self.remaining > 0 {
                return None;
            }
            for sum in &mut self.values {
                *sum /= self.period as f64;
            }
        } else {
            for (avg, v) in self.values.iter_mut().zip(input) {
                *avg = self.alpha.mul_add(v - *avg, *avg);
            }
        }
        Some(self.values)
    }
}
