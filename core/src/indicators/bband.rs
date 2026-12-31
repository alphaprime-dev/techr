use super::stddev::for_each_mean_stddev;
use super::Series;
use crate::utils::{can_sum_integer_prices_exactly, for_each_rolling_block, rolling_mean_strict};

pub fn bband(data: &[Option<f64>], period: usize, sigma: Option<f64>) -> (Series, Series, Series) {
    let sigma = sigma.unwrap_or(2.0);
    let mut upper = vec![None; data.len()];
    let mut center = vec![None; data.len()];
    let mut lower = vec![None; data.len()];
    for_each_mean_stddev(data, period, |i, mean, stddev| {
        let width = sigma * stddev;
        upper[i] = Some(mean + width);
        center[i] = Some(mean);
        lower[i] = Some(mean - width);
    });

    (upper, center, lower)
}

pub fn bband_middle(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period > 0
        && period <= data.len()
        && can_sum_integer_prices_exactly(data, period as f64 + 1.0)
    {
        return rolling_mean_strict(data, period);
    }
    let mut center = vec![None; data.len()];
    // A finite second value is the exact price of a flat window. NaN marks
    // mixed prices and cannot collide with an input because we skip nonfinite bars.
    let mut overflow = false;
    for_each_rolling_block(
        data.len(),
        period,
        |i| data[i].filter(|v| v.is_finite()).map(|v| (v, v)),
        |(a, x), (b, y)| (a + b, if x == y { x } else { f64::NAN }),
        |i, (sum, flat)| {
            overflow |= !sum.is_finite();
            center[i] = Some(if flat.is_nan() {
                sum / period as f64
            } else {
                flat
            });
        },
    );
    if overflow {
        for_each_mean_stddev(data, period, |i, mean, _| center[i] = Some(mean));
    }
    center
}

pub fn bband_upper(data: &[Option<f64>], period: usize, sigma: Option<f64>) -> Vec<Option<f64>> {
    let sigma = sigma.unwrap_or(2.0);
    let mut upper = vec![None; data.len()];
    for_each_mean_stddev(data, period, |i, mean, stddev| {
        upper[i] = Some(mean + sigma * stddev)
    });
    upper
}

pub fn bband_lower(data: &[Option<f64>], period: usize, sigma: Option<f64>) -> Vec<Option<f64>> {
    let sigma = sigma.unwrap_or(2.0);
    let mut lower = vec![None; data.len()];
    for_each_mean_stddev(data, period, |i, mean, stddev| {
        lower[i] = Some(mean - sigma * stddev)
    });
    lower
}

composite_stream!(
    Bband,
    use super::super::stddev::Dispersion;
    (data),
    (period: usize = 5 => DEFAULT_PERIOD,
     sigma: f64 = 2.0 => DEFAULT_SIGMA), 3,
    { bands: Dispersion = Dispersion::default() },
    |s| {
        let Some((mean, dev)) = s.bands.update(data, s.period) else {
            return (None, None, None);
        };
        let width = s.sigma * dev;
        (Some(mean + width), Some(mean), Some(mean - width))
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_bband() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let input = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");
            let (upper, middle, lower) = bband(&input, 20, None);

            let expected_upper = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/bband_upper_{}.json",
                symbol
            ));
            let expected_middle = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/sma_{}.json",
                symbol
            ));
            let expected_lower = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/bband_lower_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(upper, 8),
                expected_upper,
                "BBAND upper test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(middle, 8),
                expected_middle,
                "BBAND middle test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(lower, 8),
                expected_lower,
                "BBAND lower test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_bband_with_interior_gap_invalidates_full_window() {
        let input = vec![Some(1.0), Some(2.0), None, Some(4.0), Some(5.0)];

        let (upper, middle, lower) = bband(&input, 2, Some(2.0));

        assert_eq!(middle, vec![None, Some(1.5), None, None, Some(4.5)]);
        assert_eq!(upper, vec![None, Some(2.5), None, None, Some(5.5)]);
        assert_eq!(lower, vec![None, Some(0.5), None, None, Some(3.5)]);
    }

    #[test]
    fn test_bband_recovers_after_nonfinite_prices_and_preserves_flat_windows() {
        let data = [1., 2., f64::NAN, 0.1, 0.1, 0.1].map(Some);
        let expected = vec![None, None, None, None, None, Some(0.1)];
        let (upper, middle, lower) = bband(&data, 3, None);
        for line in [
            upper,
            middle,
            lower,
            bband_upper(&data, 3, None),
            bband_middle(&data, 3),
            bband_lower(&data, 3, None),
        ] {
            assert_eq!(line, expected);
        }
    }

    #[test]
    fn test_middle_matches_combined_bands_across_gaps_and_flat_prices() {
        let prices = [
            Some(2.1),
            Some(3.5),
            Some(7.2),
            Some(8.4),
            None,
            Some(0.1),
            Some(0.1),
            Some(0.1),
            Some(0.2),
            Some(0.3),
        ];
        let large = [Some(f64::MAX), Some(f64::MAX / 2.)];
        assert_eq!(bband_middle(&large, 2), bband(&large, 2, None).1);
        for period in [0, 1, 2, 3, 4, 11] {
            assert_eq!(
                bband_middle(&prices, period),
                bband(&prices, period, None).1
            );
        }
    }

    #[test]
    fn test_bband_full_window_invalidation() {
        let input = vec![None, Some(2.0), None, Some(4.0)];

        let (upper, middle, lower) = bband(&input, 2, None);

        assert_eq!(upper, vec![None, None, None, None]);
        assert_eq!(middle, vec![None, None, None, None]);
        assert_eq!(lower, vec![None, None, None, None]);
    }
}
