use super::*;

/// Score an inside-bar breakout (±100) and its first confirmation within three bars (±200).
pub fn cdlhikkake<T: Copy + Into<Option<f64>>>(
    open: &[T],
    high: &[T],
    low: &[T],
    close: &[T],
) -> Vec<Option<i16>> {
    hikkake::<false, _>(open, high, low, close)
}

#[cfg(test)]
first_signal_after_gap!(
    cdlhikkake,
    5,
    -200,
    [15, 19, 8, 10],
    [16, 16, 13, 13],
    [28, 31, 19, 21],
    [18, 22, 17, 17],
    [15, 19, 8, 10]
);
