use crate::indicators::rsi::rsi_line;
use crate::utils::{rolling_max_min, rolling_mean_strict};

const FLAT_RANGE_RELATIVE_TOLERANCE: f64 = 1e-14;

pub fn stochrsi(
    closes: &[Option<f64>],
    period_rsi: usize,
    period_k: usize,
    period_d: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    let percent_k = stochrsi_percent_k(closes, period_rsi, period_k);
    let percent_d = if period_d == 1 {
        percent_k.clone()
    } else {
        rolling_mean_strict(&percent_k, period_d)
    };
    (percent_k, percent_d)
}

pub fn stochrsi_percent_k(
    closes: &[Option<f64>],
    period_rsi: usize,
    period_k: usize,
) -> Vec<Option<f64>> {
    let len = closes.len();
    let mut percent_k = vec![None; len];

    if len < period_rsi + period_k || period_rsi <= 1 || period_k <= 1 {
        return percent_k;
    }

    let rsi_values = rsi_line(closes, period_rsi);
    let (rolling_max, rolling_min) = rolling_max_min(&rsi_values, &rsi_values, period_k);

    for i in (period_rsi + period_k - 1)..len {
        let (Some(rsi), Some(rsi_max), Some(rsi_min)) =
            (rsi_values[i], rolling_max[i], rolling_min[i])
        else {
            continue;
        };

        let range = rsi_max - rsi_min;
        percent_k[i] = if range <= FLAT_RANGE_RELATIVE_TOLERANCE * (rsi_max.abs() + rsi_min.abs()) {
            None
        } else {
            Some(((rsi - rsi_min) / range) * 100.0)
        };
    }

    percent_k
}

composite_stream!(
    Stochrsi,
    use super::super::momentum::RangeWindow;
    use super::super::stochs::StrictMean;
    use crate::stream::Rsi;
    (closes),
    (period_rsi: usize = 14 => DEFAULT_PERIOD_RSI, period_k: usize = 5 => DEFAULT_PERIOD_K, period_d: usize = 3 => DEFAULT_PERIOD_D),
    2,
    {
        rsi: Rsi = Rsi::new(period_rsi,1),
        window: RangeWindow = RangeWindow::default(),
        mean: StrictMean = StrictMean::default(),
    },
    |s| {
        if s.period_k <= 1 || s.period_rsi <= 1 {
            return (None, None);
        }
        let v = s.rsi.commit(closes).0;
        let k = (|| {
            let (hi, lo) = s.window.range(v, v, s.period_k)?;
            if hi - lo <= super::FLAT_RANGE_RELATIVE_TOLERANCE * (hi.abs() + lo.abs()) {
                return None;
            }
            Some((v? - lo) / (hi - lo) * 100.)
        })();
        (k, s.mean.update(k, s.period_d))
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils;
    use crate::utils::round_vec;

    #[test]
    fn test_stochrsi() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let closes = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");

            let (percent_k, percent_d) = stochrsi(&closes, 14, 14, 3);

            let expected_k = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/stochrsi_K_{}.json",
                symbol
            ));
            let expected_d = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/stochrsi_D_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(percent_k, 4),
                round_vec(expected_k, 4),
                "StochRSI %K test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(percent_d, 4),
                round_vec(expected_d, 4),
                "StochRSI %D test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_stochrsi_gap_requires_full_valid_rsi_windows_to_resume() {
        let closes = vec![
            Some(1.0),
            Some(2.0),
            Some(3.0),
            Some(2.0),
            None,
            Some(4.0),
            Some(5.0),
            Some(6.0),
            Some(7.0),
        ];

        let (percent_k, percent_d) = stochrsi(&closes, 3, 2, 2);

        assert_eq!(
            round_vec(percent_k, 8),
            round_vec(
                vec![
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    Some(100.0),
                    Some(100.0)
                ],
                8
            )
        );
        assert_eq!(
            round_vec(percent_d, 8),
            round_vec(
                vec![None, None, None, None, None, None, None, None, Some(100.0)],
                8
            )
        );
    }
}
