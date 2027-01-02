pub fn vr(closes: &[Option<f64>], volumes: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let len = closes.len();
    let mut result = vec![None; len];
    if len != volumes.len() || period == 0 || len <= period {
        return result;
    }
    let at = |i: usize| classify(closes[i], closes[i - 1], volumes[i]);
    let mut sums = [0.0; 3];
    let mut last_nonzero = [0; 3];
    let mut run = 0;

    for (i, value) in result.iter_mut().enumerate().skip(1) {
        let Some((category, volume)) = at(i) else {
            sums = [0.0; 3];
            last_nonzero = [0; 3];
            run = 0;
            continue;
        };
        sums[category] += volume;
        if volume != 0.0 {
            last_nonzero[category] = i;
        }
        run += 1;

        if run >= period {
            *value = ratio(sums);
            let start = i + 1 - period;
            let (outgoing, volume) = at(start).unwrap();
            sums[outgoing] = if last_nonzero[outgoing] <= start {
                0.
            } else {
                sums[outgoing] - volume
            };
        }
    }

    result
}

fn classify(
    close: Option<f64>,
    previous: Option<f64>,
    volume: Option<f64>,
) -> Option<(usize, f64)> {
    let (close, previous) = (close?, previous?);
    Some((
        if close > previous {
            0
        } else if close < previous {
            1
        } else {
            2
        },
        volume?,
    ))
}

fn ratio(sums: [f64; 3]) -> Option<f64> {
    let half_flat = sums[2] * 0.5;
    let denominator = sums[1] + half_flat;
    (denominator != 0.).then(|| ((sums[0] + half_flat) / denominator) * 100.)
}

pub mod stream {
    use crate::indicators::history::History;
    #[derive(Clone)]
    pub struct Vr {
        period: usize,
        previous: Option<f64>,
        window: History<(usize, f64)>,
        sums: [f64; 3],
        nonzero: [usize; 3],
    }

    impl Default for Vr {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Vr {
        pub const DEFAULT_PERIOD: usize = 20;

        pub fn new(period: usize) -> Self {
            Self {
                period,
                previous: None,
                window: History::new(),
                sums: [0.; 3],
                nonzero: [0; 3],
            }
        }

        pub fn initialize(
            &mut self,
            close: &[Option<f64>],
            volume: &[Option<f64>],
        ) -> Vec<Option<f64>> {
            self.reset();
            if volume.len() != close.len() {
                return vec![None; close.len()];
            }

            (0..close.len())
                .map(|i| self.commit(close[i], volume[i]))
                .collect()
        }

        pub fn preview(
            &self,
            close: impl Into<Option<f64>>,
            volume: impl Into<Option<f64>>,
        ) -> Option<f64> {
            if self.window.len() + 1 != self.period {
                return None;
            }
            let (category, volume) = super::classify(close.into(), self.previous, volume.into())?;
            let mut sums = self.sums;
            sums[category] += volume;
            super::ratio(sums)
        }

        pub fn commit(
            &mut self,
            close: impl Into<Option<f64>>,
            volume: impl Into<Option<f64>>,
        ) -> Option<f64> {
            let close = close.into();
            let volume = volume.into();
            let previous = std::mem::replace(&mut self.previous, close);
            if self.period == 0 {
                return None;
            }
            let Some((category, volume)) = super::classify(close, previous, volume) else {
                self.window.clear();
                self.sums = [0.; 3];
                self.nonzero = [0; 3];
                return None;
            };
            self.window.push_back((category, volume));
            self.sums[category] += volume;
            self.nonzero[category] += usize::from(volume != 0.);
            if self.window.len() < self.period {
                return None;
            }
            let result = super::ratio(self.sums);
            let (idx, old) = self.window.pop_front().unwrap();
            self.nonzero[idx] -= usize::from(old != 0.);
            self.sums[idx] = if self.nonzero[idx] == 0 {
                0.
            } else {
                self.sums[idx] - old
            };
            result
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

        let expected = super::vr(&values, &low, 2);
        let mut state = super::stream::Vr::new(2);
        assert_eq!(state.initialize(&values, &low), expected);
        state.reset();
        for i in 0..values.len() {
            let expected = super::vr(&values[..=i], &low[..=i], 2);
            let point = expected[i];
            assert_eq!(state.preview(values[i], low[i]), point);
            assert_eq!(state.commit(values[i], low[i]), point);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_vr() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let close = testutils::load_data(&format!("../data/{}.json", symbol), "c")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let volume = testutils::load_data(&format!("../data/{}.json", symbol), "v")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let result = vr(&close, &volume, 20);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/vr_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 8),
                round_vec(expected, 8),
                "VR test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_vr_gap_invalidates_window_until_full_pairwise_window_returns() {
        let closes = vec![
            Some(10.0),
            Some(11.0),
            Some(10.0),
            None,
            Some(10.0),
            Some(11.0),
        ];
        let volumes = vec![Some(1.0), Some(3.0), Some(2.0), None, Some(4.0), Some(5.0)];

        let result = vr(&closes, &volumes, 2);

        assert_eq!(result, vec![None, None, Some(150.0), None, None, None]);
    }

    #[test]
    fn test_vr_is_missing_on_zero_volume_or_consecutive_rises() {
        let closes = [4.0, 3.0, 2.0, 3.0, 4.0, 4.0, 3.0].map(Some);
        let zero_volumes = [Some(0.0); 7];
        let volumes = [0.0, 0.1, 0.2, 1.0, 1.0, 2.0, 3.0].map(Some);

        assert_eq!(vr(&closes, &zero_volumes, 2), [None; 7]);
        assert_eq!(
            round_vec(vr(&closes, &volumes, 2), 8),
            [
                None,
                None,
                Some(0.0),
                Some(500.0),
                None,
                Some(200.0),
                Some(25.0)
            ]
        );
    }

    #[test]
    fn test_vr_matches_frontend_when_the_rolling_denominator_rounds_to_zero() {
        let closes = [4.0, 3.0, 2.0, 3.0].map(Some);
        let volumes = [0.0, 2.0_f64.powi(54), 1.0, 2.0].map(Some);

        assert_eq!(vr(&closes, &volumes, 2), [None, None, Some(0.0), None]);
    }

    #[test]
    fn vr_discards_expired_fractional_up_volume() {
        let prices = [1., 2., 3., 2., 1.].map(Some);
        let volume = [0., 0.1, 0.2, 1e-30, 1e-30].map(Some);
        assert_eq!(vr(&prices, &volume, 2)[4], Some(0.));
        let rebound = [1., 2., 3., 2., 3.].map(Some);
        assert_eq!(vr(&rebound, &volume, 2)[4], Some(100.));
    }
}
