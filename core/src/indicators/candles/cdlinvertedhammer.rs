use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    star::<false, _>(out, bars)
}

#[cfg(test)]
first_signal_after_gap!(cdlinvertedhammer, 11, 100, [6, 9, 6, 7]);
