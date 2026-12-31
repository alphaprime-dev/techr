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

#[test]
fn strict_body_comparison_preserves_serial_rounding() {
    // After 100 expires the serial range sum is just above 25. Replacing
    // it with a fresh 25 would reject the one-point body difference.
    let open = [0., 0., 0., 0., 0., 0., 20., 13., 10.].map(Some);
    let high = [0., 100., 0.4, 0.4, 0.4, 15.8, 26., 14., 17.].map(Some);
    let low = [0., 0., 0., 0., 0., 0., 18., 3., 8.].map(Some);
    let close = [0., 0., 0., 0., 0., 0., 23., 6., 16.].map(Some);
    assert_eq!(cdltasukigap(&open, &high, &low, &close)[8], Some(-100));
}
