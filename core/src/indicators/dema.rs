use super::ema;

pub fn dema(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let first = ema(data, period);
    let second = ema(&first, period);
    first
        .into_iter()
        .zip(second)
        .map(|(a, b)| Some(2.0 * a? - b?))
        .collect()
}

composite_stream!(
    Dema,
    use crate::stream::Ema;
    (data),
    (period: usize = 30 => DEFAULT_PERIOD),
    1,
    {
        first: Ema = Ema::new(period),
        second: Ema = Ema::new(period),
    },
    |s| {
        let a = s.first.commit(data);
        let b = s.second.commit(a);
        Some(2.0 * a? - b?)
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_dema() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let close = load_data_nullable(&path, "c");
            assert_indicator("dema", symbol, &dema(&close, 20));
        }
    }

    #[test]
    fn test_dema_resumes_after_gap() {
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
            crate::round_vec(dema(&data, 2), 8),
            vec![
                None,
                None,
                Some(3.),
                Some(4.),
                Some(5.),
                None,
                Some(6.88888889)
            ]
        );
        for period in [0, 8] {
            assert_eq!(dema(&data, period), vec![None; 7]);
        }
    }
}
