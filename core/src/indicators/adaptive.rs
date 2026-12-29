use super::FinitePrices;
use crate::utils::for_each_rolling_block;
type Line = Vec<Option<f64>>;

/// Split nullable inputs into aligned runs and scatter dense results back into the original rows.
pub(super) fn studies<const N: usize, const M: usize>(
    inputs: [&[Option<f64>]; N],
    compute: impl Fn(usize, [FinitePrices<'_>; N]) -> Option<([Vec<f64>; M], usize)>,
) -> [Line; M] {
    let len = inputs[0].len();
    if inputs.iter().any(|x| x.len() != len) {
        return std::array::from_fn(|_| vec![None; len]);
    }
    let mut out: [Line; M] = std::array::from_fn(|_| Vec::with_capacity(len));
    let mut cols: [Vec<f64>; N] = std::array::from_fn(|_| Vec::with_capacity(len));
    let mut start = 0;
    for i in 0..=len {
        if i < len {
            let row = inputs.map(|x| x[i].unwrap_or(f64::NAN));
            if row.iter().all(|v| v.is_finite()) {
                for (col, value) in cols.iter_mut().zip(row) {
                    col.push(value);
                }
                continue;
            }
        }
        if i > start {
            if let Some((values, warmup)) = compute(start, cols.each_ref().map(|x| FinitePrices(x)))
            {
                for (dst, src) in out.iter_mut().zip(values) {
                    dst.resize(start + warmup, None);
                    dst.extend(
                        src[warmup..]
                            .iter()
                            .copied()
                            .map(|v| (!v.is_nan()).then_some(v)),
                    );
                }
            }
            for col in &mut cols {
                col.clear();
            }
        }
        start = i + 1;
    }
    for col in &mut out {
        col.resize(len, None);
    }
    out
}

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

/// Fractal adaptive moving average of the midpoint over an even period.
pub fn frama(high: &[Option<f64>], low: &[Option<f64>], period: usize) -> Line {
    let [out] = studies([high, low], |_, [high, low]| high.frama(&low, period));
    out
}
impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`frama`].
    pub fn frama(&self, low: &Self, period: usize) -> Option<([Vec<f64>; 1], usize)> {
        let high = self.0;
        let low = low.0;
        if low.len() != high.len() {
            return None;
        }
        if !period.is_multiple_of(2) || !(2..=100000).contains(&period) {
            return None;
        }
        let len_rows = high.len();
        if len_rows < period + 1 {
            return None;
        }
        let mut out = vec![0.; len_rows];
        let half = period / 2;
        // The range and smoothing coefficient are independent of the previous average.
        // Compute overlapping windows in parallel, then apply the recurrence in order.
        let coefficients = |offset: usize, dst: &mut [f64]| {
            let mut history = vec![[0.; 2]; half];
            for_each_rolling_block(
                dst.len() + period,
                half,
                |i| Some([high[i + offset], low[i + offset]]),
                |a, b| [a[0].max(b[0]), a[1].min(b[1])],
                |i, [h, l]| {
                    let [ph, pl] = std::mem::replace(&mut history[i % half], [h, l]);
                    if i < period {
                        return;
                    }
                    let (a, b, r) = (h - l, ph - pl, h.max(ph) - l.min(pl));
                    dst[i - period] = if a > 0. && b > 0. && a + b > r {
                        (-4.6 / std::f64::consts::LN_2 * ((a + b) / r).ln()).exp()
                    } else {
                        1.
                    };
                },
            );
        };
        #[cfg(feature = "parallel")]
        if let Some(chunk) = crate::utils::parallel_chunk_size(len_rows - period, period) {
            use rayon::prelude::*;
            out[period..]
                .par_chunks_mut(chunk)
                .enumerate()
                .for_each(|(i, rows)| coefficients(i * chunk, rows));
        } else {
            coefficients(0, &mut out[period..]);
        }
        #[cfg(not(feature = "parallel"))]
        coefficients(0, &mut out[period..]);
        let mut avg = (high[period - 1] + low[period - 1]) / 2.;
        for i in period..len_rows {
            let alpha = out[i];
            let price = (high[i] + low[i]) / 2.;
            avg = if alpha == 1. {
                price
            } else {
                (1. - alpha).mul_add(avg, alpha * price)
            };
            out[i] = avg;
        }
        Some(([out], period))
    }
}

/// Williams Alligator jaw, teeth and lips in calculation order, before chart shifts.
pub fn alligator(
    high: &[Option<f64>],
    low: &[Option<f64>],
    periods: [usize; 3],
) -> (Line, Line, Line) {
    let [jaw, teeth, lips] = studies([high, low], |_, [high, low]| high.alligator(&low, periods));
    (jaw, teeth, lips)
}
impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`alligator`].
    pub fn alligator(&self, low: &Self, periods: [usize; 3]) -> Option<([Vec<f64>; 3], usize)> {
        let high = self.0;
        let low = low.0;
        if low.len() != high.len() {
            return None;
        }
        if !(periods.iter().all(|p| (1..=100000).contains(p))) {
            return None;
        }
        let len = *periods.iter().max().unwrap();
        let len_rows = high.len();
        if len_rows < len {
            return None;
        }
        let mut jaw = vec![0.; len_rows];
        let mut teeth = vec![0.; len_rows];
        let mut lips = vec![0.; len_rows];
        let [a, b, c] = averages(high, low, len - 1, periods, [0; 3]);
        for (j, ((u, v), w)) in a.zip(b).zip(c).enumerate() {
            let i = len - 1 + j;
            jaw[i] = u;
            teeth[i] = v;
            lips[i] = w;
        }
        Some(([jaw, teeth, lips], len - 1))
    }
}

/// Gator upper and lower histogram distances for displaced Alligator lines.
pub fn gator(
    high: &[Option<f64>],
    low: &[Option<f64>],
    periods: [usize; 3],
    shifts: [usize; 3],
) -> (Line, Line) {
    let [top, bottom] = studies([high, low], |_, [high, low]| {
        high.gator(&low, periods, shifts)
    });
    (top, bottom)
}
impl FinitePrices<'_> {
    /// Return the dense outputs and common warm-up length for [`gator`].
    pub fn gator(
        &self,
        low: &Self,
        periods: [usize; 3],
        shifts: [usize; 3],
    ) -> Option<([Vec<f64>; 2], usize)> {
        let high = self.0;
        let low = low.0;
        if low.len() != high.len() {
            return None;
        }
        if !(periods.iter().all(|p| (1..=100000).contains(p))
            && shifts.iter().all(|&s| s <= 100000))
        {
            return None;
        }
        let [j, t, l] = shifts;
        let back = [
            j.saturating_sub(t),
            t.saturating_sub(j),
            t.saturating_sub(l),
            l.saturating_sub(t),
        ];
        let [a, b, c] = periods;
        let ps = [a, b, b, c];
        let len = ps.iter().zip(back).map(|(p, b)| p + b).max().unwrap();
        let len_rows = high.len();
        if len_rows < len {
            return None;
        }
        let mut top = vec![0.; len_rows];
        let mut bottom = vec![0.; len_rows];
        let [a, b, c, d] = averages(high, low, len - 1, ps, back);
        for (j, ((u, v), (w, z))) in a.zip(b).zip(c.zip(d)).enumerate() {
            let i = len - 1 + j;
            top[i] = (u - v).abs();
            bottom[i] = -(w - z).abs();
        }
        Some(([top, bottom], len - 1))
    }
}

fn averages<'a, const N: usize>(
    high: &'a [f64],
    low: &'a [f64],
    first: usize,
    periods: [usize; N],
    lags: [usize; N],
) -> [impl Iterator<Item = f64> + 'a; N] {
    std::array::from_fn(|k| {
        let n = periods[k];
        let i = first - lags[k];
        let mid = move |i: usize| (high[i] + low[i]) * 0.5;
        let mut avg = (i + 1 - n..=i).map(mid).sum::<f64>() / n as f64;
        let beta = (n - 1) as f64 / n as f64;
        let end = high.len() - lags[k];
        std::iter::once(avg).chain(high[i + 1..end].iter().zip(&low[i + 1..end]).map(
            move |(&h, &l)| {
                avg = beta.mul_add(avg, (1. - beta) * ((h + l) * 0.5));
                avg
            },
        ))
    })
}
