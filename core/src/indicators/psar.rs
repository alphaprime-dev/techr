pub fn psar(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    increment: f64,
    initial_acceleration_factor: f64,
    max_acceleration_factor: f64,
) -> Vec<Option<f64>> {
    stream::Psar::new(
        increment,
        initial_acceleration_factor,
        max_acceleration_factor,
    )
    .initialize(highs, lows, closes)
}

pub mod stream {
    #[derive(Clone)]
    struct Trend {
        long: bool,
        extreme: f64,
        sar: f64,
        acceleration: f64,
        previous: (f64, f64),
        older: Option<(f64, f64)>,
    }

    #[derive(Clone)]
    pub struct Psar {
        increment: f64,
        initial_acceleration_factor: f64,
        max_acceleration_factor: f64,
        seed: Option<(f64, f64)>,
        trend: Option<Trend>,
    }

    impl Default for Psar {
        fn default() -> Self {
            Self::new(
                Self::DEFAULT_INCREMENT,
                Self::DEFAULT_INITIAL_ACCELERATION_FACTOR,
                Self::DEFAULT_MAX_ACCELERATION_FACTOR,
            )
        }
    }

    impl Psar {
        pub const DEFAULT_INCREMENT: f64 = 0.02;
        pub const DEFAULT_INITIAL_ACCELERATION_FACTOR: f64 = 0.02;
        pub const DEFAULT_MAX_ACCELERATION_FACTOR: f64 = 0.2;

        pub fn new(
            increment: f64,
            initial_acceleration_factor: f64,
            max_acceleration_factor: f64,
        ) -> Self {
            Self {
                increment,
                initial_acceleration_factor,
                max_acceleration_factor,
                seed: None,
                trend: None,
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

            let Some(t) = &mut self.trend else {
                // Close presence gates only the first two consecutive bars.
                let first = self.seed;
                self.seed = high.zip(low).filter(|_| close.is_some());
                let (first_high, first_low) = first?;
                let (h, l) = self.seed?;
                let long = (h - first_high).max(0.) >= (first_low - l).max(0.);
                self.trend = Some(Trend {
                    long,
                    extreme: if long { h } else { l },
                    sar: if long { first_low } else { first_high },
                    acceleration: self.initial_acceleration_factor,
                    previous: (h, l),
                    older: None,
                });
                return None;
            };
            let (h, l) = (high?, low?);
            t.sar += t.acceleration * (t.extreme - t.sar);
            if let Some((older_high, older_low)) = t.older {
                t.sar = if t.long {
                    t.sar.min(older_low.min(t.previous.1))
                } else {
                    t.sar.max(older_high.max(t.previous.0))
                };
            }
            let reverses = if t.long { l < t.sar } else { h > t.sar };
            if reverses {
                t.long = !t.long;
                t.sar = t.extreme;
                t.extreme = if t.long { h } else { l };
                t.acceleration = self.initial_acceleration_factor;
            } else if (t.long && h > t.extreme) || (!t.long && l < t.extreme) {
                t.extreme = if t.long { h } else { l };
                t.acceleration =
                    (t.acceleration + self.increment).min(self.max_acceleration_factor);
            }
            t.older = Some(t.previous);
            t.previous = (h, l);
            Some(t.sar)
        }

        pub fn reset(&mut self) {
            *self = Self::new(
                self.increment,
                self.initial_acceleration_factor,
                self.max_acceleration_factor,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_psar() {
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
            let result = psar(&high, &low, &close, 0.02, 0.02, 0.2);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/psar_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "PSAR test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_psar_starts_at_the_third_bar_and_reverses_on_strict_crosses() {
        let highs = [11.0, 12.0, 13.0, 14.0, 15.0].map(Some);
        let lows = [Some(9.0); 5];
        let closes = [Some(10.0); 5];

        let result = psar(&highs, &lows, &closes, 0.02, 0.02, 0.2);

        assert_eq!(result, [None, None, Some(12.0), Some(9.0), Some(9.0)]);
    }

    #[test]
    fn test_psar_seeds_from_directional_movement() {
        let closes = [Some(10.0); 3];
        for (highs, lows, expected) in [
            ([11.0, 12.0, 11.0], [9.0, 7.0, 6.0], 7.0),
            ([11.0, 12.0, 13.0], [9.0, 8.0, 10.0], 9.06),
        ] {
            let result = psar(&highs.map(Some), &lows.map(Some), &closes, 0.02, 0.02, 0.2);
            assert_eq!(round_vec(result, 8), [None, None, Some(expected)]);
        }
    }

    #[test]
    fn test_psar_caps_and_resets_acceleration_on_reversal() {
        let highs = [
            11.0, 12.0, 20.0, 17.0, 16.0, 13.0, 14.0, 12.0, 11.0, 18.0, 19.0, 20.0,
        ]
        .map(Some);
        let lows = [
            9.0, 10.0, 12.0, 13.0, 12.0, 8.0, 7.0, 6.0, 5.0, 10.0, 11.0, 12.0,
        ]
        .map(Some);
        let closes = [Some(11.0); 12];

        let result = psar(&highs, &lows, &closes, 0.07, 0.03, 0.1);

        let expected = [None, None]
            .into_iter()
            .chain(
                [
                    9.09, 10.0, 11.0, 20.0, 19.64, 18.376, 17.1384, 5.0, 5.0, 6.4,
                ]
                .map(Some),
            )
            .collect::<Vec<_>>();
        assert_eq!(round_vec(result, 8), expected);
    }

    #[test]
    fn test_psar_gap_preserves_state_and_resumes_without_reseed() {
        let highs = [
            Some(20.0),
            Some(21.0),
            Some(10.0),
            Some(11.0),
            Some(12.0),
            None,
            Some(13.0),
            Some(14.0),
        ];
        let lows = highs.map(|high| high.map(|price| price - 2.0));
        let closes = [
            Some(19.0),
            None,
            Some(9.0),
            Some(10.0),
            None,
            None,
            Some(12.0),
            Some(13.0),
        ];

        let result = psar(&highs, &lows, &closes, 0.02, 0.02, 0.2);

        assert_eq!(
            result,
            vec![
                None,
                None,
                None,
                None,
                Some(8.06),
                None,
                Some(8.217600000000001),
                Some(8.504544000000001),
            ]
        );
    }
}
