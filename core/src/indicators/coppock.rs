use crate::utils::map_window_chunks;

/// Return the Coppock Curve as a weighted moving average of two summed percentage rates of change.
pub fn coppock(
    data: &[Option<f64>],
    wma_period: usize,
    roc1_period: usize,
    roc2_period: usize,
) -> Vec<Option<f64>> {
    if wma_period == 0 {
        return vec![None; data.len()];
    }
    let width = wma_period.saturating_add(roc1_period.max(roc2_period));
    map_window_chunks(data, width, |_, data, out| {
        let mut sum = crate::rocp(data, roc1_period);
        for (a, b) in sum.iter_mut().zip(crate::rocp(data, roc2_period)) {
            *a = a.zip(b).map(|(x, y)| 100.0 * (x + y));
        }
        out.copy_from_slice(&crate::wma(&sum, wma_period)[width - 1..]);
    })
}

impl super::FinitePrices<'_> {
    /// Return the values and warm-up length for [`coppock`] with a short smoothing window.
    pub fn coppock(&self, wma: usize, first: usize, second: usize) -> Option<(Vec<f64>, usize)> {
        use crate::utils::WINDOW_BATCH_SIZE as LANES;
        let lag = first.max(second);
        let width = lag.checked_add(wma)?;
        if first == 0 || second == 0 || !(1..=LANES).contains(&wma) || width > self.0.len() {
            return None;
        }
        let divisor = (wma * (wma + 1) / 2) as f64;
        let out = map_window_chunks(self.0, width, |_, x, rows| {
            let rate = |i: usize| {
                100.0
                    * (crate::calc_rocp([x[i], x[i - first]])
                        + crate::calc_rocp([x[i], x[i - second]]))
            };
            // Retain the overlap so each bar's rate is evaluated once per chunk.
            let mut rates = [0.; LANES * 2];
            for (j, value) in rates[..wma - 1].iter_mut().enumerate() {
                *value = rate(lag + j);
            }
            for (batch, chunk) in rows.chunks_mut(LANES).enumerate() {
                for j in 0..chunk.len() {
                    rates[wma - 1 + j] = rate(width - 1 + batch * LANES + j);
                }
                // Each lane sums one window in the same order as WMA.
                let mut sums = [0.; LANES];
                for (j, row) in rates[..LANES + wma - 1].windows(LANES).enumerate() {
                    for (sum, &v) in sums.iter_mut().zip(row.first_chunk::<LANES>().unwrap()) {
                        *sum += v * (j + 1) as f64;
                    }
                }
                for (value, sum) in chunk.iter_mut().zip(sums) {
                    *value = sum / divisor;
                }
                rates.copy_within(LANES..LANES + wma - 1, 0);
            }
        });
        Some((out, width - 1))
    }
}

composite_stream!(
    Coppock,
    use crate::stream::Rocp;
    use crate::stream::Wma;
    (data),
    (wma_period: usize = 10 => DEFAULT_WMA_PERIOD,
     roc1_period: usize = 11 => DEFAULT_ROC1_PERIOD,
     roc2_period: usize = 14 => DEFAULT_ROC2_PERIOD), 1,
    {
        first: Rocp = Rocp::new(roc1_period),
        second: Rocp = Rocp::new(roc2_period),
        average: Wma = Wma::new(wma_period)
    },
    |s| {
        let pair = s.first.commit(data).zip(s.second.commit(data));
        s.average.commit(pair.map(|(a,b)| 100. * (a + b)))
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coppock_preserves_warmup_and_weight_order_across_partial_batches() {
        let x: Vec<_> = (0..40_013).map(|i| (i % 71) as f64 / 7.).collect();
        let nullable: Vec<_> = x.iter().copied().map(Some).collect();
        let prices = crate::FinitePrices::new(&x).unwrap();
        for wma in [1, 10, 16] {
            let (values, start) = prices.coppock(wma, 14, 11).unwrap();
            let expected = coppock(&nullable, wma, 14, 11);
            assert_eq!(start, 14 + wma - 1);
            assert!(expected[..start].iter().all(Option::is_none));
            assert!(values[start..]
                .iter()
                .zip(&expected[start..])
                .all(|(v, e)| v.to_bits() == e.unwrap().to_bits()));
        }
    }

    #[test]
    fn coppock_restarts_after_a_gap_and_handles_flat_prices() {
        let prices = [
            Some(1.),
            Some(2.),
            Some(4.),
            None,
            Some(2.),
            Some(2.),
            Some(2.),
        ];

        let values = coppock(&prices, 1, 1, 2);
        assert_eq!(&values[..2], &[None; 2]);
        assert!((values[2].unwrap() - (400.)).abs() < 1e-10);
        assert_eq!(&values[3..], &[None, None, None, Some(0.)]);
    }
}
