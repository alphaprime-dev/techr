use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    spinning_top::<true, _>(out, bars)
}

#[cfg(test)]
first_signal_after_gap!(cdlhighwave, 10, -100, [10, 13, 6, 9]);
