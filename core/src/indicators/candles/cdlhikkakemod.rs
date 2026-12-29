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

#[test]
fn hikkake_dense_preserves_confirmations_across_boundaries_and_gaps() {
    // Confirmations land on the first output of each ten-bar-aligned chunk.
    let mut open = [26., 15., 23., 21., 14.].repeat(8192);
    let mut high = [32., 25., 23., 22., 14.].repeat(8192);
    let low = [23., 14., 16., 18., 4.].repeat(8192);
    let close = [29., 23., 16.5, 22., 7.].repeat(8192);
    for gap in [None, Some(20_480)] {
        if let Some(i) = gap {
            // A large expired range changes the serial sum until the gap.
            high[150] = 1e20;
            open[i] = f64::NAN;
        }
        let cols = [&open[..], &high, &low, &close];
        let mut scores = vec![i16::MIN; open.len()];
        let warmup = write_hikkake_dense::<true>(cols, &mut scores);
        assert_eq!(warmup, gap.is_none().then_some(10));
        let expected = cdlhikkakemod(&open, &high, &low, &close);
        assert_eq!(expected[10], Some(200));
        assert_eq!(expected[10_000], Some(if gap.is_some() { 0 } else { 200 }));
        for (score, serial) in scores.into_iter().zip(expected) {
            assert_eq!(score, serial.unwrap_or(i16::MIN));
        }
    }
}
