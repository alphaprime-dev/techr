use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(
    out: &mut [O],
    bars: impl Fn(usize) -> Bar + Sync,
    pen: f64,
) -> Option<usize> {
    reversal_star::<true, false, _>(out, bars, pen)
}

#[cfg(test)]
first_signal_after_gap!(
    cdlmorningstar(0.3),
    12,
    100,
    [27, 32, 25, 29],
    [19, 23, 13, 15],
    [13, 16, 8, 11],
    [13, 23, 13, 21]
);
