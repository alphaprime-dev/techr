use super::wma;

/// Hull moving average; windows containing gaps are unavailable.
/// Half and square-root periods are floored, with a minimum of one.
pub fn hma(data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    if period == 0 || period > data.len() {
        return vec![None; data.len()];
    }
    if period == 1 {
        return data.iter().map(|v| v.filter(|v| v.is_finite())).collect();
    }
    let half = wma(data, (period / 2).max(1));
    let full = wma(data, period);
    let difference: Vec<_> = half
        .iter()
        .zip(full)
        .map(|(a, b)| Some(2.0 * (*a)? - b?))
        .collect();
    wma(&difference, ((period as f64).sqrt() as usize).max(1))
        .into_iter()
        .map(|v| v.filter(|v| v.is_finite()))
        .collect()
}

composite_stream!(
    Hma,
    use crate::stream::Wma;
    (data), (period: usize = 20 => DEFAULT_PERIOD), 1,
    {
        half: Wma = Wma::new((period / 2).max(1)),
        full: Wma = Wma::new(period),
        smooth: Wma = Wma::new(period.isqrt().max(1)),
        count: usize = 0
    },
    |s| {
        if s.period <= 1 { return data.filter(|p| s.period == 1 && p.is_finite()); }
        let pair = s.half.commit(data).zip(s.full.commit(data));
        s.count += 1;
        let diff = pair.filter(|_| s.count >= s.period).map(|(a,b)| 2. * a - b);
        s.smooth.commit(diff).filter(|v| v.is_finite())
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_hma() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let close = load_data_nullable(&path, "c");
            assert_indicator("hma", symbol, &hma(&close, 20));
        }
    }

    #[test]
    fn test_hma_window_boundaries() {
        let data = [Some(1.), None, Some(3.), Some(4.)];
        assert_eq!(hma(&[Some(f64::MAX)], 1), vec![Some(f64::MAX)]);
        assert_eq!(hma(&data, 0), vec![None; 4]);
        assert_eq!(hma(&data, 5), vec![None; 4]);
        assert_eq!(
            crate::round_vec(hma(&data, 2), 8),
            vec![None, None, None, Some(4.33333333)]
        );
    }
}
