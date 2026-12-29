use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    marubozu(out, bars, |x, limit| {
        (x.upper() < limit) & (x.lower() < limit)
    })
}

#[cfg(test)]
first_signal_after_gap!(cdlmarubozu, 10, -100, [13, 13, 8, 8]);
