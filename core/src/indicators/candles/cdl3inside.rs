use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        12,
        || [Body(2), Body(1)],
        |x, p, a, [long, short]| {
            signal(
                p.inside(a)
                    && a.white() != x.white()
                    && (if x.white() { x.c > a.o } else { x.c < a.o })
                    && a.body() > long
                    && p.body() <= short,
                100 * x.sign(),
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdl3inside,
    12,
    -100,
    [18, 27, 17, 26],
    [20, 25, 16, 22],
    [16, 16, 13, 15]
);
