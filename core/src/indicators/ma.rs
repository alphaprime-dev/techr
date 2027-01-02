use super::*;

/// Moving average selectors in numeric order (0 through 16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaType {
    Sma,
    Ema,
    Wma,
    Dema,
    Tema,
    Trima,
    Kama,
    Mama,
    T3,
    Hma,
    Identity,
    Default,
    Zlema,
    Rma,
    Vidya,
    Alma,
    Ssf,
}

impl MaType {
    /// Decode a moving average selector.
    pub fn from_code(code: u8) -> Option<Self> {
        use MaType::*;
        [
            Sma, Ema, Wma, Dema, Tema, Trima, Kama, Mama, T3, Hma, Identity, Default, Zlema, Rma,
            Vidya, Alma, Ssf,
        ]
        .get(code as usize)
        .copied()
    }

    pub(super) fn apply(self, data: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
        match self {
            Self::Sma | Self::Default => sma(data, period),
            Self::Ema => ema(data, period),
            Self::Wma => wma(data, period),
            Self::Dema => dema(data, period),
            Self::Tema => tema(data, period),
            Self::Trima => trima(data, period),
            Self::Kama => kama(data, period),
            Self::Mama => mama(data, 0.5, 0.05).0,
            Self::T3 => t3(data, period, 0.7),
            Self::Hma => hma(data, period),
            Self::Identity => data.to_vec(),
            Self::Zlema => zlema(data, period),
            Self::Rma => rma(data, period),
            Self::Vidya => super::vidya::vidya_values(
                data,
                period,
                (period.saturating_mul(3).saturating_add(2)) / 4,
            ),
            Self::Alma => alma(data, period, 6., 0.85),
            Self::Ssf => ssf(data, period),
        }
    }

    pub(super) fn smooth(self, x: &[Option<f64>], period: usize) -> Vec<Option<f64>> {
        if period == 1 {
            x.to_vec()
        } else {
            self.apply(x, period)
        }
    }

    pub(super) fn lookback(self, n: usize) -> usize {
        if n == 1 {
            return 0;
        }
        match self {
            MaType::Dema => 2 * (n - 1),
            MaType::Tema => 3 * (n - 1),
            MaType::T3 => 6 * (n - 1),
            MaType::Kama => n,
            MaType::Mama => 32,
            MaType::Hma => n + n.isqrt() - 2,
            MaType::Identity => 0,
            MaType::Zlema => n - 1 + (n - 1) / 2,
            MaType::Vidya => (3 * n + 2) / 4,
            MaType::Ssf => (n - 1).max(3),
            MaType::Sma
            | MaType::Default
            | MaType::Ema
            | MaType::Wma
            | MaType::Trima
            | MaType::Rma
            | MaType::Alma => n - 1,
        }
    }

    pub(super) fn aligned(
        self,
        data: &[Option<f64>],
        period: usize,
        first: usize,
    ) -> (Vec<Option<f64>>, usize) {
        let back = self.lookback(period);
        let offset = first.saturating_sub(back);
        (self.smooth(&data[offset..], period), offset)
    }
}

/// Moving average selected by TA-Lib type, with period one returning the price.
pub fn ma(data: &[Option<f64>], period: usize, kind: MaType) -> Vec<Option<f64>> {
    if !(1..=10000).contains(&period) {
        return vec![None; data.len()];
    }
    if period > 1 && data.iter().all(|v| v.is_none_or(f64::is_finite)) {
        return kind.apply(data, period);
    }
    let x: Vec<Option<f64>> = data.iter().map(|v| v.filter(|p| p.is_finite())).collect();
    if period == 1 || kind == MaType::Identity {
        return x;
    }
    kind.apply(&x, period)
}

// WMA caps its period at available history, so prior previews cannot
// replace the warm-up rows produced by the batch function.
composite_stream!(
    Ma, batch ma;
    use super::super::momentum::Smoother;
    use crate::MaType;
    (data),
    (period: usize = 30 => DEFAULT_PERIOD, ma_type: MaType = MaType::Sma => DEFAULT_MA_TYPE), 1,
    {
        average: Option<Smoother> = (1..=10000).contains(&period).then(|| Smoother::new(ma_type, period))
    },
    |s| {
        s.average.as_mut()?.update(data.filter(|v| v.is_finite()))
    }
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let c = load_data_nullable(&path, "c");
            assert_indicator("ma", symbol, &ma(&c, 30, MaType::Sma));
        }
    }

    #[test]
    fn lookback_matches_first_valid_average() {
        let data = [Some(10.); 128];
        for code in 0..=16 {
            let kind = MaType::from_code(code).unwrap();
            for period in [1, 2, 3, 4, 7, 10, 14] {
                let values = ma(&data, period, kind);
                assert_eq!(
                    values.iter().position(Option::is_some),
                    Some(kind.lookback(period)),
                    "{kind:?} {period}"
                );
            }
        }
    }

    #[test]
    fn selected_averages_preserve_warmup_and_gap_behavior() {
        let mut prices: Vec<_> = (0..160).map(|i| Some(((i * 7) % 23) as f64)).collect();
        prices[47] = None;
        prices[88] = Some(f64::INFINITY);
        for code in 0..=16 {
            let kind = MaType::from_code(code).unwrap();
            for period in [1, 2, 7] {
                let mut state = stream::Ma::new(period, kind);
                let expected = ma(&prices, period, kind);
                assert_eq!(
                    state.initialize(&prices[..36]),
                    expected[..36],
                    "{kind:?} {period}"
                );
                for i in 36..prices.len() {
                    assert_eq!(
                        state.preview(prices[i]),
                        expected[i],
                        "{kind:?} {period} at {i}"
                    );
                    assert_eq!(
                        state.commit(prices[i]),
                        expected[i],
                        "{kind:?} {period} at {i}"
                    );
                }
            }
        }
    }

    #[test]
    fn ma_period_one_preserves_gaps_and_zeros() {
        let x = [Some(0.), None, Some(1.)];
        assert_eq!(ma(&x, 1, MaType::Tema), x);
    }
}
