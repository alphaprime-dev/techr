use super::Series;

pub fn pchan(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    period: usize,
) -> (Series, Series, Series) {
    let upper = pchan_upper(highs, lows, period);
    let lower = pchan_lower(highs, lows, period);
    let middle = upper
        .iter()
        .zip(&lower)
        .map(|(&h, &l)| Some((h? + l?) / 2.0))
        .collect();
    (upper, middle, lower)
}

pub fn pchan_upper(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    pchan_side::<true>(highs, lows, period)
}

pub fn pchan_lower(highs: &[Option<f64>], lows: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
    pchan_side::<false>(highs, lows, period)
}

fn pchan_side<const MAX: bool>(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let mut result = vec![None; highs.len()];
    let (data, other) = if MAX { (highs, lows) } else { (lows, highs) };
    if data.len() == other.len() && data.len() > period {
        crate::utils::for_each_extreme::<MAX>(
            &data[..data.len() - 1],
            other,
            period,
            |i, index| result[i + 1] = data[index],
        );
    }
    result
}

pub fn pchan_middle(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    let mut middle = pchan_upper(highs, lows, period);
    if highs.len() == lows.len() && lows.len() > period {
        crate::utils::for_each_extreme::<false>(
            &lows[..lows.len() - 1],
            highs,
            period,
            |i, index| {
                middle[i + 1] = middle[i + 1].zip(lows[index]).map(|(h, l)| (h + l) / 2.0);
            },
        );
    }
    middle
}

composite_stream!(
    Pchan,
    use super::super::momentum::RangeWindow;
    (highs, lows), (period: usize = 20 => DEFAULT_PERIOD), 3,
    { window: RangeWindow = RangeWindow::default(), previous: Option<(f64, f64)> = None },
    |s| {
        let prior = s.previous;
        s.previous = s.window.range(highs, lows, s.period);
        prior.map(|(h, l)| (Some(h), Some((h + l) / 2.), Some(l))).unwrap_or_default()
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_pchan() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let highs = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "h");
            let lows = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "l");
            let (upper, middle, lower) = pchan(&highs, &lows, 20);

            let expected_upper = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/pchan_upper_{}.json",
                symbol
            ));
            let expected_middle = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/pchan_middle_{}.json",
                symbol
            ));
            let expected_lower = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/pchan_lower_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(upper, 8),
                round_vec(expected_upper, 8),
                "PCHAN upper test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(middle, 8),
                round_vec(expected_middle, 8),
                "PCHAN middle test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(lower, 8),
                round_vec(expected_lower, 8),
                "PCHAN lower test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_pchan_gap_invalidates_prior_window_until_recovery() {
        let highs = vec![Some(3.0), Some(5.0), None, Some(9.0), Some(11.0)];
        let lows = vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0), Some(6.0)];

        let (upper, middle, lower) = pchan(&highs, &lows, 2);

        assert_eq!(upper, vec![None, None, Some(5.0), None, None]);
        assert_eq!(middle, vec![None, None, Some(3.0), None, None]);
        assert_eq!(pchan_middle(&highs, &lows, 2), middle);
        assert_eq!(lower, vec![None, None, Some(1.0), None, None]);
    }
}
