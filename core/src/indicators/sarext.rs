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
        let mut state = Trail::default();
        state.next(high[0], low[0], start_value, offset, long, short);
        for i in 1..len_rows {
            out[i] = state.next(high[i], low[i], start_value, offset, long, short)?;
        }
        Some(([out], 1))
    }
}

#[derive(Default, Clone)]
struct Trail {
    previous: Option<[f64; 2]>,
    active: Option<(bool, f64, f64, f64)>,
}
impl Trail {
    fn next(
        &mut self,
        h: f64,
        l: f64,
        start_value: f64,
        offset: f64,
        long: [f64; 3],
        short: [f64; 3],
    ) -> Option<f64> {
        let mut prev = self.previous.replace([h, l])?;
        let (mut up, mut ep, mut sar, mut acc) = self.active.unwrap_or_else(|| {
            let up = if start_value == 0. {
                prev[1] - l <= (h - prev[0]).max(0.)
            } else {
                start_value > 0.
            };
            let ep = if up { h } else { l };
            let sar = if start_value == 0. {
                if up {
                    prev[1]
                } else {
                    prev[0]
                }
            } else {
                start_value.abs()
            };
            let params = [short, long];
            let acc = params[up as usize][0].min(params[up as usize][2]);

            prev = [h, l];
            (up, ep, sar, acc)
        });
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
        let value = if up { sar } else { -sar };
        sar = acc.mul_add(ep - sar, sar);
        sar = if up { sar.min(lo) } else { sar.max(hi) };

        self.active = Some((up, ep, sar, acc));
        (!value.is_nan()).then_some(value)
    }
}

composite_stream!(
    Sarext,
    use super::Trail;
    (high, low),
    (start_value: f64 = 0.0 => DEFAULT_START_VALUE,
     offset_on_reverse: f64 = 0.0 => DEFAULT_OFFSET_ON_REVERSE,
     long: [f64; 3] = [0.02, 0.02, 0.2] => DEFAULT_LONG,
     short: [f64; 3] = [0.02, 0.02, 0.2] => DEFAULT_SHORT), 1,
    { trail: Trail = Trail::default() },
    |s| {
        let Some((h, l)) = high
            .zip(low)
            .filter(|(h, l)| h.is_finite() && l.is_finite())
        else {
            s.reset();
            return None;
        };
        if !(-3e37..=3e37).contains(&s.start_value)
            || s.long
                .into_iter()
                .chain(s.short)
                .chain([s.offset_on_reverse])
                .any(|v| !(0.0..=3e37).contains(&v))
        {
            return None;
        }
        s.trail
            .next(h, l, s.start_value, s.offset_on_reverse, s.long, s.short)
    }
);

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
