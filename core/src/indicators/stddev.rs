/// Population standard deviation over complete windows.
pub fn stddev(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut result = vec![None; data.len()];
    if period == 0 || period > data.len() {
        return result;
    }
    // Combine centered sums of squares to retain small fluctuations at large prices.
    crate::utils::rolling_blocks(
        &mut result,
        period,
        |i| data[i].filter(|v| v.is_finite()).map(|v| (1.0, v, 0.0)),
        |(n, mean_a, ss_a), (m, mean_b, ss_b)| {
            let delta = mean_b - mean_a;
            let weight = m / (n + m);
            (
                n + m,
                mean_a + delta * weight,
                ss_a + ss_b + delta * delta * (n * weight),
            )
        },
        |(n, _, squares)| Some((squares / n).sqrt()),
    );
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_stddev() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let close = load_data_nullable(&path, "c");
            assert_indicator("stddev", symbol, &stddev(&close, 20));
        }
    }

    #[test]
    fn test_stddev_recovers_after_missing_or_nonfinite_prices() {
        for gap in [None, Some(f64::NAN)] {
            let data = [Some(1.), gap, Some(3.), Some(5.)];
            assert_eq!(stddev(&data, 2), vec![None, None, None, Some(1.)]);
            assert_eq!(stddev(&data, 1), vec![Some(0.), None, Some(0.), Some(0.)]);
            assert_eq!(stddev(&data, 0), vec![None; 4]);
        }
    }

    #[test]
    fn test_stddev_retains_small_spreads_after_an_outlier_expires() {
        let data = [0., 1e12, 1e12 + 2., 1e12 + 4., 1e12 + 4., 1e12 + 4.].map(Some);
        assert_eq!(
            &stddev(&data, 3)[3..],
            &[
                Some((8.0_f64 / 3.).sqrt()),
                Some((8.0_f64 / 9.).sqrt()),
                Some(0.)
            ]
        );
    }
}
