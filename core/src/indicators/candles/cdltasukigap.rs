use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        7,
        || [Recent(1)],
        |x, p, a, [r]| {
            signal(
                p.white() != x.white()
                    && (p.body() - x.body()).abs() < 0.2 * r
                    && if p.white() {
                        p.bottom() > a.top() && x.o < p.c && x.o > p.o && x.c < p.o && x.c > a.top()
                    } else {
                        p.top() < a.bottom()
                            && x.o < p.o
                            && x.o > p.c
                            && x.c > p.o
                            && x.c < a.bottom()
                    },
                100 * p.sign(),
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdltasukigap,
    7,
    -100,
    [20, 26, 18, 23],
    [13, 14, 3, 6],
    [10, 17, 8, 16]
);
