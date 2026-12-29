use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    marubozu(out, bars, |x, limit| {
        if x.white() {
            x.upper() < limit
        } else {
            x.lower() < limit
        }
    })
}

#[cfg(test)]
first_signal_after_gap!(cdlclosingmarubozu, 10, 100, [8, 13, 6, 13]);
