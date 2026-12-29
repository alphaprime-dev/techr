pub fn efi(closes: &[Option<f64>], volumes: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    stream::Efi::new(period).initialize(closes, volumes)
}

pub mod stream {
    use super::super::ema::stream::Ema;
    #[derive(Clone)]
    pub struct Efi {
        period: usize,
        previous: Option<f64>,
        average: Ema,
    }

    impl Default for Efi {
        fn default() -> Self {
            Self::new(Self::DEFAULT_PERIOD)
        }
    }

    impl Efi {
        pub const DEFAULT_PERIOD: usize = 13;

        pub fn new(period: usize) -> Self {
            Self {
                period,
                previous: None,
                average: Ema::new(period),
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
            self.clone().commit(close, volume)
        }

        pub fn commit(
            &mut self,
            close: impl Into<Option<f64>>,
            volume: impl Into<Option<f64>>,
        ) -> Option<f64> {
            let close = close.into();
            let volume = volume.into();
            let previous = std::mem::replace(&mut self.previous, close)?;
            let force = (close? - previous) * volume?;
            if self.period == 1 {
                Some(force)
            } else {
                self.average.commit(force)
            }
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

        let expected = super::efi(&values, &low, 2);
        let mut state = super::stream::Efi::new(2);
        assert_eq!(state.initialize(&values, &low), expected);
        state.reset();
        for i in 0..values.len() {
            let expected = super::efi(&values[..=i], &low[..=i], 2);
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
    fn test_efi() {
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
            let result = efi(&close, &volume, 14);
            let expected = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/efi_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(result, 4),
                round_vec(expected, 4),
                "EFI test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_efi_gap_skips_missing_pair_and_resumes_ema_state() {
        let closes = vec![
            Some(10.0),
            Some(11.0),
            Some(13.0),
            None,
            Some(16.0),
            Some(17.0),
        ];
        let volumes = vec![
            Some(1.0),
            Some(2.0),
            Some(3.0),
            Some(4.0),
            Some(5.0),
            Some(6.0),
        ];

        let result = efi(&closes, &volumes, 2);

        assert_eq!(
            round_vec(result, 8),
            round_vec(
                vec![None, None, Some(4.0), None, None, Some(5.333333333333333)],
                8
            )
        );
    }
}
