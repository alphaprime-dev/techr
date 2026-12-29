use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(
    out: &mut [O],
    bars: impl Fn(usize) -> Bar + Sync,
    pen: f64,
) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        12,
        || [Body(2), Range(1), Body(0)],
        |x, p, a, [long, r, short]| {
            signal(
                x.white() != a.white()
                    && a.body() > long
                    && p.body() <= 0.1 * r
                    && x.body() > short
                    && if x.white() {
                        p.h < a.l && x.l > p.h && x.c > a.body().mul_add(pen, a.c)
                    } else {
                        p.l > a.h && x.h < p.l && x.c < a.c - a.body() * pen
                    },
                100 * x.sign(),
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlabandonedbaby(0.3),
    12,
    -100,
    [16, 23, 16, 21],
    [30, 34, 27, 30],
    [22, 22, 14, 15]
);
