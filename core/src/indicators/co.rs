use crate::utils::calc_clv;

pub fn co(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    volumes: &[Option<f64>],
    period_short: usize,
    period_long: usize,
) -> Vec<Option<f64>> {
    stream::Co::new(period_short, period_long).initialize(highs, lows, closes, volumes)
}

pub mod stream {
    #[derive(Clone)]
    pub struct Co {
        period_short: usize,
        period_long: usize,
        ad: f64,
        short: Option<f64>,
        long: Option<f64>,
        count: usize,
    }

    impl Default for Co {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD_SHORT, Self::DEFAULT_PERIOD_LONG)
        }
    }

    impl Co {
        pub const DEFAULT_PERIOD_SHORT: usize = 3;
        pub const DEFAULT_PERIOD_LONG: usize = 10;

        pub fn new(period_short: usize, period_long: usize) -> Self {
            Self {
                period_short,
                period_long,
                ad: 0.,
                short: None,
                long: None,
                count: 0,
            }
        }

        pub fn initialize(
            &mut self,
            high: &[Option<f64>],
            low: &[Option<f64>],
            close: &[Option<f64>],
            volume: &[Option<f64>],
        ) -> Vec<Option<f64>> {
            self.reset();
            if low.len() != high.len() || close.len() != high.len() || volume.len() != high.len() {
                return vec![None; high.len()];
            }

            (0..high.len())
                .map(|i| self.commit(high[i], low[i], close[i], volume[i]))
                .collect()
        }

        pub fn preview(
            &self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
            volume: impl Into<Option<f64>>,
        ) -> Option<f64> {
            self.clone().commit(high, low, close, volume)
        }

        pub fn commit(
            &mut self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
            volume: impl Into<Option<f64>>,
        ) -> Option<f64> {
            let high = high.into();
            let low = low.into();
            let close = close.into();
            let volume = volume.into();
            if self.period_short == 0 || self.period_long == 0 {
                return None;
            }
            if self.period_short == self.period_long {
                self.count += 1;
                return (self.count >= self.period_long.max(2)
                    && high? != low?
                    && close.is_some()
                    && volume.is_some())
                .then_some(0.);
            }
            let (Some(high), Some(low), Some(close), Some(volume)) = (high, low, close, volume)
            else {
                if self.count < self.period_long {
                    self.count = 0;
                    self.short = None;
                    self.long = None;
                }
                return None;
            };
            self.count += 1;
            if high == low {
                return None;
            }
            self.ad += super::calc_clv(high, low, close) * volume;
            let smooth = |previous: Option<f64>, period: usize| {
                let alpha = 2. / (period as f64 + 1.);
                if period == 1 {
                    self.ad
                } else {
                    previous.map_or(self.ad, |prev| self.ad * alpha + prev * (1. - alpha))
                }
            };
            let short = smooth(self.short, self.period_short);
            let long = smooth(self.long, self.period_long);
            self.short = Some(short);
            self.long = Some(long);
            (self.count >= self.period_long).then_some(short - long)
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.period_short, self.period_long);
        }
    }
}

#[cfg(test)]
mod stream_tests {
    #[test]
    fn preview_and_commit_match_history_across_gaps() {
        let mut values = [2., 4., 3., 0., 2., 3., 2., 4., 5., 3., 6., 4., 5., 7.].map(Some);
        values[4] = None;
        let low = values.map(|x| x.map(|v| v * 0.5));
        let volume = values.map(|x| x.map(|v| v * 100.));
        let expected = super::co(&values, &low, &values, &volume, 2, 3);
        let mut state = super::stream::Co::new(2, 3);
        assert_eq!(state.initialize(&values, &low, &values, &volume), expected);
        state.reset();
        for i in 0..values.len() {
            let expected = super::co(
                &values[..=i],
                &low[..=i],
                &values[..=i],
                &volume[..=i],
                2,
                3,
            );
            let point = expected[i];
            assert_eq!(
                state.preview(values[i], low[i], values[i], volume[i]),
                point
            );
            assert_eq!(state.commit(values[i], low[i], values[i], volume[i]), point);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_co() {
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
            let volumes = testutils::load_data(&format!("../data/{}.json", symbol), "v")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();

            let co_result = co(&highs, &lows, &closes, &volumes, 3, 10);

            let expected_co = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/co_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(co_result, 4),
                round_vec(expected_co, 4),
                "CO test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_co_requires_contiguous_seed_window_and_resumes_after_gap() {
        let highs = vec![
            Some(10.0),
            Some(12.0),
            None,
            Some(14.0),
            Some(16.0),
            Some(18.0),
            None,
            Some(20.0),
        ];
        let lows = vec![
            Some(8.0),
            Some(10.0),
            None,
            Some(12.0),
            Some(14.0),
            Some(16.0),
            None,
            Some(18.0),
        ];
        let closes = vec![
            Some(9.0),
            Some(11.0),
            None,
            Some(13.0),
            Some(15.0),
            Some(17.0),
            None,
            Some(19.0),
        ];
        let volumes = vec![
            Some(100.0),
            Some(100.0),
            None,
            Some(100.0),
            Some(100.0),
            Some(100.0),
            None,
            Some(100.0),
        ];

        let result = co(&highs, &lows, &closes, &volumes, 2, 3);

        assert_eq!(
            result,
            vec![None, None, None, None, None, Some(0.0), None, Some(0.0)]
        );
    }

    #[test]
    fn test_co_equal_periods_return_zero_on_valid_ad_rows() {
        let highs = vec![Some(10.0), Some(12.0), None, Some(14.0), Some(16.0)];
        let lows = vec![Some(8.0), Some(10.0), None, Some(12.0), Some(14.0)];
        let closes = vec![Some(9.0), Some(11.0), None, Some(13.0), Some(15.0)];
        let volumes = vec![Some(100.0), Some(100.0), None, Some(100.0), Some(100.0)];

        let result = co(&highs, &lows, &closes, &volumes, 3, 3);

        assert_eq!(result, vec![None, None, None, Some(0.0), Some(0.0)]);
    }
}
