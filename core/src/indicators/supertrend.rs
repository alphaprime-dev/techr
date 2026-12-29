/// Supertrend seeded bullish at the first available Techr ATR.
/// Switches only when close strictly crosses the current final band;
/// equality keeps the trend. Gaps preserve bands and the last valid close.
pub fn supertrend(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
    multiplier: f64,
) -> Vec<Option<f64>> {
    stream::Supertrend::new(period, multiplier).initialize(high, low, close)
}

pub mod stream {
    use super::super::atr::stream::Atr;

    #[derive(Clone)]
    pub struct Supertrend {
        atr: Atr,
        multiplier: f64,
        state: Option<(f64, f64, f64, bool)>,
    }

    impl Default for Supertrend {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD, Self::DEFAULT_MULTIPLIER)
        }
    }

    impl Supertrend {
        pub const DEFAULT_PERIOD: usize = 10;
        pub const DEFAULT_MULTIPLIER: f64 = 3.0;

        pub fn new(period: usize, multiplier: f64) -> Self {
            Self {
                atr: Atr::new(period),
                multiplier,
                state: None,
            }
        }

        pub fn initialize(
            &mut self,
            highs: &[Option<f64>],
            lows: &[Option<f64>],
            closes: &[Option<f64>],
        ) -> Vec<Option<f64>> {
            self.reset();
            if highs.len() != lows.len() || highs.len() != closes.len() {
                return vec![None; highs.len()];
            }
            (0..highs.len())
                .map(|i| self.commit(highs[i], lows[i], closes[i]))
                .collect()
        }

        pub fn preview(
            &self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
        ) -> Option<f64> {
            self.clone().commit(high, low, close)
        }

        pub fn commit(
            &mut self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
        ) -> Option<f64> {
            let high = high.into();
            let low = low.into();
            let close = close.into();

            if !self.multiplier.is_finite() || self.multiplier < 0. {
                return None;
            }
            let a = self
                .atr
                .commit(high, low, close)
                .filter(|x| x.is_finite())?;
            let h = high.filter(|x| x.is_finite())?;
            let l = low.filter(|x| x.is_finite())?;
            let c = close.filter(|x| x.is_finite())?;
            let mut upper = h / 2.0 + l / 2.0 + self.multiplier * a;
            let mut lower = h / 2.0 + l / 2.0 - self.multiplier * a;
            let bullish = if let Some((u, l, p, bullish)) = self.state {
                if upper >= u && p <= u {
                    upper = u;
                }
                if lower <= l && p >= l {
                    lower = l;
                }
                if bullish {
                    c >= lower
                } else {
                    c > upper
                }
            } else {
                true
            };
            self.state = Some((upper, lower, c, bullish));

            Some(if bullish { lower } else { upper })
        }

        pub fn reset(&mut self) {
            self.atr.reset();
            self.state = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_supertrend() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let high = load_data_nullable(&path, "h");
            let low = load_data_nullable(&path, "l");
            let close = load_data_nullable(&path, "c");
            assert_indicator(
                "supertrend",
                symbol,
                &supertrend(&high, &low, &close, 20, 3.0),
            );
        }
    }

    #[test]
    fn test_supertrend_preserves_state_across_gaps() {
        let close = [
            Some(10.),
            Some(10.),
            Some(8.),
            Some(7.),
            None,
            Some(7.),
            Some(7.),
        ];
        let high = close.map(|c| c.map(|v| v + 1.));
        let low = close.map(|c| c.map(|v| v - 1.));
        assert_eq!(
            supertrend(&high, &low, &close, 1, 1.),
            vec![None, Some(8.), Some(8.), Some(9.), None, None, Some(9.)]
        );
        assert_eq!(supertrend(&high, &low, &close, 0, 2.), vec![None; 7]);
    }

    #[test]
    fn test_supertrend_distinguishes_bands_and_preserves_trend_at_equality() {
        let high = [11., 11., 9., 8., 10., 11.].map(Some);
        let low = [9., 9., 7., 6., 8., 9.].map(Some);
        let close = [10., 10., 8., 7., 9., 10.].map(Some);
        assert_eq!(
            supertrend(&high, &low, &close, 1, 1.),
            vec![None, Some(8.), Some(8.), Some(9.), Some(9.), Some(8.)]
        );
    }

    #[test]
    fn test_supertrend_starts_bullish_at_techr_atr_seed() {
        let high = [2., 5., 3.].map(Some);
        let low = [0., 3., 1.].map(Some);
        let close = [1., 4., 2.].map(Some);
        assert_eq!(
            supertrend(&high, &low, &close, 2, 1.),
            vec![None, Some(0.), Some(0.)]
        );
        assert_eq!(supertrend(&high, &low, &close, 2, -1.), vec![None; 3]);
    }
}
