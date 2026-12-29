macro_rules! patterns {
    ($($(#[doc = $doc:literal])+ $name:ident => $variant:ident,)+) => {
        /// Candlestick patterns scored on aligned open, high, low and close columns.
        #[derive(Clone, Copy)]
        pub enum CandlePattern { $( $(#[doc = $doc])+ $variant,)+ }

        $(
        $(#[doc = $doc])+
        #[doc = "A nonmatch scores zero. Missing or non-finite bars restart warm-up, which yields `None`."]
        pub fn $name(open: &[Option<f64>], high: &[Option<f64>], low: &[Option<f64>], close: &[Option<f64>]) -> Vec<Option<i8>> {
            CandlePattern::$variant.evaluate([open, high, low, close])
        })+
    };
}

patterns! {
    /// Score a doji when the body is small relative to recent high-low ranges. A match scores +100.
    cdldoji => Doji,
    /// Score a dragonfly doji with a long lower shadow and very short upper shadow. A match scores
    /// +100.
    cdldragonflydoji => DragonflyDoji,
    /// Score a gravestone doji with a long upper shadow and very short lower shadow. A match scores
    /// +100.
    cdlgravestonedoji => GravestoneDoji,
    /// Score a long-legged doji when at least one shadow exceeds the doji's body. A match scores
    /// +100.
    cdllongleggeddoji => LongLeggedDoji,
    /// Score a rickshaw man when a doji lies near the middle of its range with two long shadows. A
    /// match scores +100.
    cdlrickshawman => RickshawMan,
    /// Score a takuri doji with a very short upper shadow and a lower shadow exceeding twice the
    /// body. A match scores +100.
    cdltakuri => Takuri,
    /// Score a spinning top when both shadows exceed the length of a short body. A match scores
    /// +100 for a bullish current candle and -100 for a bearish one.
    cdlspinningtop => SpinningTop,
    /// Score a high-wave candle with a small body and two very long shadows. A match scores +100
    /// for a bullish current candle and -100 for a bearish one.
    cdlhighwave => HighWave,
    /// Score a long-line candle with a long body and two short shadows. A match scores +100 for a
    /// bullish current candle and -100 for a bearish one.
    cdllongline => LongLine,
    /// Score a short-line candle with a small body and two short shadows. A match scores +100 for a
    /// bullish current candle and -100 for a bearish one.
    cdlshortline => ShortLine,
    /// Score a marubozu with a long body and very short shadows at both ends. A match scores +100
    /// for a bullish current candle and -100 for a bearish one.
    cdlmarubozu => Marubozu,
    /// Score a closing marubozu when a long body has a very short closing shadow. A match scores
    /// +100 for a bullish current candle and -100 for a bearish one.
    cdlclosingmarubozu => ClosingMarubozu,
    /// Score a belt hold when a long body has a very short opening shadow. A match scores +100 for
    /// a bullish current candle and -100 for a bearish one.
    cdlbelthold => BeltHold,
    /// Score a hammer with a small body near the prior low and a long lower shadow. A match scores
    /// +100.
    cdlhammer => Hammer,
    /// Score a hanging man with a small body near the prior high and a long lower shadow. A match
    /// scores -100.
    cdlhangingman => HangingMan,
    /// Score an inverted hammer with a long upper shadow after a downward body gap. A match scores
    /// +100.
    cdlinvertedhammer => InvertedHammer,
    /// Score a shooting star with a long upper shadow after an upward body gap. A match scores
    /// -100.
    cdlshootingstar => ShootingStar,
    /// Score a candle whose body engulfs the preceding opposite body. Strict containment scores
    /// ±100 and a shared boundary scores ±80. The sign follows the engulfing candle.
    cdlengulfing => Engulfing,
    /// Score a harami when a short body lies within the preceding long body. Strict containment
    /// scores ±100 and a shared boundary scores ±80. The sign opposes the preceding candle.
    cdlharami => Harami,
    /// Score a harami cross when a doji lies within the preceding long body. Strict containment
    /// scores ±100 and a shared boundary scores ±80. The sign opposes the preceding candle.
    cdlharamicross => HaramiCross,
    /// Score a doji star when a doji gaps away from a long body. A match scores +100 after a
    /// bearish candle and -100 after a bullish one.
    cdldojistar => DojiStar,
    /// Score a homing pigeon when a short bearish body lies inside a longer bearish body. A match
    /// scores +100.
    cdlhomingpigeon => HomingPigeon,
    /// Score matching lows when two bearish candles close at nearly the same price. A match scores
    /// +100.
    cdlmatchinglow => MatchingLow,
    /// Score a stick sandwich when a bullish candle separates two bearish candles with similar
    /// closes. A match scores +100.
    cdlsticksandwich => StickSandwich,
    /// Score a piercing pattern when a bullish candle opens below the prior low and closes above
    /// the prior body's midpoint. A match scores +100.
    cdlpiercing => Piercing,
    /// Score an on-neck pattern when a gap down recovers to near the prior bearish candle's low. A
    /// match scores -100.
    cdlonneck => OnNeck,
    /// Score an in-neck pattern when a gap down recovers to or just above the prior bearish close.
    /// A match scores -100.
    cdlinneck => InNeck,
    /// Score a thrusting pattern when a gap down recovers into the lower half of the preceding
    /// bearish body. A match scores -100.
    cdlthrusting => Thrusting,
    /// Score three outside up or down when a third close confirms the engulfing candle. A match
    /// scores +100 for a bullish second candle and -100 for a bearish one.
    cdl3outside => ThreeOutside,
    /// Score upside or downside gap three methods when the third candle bridges a gap between
    /// like-colored bodies. A match scores +100 for a bullish first candle and -100 for a bearish
    /// one.
    cdlxsidegap3methods => SideGapThreeMethods,
}

trait Score: From<i8> + Send {
    const DENSE: bool;
}
impl Score for i8 {
    const DENSE: bool = true;
}
impl Score for Option<i8> {
    const DENSE: bool = false;
}

impl CandlePattern {
    /// Evaluate contiguous OHLC columns. Missing or non-finite bars restart warm-up.
    pub fn evaluate_dense(self, columns: [&[f64]; 4]) -> Vec<Option<i8>> {
        self.evaluate(columns)
    }

    /// Write only valid scores into a caller-initialized buffer. Returns the
    /// warm-up length if all remaining rows are valid, or None for gaps
    /// or unequal lengths. Inputs wholly within warm-up return their length.
    /// Unavailable rows retain their initial values.
    pub fn write_dense(self, columns: [&[f64]; 4], out: &mut [i8]) -> Option<usize> {
        self.write(columns, out)
    }

    fn evaluate<T: Copy + Into<Option<f64>> + Sync>(self, columns: [&[T]; 4]) -> Vec<Option<i8>> {
        let mut out = vec![None; columns[0].len()];
        self.write(columns, &mut out);
        out
    }

    fn write<T: Copy + Into<Option<f64>> + Sync, O: Score>(
        self,
        columns: [&[T]; 4],
        out: &mut [O],
    ) -> Option<usize> {
        if columns.iter().any(|x| x.len() != out.len()) {
            return None;
        }
        let bars = |i: usize| match (
            columns[0][i].into(),
            columns[1][i].into(),
            columns[2][i].into(),
            columns[3][i].into(),
        ) {
            (Some(o), Some(h), Some(l), Some(c)) => Bar { o, h, l, c },
            _ => Bar {
                o: f64::NAN,
                ..Bar::default()
            },
        };
        use CandlePattern::*;
        use Measure::*;
        // Thresholds use only bars before the candle being classified.
        // Evaluate cheap independent comparisons together with & to avoid
        // unpredictable branches on irregular price series.
        match self {
            Doji => doji(out, bars, |_, _| true),
            DragonflyDoji => doji(out, bars, |x, limit| {
                (x.upper() < limit) & (x.lower() > limit)
            }),
            GravestoneDoji => doji(out, bars, |x, limit| {
                (x.lower() < limit) & (x.upper() > limit)
            }),
            LongLeggedDoji => doji(out, bars, |x, _| {
                (x.lower() > x.body()) | (x.upper() > x.body())
            }),
            Takuri => doji(out, bars, |x, limit| {
                (x.upper() < limit) & (x.lower() > 2. * x.body())
            }),
            RickshawMan => scan(
                out,
                bars,
                10,
                || [Range(0), Recent(0)],
                |x, _, _, [r, near]| {
                    let mid = x.l + (x.h - x.l) / 2.;
                    signal(
                        (x.body() <= 0.1 * r)
                            & (x.lower() > x.body())
                            & (x.upper() > x.body())
                            & (x.bottom() <= mid + 0.2 * near)
                            & (x.top() >= mid - 0.2 * near),
                        100,
                    )
                },
            ),
            HighWave => spinning_top::<true, _>(out, bars),
            SpinningTop => spinning_top::<false, _>(out, bars),
            LongLine => line::<true, _>(out, bars),
            ShortLine => line::<false, _>(out, bars),
            Marubozu => marubozu(out, bars, |x, limit| {
                (x.upper() < limit) & (x.lower() < limit)
            }),
            ClosingMarubozu => marubozu(out, bars, |x, limit| {
                if x.white() {
                    x.upper() < limit
                } else {
                    x.lower() < limit
                }
            }),
            BeltHold => marubozu(out, bars, |x, limit| {
                if x.white() {
                    x.lower() < limit
                } else {
                    x.upper() < limit
                }
            }),
            Hammer => hammer::<true, _>(out, bars),
            HangingMan => hammer::<false, _>(out, bars),
            ShootingStar => star::<true, _>(out, bars),
            InvertedHammer => star::<false, _>(out, bars),
            Engulfing => fixed_window(out, bars, 2, |x, p, _| {
                let up = !p.white() & (x.o <= p.c) & (x.c >= p.o);
                let down = p.white() & (x.o >= p.c) & (x.c <= p.o);
                let strict = (x.o != p.c) & (x.c != p.o);
                let distinct = (x.o != p.c) | (x.c != p.o);
                let score = if strict { 100 } else { 80 };
                signal(
                    (up | down) & distinct,
                    if p.white() { -score } else { score },
                )
            }),
            Harami => scan(
                out,
                bars,
                11,
                || [Body(1), Body(0)],
                |x, p, _, [long, short]| harami(x, p, long, short),
            ),
            HaramiCross => scan(
                out,
                bars,
                11,
                || [Body(1), Range(0)],
                |x, p, _, [long, range]| harami(x, p, long, 0.1 * range),
            ),
            HomingPigeon => scan(
                out,
                bars,
                11,
                || [Body(1), Body(0)],
                |x, p, _, [long, short]| {
                    let valid = (p.body() > long) & (x.body() <= short);
                    signal(valid & (p.c < x.c) & (x.c < x.o) & (x.o < p.o), 100)
                },
            ),
            DojiStar => scan(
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
            ),
            MatchingLow => scan(
                out,
                bars,
                6,
                || [Recent(1)],
                |x, p, _, [r]| {
                    signal(
                        !x.white() & !p.white() & (x.c >= p.c - 0.05 * r) & (x.c <= p.c + 0.05 * r),
                        100,
                    )
                },
            ),
            StickSandwich => scan(
                out,
                bars,
                7,
                || [Recent(2)],
                |x, p, b, [r]| {
                    signal(
                        !b.white()
                            & p.white()
                            & !x.white()
                            & (p.l > b.c)
                            & (x.c >= b.c - 0.05 * r)
                            & (x.c <= b.c + 0.05 * r),
                        100,
                    )
                },
            ),
            Piercing => scan(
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
            ),
            OnNeck => neck(out, bars, |x, p, e| (x.c >= p.l - e) & (x.c <= p.l + e)),
            InNeck => neck(out, bars, |x, p, e| (x.c >= p.c) & (x.c <= p.c + e)),
            Thrusting => neck(out, bars, |x, p, e| {
                (x.c > p.c + e) & (x.c <= p.c + p.body() / 2.)
            }),
            ThreeOutside => fixed_window(out, bars, 3, |x, p, b| {
                let up = !b.white() & (p.o < b.c) & (p.c > b.o) & (x.c > p.c);
                let down = b.white() & (p.o > b.c) & (p.c < b.o) & (x.c < p.c);
                signal(up | down, if up { 100 } else { -100 })
            }),
            SideGapThreeMethods => fixed_window(out, bars, 2, |x, p, b| {
                // An open inside the second body and a close inside the first
                // imply the candle colors once the gap direction is fixed.
                let up = (b.o < x.c) & (x.c < b.c) & (b.c < p.o) & (p.o < x.o) & (x.o < p.c);
                let down = (b.o > x.c) & (x.c > b.c) & (b.c > p.o) & (p.o > x.o) & (x.o > p.c);
                signal(up | down, if up { 100 } else { -100 })
            }),
        }
    }
}

fn signal(yes: bool, score: i8) -> i8 {
    if yes {
        score
    } else {
        0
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
        // A finite sum guarantees four finite inputs. Check each price on overflow.
        if ((self.o + self.h) + (self.l + self.c)).is_finite() {
            return true;
        }
        (self.o.abs() <= f64::MAX)
            & (self.h.abs() <= f64::MAX)
            & (self.l.abs() <= f64::MAX)
            & (self.c.abs() <= f64::MAX)
    }

    fn white(self) -> bool {
        self.c >= self.o
    }
    fn sign(self) -> i8 {
        if self.white() {
            1
        } else {
            -1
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

#[inline(always)]
fn spinning_top<const HIGH_WAVE: bool, O: Score>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar + Sync,
) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        read,
        10,
        || [Body(0)],
        |x, _, _, [body]| {
            let limit = if HIGH_WAVE { 2. * x.body() } else { x.body() };
            signal(
                (x.body() < body) & (x.upper() > limit) & (x.lower() > limit),
                x.sign() * 100,
            )
        },
    )
}

fn line<const LONG: bool, O: Score>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar + Sync,
) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        read,
        10,
        || [Body(0), Shadows],
        |x, _, _, [body, shadows]| {
            let size = if LONG {
                x.body() > body
            } else {
                x.body() < body
            };
            signal(
                size & (x.upper() < shadows / 2.) & (x.lower() < shadows / 2.),
                x.sign() * 100,
            )
        },
    )
}

fn hammer<const HAMMER: bool, O: Score>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar + Sync,
) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        read,
        11,
        || [Body(0), Range(0), Recent(1)],
        |x, p, _, [body, r, near]| {
            let position = if HAMMER {
                x.bottom() <= p.l + 0.2 * near
            } else {
                x.bottom() >= p.h - 0.2 * near
            };
            signal(
                (x.body() < body) & (x.lower() > x.body()) & (x.upper() < 0.1 * r) & position,
                if HAMMER { 100 } else { -100 },
            )
        },
    )
}

fn star<const STAR: bool, O: Score>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar + Sync,
) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        read,
        11,
        || [Body(0), Range(0)],
        |x, p, _, [body, r]| {
            let gap = if STAR {
                x.bottom() > p.top()
            } else {
                x.top() < p.bottom()
            };
            signal(
                (x.body() < body) & (x.upper() > x.body()) & (x.lower() < 0.1 * r) & gap,
                if STAR { -100 } else { 100 },
            )
        },
    )
}

fn neck<O: Score>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar + Sync,
    close: impl Fn(Bar, Bar, f64) -> bool + Sync,
) -> Option<usize> {
    scan(
        out,
        read,
        11,
        || [Measure::Body(1), Measure::Recent(1)],
        |x, p, _, [long, r]| {
            signal(
                !p.white() & (p.body() > long) & x.white() & (x.o < p.l) & close(x, p, 0.05 * r),
                -100,
            )
        },
    )
}

#[inline(always)]
fn marubozu<O: Score>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar + Sync,
    shadows: impl Fn(Bar, f64) -> bool + Sync,
) -> Option<usize> {
    scan(
        out,
        read,
        10,
        || [Measure::Body(0), Measure::Range(0)],
        |x, _, _, [body, r]| signal((x.body() > body) & shadows(x, 0.1 * r), x.sign() * 100),
    )
}

#[inline]
fn harami(x: Bar, p: Bar, long: f64, limit: f64) -> i8 {
    let valid = (p.body() > long) & (x.body() <= limit);
    let score = if x.inside(p) { -100 } else { -80 };
    signal(
        valid & (x.bottom() >= p.bottom()) & (x.top() <= p.top()),
        score * p.sign(),
    )
}

// Choose the shadow test once per scan so each bar only evaluates its own pattern.
#[inline(always)]
fn doji<O: Score>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar + Sync,
    shadows: impl Fn(Bar, f64) -> bool + Sync,
) -> Option<usize> {
    scan(
        out,
        read,
        10,
        || [Measure::Range(0)],
        |x, _, _, [r]| {
            let limit = 0.1 * r;
            signal((x.body() <= limit) & shadows(x, limit), 100)
        },
    )
}

// Let the calling thread score the first chunk while Rayon handles the rest.
// Keep each boundary check separate so a failed check always forces a replay.
#[cfg(feature = "parallel")]
fn parallel_chunks<O: Send>(
    rows: &mut [O],
    size: usize,
    compute: impl Fn(usize, &mut [O]) -> Option<bool> + Sync,
) -> Option<bool> {
    // Small candle windows make finer-grained work sharing inexpensive.
    let size = size.div_ceil(2);
    let mut results = vec![None; rows.len().div_ceil(size)];
    rayon::in_place_scope(|scope| {
        let mut chunks = rows.chunks_mut(size).zip(&mut results);
        let (first, result) = chunks.next().unwrap();
        let compute = &compute;
        for (i, (chunk, slot)) in chunks.enumerate() {
            scope.spawn(move |_| *slot = compute((i + 1) * size, chunk));
        }
        *result = compute(0, first);
    });
    results
        .into_iter()
        .try_fold(true, |all, valid| Some(all & valid?))
}

fn fixed_window<O: Score>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar + Sync,
    lookback: usize,
    classify: impl Fn(Bar, Bar, Bar) -> i8 + Sync,
) -> Option<usize> {
    if out.len() <= lookback {
        return Some(out.len());
    }
    let rows = &mut out[lookback..];
    let compute = |start: usize, chunk: &mut [O]| {
        let mut ready_at = lookback;
        let (mut prev, mut older) = (Bar::default(), Bar::default());
        for i in 0..chunk.len() + lookback {
            let b = read(start + i);
            if !b.is_finite() {
                ready_at = i + lookback + 1;
            }
            if i >= ready_at {
                chunk[i - lookback] = O::from(classify(b, prev, older));
            }
            older = prev;
            prev = b;
        }
        ready_at == lookback
    };
    #[cfg(feature = "parallel")]
    if let Some(size) = crate::utils::parallel_chunk_size(rows.len(), lookback) {
        return parallel_chunks(rows, size, |start, chunk| Some(compute(start, chunk)))?
            .then_some(lookback);
    }
    compute(0, rows).then_some(lookback)
}

#[inline(always)]
fn scan<const N: usize, O: Score>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar + Sync,
    lookback: usize,
    measures: impl Fn() -> [Measure; N] + Sync,
    classify: impl Fn(Bar, Bar, Bar, [f64; N]) -> i8 + Sync,
) -> Option<usize> {
    debug_assert!(
        measures().iter().all(|m| lookback >= m.period() + m.lag()),
        "candle warm-up must cover each rolling window and its lag"
    );
    if out.len() <= lookback {
        return Some(out.len());
    }
    let rows = &mut out[lookback..];
    // Sample beyond the prefix so a flat start cannot hide later rounding drift.
    // Every parallel boundary is still verified before accepting its scores.
    #[cfg(feature = "parallel")]
    let parallel = crate::utils::parallel_chunk_size(rows.len(), lookback).filter(|_| {
        let probe = rows.len().min(24);
        let last = rows.len() - probe;
        [0, last / 2, last].into_iter().all(|start| {
            scan_chunk(
                &mut rows[start..start + probe],
                |j| read(start + j),
                lookback,
                measures(),
                &classify,
                true,
            )
            .is_some()
        })
    });
    #[cfg(feature = "parallel")]
    if let Some(size) = parallel {
        let len = rows.len();
        let status = parallel_chunks(rows, size, |start, chunk| {
            let last = start + chunk.len() == len;
            scan_chunk(
                chunk,
                |j| read(start + j),
                lookback,
                measures(),
                &classify,
                !last,
            )
        });
        if let Some(complete) = status {
            return complete.then_some(lookback);
        }
    }
    // A different sum at a chunk boundary can flip a strict comparison.
    // Recompute in original order if any boundary could not be verified.
    scan_chunk(rows, read, lookback, measures(), classify, false)?.then_some(lookback)
}

// Some reports whether every score was written. None requests a serial replay.
#[inline(always)]
fn scan_chunk<const N: usize, O: Score>(
    rows: &mut [O],
    read: impl Fn(usize) -> Bar,
    lookback: usize,
    measures: [Measure; N],
    classify: impl Fn(Bar, Bar, Bar, [f64; N]) -> i8,
    verify: bool,
) -> Option<bool> {
    let mut ready_at = lookback;
    const SIZE: usize = 16;
    let mut values = [[0.; N]; SIZE];
    let mut sums = [0.; N];

    let (mut prev, mut older) = (Bar::default(), Bar::default());
    let len = rows.len() + lookback;
    for i in 0..len {
        let b = read(i);
        if !b.is_finite() {
            ready_at = i + lookback + 1;
            sums = [0.; N];
            continue;
        }
        // Apply the lag once, so every rolling window ends at the same index.
        let current = std::array::from_fn(|j| {
            let m = measures[j];
            m.value(match m.lag() {
                0 => b,
                1 => prev,
                2 => older,
                _ => unreachable!("candle measures use at most two prior bars"),
            })
        });
        values[i % SIZE] = current;
        let (previous, second) = (prev, older);
        (prev, older) = (b, prev);
        if i < ready_at {
            for (j, (m, sum)) in measures.iter().zip(&mut sums).enumerate() {
                if i >= ready_at - m.period() {
                    *sum += current[j];
                }
            }
            continue;
        }
        let averages = std::array::from_fn(|j| sums[j] / measures[j].period() as f64);
        for (j, (m, sum)) in measures.iter().zip(&mut sums).enumerate() {
            // Re-reading one dense range or body avoids carrying a ring buffer.
            // Nullable inputs would need to check all four columns a second time.
            let expired = if N == 1 && m.lag() == 0 && O::DENSE {
                m.value(read(i - m.period()))
            } else {
                values[(i - m.period()) % SIZE][j]
            };
            *sum += current[j] - expired;
        }
        rows[i - lookback] = O::from(classify(b, previous, second, averages));
    }
    // Rebuild the next chunk's seed using its exact warm-up order. A gap in
    // the overlap resets both scans at the same bar, so no sum carries over.
    if verify && len >= ready_at {
        for (j, (m, sum)) in measures.iter().zip(sums).enumerate() {
            let seed = (len - m.period()..len).fold(0., |s, i| s + values[i % SIZE][j]);
            if seed.to_bits() != sum.to_bits() {
                return None;
            }
        }
    }
    Some(ready_at == lookback)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doji_accepts_finite_prices_even_when_their_sum_overflows() {
        let prices = [Some(f64::MAX); 11];
        let scores = cdldoji(&prices, &prices, &prices, &prices);
        assert_eq!(scores[10], Some(100));
    }

    #[test]
    fn harami_cross_rejects_an_undefined_doji_threshold() {
        let mut open = [Some(10.); 13];
        let mut close = [Some(11.); 13];
        let mut high = [Some(21.); 13];
        let mut low = [Some(9.); 13];
        high[1] = Some(1e308);
        low[1] = Some(-1e308);
        close[11] = Some(20.);
        open[12] = Some(15.);
        close[12] = Some(16.);
        assert_eq!(cdlharamicross(&open, &high, &low, &close)[12], Some(0));
    }

    #[test]
    fn harami_and_homing_pigeon_reject_undefined_body_thresholds() {
        let mut open = [Some(10.); 14];
        let mut close = [Some(11.); 14];
        let mut high = [Some(21.); 14];
        let mut low = [Some(9.); 14];
        high[1] = Some(1e308);
        low[1] = Some(-1e308);
        open[1] = high[1];
        close[1] = low[1];
        open[12] = Some(20.);
        close[12] = Some(10.);
        open[13] = Some(16.);
        close[13] = Some(15.);
        assert_eq!(cdlharami(&open, &high, &low, &close)[13], Some(0));
        assert_eq!(cdlhomingpigeon(&open, &high, &low, &close)[13], Some(0));
    }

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
        assert_eq!(&scores[10..12], &[Some(100), Some(0)]);
        assert_eq!(&scores[12..23], &[None; 11]);
        assert_eq!(scores[23], Some(100));
    }

    #[test]
    fn doji_keeps_the_serial_threshold_after_a_large_range_expires() {
        let open = vec![Some(0.0); 40_000];
        let mut high = vec![Some(10.0); open.len()];
        let close = vec![Some(1.0); open.len()];
        // A huge range absorbs the other nine terms. Re-seeding later would
        // incorrectly restore the threshold to 1 before the next gap.
        high[150] = Some(1e20);
        high[30_000] = None;
        let scores = cdldoji(&open, &high, &open, &close);
        assert_eq!(scores[149], Some(100));
        assert_eq!(scores[29_999], Some(0));
        assert_eq!(&scores[30_000..30_011], &[None; 11]);
        assert_eq!(scores[30_011], Some(100));
    }

    #[test]
    fn stick_sandwich_uses_only_the_five_ranges_before_the_pattern_after_a_gap() {
        let open = [5., 5., 5., 5., 5., 5., 5., 5., 4., 5.].map(Some);
        let close = [5., 5., 5., 5., 5., 5., 5., 3., 6., 3.1].map(Some);
        let low = [4., 4., 4., 4., 4., 4., 4., 3., 4., 3.].map(Some);
        let mut high = [100., 5., 5., 5., 5., 5., 5., 100., 6., 5.].map(Some);
        high[1] = None;
        let scores = cdlsticksandwich(&open, &high, &low, &close);
        assert_eq!(scores[..9], [None; 9]);
        assert_eq!(scores[9], Some(0));

        high[2] = Some(15.);
        assert_eq!(cdlsticksandwich(&open, &high, &low, &close)[9], Some(100));
    }

    #[test]
    fn engulfing_restarts_after_gaps_across_long_series() {
        let open = [Some(1.), Some(3.), Some(2.), Some(5.), None].repeat(8000);
        let close = [Some(1.), Some(2.), Some(4.), Some(1.), Some(1.)].repeat(8000);
        let high = vec![Some(5.); open.len()];
        let low = vec![Some(1.); open.len()];
        assert_eq!(
            cdlengulfing(&open, &high, &low, &close),
            [None, None, Some(80), Some(-100), None].repeat(8000)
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
            [None, None, Some(80), Some(-100), Some(0)]
        );
    }
}

#[cfg(test)]
mod first_signal_after_gap {
    macro_rules! pattern {
        ($name:ident, $lookback:literal, $score:expr, $($bar:expr),+) => {
            #[test]
            fn $name() {
                // A neutral window, one missing close, then the shortest window that can signal.
                const WINDOW: usize = $lookback + 1;
                let mut bars = [[8, 15, 5, 12]; 2 * WINDOW + 1];
                let ending = [$($bar),+];
                let start = bars.len() - ending.len();
                bars[start..].copy_from_slice(&ending);
                let [open, high, low, mut close] = [0, 1, 2, 3].map(|i| {
                    bars.map(|bar| Some(f64::from(bar[i])))
                });
                close[WINDOW] = None;

                let scores = super::$name(&open, &high, &low, &close);

                let mut expected = [None; 2 * WINDOW + 1];
                expected[$lookback] = Some(0);
                expected[2 * WINDOW] = Some($score);
                assert_eq!(scores, expected);
            }
        };
    }

    // Pattern, lookback, expected score, final OHLC bars in chronological order.
    pattern!(cdldoji, 10, 100, [9, 12, 8, 10]);
    pattern!(cdldragonflydoji, 10, 100, [9, 10, 7, 10]);
    pattern!(cdlgravestonedoji, 10, 100, [9, 12, 9, 10]);
    pattern!(cdllongleggeddoji, 10, 100, [9, 12, 9, 10]);
    pattern!(cdltakuri, 10, 100, [9, 10, 6, 10]);
    pattern!(cdlrickshawman, 10, 100, [9, 12, 7, 10]);
    pattern!(cdlhighwave, 10, -100, [10, 13, 6, 9]);
    pattern!(cdlspinningtop, 10, 100, [9, 12, 7, 10]);
    pattern!(cdllongline, 10, -100, [13, 15, 6, 8]);
    pattern!(cdlshortline, 10, 100, [9, 14, 7, 12]);
    pattern!(cdlmarubozu, 10, -100, [13, 13, 8, 8]);
    pattern!(cdlclosingmarubozu, 10, 100, [8, 13, 6, 13]);
    pattern!(cdlbelthold, 10, -100, [13, 13, 6, 8]);
    pattern!(cdlhammer, 11, 100, [7, 8, 5, 8]);
    pattern!(cdlhangingman, 11, -100, [14, 14, 11, 13]);
    pattern!(cdlshootingstar, 11, -100, [14, 16, 13, 13]);
    pattern!(cdlinvertedhammer, 11, 100, [6, 9, 6, 7]);
    pattern!(cdlengulfing, 2, -80, [8, 15, 5, 12], [12, 13, 6, 7]);
    pattern!(cdlharami, 11, -80, [6, 15, 5, 14], [9, 10, 6, 6]);
    pattern!(cdlharamicross, 11, 100, [14, 15, 5, 6], [9, 11, 8, 10]);
    pattern!(cdlhomingpigeon, 11, 100, [14, 15, 5, 6], [12, 13, 7, 8]);
    pattern!(cdldojistar, 11, -100, [6, 15, 5, 14], [15, 17, 14, 16]);
    pattern!(cdlmatchinglow, 6, 100, [14, 15, 5, 6], [12, 13, 5, 6]);
    pattern!(
        cdlsticksandwich,
        7,
        100,
        [14, 15, 5, 6],
        [7, 12, 7, 11],
        [12, 13, 5, 6]
    );
    pattern!(cdlpiercing, 11, 100, [14, 15, 5, 6], [4, 12, 3, 11]);
    pattern!(cdlonneck, 11, -100, [14, 15, 5, 6], [4, 6, 3, 5]);
    pattern!(cdlinneck, 11, -100, [14, 15, 5, 6], [4, 7, 3, 6]);
    pattern!(cdlthrusting, 11, -100, [14, 15, 5, 6], [4, 11, 3, 10]);
    pattern!(
        cdl3outside,
        3,
        100,
        [12, 13, 7, 8],
        [7, 14, 6, 13],
        [13, 15, 12, 14]
    );
    pattern!(
        cdlxsidegap3methods,
        2,
        -100,
        [15, 16, 10, 11],
        [10, 11, 5, 6],
        [8, 14, 7, 13]
    );
}
