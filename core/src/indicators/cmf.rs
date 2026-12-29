use crate::utils::calc_clv;

pub fn cmf(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    volumes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    stream::Cmf::new(period).initialize(highs, lows, closes, volumes)
}

pub mod stream {
    #[derive(Clone)]
    pub struct Cmf {
        period: usize,
        window: Vec<(f64, f64)>,
        flow: f64,
        volume: f64,
        count: usize,
        last_nonzero: usize,
        run: usize,
    }

    impl Default for Cmf {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Cmf {
        pub const DEFAULT_PERIOD: usize = 20;

        pub fn new(period: usize) -> Self {
            Self {
                period,
                window: Vec::new(),
                flow: 0.,
                volume: 0.,
                count: 0,
                last_nonzero: 0,
                run: 0,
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
            if self.period == 0 {
                return None;
            }
            let slot = self.count % self.period;
            self.count += 1;
            if self.window.len() < self.period {
                self.window.push((0., 0.));
            }
            let (old_flow, old_volume) = std::mem::take(&mut self.window[slot]);
            let empty = self.last_nonzero <= self.count.saturating_sub(self.period);
            self.flow = crate::utils::remaining_sum(self.flow, old_flow, empty, || {
                self.window.iter().map(|v| v.0)
            });
            self.volume = crate::utils::remaining_sum(self.volume, old_volume, empty, || {
                self.window.iter().map(|v| v.1)
            });
            let (Some(high), Some(low), Some(close), Some(volume)) =
                (high, low, close, volume.filter(|v| v.is_finite()))
            else {
                self.run = 0;
                return None;
            };
            let (flow, volume) = if high == low {
                (0., 0.)
            } else {
                (super::calc_clv(high, low, close) * volume, volume)
            };
            self.window[slot] = (flow, volume);
            self.flow += flow;
            self.volume += volume;
            if volume != 0. {
                self.last_nonzero = self.count;
            }
            self.run += 1;
            (self.run >= self.period && self.volume != 0.).then(|| self.flow / self.volume)
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.period);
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
        let expected = super::cmf(&values, &low, &values, &volume, 2);
        let mut state = super::stream::Cmf::new(2);
        assert_eq!(state.initialize(&values, &low, &values, &volume), expected);
        state.reset();
        for i in 0..values.len() {
            let expected = super::cmf(&values[..=i], &low[..=i], &values[..=i], &volume[..=i], 2);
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
    fn test_cmf() {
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
            let volume = testutils::load_data(&format!("../data/{}.json", symbol), "v")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let result = cmf(&high, &low, &close, &volume, 21);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/cmf_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "CMF test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_cmf_gap_invalidates_window_until_full_window_recovers() {
        let highs = vec![Some(10.0), Some(12.0), None, Some(14.0), Some(16.0)];
        let lows = vec![Some(8.0), Some(10.0), None, Some(12.0), Some(14.0)];
        let closes = vec![Some(9.0), Some(11.0), None, Some(13.0), Some(15.0)];
        let volumes = vec![Some(100.0), Some(100.0), None, Some(100.0), Some(100.0)];

        let result = cmf(&highs, &lows, &closes, &volumes, 2);

        assert_eq!(result, vec![None, Some(0.0), None, None, Some(0.0)]);
    }

    #[test]
    fn test_cmf_period_one_reports_each_bar() {
        let highs = [Some(2.0); 3];
        let lows = [Some(0.0); 3];
        let closes = [2.0, 2.0, 0.0].map(Some);
        let volumes = [100.0, 0.0, 100.0].map(Some);

        assert_eq!(
            cmf(&highs, &lows, &closes, &volumes, 1),
            [Some(1.0), None, Some(-1.0)]
        );
    }

    #[test]
    fn test_cmf_recovers_when_nonfinite_volume_leaves_the_window() {
        let highs = [Some(2.0); 6];
        let lows = [Some(0.0); 6];
        let closes = highs;

        for missing_volume in [f64::NAN, f64::INFINITY] {
            let volumes = [100.0, 100.0, missing_volume, 0.0, 0.0, 100.0].map(Some);
            assert_eq!(
                cmf(&highs, &lows, &closes, &volumes, 2),
                [None, Some(1.0), None, None, None, Some(1.0)]
            );
        }
    }

    #[test]
    fn test_cmf_returns_none_for_zero_volume_windows() {
        let highs = [Some(2.0); 7];
        let lows = [Some(0.0); 7];
        let closes = [0.0, 2.0, 2.0, 2.0, 2.0, 2.0, 0.0].map(Some);
        let volumes = [0.0, 0.0, 0.1, 0.2, 0.0, 0.0, 1.0].map(Some);

        assert_eq!(
            cmf(&highs, &lows, &closes, &volumes, 2),
            [
                None,
                None,
                Some(1.0),
                Some(1.0),
                Some(1.0),
                None,
                Some(-1.0)
            ]
        );
    }

    #[test]
    fn test_cmf_excludes_volume_from_flat_bars() {
        let highs = [2.0, 1.0, 1.0].map(Some);
        let lows = [0.0, 1.0, 3.0].map(Some);
        let closes = [2.0, 2.0, 3.0].map(Some);
        let volumes = [Some(1.0); 3];

        assert_eq!(
            cmf(&highs, &lows, &closes, &volumes, 2),
            [None, Some(1.0), Some(-1.0)]
        );
    }

    #[test]
    fn cmf_uses_only_the_new_selling_volume_after_buying_volume_expires() {
        let closes = [1., 1., 0., 0.].map(Some);
        let volumes = [0.1, 0.2, 0., 1e-30].map(Some);
        assert_eq!(
            cmf(&[Some(1.); 4], &[Some(0.); 4], &closes, &volumes, 2)[3],
            Some(-1.)
        );
    }

    #[test]
    fn cmf_balances_small_opposing_flows_after_large_volume_expires() {
        let volumes = [1e9, 1e-8, 1e-8].map(Some);
        let closes = [1., 0.25, 1.].map(Some);
        assert_eq!(
            cmf(&[Some(1.); 3], &[Some(0.); 3], &closes, &volumes, 2)[2],
            Some(0.25)
        );
    }
}
