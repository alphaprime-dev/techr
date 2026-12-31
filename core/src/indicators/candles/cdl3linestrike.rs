use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan_five(
        out,
        bars,
        8,
        || [Recent(3), Recent(2)],
        |[x, p, a, b, _], [r, s]| {
            signal(
                (b.white() == a.white()) & (a.white() == p.white()) & (x.white() != p.white())
                    && a.o >= b.bottom() - 0.2 * r
                    && a.o <= b.top() + 0.2 * r
                    && p.o >= a.bottom() - 0.2 * s
                    && p.o <= a.top() + 0.2 * s
                    && if p.white() {
                        p.c > a.c && a.c > b.c && x.o > p.c && x.c < b.o
                    } else {
                        p.c < a.c && a.c < b.c && x.o < p.c && x.c > b.o
                    },
                100 * p.sign(),
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdl3linestrike,
    8,
    100,
    [14, 15, 10, 15],
    [13, 19, 12, 17],
    [17, 19, 13, 19],
    [20, 21, 11, 12]
);
