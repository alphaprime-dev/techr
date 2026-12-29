use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(
    out: &mut [O],
    bars: impl Fn(usize) -> Bar + Sync,
    pen: f64,
) -> Option<usize> {
    reversal_star::<false, false, _>(out, bars, pen)
}

#[cfg(test)]
first_signal_after_gap!(
    cdleveningstar(0.3),
    12,
    -100,
    [15, 20, 15, 16],
    [10, 22, 8, 18],
    [25, 27, 22, 24],
    [11, 13, 7, 7]
);
