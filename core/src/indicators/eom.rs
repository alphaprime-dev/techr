pub fn eom(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    volumes: &[Option<f64>],
    period: usize,
    signal_period: usize,
    scale: f64,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let eom_line = eom_line(highs, lows, volumes, period, scale);
    let signal = eom_sma(eom_line.iter().copied(), volumes, signal_period);

    (eom_line, signal)
}

pub fn eom_signal(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    volumes: &[Option<f64>],
    period: usize,
    signal_period: usize,
    scale: f64,
) -> Vec<Option<f64>> {
    eom(highs, lows, volumes, period, signal_period, scale).1
}

pub fn eom_line(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    volumes: &[Option<f64>],
    period: usize,
    scale: f64,
) -> Vec<Option<f64>> {
    let len = highs.len();
    if len != lows.len() || len != volumes.len() || len <= period {
        return vec![None; len];
    }

    let mut previous_midpoint = None;
    let raw_values = highs
        .iter()
        .zip(lows)
        .zip(volumes)
        .map(|((&high, &low), &volume)| movement(&mut previous_midpoint, high, low, volume, scale));
    eom_sma(raw_values, volumes, period)
}

fn eom_sma(
    values: impl ExactSizeIterator<Item = Option<f64>>,
    volumes: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let len = values.len();
    let mut result = vec![None; len];
    if period == 0 || len < period || len != volumes.len() {
        return result;
    }

    let mut average = Average::default();
    for ((value, volume), out) in values.zip(volumes).zip(&mut result) {
        if *volume != Some(0.) {
            *out = average.next(value, period);
        }
    }
    result
}

fn movement(
    previous: &mut Option<f64>,
    high: Option<f64>,
    low: Option<f64>,
    volume: Option<f64>,
    scale: f64,
) -> Option<f64> {
    let (Some(high), Some(low)) = (high, low) else {
        *previous = None;
        return None;
    };
    let midpoint = (high + low) / 2.;
    let previous = previous.replace(midpoint)?;
    raw_eom(midpoint - previous, high - low, volume?, scale)
}

#[derive(Clone, Default)]
struct Average {
    window: Vec<f64>,
    sum: f64,
    run: usize,
    last_nonzero: usize,
    previous: Option<f64>,
    same: usize,
    end: usize,
}

impl Average {
    fn next(&mut self, value: Option<f64>, period: usize) -> Option<f64> {
        if period == 0 {
            return None;
        }
        let slot = self.end % period;
        self.end += 1;
        if self.window.len() < period {
            self.window.push(0.);
        }
        let old = std::mem::take(&mut self.window[slot]);
        self.sum = crate::utils::remaining_sum(
            self.sum,
            old,
            self.last_nonzero <= self.end.saturating_sub(period),
            || self.window.iter().copied(),
        );
        self.window[slot] = value.unwrap_or(0.);
        let previous = std::mem::replace(&mut self.previous, value);
        let Some(value) = value else {
            self.run = 0;
            self.same = 0;
            return None;
        };
        self.run += 1;
        self.sum += value;
        self.same = if previous == Some(value) {
            self.same + 1
        } else {
            1
        };
        if value != 0. {
            self.last_nonzero = self.end;
        }
        if self.same >= period {
            self.sum = value * period as f64;
            return Some(value);
        }
        (self.run >= period).then(|| self.sum / period as f64)
    }
}

fn raw_eom(distance: f64, range: f64, volume: f64, scale: f64) -> Option<f64> {
    if range == 0.0 || volume == 0.0 {
        return Some(0.0);
    }

    let raw = (distance * range * scale) / volume;
    raw.is_finite().then_some(raw)
}

pub mod stream {
    #[derive(Clone)]
    pub struct Eom {
        period: usize,
        signal_period: usize,
        scale: f64,
        previous: Option<f64>,
        line: super::Average,
        signal: super::Average,
    }

    impl Default for Eom {
        fn default() -> Self {
            Self::new(
                Self::DEFAULT_PERIOD,
                Self::DEFAULT_SIGNAL_PERIOD,
                Self::DEFAULT_SCALE,
            )
        }
    }

    impl Eom {
        pub const DEFAULT_PERIOD: usize = 14;
        pub const DEFAULT_SIGNAL_PERIOD: usize = 3;
        pub const DEFAULT_SCALE: f64 = 10000.0;

        pub fn new(period: usize, signal_period: usize, scale: f64) -> Self {
            Self {
                period,
                signal_period,
                scale,
                previous: None,
                line: super::Average::default(),
                signal: super::Average::default(),
            }
        }

        pub fn initialize(
            &mut self,
            high: &[Option<f64>],
            low: &[Option<f64>],
            volume: &[Option<f64>],
        ) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
            self.reset();
            if low.len() != high.len() || volume.len() != high.len() {
                return (vec![None; high.len()], vec![None; high.len()]);
            }

            (0..high.len())
                .map(|i| self.commit(high[i], low[i], volume[i]))
                .unzip()
        }

        pub fn preview(
            &self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            volume: impl Into<Option<f64>>,
        ) -> (Option<f64>, Option<f64>) {
            self.clone().commit(high, low, volume)
        }

        pub fn commit(
            &mut self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            volume: impl Into<Option<f64>>,
        ) -> (Option<f64>, Option<f64>) {
            let high = high.into();
            let low = low.into();
            let volume = volume.into();
            let raw = super::movement(&mut self.previous, high, low, volume, self.scale);
            if volume == Some(0.) {
                return (None, None);
            }
            let line = self.line.next(raw, self.period);
            (line, self.signal.next(line, self.signal_period))
        }

        pub fn reset(&mut self) {
            *self = Self::new(self.period, self.signal_period, self.scale);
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

        let expected = super::eom(&values, &low, &values, 2, 2, 10000.0);
        let mut state = super::stream::Eom::new(2, 2, 10000.0);
        assert_eq!(state.initialize(&values, &low, &values), expected);
        state.reset();
        for i in 0..values.len() {
            let expected = super::eom(&values[..=i], &low[..=i], &values[..=i], 2, 2, 10000.0);
            let point = (expected.0[i], expected.1[i]);
            assert_eq!(state.preview(values[i], low[i], values[i]), point);
            assert_eq!(state.commit(values[i], low[i], values[i]), point);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    /// Verifies the standard EOM outputs against fixture data.
    #[test]
    fn test_eom() {
        // Given
        let test_cases = vec!["005930", "TSLA"];

        // When
        for symbol in test_cases {
            let highs = testutils::load_data(&format!("../data/{}.json", symbol), "h")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let lows = testutils::load_data(&format!("../data/{}.json", symbol), "l")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();
            let volumes = testutils::load_data(&format!("../data/{}.json", symbol), "v")
                .into_iter()
                .map(Some)
                .collect::<Vec<_>>();

            let (eom, signal) = eom(&highs, &lows, &volumes, 14, 3, 10000.0);

            let expected_eom = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/eom_line_{}.json",
                symbol
            ));
            let expected_signal = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/eom_signal_{}.json",
                symbol
            ));

            // Then
            assert_eq!(
                round_vec(eom, 8),
                round_vec(expected_eom, 8),
                "EOM line test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(signal, 8),
                round_vec(expected_signal, 8),
                "EOM signal test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_eom_gap_invalidates_sma_window_until_full_valid_window_returns() {
        let highs = [
            Some(10.0),
            Some(12.0),
            Some(14.0),
            None,
            Some(16.0),
            Some(18.0),
            Some(20.0),
            Some(22.0),
            Some(24.0),
            Some(26.0),
        ];
        let lows = highs.map(|high| high.map(|price| price - 2.0));
        let mut volumes = [Some(100.0); 10];
        volumes[7] = None;

        let result = eom_line(&highs, &lows, &volumes, 2, 100.0);

        assert_eq!(
            result,
            [
                None,
                None,
                Some(4.0),
                None,
                None,
                None,
                Some(4.0),
                None,
                None,
                Some(4.0)
            ]
        );
    }

    #[test]
    fn test_eom_skips_zero_volume_bars_in_rolling_windows() {
        let highs = [10.0, 12.0, 14.0, 16.0, 18.0, 22.0].map(Some);
        let lows = [8.0, 10.0, 14.0, 14.0, 16.0, 20.0].map(Some);
        let volumes = [100.0, 100.0, 100.0, 100.0, 0.0, 100.0].map(Some);

        let result = eom_line(&highs, &lows, &volumes, 2, 100.0);

        assert_eq!(result, [None, None, Some(2.0), Some(1.0), None, Some(5.0)]);
    }

    #[test]
    fn test_eom_period_one_preserves_small_raw_values_following_a_large_value() {
        let highs = [2.0, 3.0, 4.0, 5.0].map(Some);
        let lows = [0.0, 1.0, 2.0, 3.0].map(Some);
        let volumes = [1.0, 2.0_f64.powi(-54), 2.0, 2.0].map(Some);

        let (line, signal) = eom(&highs, &lows, &volumes, 1, 1, 1.0);

        let expected = [None, Some(2.0_f64.powi(55)), Some(1.0), Some(1.0)];
        assert_eq!(line, expected);
        assert_eq!(signal, expected);
    }

    #[test]
    fn eom_preserves_a_small_move_after_a_flat_bar() {
        let highs = [1., 2., 3., 3., 4.].map(Some);
        let lows = [0., 1., 2., 2., 3.].map(Some);
        let volumes = [1., 10., 5., 1., 1e30].map(Some);
        assert_eq!(
            eom_line(&highs, &lows, &volumes, 2, 1.)[4],
            Some(0.5 / 1e30)
        );
    }

    #[test]
    fn eom_keeps_both_small_moves_after_a_large_move_expires() {
        let highs = [1., 2., 3., 4.].map(Some);
        let lows = [0., 1., 2., 3.].map(Some);
        let volumes = [1., 1e-9, 1e8, 2e8].map(Some);
        let line = eom_line(&highs, &lows, &volumes, 2, 1.);
        assert_eq!(line[3], Some((1e-8 + 5e-9) / 2.));
    }
}
