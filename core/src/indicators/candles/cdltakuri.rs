use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    doji(out, bars, |x, limit| {
        (x.upper() < limit) & (x.lower() > 2. * x.body())
    })
}

#[cfg(test)]
first_signal_after_gap!(cdltakuri, 10, 100, [9, 10, 6, 10]);
