use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        12,
        || [Body(2), Body(1), Range(1), Recent(2), Body(0), Recent(1)],
        |x, p, a, [u, v, r, s, w, t]| {
            signal(
                a.white() & p.white() & x.white()
                    && x.c > p.c
                    && p.c > a.c
                    && a.body() > u
                    && p.body() > v
                    && p.upper() < 0.1 * r
                    && p.o > a.o
                    && p.o <= a.c + 0.2 * s
                    && x.body() < w
                    && x.o >= p.c - x.body() - 0.2 * t,
                -100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlstalledpattern,
    12,
    -100,
    [16, 24, 16, 21],
    [20, 26, 17, 26],
    [26, 30, 25, 27]
);
