use crate::utils::{finite_window, for_each_rolling_block, map_window_chunks, WindowValue};

/// Return the rolling population variance using the full window size as the divisor.
pub fn var(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    variance(data, period)
}

/// Compute [`var`] on contiguous inputs. Return values and warm-up length.
pub fn var_dense(data: &[f64], period: usize) -> Option<(Vec<f64>, usize)> {
    finite_window(&[data], period).then(|| (variance(data, period), period - 1))
}

fn variance<T: WindowValue>(data: &[T], period: usize) -> Vec<T> {
    map_window_chunks(data, period, |_, data, out| {
        // Merge centered sums without subtracting expired outliers.
        for_each_rolling_block(
            data.len(),
            period,
            |i| Some((1.0, data[i].finite()?, 0.0, 0.0)),
            merge,
            |i, values| out[i + 1 - period] = T::from(population(values)),
        );
    })
}

type Summary = (f64, f64, f64, f64);

fn merge((n, a, sum, squares): Summary, (m, b, other, other_squares): Summary) -> Summary {
    let d = b - a;
    (
        n + m,
        a,
        sum + other + m * d,
        squares + other_squares + 2.0 * d * other + m * d * d,
    )
}

fn population((n, _, sum, squares): Summary) -> f64 {
    ((squares - sum * sum / n) / n).max(0.0)
}

composite_stream!(
    Var,
    use super::super::statistics::Block;
    (data),
    (period: usize = 5 => DEFAULT_PERIOD), 1,
    { values: Block<super::Summary> = Block::default() },
    |s| {
        let item = data.filter(|v| v.is_finite()).map(|v| (1., v, 0., 0.));
        s.values.update(s.period, item, super::merge).map(super::population)
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variance_recovers_when_an_outlier_leaves_the_window() {
        let x = [Some(1e10), Some(1.0), Some(2.0), Some(3.0)];
        assert_eq!(var(&x, 3)[3], Some(2.0 / 3.0));
    }

    #[test]
    fn var_divides_by_the_full_window_size_and_recovers_after_a_gap() {
        let prices = [
            Some(1.),
            Some(2.),
            Some(2.),
            None,
            Some(4.),
            Some(4.),
            Some(4.),
        ];

        assert_eq!(
            var(&prices, 2),
            [None, Some(0.25), Some(0.), None, None, Some(0.), Some(0.)]
        );
    }
}
