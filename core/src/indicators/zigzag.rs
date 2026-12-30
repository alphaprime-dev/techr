use super::{
    study::{studies, Line},
    FinitePrices,
};

/// Current ZigZag pivot, direction and absolute pivot row index.
pub fn zigzag(
    high: &[Option<f64>],
    low: &[Option<f64>],
    sensitivity: f64,
    min_trend_length: usize,
) -> (Line, Line, Line) {
    let [pivots, trends, indices] = studies([high, low], |offset, [h, l]| {
        let (mut lines, warmup) = h.zigzag(&l, sensitivity, min_trend_length)?;
        if offset > 0 {
            for index in &mut lines[2][warmup..] {
                *index += offset as f64;
            }
        }
        Some((lines, warmup))
    });
    (pivots, trends, indices)
}

impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`zigzag`].
    pub fn zigzag(
        &self,
        low: &Self,
        sensitivity: f64,
        min_trend_length: usize,
    ) -> Option<([Vec<f64>; 3], usize)> {
        let high = self.0;
        let low = low.0;
        if low.len() != high.len() {
            return None;
        }
        if !((0.0..=100.).contains(&sensitivity) && (1..=100000).contains(&min_trend_length)) {
            return None;
        }
        let len_rows = high.len();
        if len_rows < min_trend_length + 1 {
            return None;
        }
        let mut pivots = vec![0.; len_rows];
        let mut trends = vec![0.; len_rows];
        let mut indices = vec![0.; len_rows];
        let (mut up, mut pivot, mut index) = (false, low[0], 0);
        let fraction = sensitivity / 100.;
        for i in 1..len_rows {
            let (h, l) = (high[i], low[i]);
            let flip = i - index >= min_trend_length
                && if up {
                    l <= pivot * (1. - fraction)
                } else {
                    h >= pivot * (1. + fraction)
                };
            if flip {
                up = !up;
            }
            if flip || if up { h >= pivot } else { l <= pivot } {
                pivot = if up { h } else { l };
                index = i;
            }
            if i >= min_trend_length {
                pivots[i] = pivot;
                trends[i] = if up { 1. } else { -1. };
                indices[i] = index as f64;
            }
        }
        Some(([pivots, trends, indices], min_trend_length))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_expected_market_values() {
        for symbol in ["TSLA", "005930"] {
            let load = |field: &str| load_data_nullable(&format!("../data/{symbol}.json"), field);
            let h = load("h");
            let l = load("l");
            let scores = zigzag(&h, &l, 5.0, 1);
            assert_indicator("zigzag_zigzag", symbol, &scores.0);
            assert_indicator("zigzag_trend", symbol, &scores.1);
            assert_indicator("zigzag_pivotidx", symbol, &scores.2);
        }
    }

    #[test]
    fn preserves_absolute_pivot_positions() {
        let h = [None, Some(10.), Some(12.)];
        let l = [None, Some(8.), Some(9.)];
        let (p, d, index) = zigzag(&h, &l, 5., 1);
        assert_eq!((p[2], d[2], index[2]), (Some(12.), Some(1.), Some(2.)));
    }
}
