use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(
    out: &mut [O],
    bars: impl Fn(usize) -> Bar + Sync,
    pen: f64,
) -> Option<usize> {
    reversal_star::<true, true, _>(out, bars, pen)
}

#[cfg(test)]
first_signal_after_gap!(
    cdlmorningdojistar(0.3),
    12,
    100,
    [26, 30, 14, 18],
    [14, 17, 13, 15],
    [25, 34, 24, 33]
);
