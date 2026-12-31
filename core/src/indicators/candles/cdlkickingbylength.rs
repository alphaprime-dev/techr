use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    kicking::<true, _>(out, bars)
}

#[cfg(test)]
first_signal_after_gap!(
    cdlkickingbylength,
    11,
    -100,
    [15, 15, 7, 7],
    [28, 35, 28, 35]
);
