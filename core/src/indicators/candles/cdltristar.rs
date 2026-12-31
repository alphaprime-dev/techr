use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        12,
        || [Range(2)],
        |x, p, a, [r]| {
            let limit = 0.1 * r;
            let dojis = (a.body() <= limit) & (p.body() <= limit) & (x.body() <= limit);
            if !dojis {
                return 0;
            }
            let up = p.bottom() > a.top() && x.top() < p.top();
            let down = p.top() < a.bottom() && x.bottom() > p.bottom();
            signal(up || down, if up { -100 } else { 100 })
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdltristar,
    12,
    -100,
    [16, 20, 13, 17],
    [20, 24, 18, 21],
    [19, 21, 15, 20]
);
