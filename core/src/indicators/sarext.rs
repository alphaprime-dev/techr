use super::{
    study::{studies, Line},
    FinitePrices,
};

/// Signed extended parabolic SAR. Each side specifies initial, step and maximum acceleration.
pub fn sarext(
    high: &[Option<f64>],
    low: &[Option<f64>],
    start_value: f64,
    offset: f64,
    long: [f64; 3],
    short: [f64; 3],
) -> Line {
    let [out] = studies([high, low], |_, [high, low]| {
        high.sarext(&low, start_value, offset, long, short)
    });
    out
}

impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`sarext`].
    pub fn sarext(
        &self,
        low: &Self,
        start_value: f64,
        offset: f64,
        long: [f64; 3],
        short: [f64; 3],
    ) -> Option<([Vec<f64>; 1], usize)> {
        let high = self.0;
        let low = low.0;
        if low.len() != high.len() {
            return None;
        }
        if !(-3e37..=3e37).contains(&start_value)
            || long
                .into_iter()
                .chain(short)
                .chain([offset])
                .any(|v| !(0.0..=3e37).contains(&v))
        {
            return None;
        }
        let len_rows = high.len();
        if len_rows < 2 {
            return None;
        }
        let mut out = vec![0.; len_rows];
        let mut up = if start_value == 0. {
            low[0] - low[1] <= (high[1] - high[0]).max(0.)
        } else {
            start_value > 0.
        };
        let mut ep = if up { high[1] } else { low[1] };
        let mut sar = if start_value == 0. {
            if up {
                low[0]
            } else {
                high[0]
            }
        } else {
            start_value.abs()
        };
        let params = [short, long];
        let mut acc = params[up as usize][0].min(params[up as usize][2]);
        let mut prev = [high[1], low[1]];
        for i in 1..len_rows {
            let (h, l) = (high[i], low[i]);
            let hi = h.max(prev[0]);
            let lo = l.min(prev[1]);
            if up && l <= sar {
                up = false;
                sar = ep.max(hi);
                sar += sar * offset;
                ep = l;
                acc = short[0].min(short[2]);
            } else if !up && h >= sar {
                up = true;
                sar = ep.min(lo);
                sar -= sar * offset;
                ep = h;
                acc = long[0].min(long[2]);
            } else if up && h > ep {
                ep = h;
                acc = (acc + long[1]).min(long[2]);
            } else if !up && l < ep {
                ep = l;
                acc = (acc + short[1]).min(short[2]);
            }
            out[i] = if up { sar } else { -sar };
            sar = acc.mul_add(ep - sar, sar);
            sar = if up { sar.min(lo) } else { sar.max(hi) };
            prev = [h, l];
        }
        Some(([out], 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_market_prices() {
        for symbol in ["TSLA", "005930"] {
            let load = |field: &str| load_data_nullable(&format!("../data/{symbol}.json"), field);
            let h = load("h");
            let l = load("l");
            let scores = sarext(&h, &l, 0.0, 0.0, [0.02, 0.02, 0.2], [0.02, 0.02, 0.2]);
            assert_indicator("sarext", symbol, &scores);
        }
    }

    #[test]
    fn rising_highs_reverse_short_stops() {
        let h = [None, Some(10.), Some(12.)];
        let l = [None, Some(8.), Some(9.)];
        assert_eq!(
            sarext(&h, &l, -11., 0., [0.02, 0.02, 0.2], [0.02, 0.02, 0.2])[2],
            Some(9.)
        );
    }

    #[test]
    fn sarext_stays_long_when_the_low_is_one_ulp_above_the_stop() {
        let h = [2., 8., 9.].map(Some);
        let l = [1., 7., 1.1400000000000001].map(Some);
        let side = [0.02, 0.02, 0.2];
        assert_eq!(
            sarext(&h, &l, 0., 0., side, side),
            [None, Some(1.), Some(1.14)]
        );
    }
}
