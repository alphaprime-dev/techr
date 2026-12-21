use crate::utils::{can_sum_integer_prices_exactly, for_each_valid_window, rolling_mean_strict};

pub fn bband(
    data: &[Option<f64>],
    period: usize,
    sigma: Option<f64>,
) -> (Vec<Option<f64>>, Vec<Option<f64>>, Vec<Option<f64>>) {
    let sigma = sigma.unwrap_or(2.0);
    let mut upper = vec![None; data.len()];
    let mut center = vec![None; data.len()];
    let mut lower = vec![None; data.len()];
    for_each_band::<true>(data, period, |i, mean, stddev| {
        let width = sigma * stddev;
        upper[i] = Some(mean + width);
        center[i] = Some(mean);
        lower[i] = Some(mean - width);
    });

    (upper, center, lower)
}

fn for_each_band<const VARIANCE: bool>(
    data: &[Option<f64>],
    period: usize,
    mut write: impl FnMut(usize, f64, f64),
) {
    let mut identical_run = 0;
    let mut previous = None;
    for_each_valid_window(data, period, |i, window| {
        let current = window[period - 1];
        identical_run = match previous {
            Some((previous_index, previous_price)) if i == previous_index + 1 => {
                if current == previous_price {
                    identical_run + 1
                } else {
                    1
                }
            }
            _ => window
                .iter()
                .rev()
                .take_while(|&&value| value == current)
                .count()
                .max(1),
        };
        previous = Some((i, current));
        if identical_run >= period {
            write(i, current, 0.0);
            return;
        }

        let mean = window.iter().sum::<f64>() / period as f64;
        let stddev = if VARIANCE {
            population_stddev(window, mean)
        } else {
            0.0
        };
        write(i, mean, stddev);
    });
}

fn population_stddev(window: &[f64], mean: f64) -> f64 {
    let variance: f64 = window
        .iter()
        .map(|price| {
            let offset = price - mean;
            offset * offset
        })
        .sum();
    (variance / window.len() as f64).sqrt()
}

pub fn bband_middle(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period > 0
        && period <= data.len()
        && can_sum_integer_prices_exactly(data, period as f64 + 1.0)
    {
        return rolling_mean_strict(data, period);
    }
    let mut center = vec![None; data.len()];
    for_each_band::<false>(data, period, |i, mean, _| center[i] = Some(mean));
    center
}

pub fn bband_upper(data: &[Option<f64>], period: usize, sigma: Option<f64>) -> Vec<Option<f64>> {
    let sigma = sigma.unwrap_or(2.0);
    let mut upper = vec![None; data.len()];
    for_each_band::<true>(data, period, |i, mean, stddev| {
        upper[i] = Some(mean + sigma * stddev)
    });
    upper
}

pub fn bband_lower(data: &[Option<f64>], period: usize, sigma: Option<f64>) -> Vec<Option<f64>> {
    let sigma = sigma.unwrap_or(2.0);
    let mut lower = vec![None; data.len()];
    for_each_band::<true>(data, period, |i, mean, stddev| {
        lower[i] = Some(mean - sigma * stddev)
    });
    lower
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
}
