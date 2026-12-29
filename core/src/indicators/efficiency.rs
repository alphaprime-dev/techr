pub(super) fn with_efficiency(
    data: &[Option<f64>],
    period: usize,
    update: impl Fn(f64, f64, f64, f64) -> f64,
) -> Vec<Option<f64>> {
    let mut out = vec![None; data.len()];
    if period < 2 || period >= data.len() {
        return out;
    }
    run(data, period, update, |i, v| out[i] = Some(v));
    out
}

#[inline(always)]
fn run<T: Copy + Into<Option<f64>>>(
    x: &[T],
    period: usize,
    update: impl Fn(f64, f64, f64, f64) -> f64,
    mut emit: impl FnMut(usize, f64),
) -> f64 {
    let mut previous = 0.;
    let mut prev_price = 0.;
    let mut volatility = 0.;
    let mut last_change = 0;
    let mut count = 0;
    for (i, &value) in x.iter().enumerate() {
        let Some(price) = value.into().filter(|x| x.is_finite()) else {
            count = 0;
            volatility = 0.;
            continue;
        };
        let old = std::mem::replace(&mut prev_price, price);
        count += 1;
        if count == 1 {
            continue;
        }
        let movement = (price - old).abs();
        if movement != 0.0 {
            last_change = i;
        }
        volatility += movement;
        if count <= period {
            previous = price;
            continue;
        }
        // A flat window has unit efficiency and no outgoing movement.
        if last_change <= i - period {
            previous = update(price, previous, 1., 0.);
            emit(i, previous);
            continue;
        }
        let first = x[i - period].into().unwrap();
        let delta = price - first;
        let change = delta.abs();
        let efficiency = if change >= volatility {
            1.0
        } else {
            change / volatility
        };
        previous = update(price, previous, efficiency, delta);
        emit(i, previous);
        let next = i - period + 1;
        volatility =
            crate::utils::remaining_movement(volatility, first, &x[next..=i], last_change <= next);
    }
    volatility
}

impl super::FinitePrices<'_> {
    // ER and CMOU do not depend on the previous output, unlike KAMA.
    pub(super) fn independent_efficiency(
        &self,
        period: usize,
        update: impl Fn(f64, f64, f64, f64) -> f64 + Sync,
    ) -> Option<(Vec<f64>, usize)> {
        if period < 2 || period >= self.0.len() {
            return None;
        }
        let seed = |start: usize| {
            self.0[start..start + period]
                .windows(2)
                .fold(0., |sum, p| sum + (p[1] - p[0]).abs())
        };
        let values =
            crate::utils::verified_chunks(self.0.len(), period, period, seed, |start, rows| {
                let data = &self.0[start..start + rows.len() + period];
                Some(run(data, period, &update, |i, v| rows[i - period] = v))
            });
        values
            .map(|out| (out, period))
            .or_else(|| self.efficiency(period, update))
    }

    pub(super) fn efficiency(
        &self,
        period: usize,
        update: impl Fn(f64, f64, f64, f64) -> f64,
    ) -> Option<(Vec<f64>, usize)> {
        if period < 2 || period >= self.0.len() {
            return None;
        }
        let mut out = vec![0.; self.0.len()];
        run(self.0, period, update, |i, v| out[i] = v);
        Some((out, period))
    }
}

#[cfg(test)]
mod tests {
    use crate::{cmou, er, FinitePrices};

    #[test]
    fn efficiency_preserves_rounding_after_a_large_move_expires() {
        let mut prices: Vec<_> = (0..40_031).map(|i| (i % 3) as f64).collect();
        prices[128] = 1e25;
        let dense = FinitePrices::new(&prices).unwrap();
        let nullable: Vec<_> = prices.iter().copied().map(Some).collect();

        for ((values, warmup), expected) in [
            (dense.er(10).unwrap(), er(&nullable, 10)),
            (dense.cmou(14).unwrap(), cmou(&nullable, 14)),
        ] {
            assert_eq!(
                values[warmup..]
                    .iter()
                    .copied()
                    .map(Some)
                    .collect::<Vec<_>>(),
                expected[warmup..]
            );
        }
    }
}
