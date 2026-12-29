use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan_five(
        out,
        bars,
        14,
        || [Body(4)],
        |[x, p, a, b, c], [long]| {
            signal(
                (c.white() == b.white()) & (b.white() == p.white()) & (x.white() != p.white())
                    && c.body() > long
                    && if x.white() {
                        b.top() < c.bottom()
                            && a.h < b.h
                            && a.l < b.l
                            && p.h < a.h
                            && p.l < a.l
                            && x.c > b.o
                            && x.c < c.c
                    } else {
                        b.bottom() > c.top()
                            && a.h > b.h
                            && a.l > b.l
                            && p.h > a.h
                            && p.l > a.l
                            && x.c < b.o
                            && x.c > c.c
                    },
                100 * x.sign(),
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlbreakaway,
    14,
    100,
    [30, 32, 25, 25],
    [20, 23, 15, 18],
    [19, 19, 12, 16],
    [13, 16, 7, 11],
    [15, 26, 13, 22]
);
