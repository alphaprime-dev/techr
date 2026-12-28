/// Return the True Strength Index from double-smoothed changes and their absolute magnitudes.
pub fn tsi(data: &[Option<f64>], first_period: usize, second_period: usize) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if first_period < 2
        || second_period < 2
        || first_period > data.len().saturating_sub(second_period)
    {
        return out;
    }
    let mut first = MomentumEma::new(first_period);
    let mut second = MomentumEma::new(second_period);
    for (pair, result) in data.windows(2).zip(&mut out[1..]) {
        let Some(change) = pair[1]
            .zip(pair[0])
            .map(|(cur, prev)| cur - prev)
            .filter(|x| x.is_finite())
        else {
            continue;
        };
        if let Some([momentum, magnitude]) = first
            .update([change, change.abs()])
            .and_then(|value| second.update(value))
        {
            // A subnormal magnitude can persist after a long flat stretch.
            *result = Some(if magnitude < f64::MIN_POSITIVE {
                0.0
            } else {
                100.0 * (momentum / magnitude)
            });
        }
    }
    out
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
