use super::{
    study::{studies, Line},
    FinitePrices, MaType,
};

/// Know Sure Thing with independent rate-of-change and signal smoothers.
pub fn kstext(
    data: &[Option<f64>],
    roc: [usize; 4],
    periods: [usize; 4],
    signal: usize,
    roc_ma: MaType,
    signal_ma: MaType,
) -> (Line, Line) {
    let [line, sig] = studies([data], |_, [data]| {
        data.kstext(roc, periods, signal, roc_ma, signal_ma)
    });
    (line, sig)
}

impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`kstext`].
    /// NaN represents unavailable values after intermediate overflow.
    pub fn kstext(
        &self,
        roc: [usize; 4],
        periods: [usize; 4],
        signal: usize,
        roc_ma: MaType,
        signal_ma: MaType,
    ) -> Option<([Vec<f64>; 2], usize)> {
        // Selectable moving averages have a smaller maximum period than KST's fixed SMA.
        if periods.into_iter().chain([signal]).any(|n| n > 10_000) {
            return None;
        }
        self.kst_impl(roc, periods, signal, roc_ma, signal_ma)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let c = load_data_nullable(&format!("../data/{symbol}.json"), "c");
            let scores = kstext(
                &c,
                [10, 15, 20, 30],
                [10, 10, 10, 15],
                9,
                MaType::Sma,
                MaType::Sma,
            );
            assert_indicator("kstext_kst", symbol, &scores.0);
            assert_indicator("kstext_kstsignal", symbol, &scores.1);
        }
    }

    #[test]
    fn follows_each_smoothers_first_valid_row() {
        let x = [Some(3.); 128];
        for code in 0..=16 {
            let ma = MaType::from_code(code).unwrap();
            for period in [1, 3, 10] {
                let smooth = ma.smooth(&x, period);
                let start = smooth.iter().position(Option::is_some).unwrap();
                let (line, signal) = kstext(&x, [1; 4], [period; 4], period, ma, ma);
                for values in [line, signal] {
                    assert_eq!(
                        values.iter().position(Option::is_some),
                        Some(1 + 2 * start),
                        "{ma:?} {period}"
                    );
                }
            }
        }
    }

    #[test]
    fn neutral_on_zero_range() {
        let x = [Some(0.); 68];
        let (a, b) = kstext(
            &x,
            [10, 15, 20, 30],
            [10, 10, 10, 15],
            9,
            MaType::Ema,
            MaType::Ema,
        );
        assert_eq!((a[52], b[52]), (Some(0.), Some(0.)));
    }

    #[test]
    fn rejects_smoothing_period_above_ten_thousand() {
        let prices = vec![Some(1.); 10_002];
        let periods = [10_001, 1, 1, 1];
        let (line, signal) = kstext(&prices, [1; 4], periods, 1, MaType::Sma, MaType::Sma);
        assert_eq!(line[10_001], None);
        assert_eq!(signal[10_001], None);
    }
}

composite_stream!(
    Kstext,
    use crate::MaType;
    (close),
    (roc: [usize; 4] = [10, 15, 20, 30] => DEFAULT_ROC,
     periods: [usize; 4] = [10, 10, 10, 15] => DEFAULT_PERIODS,
     signal_period: usize = 9 => DEFAULT_SIGNAL_PERIOD,
     roc_ma_type: MaType = MaType::Sma => DEFAULT_ROC_MA_TYPE,
     signal_ma_type: MaType = MaType::Sma => DEFAULT_SIGNAL_MA_TYPE), 2,
    {
        state: Option<super::super::kst::Curve> = super::super::kst::Curve::new(roc, periods, signal_period, roc_ma_type, signal_ma_type),
    },
    |s| {
        let Some(close) = close.filter(|x| x.is_finite()) else {
            s.reset();
            return (None, None);
        };
        if !(s
            .periods
            .into_iter()
            .chain([s.signal_period])
            .all(|n| n <= 10000))
        {
            return (None, None);
        }

        let Some(curve) = &mut s.state else {
            return (None, None);
        };
        curve.update(close)
    }
);
