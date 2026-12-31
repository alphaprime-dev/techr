/// Volume-weighted mean over complete windows; zero total volume is unavailable.
pub fn vwma(data: &[Option<f64>], volume: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    let mut result = vec![None; data.len()];
    if period == 0 || period > data.len() || data.len() != volume.len() {
        return result;
    }
    crate::utils::for_each_rolling_block(
        data.len(),
        period,
        |i| term(data[i], volume[i]),
        |(a, b), (c, d)| (a + c, b + d),
        |i, (weighted, total)| result[i] = (total > 0.0).then(|| weighted / total),
    );
    result
}

fn term(price: Option<f64>, volume: Option<f64>) -> Option<(f64, f64)> {
    let (p, v) = price.zip(volume)?;
    (p.is_finite() && v.is_finite() && v >= 0.0).then_some((p * v, v))
}

composite_stream!(
    Vwma,
    use super::super::statistics::Block;
    (data, volume), (period: usize = 20 => DEFAULT_PERIOD), 1,
    {
        window: Block<(f64, f64)> = Block::default(),
    },
    |s| {
        let term = super::term(data, volume);
        let (weighted, total) = s.window.update(s.period, term, |(a, b), (c, d)| (a + c, b + d))?;
        (total > 0.).then(|| weighted / total)
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn test_vwma() {
        for symbol in ["005930", "TSLA"] {
            let path = format!("../data/{symbol}.json");
            let close = load_data_nullable(&path, "c");
            let volume = load_data_nullable(&path, "v");
            assert_indicator("vwma", symbol, &vwma(&close, &volume, 20));
        }
    }

    #[test]
    fn test_vwma_requires_complete_windows_and_positive_total_volume() {
        let data = [Some(1.), Some(f64::NAN), Some(3.), Some(5.)];
        assert_eq!(
            vwma(&data, &[Some(1.); 4], 2),
            vec![None, None, None, Some(4.)]
        );
        assert_eq!(vwma(&data, &[Some(0.); 4], 2), vec![None; 4]);
        assert_eq!(vwma(&data, &[], 2), vec![None; 4]);
    }

    #[test]
    fn test_vwma_expired_large_volume_leaves_no_residual_weight() {
        let prices = [10., 20., 30., 40., 50.].map(Some);
        let volumes = [1e20, 1., 0., 0., 2.].map(Some);
        assert_eq!(
            vwma(&prices, &volumes, 2),
            vec![None, Some(10.), Some(20.), None, Some(50.)]
        );
    }
}
