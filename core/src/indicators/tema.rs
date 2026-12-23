use super::ema;

pub fn tema(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let first = ema(data, period);
    let second = ema(&first, period);
    let third = ema(&second, period);
    first
        .into_iter()
        .zip(second)
        .zip(third)
        .map(|((a, b), c)| Some(3.0 * a? - 3.0 * b? + c?))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_tema() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let close = load_data_nullable(&path, "c");
            assert_indicator("tema", symbol, &tema(&close, 20));
        }
    }

    #[test]
    fn test_tema_resumes_after_gap() {
        let data = [
            Some(1.),
            Some(2.),
            Some(3.),
            Some(4.),
            Some(5.),
            None,
            Some(7.),
        ];
        assert_eq!(
            crate::round_vec(tema(&data, 2), 8),
            vec![None, None, None, Some(4.), Some(5.), None, Some(6.96296296)]
        );
        for period in [0, 8] {
            assert_eq!(tema(&data, period), vec![None; 7]);
        }
    }
}
