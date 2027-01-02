pub fn adxr(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    dmi_period: usize,
    adx_period: usize,
    adxr_period: usize,
) -> Vec<Option<f64>> {
    stream::Adxr::new(dmi_period, adx_period, adxr_period).initialize(highs, lows, closes)
}

pub mod stream {
    use super::super::adx::stream::Adx;
    use crate::indicators::history::History;

    #[derive(Clone)]
    pub struct Adxr {
        adx: Adx,
        adxr_period: usize,
        history: History<Option<f64>>,
    }

    impl Default for Adxr {
        fn default() -> Self {
            Self::new(
                Self::DEFAULT_DMI_PERIOD,
                Self::DEFAULT_ADX_PERIOD,
                Self::DEFAULT_ADXR_PERIOD,
            )
        }
    }

    impl Adxr {
        pub const DEFAULT_DMI_PERIOD: usize = 14;
        pub const DEFAULT_ADX_PERIOD: usize = 14;
        pub const DEFAULT_ADXR_PERIOD: usize = 14;

        pub fn new(dmi_period: usize, adx_period: usize, adxr_period: usize) -> Self {
            Self {
                adx: Adx::new(dmi_period, adx_period),
                adxr_period,
                history: History::new(),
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
            self.rating(self.adx.preview(high, low, close))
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

            let current = self.adx.commit(high, low, close);
            let value = self.rating(current);
            if self.adxr_period > 1 {
                self.history.push_back(current);
                if self.history.len() == self.adxr_period {
                    self.history.pop_front();
                }
            }
            value
        }

        pub fn reset(&mut self) {
            self.adx.reset();
            self.history.clear();
        }

        fn rating(&self, current: Option<f64>) -> Option<f64> {
            match self.adxr_period {
                1 => current,
                n if n == self.history.len() + 1 => {
                    Some((current? + self.history.front().copied().flatten()?) / 2.)
                }
                _ => None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_adxr() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let highs = testutils::load_data(&format!("../data/{}.json", symbol), "h")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let lows = testutils::load_data(&format!("../data/{}.json", symbol), "l")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let closes = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();

            let result = adxr(&highs, &lows, &closes, 14, 14, 14);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/adxr_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "ADXR test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_adxr_requires_current_and_lagged_adx_after_gaps() {
        let highs = vec![
            Some(10.0),
            Some(12.0),
            Some(14.0),
            None,
            Some(15.0),
            Some(16.0),
            Some(18.0),
            None,
            Some(19.0),
            Some(20.0),
        ];
        let lows = vec![
            Some(8.0),
            Some(9.0),
            Some(11.0),
            None,
            Some(13.0),
            Some(14.0),
            Some(15.0),
            None,
            Some(17.0),
            Some(18.0),
        ];
        let closes = vec![
            Some(9.0),
            Some(11.0),
            Some(13.0),
            None,
            Some(14.0),
            Some(15.0),
            Some(17.0),
            None,
            Some(18.0),
            Some(19.0),
        ];

        let result = adxr(&highs, &lows, &closes, 2, 2, 4);

        assert_eq!(
            result,
            vec![
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                Some(100.0)
            ]
        );
    }

    #[test]
    fn previews_preserve_the_lagged_adx_across_gaps() {
        let prices = [1., 2., 3., 4., 5.].map(Some);
        let mut state = stream::Adxr::new(2, 2, 3);
        assert_eq!(state.initialize(&prices, &prices, &prices), vec![None; 5]);
        assert_eq!(state.preview(6., 6., 6.), Some(100.));
        assert_eq!(state.commit(None, None, None), None);
        assert_eq!(state.commit(7., 7., 7.), None);
        assert_eq!(state.preview(8., 8., 8.), None);
        assert_eq!(state.commit(8., 8., 8.), None);
        assert_eq!(state.commit(9., 9., 9.), None);
        assert_eq!(state.commit(10., 10., 10.), Some(100.));
        state.reset();
        assert_eq!(state.commit(11., 11., 11.), None);
    }

    #[test]
    fn test_adxr_length_mismatch_fails_closed() {
        let highs = vec![Some(10.0), Some(12.0), Some(14.0)];
        let lows = vec![Some(8.0), Some(9.0)];
        let closes = vec![Some(9.0), Some(11.0), Some(13.0)];

        let result = adxr(&highs, &lows, &closes, 2, 2, 2);

        assert_eq!(result, vec![None, None, None]);
    }
}
