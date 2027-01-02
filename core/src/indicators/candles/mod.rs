macro_rules! patterns {
    ($($(#[doc = $doc:literal])+ $name:ident => $variant:ident $(($arg:ident: $ty:ty = $default:literal))?,)+) => {
        /// Candlestick patterns scored on aligned open, high, low and close columns.
        #[derive(Clone, Copy)]
        pub enum CandlePattern { $( $(#[doc = $doc])+ $variant $(($ty))?,)+ }

        impl CandlePattern {
            #[inline(always)]
            fn dispatch<O: Score>(self, out: &mut [O], bars: impl Fn(usize) -> Bar + Sync) -> Option<usize> {
                match self {
                    $(Self::$variant$(($arg))? => {
                        $(if !(0.0..=3e37).contains(&$arg) { return None; })?
                        $name::write(out, bars $(, $arg)?)
                    },)+
                }
            }
        }

        #[test]
        fn streaming_preserves_each_candle_score_across_gaps() {
            for symbol in ["005930", "TSLA"] {
                let [open, high, low, mut close] = ["o", "h", "l", "c"].map(|field| {
                    crate::testutils::load_data_nullable(&format!("../data/{symbol}.json"), field)
                });
                close[30] = None;
                $(
                    assert_eq!(
                        stream::$variant::default().initialize(&open, &high, &low, &close),
                        $name(&open, &high, &low, &close $(, $default)?),
                        "{} on {symbol}", stringify!($name),
                    );
                )+
            }
        }

        pub mod stream {
            use super::{CandlePattern, CandleState};

            pub type Hikkake = super::hikkake::HikkakeState<false>;
            pub type HikkakeMod = super::hikkake::HikkakeState<true>;

            $(
                $(#[doc = $doc])+
                #[derive(Clone)]
                pub struct $variant {
                    state: CandleState,
                    $($arg: $ty,)?
                }

                impl Default for $variant {
                    fn default() -> Self { Self::new($($default)?) }
                }

                impl $variant {
                    $(pub const DEFAULT_PENETRATION: $ty = $default;)?

                    pub fn new($($arg: $ty)?) -> Self {
                        Self { state: CandleState::default(), $($arg,)? }
                    }

                    pub fn initialize(&mut self, open: &[Option<f64>], high: &[Option<f64>], low: &[Option<f64>], close: &[Option<f64>]) -> Vec<Option<i16>> {
                        self.reset();
                        if [high, low, close].iter().any(|s| s.len() != open.len()) {
                            return vec![None; open.len()];
                        }
                        (0..open.len()).map(|i| self.commit(open[i], high[i], low[i], close[i])).collect()
                    }

                    pub fn preview(&self, open: impl Into<Option<f64>>, high: impl Into<Option<f64>>, low: impl Into<Option<f64>>, close: impl Into<Option<f64>>) -> Option<i16> {
                        self.clone().commit(open, high, low, close)
                    }

                    pub fn commit(&mut self, open: impl Into<Option<f64>>, high: impl Into<Option<f64>>, low: impl Into<Option<f64>>, close: impl Into<Option<f64>>) -> Option<i16> {
                        self.state.commit(CandlePattern::$variant$((self.$arg))?, [open.into(),high.into(),low.into(),close.into()])
                    }

                    pub fn reset(&mut self) { self.state = CandleState::default(); }
                }
            )+
        }

        $(
        mod $name;
        $(#[doc = $doc])+
        #[doc = "A nonmatch scores zero. Missing or non-finite bars restart warm-up, which yields `None`."]
        pub fn $name(open: &[Option<f64>], high: &[Option<f64>], low: &[Option<f64>], close: &[Option<f64>] $(, $arg: $ty)?) -> Vec<Option<i16>> {
            CandlePattern::$variant $(($arg))?.evaluate([open, high, low, close])
        })+
    };
}

#[cfg(test)]
macro_rules! first_signal_after_gap {
    ($name:ident $(($penetration:literal))?, $lookback:literal, $score:expr, $($bar:expr),+) => {
        #[test]
        fn first_signal_after_gap() {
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

            let scores = super::$name(&open, &high, &low, &close $(, $penetration)?);

            let mut expected = [None; 2 * WINDOW + 1];
            expected[$lookback] = Some(0);
            expected[2 * WINDOW] = Some($score);
            assert_eq!(scores, expected);
        }
    };
}

mod cdlhikkake;
mod cdlhikkakemod;
mod hikkake;
pub use cdlhikkake::cdlhikkake;
pub use cdlhikkakemod::cdlhikkakemod;
use hikkake::hikkake;
pub use hikkake::{hikkake_scores_dense, write_hikkake_dense};

patterns! {
    /// Score two bearish crows closing back into a long bullish body (−100).
    cdl2crows => TwoCrows,
    /// Score three declining bearish candles with short lower shadows (−100).
    cdl3blackcrows => ThreeBlackCrows,
    /// Score a harami confirmed beyond the first open (±100).
    cdl3inside => ThreeInside,
    /// Score a reversal candle engulfing three like-colored candles in the original direction (±100).
    cdl3linestrike => ThreeLineStrike,
    /// Score three shrinking bearish candles with a final inside marubozu (+100).
    cdl3starsinsouth => ThreeStarsInSouth,
    /// Score three advancing bullish candles with short upper shadows (+100).
    cdl3whitesoldiers => ThreeWhiteSoldiers,
    /// Score an isolated doji between opposing candles using the required body penetration (±100).
    cdlabandonedbaby => AbandonedBaby(penetration: f64 = 0.3),
    /// Score a weakening three-candle advance (−100).
    cdladvanceblock => AdvanceBlock,
    /// Score a five-bar reversal closing inside the initial gap (±100).
    cdlbreakaway => Breakaway,
    /// Score four bearish candles ending in a concealed swallow (+100).
    cdlconcealbabyswall => ConcealBabySwallow,
    /// Score two long opposing bodies closing at nearly the same price (±100).
    cdlcounterattack => Counterattack,
    /// Score a bearish gap reversal penetrating a long bullish body (−100).
    cdldarkcloudcover => DarkCloudCover(penetration: f64 = 0.5),
    /// Score a gapped doji followed by a bearish reversal (−100).
    cdleveningdojistar => EveningDojiStar(penetration: f64 = 0.3),
    /// Score a gapped short body followed by a bearish reversal (−100).
    cdleveningstar => EveningStar(penetration: f64 = 0.3),
    /// Score two similar bullish candles after a gap in the gap direction (±100).
    cdlgapsidesidewhite => GapSideSideWhite,
    /// Score three declining bearish bodies opening near preceding closes (−100).
    cdlidentical3crows => IdenticalThreeCrows,
    /// Score opposing marubozu separated by a gap in the second candle's direction (±100).
    cdlkicking => Kicking,
    /// Score opposing gapped marubozu in the longer candle's direction (±100).
    cdlkickingbylength => KickingByLength,
    /// Score a bullish breakout after four bearish candles (+100).
    cdlladderbottom => LadderBottom,
    /// Score a bullish continuation after a three-candle pullback (+100).
    cdlmathold => MatHold(penetration: f64 = 0.5),
    /// Score a gapped doji followed by a bullish reversal (+100).
    cdlmorningdojistar => MorningDojiStar(penetration: f64 = 0.3),
    /// Score a gapped short body followed by a bullish reversal (+100).
    cdlmorningstar => MorningStar(penetration: f64 = 0.3),
    /// Score a long candle resuming the first candle's trend after three short bodies (±100).
    cdlrisefall3methods => RiseFallThreeMethods,
    /// Score opposite-colored candles with nearly equal opens in the second candle's direction (±100).
    cdlseparatinglines => SeparatingLines,
    /// Score a short bullish body stalling a two-candle advance (−100).
    cdlstalledpattern => StalledPattern,
    /// Score a partial gap fill in the direction of the preceding candle (±100).
    cdltasukigap => TasukiGap,
    /// Score three doji with a gapped middle body in the reversal direction (±100).
    cdltristar => Tristar,
    /// Score a bullish close after a bearish candle makes a lower low and higher close (+100).
    cdlunique3river => UniqueThreeRiver,
    /// Score two bearish crows remaining above the preceding bullish body (−100).
    cdlupsidegap2crows => UpsideGapTwoCrows,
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

const MISSING: i16 = i16::MIN;

/// Decode a score from a dense output buffer, including gaps and warm-up rows.
pub fn candle_score(value: i16) -> Option<i16> {
    (value != MISSING).then_some(value)
}

/// Contiguous scores for columnar consumers, with a fast path for gapless input.
pub struct CandleScores {
    values: Vec<i16>,
    warmup: Option<usize>,
}

impl CandleScores {
    fn new(len: usize, write: impl FnOnce(&mut [i16]) -> Option<usize>) -> Self {
        let mut values = vec![MISSING; len];
        let warmup = write(&mut values);
        Self { values, warmup }
    }

    /// A known prefix of unavailable rows followed only by valid scores.
    pub fn warmup(&self) -> Option<usize> {
        self.warmup
    }

    /// Validity per row, including gaps and the following warm-up.
    pub fn validity(&self) -> impl ExactSizeIterator<Item = bool> + '_ {
        self.values.iter().map(|&v| candle_score(v).is_some())
    }

    /// Consume the scores without copying. Apply the validity mask to these values.
    pub fn into_values(self) -> Vec<i16> {
        self.values
    }
}

trait Score: From<i16> + Send {
    const DENSE: bool;
    fn stream(&mut self) -> Option<&mut CandleState> {
        None
    }
}
impl Score for i16 {
    const DENSE: bool = true;
}
impl Score for Option<i16> {
    const DENSE: bool = false;
}

// Reuse each pattern's classifier while retaining rolling sums in serial order.
// Re-seeding from a trailing window would change strict threshold comparisons.
#[derive(Clone, Default)]
struct CandleState {
    bars: [Bar; 14], // ten-bar measure with up to four bars of lag
    sums: [f64; 6],
    count: usize,
    score: Option<i16>,
}

impl Score for CandleState {
    const DENSE: bool = false;
    fn stream(&mut self) -> Option<&mut CandleState> {
        Some(self)
    }
}

impl From<i16> for CandleState {
    fn from(score: i16) -> Self {
        Self {
            score: Some(score),
            ..Self::default()
        }
    }
}

impl CandleState {
    fn commit(&mut self, pattern: CandlePattern, values: [Option<f64>; 4]) -> Option<i16> {
        let [o, h, l, c] = values.map(|v| v.unwrap_or(f64::NAN));
        let bar = Bar { o, h, l, c };
        if !bar.is_finite() {
            *self = Self::default();
            return None;
        }
        pattern.dispatch(std::slice::from_mut(self), |_| bar);
        self.score
    }

    fn advance<const N: usize>(
        &mut self,
        bar: Bar,
        lookback: usize,
        measures: [Measure; N],
        classify: impl Fn([Bar; 5], [f64; N]) -> i16,
    ) {
        let size = self.bars.len();
        let prior = |lag: usize| self.bars[(self.count % size + size - lag) % size];
        if self.count >= lookback {
            let averages = std::array::from_fn(|i| self.sums[i] / measures[i].period() as f64);
            self.score = Some(classify(
                [bar, prior(1), prior(2), prior(3), prior(4)],
                averages,
            ));
        }
        for (i, m) in measures.into_iter().enumerate() {
            let value = |lag| m.value(if lag == 0 { bar } else { prior(lag) });
            let current = value(m.lag());
            if self.count >= lookback {
                let expired = value(m.period() + m.lag());
                let sum = &mut self.sums[i];
                *sum += current - expired;
                if crate::utils::needs_rebuild(*sum, expired) {
                    let fresh = (0..m.period()).rev().map(|k| value(k + m.lag())).sum();
                    *sum = recover_threshold(*sum, fresh);
                }
            } else if self.count >= lookback - m.period() {
                self.sums[i] += current;
            }
        }
        self.bars[self.count % size] = bar;
        self.count += 1;
    }
}

impl CandlePattern {
    /// Evaluate contiguous OHLC columns. Missing or non-finite bars restart warm-up.
    pub fn evaluate_dense(self, columns: [&[f64]; 4]) -> Vec<Option<i16>> {
        self.evaluate(columns)
    }

    /// Return scores and validity for a columnar output.
    pub fn scores_dense(self, columns: [&[f64]; 4]) -> CandleScores {
        CandleScores::new(columns[0].len(), |out| self.write(columns, out))
    }

    /// Replace every score in a reusable buffer. Returns the
    /// warm-up length if all remaining rows are valid, or None for gaps
    /// or unequal lengths or invalid penetration. Inputs wholly within warm-up return their length.
    /// Use [`candle_score`] to distinguish unavailable rows from valid zeros.
    pub fn write_dense(self, columns: [&[f64]; 4], out: &mut [i16]) -> Option<usize> {
        out.fill(MISSING);
        self.write(columns, out)
    }

    fn evaluate<T: Copy + Into<Option<f64>> + Sync>(self, columns: [&[T]; 4]) -> Vec<Option<i16>> {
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
        // Thresholds use only bars before the candle being classified.
        // Evaluate cheap independent comparisons together with & to avoid
        // unpredictable branches on irregular price series.
        // An open inside the second body and a close inside the first
        // imply the candle colors once the gap direction is fixed.
        self.dispatch(out, bars)
    }
}

fn signal(yes: bool, score: i16) -> i16 {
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
        (self.o.abs() <= f64::MAX)
            & (self.h.abs() <= f64::MAX)
            & (self.l.abs() <= f64::MAX)
            & (self.c.abs() <= f64::MAX)
    }

    fn white(self) -> bool {
        self.c >= self.o
    }
    fn sign(self) -> i16 {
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
    Shadows(usize),
}
impl Measure {
    fn lag(self) -> usize {
        match self {
            Self::Body(i) | Self::Range(i) | Self::Recent(i) => i,
            Self::Shadows(i) => i,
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
            Self::Shadows(_) => b.upper() + b.lower(),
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
        || [Body(0), Shadows(0)],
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
fn harami(x: Bar, p: Bar, long: f64, limit: f64) -> i16 {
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
    classify: impl Fn(Bar, Bar, Bar) -> i16 + Sync,
) -> Option<usize> {
    if let Some(state) = out.first_mut().and_then(Score::stream) {
        state.advance(read(0), lookback, [], |[b, p, q, _, _], _| {
            classify(b, p, q)
        });
        return None;
    }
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

fn advancing(x: Bar, p: Bar, a: Bar, r: f64, s: f64) -> bool {
    a.white() & p.white() & x.white()
        && x.c > p.c
        && p.c > a.c
        && p.o > a.o
        && p.o <= a.c + 0.2 * r
        && x.o > p.o
        && x.o <= p.c + 0.2 * s
}

fn near(value: f64, target: f64, margin: f64) -> bool {
    value >= target - margin && value <= target + margin
}

fn reversal_star<const MORNING: bool, const DOJI: bool, O: Score>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar + Sync,
    pen: f64,
) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        read,
        12,
        || [Body(2), if DOJI { Range(1) } else { Body(1) }, Body(0)],
        |x, p, a, [long, r, short]| {
            let limit = if DOJI { 0.1 * r } else { r };
            signal(
                (a.white() != MORNING) & (x.white() == MORNING)
                    && a.body() > long
                    && p.body() <= limit
                    && x.body() > short
                    && if MORNING {
                        p.top() < a.bottom() && x.c > a.body().mul_add(pen, a.c)
                    } else {
                        p.bottom() > a.top() && x.c < a.c - a.body() * pen
                    },
                100 * x.sign(),
            )
        },
    )
}

#[inline(always)]
fn scan<const N: usize, O: Score>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar + Sync,
    lookback: usize,
    measures: impl Fn() -> [Measure; N] + Sync,
    classify: impl Fn(Bar, Bar, Bar, [f64; N]) -> i16 + Sync,
) -> Option<usize> {
    scan_five(out, read, lookback, measures, |[x, p, a, _, _], avg| {
        classify(x, p, a, avg)
    })
}

#[inline(always)]
fn scan_five<const N: usize, O: Score>(
    out: &mut [O],
    read: impl Fn(usize) -> Bar + Sync,
    lookback: usize,
    measures: impl Fn() -> [Measure; N] + Sync,
    classify: impl Fn([Bar; 5], [f64; N]) -> i16 + Sync,
) -> Option<usize> {
    debug_assert!(
        measures().iter().all(|m| lookback >= m.period() + m.lag()),
        "candle warm-up must cover each rolling window and its lag"
    );
    if let Some(state) = out.first_mut().and_then(Score::stream) {
        state.advance(read(0), lookback, measures(), classify);
        return None;
    }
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

#[cold]
fn rebuild_measure<const N: usize, const SIZE: usize>(
    values: &[[f64; N]; SIZE],
    j: usize,
    end: usize,
    period: usize,
    sum: f64,
) -> f64 {
    let fresh = (end + 1 - period..=end).map(|k| values[k % SIZE][j]).sum();
    recover_threshold(sum, fresh)
}

// A few ulps of drift can decide strict candle comparisons. Keep the
// serial order for close ties, but replace a materially damaged sum.
fn recover_threshold(sum: f64, fresh: f64) -> f64 {
    if (sum - fresh).abs() <= fresh.abs() * 1e-12 {
        sum
    } else {
        fresh
    }
}

// Some reports whether every score was written. None requests a serial replay.
#[inline(always)]
fn scan_chunk<const N: usize, O: Score>(
    rows: &mut [O],
    read: impl Fn(usize) -> Bar,
    lookback: usize,
    measures: [Measure; N],
    classify: impl Fn([Bar; 5], [f64; N]) -> i16,
    verify: bool,
) -> Option<bool> {
    let mut ready_at = lookback;
    const SIZE: usize = 16;
    let mut values = [[0.; N]; SIZE];
    let mut sums = [0.; N];

    let mut history = [Bar::default(); 4];
    let len = rows.len() + lookback;
    for i in 0..len {
        let b = read(i);
        if !b.is_finite() {
            ready_at = i + lookback + 1;
            sums = [0.; N];
            continue;
        }
        // Apply the lag once, so every rolling window ends at the same index.
        let [prev, older, third, fourth] = history;
        let bars = [b, prev, older, third, fourth];
        let current = std::array::from_fn(|j| measures[j].value(bars[measures[j].lag()]));
        values[i % SIZE] = current;
        history = [b, prev, older, third];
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
            if crate::utils::needs_rebuild(*sum, expired) {
                *sum = rebuild_measure(&values, j, i, m.period(), *sum);
            }
        }
        rows[i - lookback] = O::from(classify(bars, averages));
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

#[inline(always)]
fn kicking<const BY_LENGTH: bool, O: Score>(
    out: &mut [O],
    bars: impl Fn(usize) -> Bar + Sync,
) -> Option<usize> {
    use Measure::*;
    scan(
        out,
        bars,
        11,
        || [Body(1), Range(1), Body(0), Range(0)],
        |x, p, _, [u, r, v, s]| {
            let gap = if x.white() { x.l > p.h } else { x.h < p.l };
            if !gap || x.white() == p.white() {
                return 0;
            }
            let direction = if BY_LENGTH && p.body() >= x.body() {
                p.sign()
            } else {
                x.sign()
            };
            signal(
                p.body() > u
                    && p.upper() < 0.1 * r
                    && p.lower() < 0.1 * r
                    && x.body() > v
                    && x.upper() < 0.1 * s
                    && x.lower() < 0.1 * s,
                100 * direction,
            )
        },
    )
}

#[test]
fn streaming_preserves_serial_doji_thresholds_until_a_gap() {
    let open = [Some(0.); 64];
    let mut high = [Some(10.); 64];
    high[14] = Some(1e20);
    high[40] = None;
    let close = [Some(1.); 64];
    let mut state = stream::Doji::new();
    let scores = cdldoji(&open, &high, &open, &close);
    assert_eq!(state.initialize(&open, &high, &open, &close), scores);
    state.reset();
    for i in 0..64 {
        state.preview(None, None, None, None);
        assert_eq!(
            state.preview(open[i], high[i], open[i], close[i]),
            scores[i]
        );
        assert_eq!(state.commit(open[i], high[i], open[i], close[i]), scores[i]);
    }
}
