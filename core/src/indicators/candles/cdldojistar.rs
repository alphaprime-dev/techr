use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        11,
        || [Body(1), Range(0)],
        |x, p, _, [long, r]| {
            let gap = if p.white() {
                x.bottom() > p.top()
            } else {
                x.top() < p.bottom()
            };
            signal(
                (p.body() > long) & (x.body() <= 0.1 * r) & gap,
                -100 * p.sign(),
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(cdldojistar, 11, -100, [6, 15, 5, 14], [15, 17, 14, 16]);
