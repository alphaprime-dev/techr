use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    spinning_top::<false, _>(out, bars)
}

#[cfg(test)]
first_signal_after_gap!(cdlspinningtop, 10, 100, [9, 12, 7, 10]);
