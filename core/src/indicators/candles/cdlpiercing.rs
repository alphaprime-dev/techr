use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        11,
        || [Body(1), Body(0)],
        |x, p, _, [long, body]| {
            signal(
                !p.white()
                    & (p.body() > long)
                    & x.white()
                    & (x.body() > body)
                    & (x.o < p.l)
                    & (x.c < p.o)
                    & (x.c > p.c + p.body() / 2.),
                100,
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(cdlpiercing, 11, 100, [14, 15, 5, 6], [4, 12, 3, 11]);
