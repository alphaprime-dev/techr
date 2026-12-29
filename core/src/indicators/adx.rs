pub fn adx(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    dmi_period: usize,
    adx_period: usize,
) -> Vec<Option<f64>> {
    stream::Adx::new(dmi_period, adx_period).initialize(highs, lows, closes)
}

pub mod stream {
    use super::super::dmi::stream::Dmi;

    #[derive(Clone)]
    pub struct Adx {
        dmi_period: usize,
        adx_period: usize,
        dmi: Dmi,
        count: usize,
        sum: f64,
        average: Option<f64>,
    }

    impl Default for Adx {
        fn default() -> Self {
            Self::new(Self::DEFAULT_DMI_PERIOD, Self::DEFAULT_ADX_PERIOD)
        }
    }

    impl Adx {
        pub const DEFAULT_DMI_PERIOD: usize = 14;
        pub const DEFAULT_ADX_PERIOD: usize = 14;

        pub fn new(dmi_period: usize, adx_period: usize) -> Self {
            Self {
                dmi_period,
                adx_period,
                dmi: Dmi::new(dmi_period),
                count: 0,
                sum: 0.,
                average: None,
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

            if self.adx_period == 0 || self.dmi_period <= 1 {
                return None;
            }
            let (plus, minus) = self.dmi.commit(high, low, close);
            let Some((p, m)) = plus.zip(minus).filter(|(p, m)| p + m != 0.) else {
                if self.average.is_none() && (high.is_none() || low.is_none() || close.is_none()) {
                    self.count = 0;
                    self.sum = 0.;
                }
                return None;
            };
            let dx = (p - m).abs() / (p + m) * 100.;
            if let Some(avg) = self.average {
                self.average =
                    Some((avg * (self.adx_period - 1) as f64 + dx) / self.adx_period as f64);
            } else {
                self.sum += dx;
                self.count += 1;
                if self.count == self.adx_period {
                    self.average = Some(self.sum / self.adx_period as f64);
                }
            }
            self.average
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.dmi_period, self.adx_period);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_adx() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let highs = testutils::load_data(&format!("../data/{}.json", symbol), "h");
            let lows = testutils::load_data(&format!("../data/{}.json", symbol), "l");
            let closes = testutils::load_data(&format!("../data/{}.json", symbol), "c");

            let highs = highs.into_iter().map(Some).collect::<Vec<_>>();
            let lows = lows.into_iter().map(Some).collect::<Vec<_>>();
            let closes = closes.into_iter().map(Some).collect::<Vec<_>>();

            let result = adx(&highs, &lows, &closes, 14, 14);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/adx_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "ADX test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_adx_requires_contiguous_seed_window_and_resumes_after_gap() {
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

        let result = adx(&highs, &lows, &closes, 2, 2);

        assert_eq!(
            result,
            vec![
                None,
                None,
                None,
                None,
                None,
                None,
                Some(100.0),
                None,
                None,
                Some(100.0)
            ]
        );
    }

    #[test]
    fn test_adx_length_mismatch_fails_closed() {
        let highs = vec![Some(10.0), Some(12.0), Some(14.0)];
        let lows = vec![Some(8.0), Some(9.0)];
        let closes = vec![Some(9.0), Some(11.0), Some(13.0)];

        let result = adx(&highs, &lows, &closes, 2, 2);

        assert_eq!(result, vec![None, None, None]);
    }
}
