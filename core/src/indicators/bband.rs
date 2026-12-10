use crate::indicators::sma::sma;
use crate::utils::rolling_mean_stddev_strict;

pub fn bband(
    data: &[Option<f64>],
    period: usize,
    sigma: Option<f64>,
) -> (Vec<Option<f64>>, Vec<Option<f64>>, Vec<Option<f64>>) {
    let center = sma(data, period);
    let (upper_band, lower_band) = bband_bands(data, period, sigma);
    (upper_band, center, lower_band)
}

pub fn bband_middle(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    sma(data, period)
}

pub fn bband_upper(data: &[Option<f64>], period: usize, sigma: Option<f64>) -> Vec<Option<f64>> {
    let (upper_band, _) = bband_bands(data, period, sigma);
    upper_band
}

pub fn bband_lower(data: &[Option<f64>], period: usize, sigma: Option<f64>) -> Vec<Option<f64>> {
    let (_, lower_band) = bband_bands(data, period, sigma);
    lower_band
}

fn bband_bands(
    data: &[Option<f64>],
    period: usize,
    sigma: Option<f64>,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let sigma = sigma.unwrap_or(2.0);
    let (means, stddevs) = rolling_mean_stddev_strict(data, period);

    means
        .into_iter()
        .zip(stddevs)
        .map(|(mean, stddev)| match (mean, stddev) {
            (Some(mean), Some(stddev)) => {
                let deviation = sigma * stddev;
                (Some(mean + deviation), Some(mean - deviation))
            }
            _ => (None, None),
        })
        .unzip()
}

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
    fn test_bband_preserves_small_price_crossings() {
        // Given
        let mut input = vec![Some(0.0005); 10];
        input.extend(vec![Some(0.0005002); 9]);
        input.extend([Some(0.00049987), Some(0.0005)]);

        // When
        let (upper, _, lower) = bband(&input, 20, Some(2.0));

        // Then
        assert_eq!(&lower[..19], &[None; 19]);
        assert!((lower[19].unwrap() - 0.0004998655757).abs() < 1e-13);
        assert!((upper[19].unwrap() - 0.0005003014243).abs() < 1e-13);
        assert!(input[19].unwrap() > lower[19].unwrap());
        assert!(input[20].unwrap() > lower[20].unwrap());
        assert_eq!(upper, bband_upper(&input, 20, Some(2.0)));
        assert_eq!(lower, bband_lower(&input, 20, Some(2.0)));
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
    fn test_bband_full_window_invalidation() {
        let input = vec![None, Some(2.0), None, Some(4.0)];

        let (upper, middle, lower) = bband(&input, 2, None);

        assert_eq!(upper, vec![None, None, None, None]);
        assert_eq!(middle, vec![None, None, None, None]);
        assert_eq!(lower, vec![None, None, None, None]);
    }

    #[test]
    fn test_bband_keeps_nonzero_variance_at_large_price_levels() {
        // Given
        let input = [Some(100_000_000.0), Some(100_000_001.0)].repeat(30);

        // When
        let (upper, _, lower) = bband(&input, 20, Some(2.0));

        // Then
        assert_eq!(upper[19..], [Some(100_000_001.5); 41]);
        assert_eq!(lower[19..], [Some(99_999_999.5); 41]);
    }
}
