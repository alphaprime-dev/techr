use super::*;

/// Moving average selectors in TA-Lib code order (0 through 16).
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
    /// Decode a TA-Lib moving average selector.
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
}
