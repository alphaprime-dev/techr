use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan_five(
        out,
        bars,
        13,
        || [Range(2), Range(1), Range(0)],
        |[x, p, a, b, _], [r, s, t]| {
            signal(
                b.white() & !a.white() & !p.white() & !x.white()
                    && p.o < a.o
                    && p.o > a.c
                    && x.o < p.o
                    && x.o > p.c
                    && b.h > a.c
                    && a.c > p.c
                    && p.c > x.c
                    && a.lower() < 0.1 * r
                    && p.lower() < 0.1 * s
                    && x.lower() < 0.1 * t,
                -100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdl3blackcrows,
    13,
    -100,
    [19, 26, 15, 24],
    [29, 31, 21, 21],
    [26, 28, 20, 20],
    [22, 22, 15, 15]
);
