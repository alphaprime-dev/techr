use super::*;

#[inline(always)]
pub(super) fn write<O: Score>(out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
    use Measure::*;
    scan_five(
        out,
        bars,
        14,
        || [Body(4)],
        |[x, p, a, b, c], [long]| {
            // The final close between b.o and c.c also guarantees
            // the gap because the first two bars have the same color.
            signal(
                (c.white() == b.white()) & (b.white() == p.white()) & (x.white() != p.white())
                    && c.body() > long
                    && if x.white() {
                        x.c > b.o && x.c < c.c && a.h < b.h && a.l < b.l && p.h < a.h && p.l < a.l
                    } else {
                        x.c < b.o && x.c > c.c && a.h > b.h && a.l > b.l && p.h > a.h && p.l > a.l
                    },
                100 * x.sign(),
            )
        },
    )
}

#[cfg(test)]
first_signal_after_gap!(
    cdlbreakaway,
    14,
    100,
    [30, 32, 25, 25],
    [20, 23, 15, 18],
    [19, 19, 12, 16],
    [13, 16, 7, 11],
    [15, 26, 13, 22]
);

#[test]
fn bearish_breakaway_must_close_strictly_inside_the_gap() {
    let mut bars = [[8., 15., 5., 12.]; 15];
    bars[10..].copy_from_slice(&[
        [10., 15., 8., 15.],
        [20., 25., 17., 22.],
        [21., 28., 21., 24.],
        [27., 33., 24., 29.],
        [25., 27., 14., 18.],
    ]);
    let [open, high, low, mut close] = [0, 1, 2, 3].map(|i| bars.map(|bar| Some(bar[i])));
    for (price, expected) in [(15., 0), (18., -100), (20., 0)] {
        close[14] = Some(price);
        assert_eq!(cdlbreakaway(&open, &high, &low, &close)[14], Some(expected));
    }
}
