use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    fixed_window(out, bars, 2, |x, p, b| {
        // An open inside the second body and a close inside the first
        // imply the candle colors once the gap direction is fixed.
        let up = (b.o < x.c) & (x.c < b.c) & (b.c < p.o) & (p.o < x.o) & (x.o < p.c);
        let down = (b.o > x.c) & (x.c > b.c) & (b.c > p.o) & (p.o > x.o) & (x.o > p.c);
        signal(up | down, if up { 100 } else { -100 })
    })
}

#[cfg(test)]
first_signal_after_gap!(
    cdlxsidegap3methods,
    2,
    -100,
    [15, 16, 10, 11],
    [10, 11, 5, 6],
    [8, 14, 7, 13]
);
