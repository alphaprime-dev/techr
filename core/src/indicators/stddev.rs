/// Population standard deviation over complete windows.
pub fn stddev(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut result = vec![None; data.len()];
    for_each_mean_stddev(data, period, |i, _, dev| result[i] = Some(dev));
    result
}

pub(super) fn for_each_mean_stddev<T: Copy + Into<Option<f64>>>(
    data: &[T],
    period: usize,
    mut write: impl FnMut(usize, f64, f64),
) {
    // Centered sums preserve small spreads. Keep the price sum separately
    // so rounding the running mean does not shift the Bollinger center line.
    crate::utils::for_each_rolling_block(
        data.len(),
        period,
        |i| {
            data[i]
                .into()
                .filter(|v| v.is_finite())
                .map(|v| (1.0, v, 0.0, v))
        },
        |(n, mean_a, ss_a, sum_a), (m, mean_b, ss_b, sum_b)| {
            let delta = mean_b - mean_a;
            let weight = m / (n + m);
            (
                n + m,
                mean_a + delta * weight,
                ss_a + ss_b + delta * delta * (n * weight),
                sum_a + sum_b,
            )
        },
        |i, (n, mean, squares, sum)| {
            write(
                i,
                if squares == 0.0 || !sum.is_finite() {
                    mean
                } else {
                    sum / n
                },
                (squares / n).sqrt(),
            )
        },
    );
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
