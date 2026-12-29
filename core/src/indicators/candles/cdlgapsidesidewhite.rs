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
            if !(p.white() & x.white()) {
                return 0;
            }
            let up = p.o > a.top() && x.o > a.top();
            let down = p.c < a.bottom() && x.c < a.bottom();
            signal(
                (up || down) && near(x.body(), p.body(), 0.2 * r) && near(x.o, p.o, 0.05 * r),
                if up { 100 } else { -100 },
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlgapsidesidewhite,
    7,
    100,
    [24, 32, 24, 29],
    [24, 34, 24, 30]
);
