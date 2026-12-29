use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    hammer::<false, _>(out, bars)
}

#[cfg(test)]
first_signal_after_gap!(cdlhangingman, 11, -100, [14, 14, 11, 13]);
