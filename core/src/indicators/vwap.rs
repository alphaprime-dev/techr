/// Prefer finite positive trading value, falling back to typical price times volume.
/// Each input slice represents one session. Skipped rows preserve the totals.
pub fn vwap(
    high: &[Option<f64>],
    low: &[Option<f64>],
    close: &[Option<f64>],
    volume: &[Option<f64>],
    trading_value: Option<&[Option<f64>]>,
) -> Vec<Option<f64>> {
    stream::Vwap::new().initialize(high, low, close, volume, trading_value)
}

pub mod stream {
    #[derive(Clone)]
    pub struct Vwap {
        total: f64,
        weighted: f64,
    }

    impl Default for Vwap {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Vwap {
        pub fn new() -> Self {
            Self {
                total: 0.,
                weighted: 0.,
            }
        }

        pub fn initialize(
            &mut self,
            high: &[Option<f64>],
            low: &[Option<f64>],
            close: &[Option<f64>],
            volume: &[Option<f64>],
            trading_value: Option<&[Option<f64>]>,
        ) -> Vec<Option<f64>> {
            self.reset();
            if low.len() != high.len()
                || close.len() != high.len()
                || volume.len() != high.len()
                || trading_value.is_some_and(|a| a.len() != high.len())
            {
                return vec![None; high.len()];
            }

            (0..high.len())
                .map(|i| {
                    self.commit(
                        high[i],
                        low[i],
                        close[i],
                        volume[i],
                        trading_value.and_then(|values| values[i]),
                    )
                })
                .collect()
        }

        pub fn preview(
            &self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
            volume: impl Into<Option<f64>>,
            trading_value: impl Into<Option<f64>>,
        ) -> Option<f64> {
            self.clone().commit(high, low, close, volume, trading_value)
        }

        pub fn commit(
            &mut self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
            volume: impl Into<Option<f64>>,
            trading_value: impl Into<Option<f64>>,
        ) -> Option<f64> {
            let high = high.into();
            let low = low.into();
            let close = close.into();
            let volume = volume.into();
            let trading_value = trading_value.into();
            let volume = volume.filter(|v| v.is_finite() && *v > 0.)?;
            let amount = trading_value
                .filter(|v| v.is_finite() && *v > 0.)
                .or_else(|| Some((high? + low? + close?) / 3. * volume))
                .filter(|v| v.is_finite())?;
            self.total += volume;
            self.weighted += amount;
            Some(self.weighted / self.total)
        }

        pub fn reset(&mut self) {
            *self = Self::new();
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
        let expected = super::vwap(&values, &low, &values, &volume, Some(&volume[..]));
        let mut state = super::stream::Vwap::new();
        assert_eq!(
            state.initialize(&values, &low, &values, &volume, Some(&volume[..])),
            expected
        );
        state.reset();
        for i in 0..values.len() {
            let expected = super::vwap(
                &values[..=i],
                &low[..=i],
                &values[..=i],
                &volume[..=i],
                Some(&volume[..=i]),
            );
            let point = expected[i];
            assert_eq!(
                state.preview(values[i], low[i], values[i], volume[i], volume[i]),
                point
            );
            assert_eq!(
                state.commit(values[i], low[i], values[i], volume[i], volume[i]),
                point
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_vwap() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let high = load_data_nullable(&path, "h");
            let low = load_data_nullable(&path, "l");
            let close = load_data_nullable(&path, "c");
            let volume = load_data_nullable(&path, "v");
            assert_indicator("vwap", symbol, &vwap(&high, &low, &close, &volume, None));
        }
    }

    #[test]
    fn test_vwap_anchors_to_input_and_preserves_totals_across_gaps() {
        let price = [Some(2.), Some(4.), None, Some(8.), Some(10.)];
        let volume = [Some(0.), Some(2.), Some(3.), Some(0.), Some(2.)];
        assert_eq!(vwap(&price, &price, &price, &[], None), vec![None; 5]);
        assert_eq!(
            vwap(&price, &price, &price, &volume, None),
            vec![None, Some(4.), None, None, Some(7.)]
        );
        assert_eq!(
            vwap(&price[4..], &price[4..], &price[4..], &volume[4..], None),
            vec![Some(10.)]
        );
    }

    #[test]
    fn test_vwap_falls_back_on_nonfinite_trading_value_and_skips_invalid_prices() {
        let price = [4., f64::NAN, f64::INFINITY, 8.].map(Some);
        let volume = [Some(1.); 4];
        let values = [Some(f64::NAN), None, None, Some(f64::INFINITY)];

        let result = vwap(&price, &price, &price, &volume, Some(&values));

        assert_eq!(result, [Some(4.), None, None, Some(6.)]);
    }

    #[test]
    fn test_vwap_uses_trading_value_and_skips_bars_without_volume() {
        let high = [None, Some(14.), Some(14.), Some(14.), Some(14.), Some(14.)];
        let low = [Some(9.); 6];
        let close = [Some(10.); 6];
        let volume = [Some(2.), Some(0.), None, Some(3.), Some(1.), Some(1.)];
        let values = [Some(28.), Some(100.), Some(200.), None, Some(0.), Some(-1.)];
        assert_eq!(
            vwap(&high, &low, &close, &volume, Some(&values)),
            vec![
                Some(14.),
                None,
                None,
                Some(61. / 5.),
                Some(12.),
                Some(83. / 7.)
            ]
        );
        assert_eq!(
            vwap(&high, &low, &close, &volume, Some(&values[..5])),
            vec![None; 6]
        );
    }
}
