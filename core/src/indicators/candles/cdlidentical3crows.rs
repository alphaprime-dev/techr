use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        12,
        || [Range(2), Range(1), Range(0), Recent(2), Recent(1)],
        |x, p, a, [u, v, w, r, s]| {
            signal(
                !a.white() & !p.white() & !x.white()
                    && a.lower() < 0.1 * u
                    && p.lower() < 0.1 * v
                    && x.lower() < 0.1 * w
                    && a.c > p.c
                    && p.c > x.c
                    && near(p.o, a.c, 0.05 * r)
                    && near(x.o, p.c, 0.05 * s),
                -100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlidentical3crows,
    12,
    -100,
    [25, 25, 20, 20],
    [20, 20, 15, 15],
    [15, 15, 10, 10]
);
