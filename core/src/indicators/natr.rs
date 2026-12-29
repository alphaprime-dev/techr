/// ATR as a percentage of close, using Techr's ATR warm-up and gap rules.
/// A zero close produces zero.
pub fn natr(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    stream::Natr::new(period).initialize(high, low, close)
}

pub mod stream {
    use super::super::atr::stream::Atr;

    #[derive(Clone)]
    pub struct Natr {
        atr: Atr,
    }

    impl Default for Natr {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Natr {
        pub const DEFAULT_PERIOD: usize = 14;

        pub fn new(period: usize) -> Self {
            Self {
                atr: Atr::new(period),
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

            let a = self
                .atr
                .commit(high, low, close)
                .filter(|x| x.is_finite())?;
            let c = close.filter(|x| x.is_finite())?;
            Some(if c == 0. { 0. } else { 100. * a / c })
        }

        pub fn reset(&mut self) {
            self.atr.reset();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_natr() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let high = load_data_nullable(&path, "h");
            let low = load_data_nullable(&path, "l");
            let close = load_data_nullable(&path, "c");
            assert_indicator("natr", symbol, &natr(&high, &low, &close, 20));
        }
    }

    #[test]
    fn test_natr_uses_techr_atr_seed_and_normalizes_period_one() {
        let high = [2., 5., 3.].map(Some);
        let low = [0., 3., 1.].map(Some);
        let close = [1., 4., 2.].map(Some);
        assert_eq!(
            natr(&high, &low, &close, 2),
            vec![None, Some(100.), Some(175.)]
        );
        assert_eq!(
            natr(&high, &low, &close, 1),
            vec![None, Some(100.), Some(150.)]
        );
        assert_eq!(
            natr(&high, &low, &[Some(0.); 3], 2),
            vec![None, Some(0.), Some(0.)]
        );
        assert_eq!(natr(&high, &[], &close, 2), vec![None; 3]);
    }
}
