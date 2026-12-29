use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    hammer::<true, _>(out, bars)
}

#[cfg(test)]
first_signal_after_gap!(cdlhammer, 11, 100, [7, 8, 5, 8]);
