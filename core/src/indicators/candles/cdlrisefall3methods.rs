use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan_five(
        out,
        bars,
        14,
        || [Body(4), Body(3), Body(2), Body(1), Body(0)],
        |[x, p, a, b, c], [long, u, v, w, end]| {
            let overlaps = |bar: Bar| bar.bottom() < c.h && bar.top() > c.l;
            signal(
                (c.white() != b.white())
                    & (b.white() == a.white())
                    & (a.white() == p.white())
                    & (p.white() != x.white())
                    && overlaps(b)
                    && overlaps(a)
                    && overlaps(p)
                    && c.body() > long
                    && b.body() < u
                    && a.body() < v
                    && p.body() < w
                    && x.body() > end
                    && if c.white() {
                        a.c < b.c && p.c < a.c && x.o > p.c && x.c > c.c
                    } else {
                        a.c > b.c && p.c > a.c && x.o < p.c && x.c < c.c
                    },
                100 * c.sign(),
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlrisefall3methods,
    14,
    100,
    [20, 21, 12, 12],
    [21, 27, 19, 24],
    [11, 14, 4, 4],
    [19, 19, 16, 16],
    [13, 16, 6, 10],
    [22, 29, 18, 26],
    [26, 37, 22, 34],
    [17, 28, 13, 25],
    [26, 29, 19, 21],
    [22, 24, 16, 17],
    [17, 17, 10, 14],
    [26, 35, 24, 33]
);
