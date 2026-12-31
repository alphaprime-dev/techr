use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(
    out: &mut [O],
    bars: impl Fn(usize) -> Bar + Sync,
    pen: f64,
) -> Option<usize> {
    use Measure::*;
    scan_five(
        out,
        bars,
        14,
        || [Body(4), Body(3), Body(2), Body(1)],
        |[x, p, a, b, c], [long, u, v, w]| {
            let floor = c.c - c.body() * pen;
            signal(
                c.white() & !b.white() & x.white()
                    && b.bottom() > c.top()
                    && a.bottom() < c.c
                    && p.bottom() < c.c
                    && a.bottom() > floor
                    && p.bottom() > floor
                    && a.top() < b.o
                    && p.top() < a.top()
                    && x.o > p.c
                    && x.c > b.h
                    && x.c > a.h
                    && x.c > p.h
                    && c.body() > long
                    && b.body() < u
                    && a.body() < v
                    && p.body() < w,
                100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlmathold(0.5),
    14,
    100,
    [10, 16, 8, 16],
    [21, 21, 18, 18],
    [18, 22, 12, 15],
    [17, 20, 13, 15],
    [19, 29, 17, 25]
);
