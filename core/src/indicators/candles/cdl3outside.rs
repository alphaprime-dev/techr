use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    fixed_window(out, bars, 3, |x, p, b| {
        let up = !b.white() & (p.o < b.c) & (p.c > b.o) & (x.c > p.c);
        let down = b.white() & (p.o > b.c) & (p.c < b.o) & (x.c < p.c);
        signal(up | down, if up { 100 } else { -100 })
    })
}

#[cfg(test)]
first_signal_after_gap!(
    cdl3outside,
    3,
    100,
    [12, 13, 7, 8],
    [7, 14, 6, 13],
    [13, 15, 12, 14]
);
