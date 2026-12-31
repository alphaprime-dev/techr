use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(
    out: &mut [O],
    bars: impl Fn(usize) -> Bar + Sync,
    pen: f64,
) -> Option<usize> {
    reversal_star::<false, true, _>(out, bars, pen)
}

#[cfg(test)]
first_signal_after_gap!(
    cdleveningdojistar(0.3),
    12,
    -100,
    [16, 23, 16, 21],
    [30, 34, 27, 30],
    [22, 22, 14, 15]
);
