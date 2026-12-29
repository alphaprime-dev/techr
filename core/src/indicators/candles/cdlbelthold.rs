use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    marubozu(out, bars, |x, limit| {
        if x.white() {
            x.lower() < limit
        } else {
            x.upper() < limit
        }
    })
}

#[cfg(test)]
first_signal_after_gap!(cdlbelthold, 10, -100, [13, 13, 6, 8]);
