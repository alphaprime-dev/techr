pub fn atr(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    stream::Atr::new(period).initialize(highs, lows, closes)
}

pub mod stream {

    use crate::indicators::trange::stream::Trange;
    #[derive(Clone)]
    pub struct Atr {
        period: usize,
        range: Trange,
        count: usize,
        sum: f64,
        average: Option<f64>,
    }

    impl Default for Atr {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Atr {
        pub const DEFAULT_PERIOD: usize = 14;
        pub fn new(period: usize) -> Self {
            Self {
                period,
                range: Trange::new(),
                count: 0,
                sum: 0.,
                average: None,
            }
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.period);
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
            let range = self
                .range
                .commit(high, low, close)
                .filter(|v| v.is_finite());
            match self.period {
                0 => return None,
                1 => return range,
                _ => {}
            }
            let Some(value) = range else {
                if self.average.is_none() {
                    self.sum = 0.;
                    self.count = 0;
                }
                return None;
            };
            if let Some(avg) = self.average {
                self.average = Some((avg * (self.period - 1) as f64 + value) / self.period as f64);
            } else {
                self.sum += value;
                self.count += 1;
                if self.count == self.period - 1 {
                    self.average = Some(self.sum / self.count as f64);
                }
            }
            self.average
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn preview_preserves_previous_close_and_recovers_after_gaps() {
        let high = [
            Some(4.),
            Some(9.),
            None,
            Some(4.),
            Some(0.),
            Some(4.),
            Some(1.),
            Some(10.),
        ];
        let low = [
            Some(2.),
            Some(8.),
            Some(2.),
            Some(2.),
            Some(0.),
            None,
            Some(0.),
            Some(8.),
        ];
        let close = [3., 8.5, 3., 2.5, 0., 3., 0.5, 9.].map(Some);
        let mut state = super::stream::Atr::new(2);
        let expected = super::atr(&high, &low, &close, 2);
        for i in 0..high.len() {
            state.preview(100., 0., 22.);
            assert_eq!(state.preview(high[i], low[i], close[i]), expected[i]);
            assert_eq!(state.commit(high[i], low[i], close[i]), expected[i]);
        }
        assert_eq!(state.initialize(&high, &low, &close), expected);
    }

    #[test]
    fn test_atr_skips_non_finite_ranges_and_resumes_smoothing() {
        let high = [11., 11., f64::INFINITY, 11., 11., 13.].map(Some);
        let low = [9., 9., 9., f64::NAN, 9., 9.].map(Some);
        let close = [10., 10., 10., f64::NEG_INFINITY, 10., 10.].map(Some);
        assert_eq!(
            atr(&high, &low, &close, 2),
            vec![None, Some(2.), None, None, None, Some(3.)]
        );
        assert_eq!(
            atr(&high, &low, &close, 1),
            vec![None, Some(2.), None, None, None, Some(4.)]
        );
    }

    #[test]
    fn test_atr() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let high = testutils::load_data(&format!("../data/{}.json", symbol), "h")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let low = testutils::load_data(&format!("../data/{}.json", symbol), "l")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let close = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let result = atr(&high, &low, &close, 20);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/atr_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 6),
                round_vec(expected, 6),
                "ATR test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_atr_with_gap_resumes_from_prior_state() {
        let highs = vec![
            Some(10.0),
            Some(12.0),
            Some(13.0),
            None,
            Some(15.0),
            Some(16.0),
        ];
        let lows = vec![
            Some(8.0),
            Some(10.0),
            Some(11.0),
            None,
            Some(13.0),
            Some(14.0),
        ];
        let closes = vec![
            Some(9.0),
            Some(11.0),
            Some(12.0),
            None,
            Some(14.0),
            Some(15.0),
        ];

        let result = atr(&highs, &lows, &closes, 3);

        assert_eq!(
            result,
            vec![None, None, Some(2.5), None, None, Some(2.3333333333333335)]
        );
    }

    #[test]
    fn test_atr_requires_contiguous_seed_window() {
        let highs = vec![
            Some(10.0),
            Some(12.0),
            None,
            Some(14.0),
            Some(15.0),
            Some(16.0),
        ];
        let lows = vec![
            Some(8.0),
            Some(10.0),
            None,
            Some(12.0),
            Some(13.0),
            Some(14.0),
        ];
        let closes = vec![
            Some(9.0),
            Some(11.0),
            None,
            Some(13.0),
            Some(14.0),
            Some(15.0),
        ];

        let result = atr(&highs, &lows, &closes, 3);

        assert_eq!(result, vec![None, None, None, None, None, Some(2.0)]);
    }
}
