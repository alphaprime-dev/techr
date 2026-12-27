macro_rules! patterns {
    ($($name:ident => $variant:ident,)+) => {
        #[derive(Clone, Copy)]
        pub enum CandlePattern { $($variant,)+ }

        $(pub fn $name(open: &[Option<f64>], high: &[Option<f64>], low: &[Option<f64>], close: &[Option<f64>]) -> Vec<Option<f64>> {
            CandlePattern::$variant.evaluate([open, high, low, close])
        })+
    };
}

patterns! {
    cdldoji => Doji,
    cdldragonflydoji => DragonflyDoji,
    cdlgravestonedoji => GravestoneDoji,
    cdllongleggeddoji => LongLeggedDoji,
    cdlrickshawman => RickshawMan,
    cdltakuri => Takuri,
    cdlspinningtop => SpinningTop,
    cdlhighwave => HighWave,
    cdllongline => LongLine,
    cdlshortline => ShortLine,
    cdlmarubozu => Marubozu,
    cdlclosingmarubozu => ClosingMarubozu,
    cdlbelthold => BeltHold,
    cdlhammer => Hammer,
    cdlhangingman => HangingMan,
    cdlinvertedhammer => InvertedHammer,
    cdlshootingstar => ShootingStar,
    cdlengulfing => Engulfing,
    cdlharami => Harami,
    cdlharamicross => HaramiCross,
    cdldojistar => DojiStar,
    cdlhomingpigeon => HomingPigeon,
    cdlmatchinglow => MatchingLow,
    cdlsticksandwich => StickSandwich,
    cdlpiercing => Piercing,
    cdlonneck => OnNeck,
    cdlinneck => InNeck,
    cdlthrusting => Thrusting,
    cdl3outside => ThreeOutside,
    cdlxsidegap3methods => SideGapThreeMethods,
}

impl CandlePattern {
    /// Evaluate contiguous OHLC columns. Missing or non-finite bars restart warm-up.
    pub fn evaluate_dense(self, columns: [&[f64]; 4]) -> Vec<Option<f64>> {
        self.evaluate(columns)
    }

    /// Write only valid scores into a caller-initialized buffer. Returns the
    /// warm-up length if all remaining rows are valid, or None for gaps
    /// or unequal lengths. Inputs wholly within warm-up return their length.
    /// Unavailable rows retain their initial values.
    pub fn write_dense(self, columns: [&[f64]; 4], out: &mut [f64]) -> Option<usize> {
        self.write(columns, out)
    }

    fn evaluate<T: Copy + Into<Option<f64>> + Sync>(self, columns: [&[T]; 4]) -> Vec<Option<f64>> {
        let mut out = vec![None; columns[0].len()];
        self.write(columns, &mut out);
        out
    }

    fn write<T: Copy + Into<Option<f64>> + Sync, O: From<f64> + Send>(
        self,
        columns: [&[T]; 4],
        out: &mut [O],
    ) -> Option<usize> {
        if columns.iter().any(|x| x.len() != out.len()) {
            return None;
        }
        let bars = |i: usize| Bar {
            o: columns[0][i].into().unwrap_or(f64::NAN),
            h: columns[1][i].into().unwrap_or(f64::NAN),
            l: columns[2][i].into().unwrap_or(f64::NAN),
            c: columns[3][i].into().unwrap_or(f64::NAN),
        };
        use CandlePattern::*;
        use Measure::*;
        // Thresholds use only bars before the candle being classified.
        match self {
            Doji | DragonflyDoji | GravestoneDoji | LongLeggedDoji | Takuri => {
                scan(out, bars, 10, [Range(0)], |x, _, _, [r]| {
                    let limit = 0.1 * r;
                    let yes = x.body() <= limit
                        && match self {
                            DragonflyDoji => x.upper() < limit && x.lower() > limit,
                            GravestoneDoji => x.lower() < limit && x.upper() > limit,
                            LongLeggedDoji => x.lower() > x.body() || x.upper() > x.body(),
                            Takuri => x.upper() < limit && x.lower() > 2. * x.body(),
                            _ => true,
                        };
                    signal(yes, 100.)
                })
            }
            RickshawMan => scan(
                out,
                bars,
                10,
                [Range(0), Recent(0)],
                |x, _, _, [r, near]| {
                    let mid = x.l + (x.h - x.l) / 2.;
                    signal(
                        x.body() <= 0.1 * r
                            && x.lower() > x.body()
                            && x.upper() > x.body()
                            && x.bottom() <= mid + 0.2 * near
                            && x.top() >= mid - 0.2 * near,
                        100.,
                    )
                },
            ),
            SpinningTop | HighWave => scan(out, bars, 10, [Body(0)], |x, _, _, [body]| {
                let limit = if matches!(self, HighWave) {
                    2. * x.body()
                } else {
                    x.body()
                };
                signal(
                    x.body() < body && x.upper() > limit && x.lower() > limit,
                    x.sign() * 100.,
                )
            }),
            LongLine | ShortLine => scan(
                out,
                bars,
                10,
                [Body(0), Shadows],
                |x, _, _, [body, shadows]| {
                    let size = if matches!(self, LongLine) {
                        x.body() > body
                    } else {
                        x.body() < body
                    };
                    signal(
                        size && x.upper() < shadows / 2. && x.lower() < shadows / 2.,
                        x.sign() * 100.,
                    )
                },
            ),
            Marubozu | ClosingMarubozu | BeltHold => {
                scan(out, bars, 10, [Body(0), Range(0)], |x, _, _, [body, r]| {
                    let (opening, closing) = if x.white() {
                        (x.lower(), x.upper())
                    } else {
                        (x.upper(), x.lower())
                    };
                    signal(
                        x.body() > body
                            && (matches!(self, ClosingMarubozu) || opening < 0.1 * r)
                            && (matches!(self, BeltHold) || closing < 0.1 * r),
                        x.sign() * 100.,
                    )
                })
            }
            Hammer | HangingMan => scan(
                out,
                bars,
                11,
                [Body(0), Range(0), Recent(1)],
                |x, p, _, [body, r, near]| {
                    let hammer = matches!(self, Hammer);
                    let position = if hammer {
                        x.bottom() <= p.l + 0.2 * near
                    } else {
                        x.bottom() >= p.h - 0.2 * near
                    };
                    signal(
                        x.body() < body && x.lower() > x.body() && x.upper() < 0.1 * r && position,
                        if hammer { 100. } else { -100. },
                    )
                },
            ),
            ShootingStar | InvertedHammer => {
                scan(out, bars, 11, [Body(0), Range(0)], |x, p, _, [body, r]| {
                    let star = matches!(self, ShootingStar);
                    let gap = if star {
                        x.bottom() > p.top()
                    } else {
                        x.top() < p.bottom()
                    };
                    signal(
                        x.body() < body && x.upper() > x.body() && x.lower() < 0.1 * r && gap,
                        if star { -100. } else { 100. },
                    )
                })
            }
            Engulfing => fixed_window(out, bars, 2, |x, p, _| {
                let opposite = x.white() != p.white();
                let inside = p.inside(x);
                if opposite && inside {
                    100. * x.sign()
                } else if opposite
                    && p.bottom() >= x.bottom()
                    && p.top() <= x.top()
                    && (p.bottom() > x.bottom() || p.top() < x.top())
                {
                    80. * x.sign()
                } else {
                    0.
                }
            }),
            Harami | HaramiCross | HomingPigeon => {
                let second = if matches!(self, HaramiCross) {
                    Range(0)
                } else {
                    Body(0)
                };
                scan(
                    out,
                    bars,
                    11,
                    [Body(1), second],
                    |x, p, _, [long, short]| {
                        let limit = if matches!(self, HaramiCross) {
                            0.1 * short
                        } else {
                            short
                        };
                        if p.body() <= long || x.body() > limit {
                            return 0.;
                        }
                        if matches!(self, HomingPigeon) {
                            return signal(!p.white() && !x.white() && x.inside(p), 100.);
                        }
                        if x.inside(p) {
                            -100. * p.sign()
                        } else {
                            signal(
                                x.bottom() >= p.bottom() && x.top() <= p.top(),
                                -80. * p.sign(),
                            )
                        }
                    },
                )
            }
            DojiStar => scan(out, bars, 11, [Body(1), Range(0)], |x, p, _, [long, r]| {
                let gap = if p.white() {
                    x.bottom() > p.top()
                } else {
                    x.top() < p.bottom()
                };
                signal(
                    p.body() > long && x.body() <= 0.1 * r && gap,
                    -100. * p.sign(),
                )
            }),
            MatchingLow => scan(out, bars, 6, [Recent(1)], |x, p, _, [r]| {
                signal(
                    !x.white() && !p.white() && x.c >= p.c - 0.05 * r && x.c <= p.c + 0.05 * r,
                    100.,
                )
            }),
            StickSandwich => scan(out, bars, 7, [Recent(2)], |x, p, b, [r]| {
                signal(
                    !b.white()
                        && p.white()
                        && !x.white()
                        && p.l > b.c
                        && x.c >= b.c - 0.05 * r
                        && x.c <= b.c + 0.05 * r,
                    100.,
                )
            }),
            Piercing => scan(
                out,
                bars,
                11,
                [Body(1), Body(0)],
                |x, p, _, [long, body]| {
                    signal(
                        !p.white()
                            && p.body() > long
                            && x.white()
                            && x.body() > body
                            && x.o < p.l
                            && x.c < p.o
                            && x.c > p.c + p.body() / 2.,
                        100.,
                    )
                },
            ),
            OnNeck | InNeck | Thrusting => {
                scan(out, bars, 11, [Body(1), Recent(1)], |x, p, _, [long, r]| {
                    let equal = 0.05 * r;
                    let close = match self {
                        OnNeck => x.c >= p.l - equal && x.c <= p.l + equal,
                        InNeck => x.c >= p.c && x.c <= p.c + equal,
                        _ => x.c > p.c + equal && x.c <= p.c + p.body() / 2.,
                    };
                    signal(
                        !p.white() && p.body() > long && x.white() && x.o < p.l && close,
                        -100.,
                    )
                })
            }
            ThreeOutside => fixed_window(out, bars, 3, |x, p, b| {
                signal(
                    b.white() != p.white()
                        && b.inside(p)
                        && if p.white() { x.c > p.c } else { x.c < p.c },
                    p.sign() * 100.,
                )
            }),
            SideGapThreeMethods => fixed_window(out, bars, 2, |x, p, b| {
                let gap = if b.white() {
                    p.bottom() > b.top()
                } else {
                    p.top() < b.bottom()
                };
                signal(
                    b.white() == p.white()
                        && x.white() != p.white()
                        && gap
                        && x.o > p.bottom()
                        && x.o < p.top()
                        && x.c > b.bottom()
                        && x.c < b.top(),
                    100. * b.sign(),
                )
            }),
        }
    }
}

fn signal(yes: bool, score: f64) -> f64 {
    if yes {
        score
    } else {
        0.
    }
}

#[derive(Clone, Copy, Default)]
struct Bar {
    o: f64,
    h: f64,
    l: f64,
    c: f64,
}
impl Bar {
    fn is_finite(self) -> bool {
        self.o.is_finite() & self.h.is_finite() & self.l.is_finite() & self.c.is_finite()
    }

    fn white(self) -> bool {
        self.c >= self.o
    }
    fn sign(self) -> f64 {
        if self.white() {
            1.
        } else {
            -1.
        }
    }
    fn body(self) -> f64 {
        (self.c - self.o).abs()
    }
    fn top(self) -> f64 {
        self.o.max(self.c)
    }
    fn bottom(self) -> f64 {
        self.o.min(self.c)
    }
    fn upper(self) -> f64 {
        self.h - self.top()
    }
    fn lower(self) -> f64 {
        self.bottom() - self.l
    }
    fn inside(self, outer: Self) -> bool {
        self.bottom() > outer.bottom() && self.top() < outer.top()
    }
}

#[derive(Clone, Copy)]
enum Measure {
    Body(usize),
    Range(usize),
    Recent(usize),
    Shadows,
}
impl Measure {
    fn lag(self) -> usize {
        match self {
            Self::Body(i) | Self::Range(i) | Self::Recent(i) => i,
            Self::Shadows => 0,
        }
    }
    fn period(self) -> usize {
        if matches!(self, Self::Recent(_)) {
            5
        } else {
            10
        }
    }
    fn value(self, b: Bar) -> f64 {
        match self {
            Self::Body(_) => b.body(),
            Self::Shadows => b.upper() + b.lower(),
            _ => b.h - b.l,
        }
    }
}

// Only patterns without rolling thresholds can restart at arbitrary chunk
// boundaries without changing floating-point comparisons.
fn fixed_window<O: From<f64> + Send>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar + Sync,
    lookback: usize,
    classify: impl Fn(Bar, Bar, Bar) -> f64 + Sync,
) -> Option<usize> {
    use rayon::prelude::*;
    if out.len() <= lookback {
        return Some(out.len());
    }
    let rows = &mut out[lookback..];
    let compute = |start: usize, chunk: &mut [O]| {
        let mut valid = 0;
        let mut complete = true;
        let (mut prev, mut older) = (Bar::default(), Bar::default());
        for i in 0..chunk.len() + lookback {
            let b = read(start + i);
            if b.is_finite() {
                if valid >= lookback {
                    chunk[i - lookback] = O::from(classify(b, prev, older));
                }
                valid += 1;
            } else {
                valid = 0;
                complete = false;
            }
            older = prev;
            prev = b;
        }
        complete
    };
    let complete = if let Some(size) = crate::utils::parallel_chunk_size(rows.len(), lookback) {
        rows.par_chunks_mut(size)
            .enumerate()
            .map(|(i, chunk)| compute(i * size, chunk))
            .reduce(|| true, |a, b| a & b)
    } else {
        compute(0, rows)
    };
    complete.then_some(lookback)
}

// Specialize the rolling periods and lags for each pattern.
#[inline(always)]
fn scan<const N: usize, O: From<f64>>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar,
    lookback: usize,
    measures: [Measure; N],
    classify: impl Fn(Bar, Bar, Bar, [f64; N]) -> f64,
) -> Option<usize> {
    if out.len() <= lookback {
        return Some(out.len());
    }
    let mut warmup = Some(lookback);
    // The longest measure reaches eleven bars back. A power of two keeps wrapping cheap.
    const SIZE: usize = 16;
    let mut bars = [Bar::default(); SIZE];
    let mut sums = [0.; N];
    let mut count = 0;
    for (i, row) in out.iter_mut().enumerate() {
        let b = read(i);
        if !b.is_finite() {
            warmup = None;
            count = 0;
            sums = [0.; N];
            continue;
        }
        bars[i % SIZE] = b;
        if count < lookback {
            for (m, sum) in measures.iter().zip(&mut sums) {
                let end = lookback - m.lag();
                if (end - m.period()..end).contains(&count) {
                    *sum += m.value(b);
                }
            }
            count += 1;
            continue;
        }
        let averages = std::array::from_fn(|j| sums[j] / measures[j].period() as f64);
        *row = O::from(classify(
            b,
            bars[(i - 1) % SIZE],
            bars[(i - 2) % SIZE],
            averages,
        ));
        for (m, sum) in measures.iter().zip(&mut sums) {
            let end = i - m.lag();
            *sum += m.value(bars[end % SIZE]) - m.value(bars[(end - m.period()) % SIZE]);
        }
    }
    warmup
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doji_uses_ten_previous_ranges_and_restarts_after_missing_bars() {
        let open = [Some(5.); 24];
        let mut high = [Some(10.); 24];
        let low = [Some(0.); 24];
        let mut close = open;
        close[10] = Some(6.);
        close[11] = Some(7.);
        high[12] = None;
        let scores = cdldoji(&open, &high, &low, &close);
        assert_eq!(&scores[..10], &[None; 10]);
        assert_eq!(&scores[10..12], &[Some(100.), Some(0.)]);
        assert_eq!(&scores[12..23], &[None; 11]);
        assert_eq!(scores[23], Some(100.));
    }

    #[test]
    fn engulfing_restarts_after_gaps_across_long_series() {
        let open = [Some(1.), Some(3.), Some(2.), Some(5.), None].repeat(8000);
        let close = [Some(1.), Some(2.), Some(4.), Some(1.), Some(1.)].repeat(8000);
        let high = vec![Some(5.); open.len()];
        let low = vec![Some(1.); open.len()];
        assert_eq!(
            cdlengulfing(&open, &high, &low, &close),
            [None, None, Some(80.), Some(-100.), None].repeat(8000)
        );
    }

    #[test]
    fn engulfing_distinguishes_shared_edges_from_strict_engulfment() {
        let open = [1., 3., 2., 5., 1.].map(Some);
        let close = [1., 2., 4., 1., 5.].map(Some);
        let high = [Some(5.); 5];
        let low = [Some(1.); 5];
        assert_eq!(
            cdlengulfing(&open, &high, &low, &close),
            [None, None, Some(80.), Some(-100.), Some(0.)]
        );
    }
}
