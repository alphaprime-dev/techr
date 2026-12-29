use super::Series;
use crate::utils::{forward_shift, rolling_midpoint};

fn leading_span_a_from_lines(
    conversion_line: &[Option<f64>],
    base_line: &[Option<f64>],
    base_line_period: usize,
) -> Vec<Option<f64>> {
    let span = conversion_line
        .iter()
        .zip(base_line.iter())
        .map(|(conversion, base)| match (conversion, base) {
            (Some(conversion), Some(base)) => {
                Some((conversion + base) / 2.0).filter(|value| *value != 0.0)
            }
            _ => None,
        })
        .collect::<Vec<_>>();

    forward_shift(span, base_line_period)
}

pub fn ichimoku_conversion_line(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    ichimoku_conversion_line_for_base(highs, lows, period, None)
}

pub fn ichimoku_conversion_line_for_base(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    period: usize,
    base_line_period: Option<usize>,
) -> Vec<Option<f64>> {
    if base_line_period.is_some_and(|base| base <= 1 || highs.len() < base) {
        return vec![None; highs.len()];
    }
    visible_line(rolling_midpoint(highs, lows, period))
}

pub fn ichimoku_base_line(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    period: usize,
) -> Vec<Option<f64>> {
    if period <= 1 {
        return vec![None; highs.len()];
    }
    visible_line(rolling_midpoint(highs, lows, period))
}

fn visible_line(mut values: Vec<Option<f64>>) -> Vec<Option<f64>> {
    for value in &mut values {
        *value = value.filter(|value| *value != 0.0);
    }
    values
}

pub fn ichimoku_lagging_span(closes: &[Option<f64>], base_line_period: usize) -> Vec<Option<f64>> {
    let len = closes.len();
    let mut lagging_span = vec![None; len];

    if base_line_period <= 1 || len < base_line_period {
        return lagging_span;
    }

    for i in (base_line_period - 1)..len {
        lagging_span[i + 1 - base_line_period] = closes[i];
    }

    lagging_span
}

pub fn ichimoku_leading_span_a(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    conversion_line_period: usize,
    base_line_period: usize,
) -> Vec<Option<f64>> {
    if base_line_period == 0 {
        return vec![None; highs.len()];
    }

    let conversion_line = rolling_midpoint(highs, lows, conversion_line_period);
    let base_line = rolling_midpoint(highs, lows, base_line_period);
    leading_span_a_from_lines(&conversion_line, &base_line, base_line_period)
}

pub fn ichimoku_leading_span_b(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    period: usize,
    base_line_period: usize,
) -> Vec<Option<f64>> {
    if base_line_period == 0 || highs.len() < base_line_period {
        return vec![None; highs.len()];
    }
    forward_shift(
        visible_line(rolling_midpoint(highs, lows, period)),
        base_line_period,
    )
}

pub fn ichimoku(
    highs: &[Option<f64>],
    lows: &[Option<f64>],
    closes: &[Option<f64>],
    conversion_line_period: usize,
    base_line_period: usize,
    leading_span_b_period: usize,
) -> (
    Series, // Conversion line
    Series, // Base line
    Series, // Lagging span
    Series, // Leading span A
    Series, // Leading span B
) {
    let len = highs.len();
    if len != lows.len() || len != closes.len() || base_line_period == 0 || len < base_line_period {
        return (
            vec![None; len],
            vec![None; len],
            vec![None; len],
            vec![None; len],
            vec![None; len],
        );
    }

    let conversion_line = rolling_midpoint(highs, lows, conversion_line_period);
    let base_line = rolling_midpoint(highs, lows, base_line_period);
    let leading_span_a = leading_span_a_from_lines(&conversion_line, &base_line, base_line_period);
    let (conversion_line, base_line) = if base_line_period == 1 {
        (vec![None; len], vec![None; len])
    } else {
        (visible_line(conversion_line), visible_line(base_line))
    };
    let lagging_span = ichimoku_lagging_span(closes, base_line_period);
    let leading_span_b =
        ichimoku_leading_span_b(highs, lows, leading_span_b_period, base_line_period);

    (
        conversion_line,
        base_line,
        lagging_span,
        leading_span_a,
        leading_span_b,
    )
}

pub mod stream {
    use super::Series;

    type Point = (
        Option<f64>,
        Option<f64>,
        Option<f64>,
        Option<f64>,
        Option<f64>,
    );

    #[derive(Clone)]
    pub struct Ichimoku {
        conversion: usize,
        base: usize,
        span: usize,
        highs: Series,
        lows: Series,
    }

    impl Default for Ichimoku {
        fn default() -> Self {
            Self::new(
                Self::DEFAULT_CONVERSION_LINE_PERIOD,
                Self::DEFAULT_BASE_LINE_PERIOD,
                Self::DEFAULT_LEADING_SPAN_B_PERIOD,
            )
        }
    }

    impl Ichimoku {
        pub const DEFAULT_CONVERSION_LINE_PERIOD: usize = 9;
        pub const DEFAULT_BASE_LINE_PERIOD: usize = 26;
        pub const DEFAULT_LEADING_SPAN_B_PERIOD: usize = 52;

        pub fn new(conversion: usize, base: usize, span: usize) -> Self {
            Self {
                conversion,
                base,
                span,
                highs: vec![],
                lows: vec![],
            }
        }

        /// Bars to subtract for the lagging span and add for the two leading spans.
        pub fn displacement(&self) -> usize {
            self.base.saturating_sub(1)
        }

        pub fn initialize(
            &mut self,
            high: &[Option<f64>],
            low: &[Option<f64>],
            close: &[Option<f64>],
        ) -> (Series, Series, Series, Series, Series) {
            self.reset();
            if high.len() == low.len() && high.len() == close.len() {
                let start = high.len().saturating_sub(self.lookback());
                self.highs.extend_from_slice(&high[start..]);
                self.lows.extend_from_slice(&low[start..]);
            }
            super::ichimoku(high, low, close, self.conversion, self.base, self.span)
        }

        pub fn preview(
            &self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
        ) -> Point {
            self.clone().commit(high, low, close)
        }

        /// Return newly computed points at their respective chart offsets.
        pub fn commit(
            &mut self,
            high: impl Into<Option<f64>>,
            low: impl Into<Option<f64>>,
            close: impl Into<Option<f64>>,
        ) -> Point {
            self.highs.push(high.into());
            self.lows.push(low.into());
            if self.highs.len() > self.lookback() {
                self.highs.remove(0);
                self.lows.remove(0);
            }
            if self.base == 0 || self.highs.len() < self.base {
                return Point::default();
            }
            let conversion = self.midpoint(self.conversion);
            let base = self.midpoint(self.base);
            let a = conversion
                .zip(base)
                .map(|(c, b)| (c + b) / 2.)
                .filter(|v| *v != 0.);
            let b = self.midpoint(self.span).filter(|v| *v != 0.);
            if self.base == 1 {
                return (None, None, None, a, b);
            }
            (
                conversion.filter(|v| *v != 0.),
                base.filter(|v| *v != 0.),
                close.into(),
                a,
                b,
            )
        }

        pub fn reset(&mut self) {
            self.highs.clear();
            self.lows.clear();
        }

        fn lookback(&self) -> usize {
            self.base.max(self.span).max(self.conversion)
        }

        fn midpoint(&self, period: usize) -> Option<f64> {
            let start = self.highs.len().checked_sub(period)?;
            let h = self.highs[start..]
                .iter()
                .try_fold(f64::NEG_INFINITY, |max, &v| Some(max.max(v?)))?;
            let l = self.lows[start..]
                .iter()
                .try_fold(f64::INFINITY, |min, &v| Some(min.min(v?)))?;
            (period > 0).then_some((h + l) / 2.)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{round_vec, testutils};

    #[test]
    fn test_ichimoku() {
        let test_cases = vec!["005930", "TSLA"];
        for symbol in test_cases {
            let high = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "h");
            let low = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "l");
            let close = testutils::load_data_nullable(&format!("../data/{}.json", symbol), "c");

            let (conversion_line, base_line, lagging_span, leading_span_a, leading_span_b) =
                ichimoku(&high, &low, &close, 9, 26, 52);

            let expected_conversion_line = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/ichimoku_conversion_line_{}.json",
                symbol
            ));
            let expected_base_line = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/ichimoku_base_line_{}.json",
                symbol
            ));
            let expected_lagging_span = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/ichimoku_lagging_span_{}.json",
                symbol
            ));
            let expected_leading_span_a = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/ichimoku_leading_span_a_{}.json",
                symbol
            ));
            let expected_leading_span_b = testutils::load_expected::<Option<f64>>(&format!(
                "../data/expected/ichimoku_leading_span_b_{}.json",
                symbol
            ));

            assert_eq!(
                round_vec(conversion_line, 8),
                round_vec(expected_conversion_line, 8),
                "Ichimoku conversion line test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(base_line, 8),
                round_vec(expected_base_line, 8),
                "Ichimoku base line test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(lagging_span, 8),
                round_vec(expected_lagging_span, 8),
                "Ichimoku lagging span test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(leading_span_a, 8),
                round_vec(expected_leading_span_a, 8),
                "Ichimoku leading span A test failed for symbol {}.",
                symbol
            );
            assert_eq!(
                round_vec(leading_span_b, 8),
                round_vec(expected_leading_span_b, 8),
                "Ichimoku leading span B test failed for symbol {}.",
                symbol
            );
        }
    }

    #[test]
    fn test_ichimoku_zero_base_period_keeps_all_lines_aligned() {
        let prices = [Some(1.0), Some(2.0)];
        let missing = vec![None; prices.len()];

        assert_eq!(ichimoku_leading_span_a(&prices, &prices, 1, 0), missing);
        assert_eq!(
            ichimoku(&prices, &prices, &prices, 1, 0, 2),
            (
                missing.clone(),
                missing.clone(),
                missing.clone(),
                missing.clone(),
                missing
            )
        );
    }

    #[test]
    fn test_ichimoku_gap_invalidates_extrema_windows_and_preserves_lagging_alignment() {
        let highs = vec![Some(5.0), Some(7.0), None, Some(10.0), Some(12.0)];
        let lows = vec![Some(1.0), Some(3.0), None, Some(6.0), Some(8.0)];
        let closes = vec![Some(4.0), Some(5.0), None, Some(8.0), Some(11.0)];

        let (conversion, base, lagging, leading_a, leading_b) =
            ichimoku(&highs, &lows, &closes, 2, 2, 2);

        assert_eq!(conversion, vec![None, Some(4.0), None, None, Some(9.0)]);
        assert_eq!(base, vec![None, Some(4.0), None, None, Some(9.0)]);
        assert_eq!(lagging, vec![Some(5.0), None, Some(8.0), Some(11.0), None]);
        assert_eq!(
            leading_a,
            vec![None, None, Some(4.0), None, None, Some(9.0)]
        );
        assert_eq!(
            leading_b,
            vec![None, None, Some(4.0), None, None, Some(9.0)]
        );
    }
}
