use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        12,
        || {
            [
                Body(2),
                Shadows(2),
                Shadows(1),
                Shadows(0),
                Recent(2),
                Recent(1),
            ]
        },
        |x, p, a, [long, u, v, w, r, s]| {
            if !(advancing(x, p, a, r, s) && a.body() > long && a.upper() < u * 0.5) {
                return 0;
            }
            let weakening = (p.body() < a.body() - 0.6 * r && x.body() < p.body() + 0.2 * s)
                || x.body() < p.body() - 0.6 * s
                || (x.body() < p.body()
                    && p.body() < a.body()
                    && (x.upper() > w * 0.5 || p.upper() > v * 0.5))
                || (x.body() < p.body() && x.upper() > x.body());
            signal(weakening, -100)
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdladvanceblock,
    12,
    -100,
    [21, 30, 19, 28],
    [23, 30, 20, 29],
    [29, 35, 29, 31]
);
