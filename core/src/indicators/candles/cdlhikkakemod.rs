use super::*;

/// Score a nested inside-bar breakout (±100) and its first confirmation within three bars (±200).
pub fn cdlhikkakemod<T: Copy + Into<Option<f64>>>(
    open: &[T],
    high: &[T],
    low: &[T],
    close: &[T],
) -> Vec<Option<i16>> {
    hikkake::<true, _>(open, high, low, close)
}

#[cfg(test)]
first_signal_after_gap!(
    cdlhikkakemod,
    10,
    200,
    [15, 25, 14, 23],
    [23, 23, 16, 16],
    [21, 22, 18, 22],
    [14, 14, 4, 7],
    [26, 32, 23, 29]
);

#[cfg(test)]
mod tests {
    use super::*;

    fn bars() -> [Vec<f64>; 4] {
        // Confirmations land on the first output of each ten-bar-aligned chunk.
        [
            [26., 15., 23., 21., 14.],
            [32., 25., 23., 22., 14.],
            [23., 14., 16., 18., 4.],
            [29., 23., 16.5, 22., 7.],
        ]
        .map(|column| column.repeat(8192))
    }

    fn check_dense(
        [open, high, low, close]: [Vec<f64>; 4],
        warmup: Option<usize>,
    ) -> Vec<Option<i16>> {
        let cols = [&open[..], &high, &low, &close];
        let mut scores = vec![i16::MIN; open.len()];
        assert_eq!(write_hikkake_dense::<true>(cols, &mut scores), warmup);
        let serial = cdlhikkakemod(&open, &high, &low, &close);
        for (i, (score, expected)) in scores.into_iter().zip(&serial).enumerate() {
            assert_eq!(score, expected.unwrap_or(i16::MIN), "row {i}");
        }
        serial
    }

    #[test]
    fn dense_preserves_confirmations_across_chunk_boundaries() {
        let scores = check_dense(bars(), Some(10));
        assert_eq!(scores[10], Some(200));
        assert_eq!(scores[10_000], Some(200));
    }

    #[test]
    fn dense_preserves_rounding_drift_after_a_large_range_expires() {
        let [open, mut high, low, close] = bars();
        high[150] = 1e20;
        let scores = check_dense([open, high, low, close], Some(10));
        assert_eq!(scores[10], Some(200));
        assert_eq!(scores[10_000], Some(0));
        assert_eq!(scores[20_495], Some(0));
    }

    #[test]
    fn gap_resets_rounding_drift_and_restarts_warmup() {
        let [mut open, mut high, low, close] = bars();
        high[150] = 1e20;
        open[20_480] = f64::NAN;
        let scores = check_dense([open, high, low, close], None);
        assert_eq!(scores[10_000], Some(0));
        assert_eq!(scores[20_480..20_491], [None; 11]);
        assert_eq!(scores[20_491], Some(0));
        assert_eq!(scores[20_495], Some(200));
    }
}
