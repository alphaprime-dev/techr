use super::FinitePrices;

pub(super) type Line = Vec<Option<f64>>;

pub enum StudyColumn {
    Dense { values: Vec<f64>, warmup: usize },
    Nullable(Vec<Option<f64>>),
}

fn valid_value(v: f64) -> Option<f64> {
    (!v.is_nan()).then_some(v)
}

impl StudyColumn {
    pub fn from_dense(values: Vec<f64>, warmup: usize) -> Self {
        let warmup = warmup.min(values.len());
        if values
            .iter()
            .fold(false, |missing, x| missing | valid_value(*x).is_none())
        {
            let mut line = Vec::with_capacity(values.len());
            line.resize(warmup, None);
            line.extend(values.into_iter().skip(warmup).map(valid_value));
            Self::Nullable(line)
        } else {
            Self::Dense { values, warmup }
        }
    }
}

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
            if let Some((values, warmup)) =
                compute(start, cols.each_ref().map(|x| FinitePrices::from_finite(x)))
            {
                for (dst, src) in out.iter_mut().zip(values) {
                    dst.resize(start + warmup, None);
                    dst.extend(src[warmup..].iter().copied().map(valid_value));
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

// Both prices are finite. Halve first only when the sum would overflow,
// preserving subnormal prices on the common path.
#[inline]
pub(super) fn midpoint(a: f64, b: f64) -> f64 {
    let sum = a + b;
    if sum.abs() <= f64::MAX {
        sum * 0.5
    } else {
        a * 0.5 + b * 0.5
    }
}

pub(super) fn decay(n: usize) -> f64 {
    let b = (n - 1) as f64 / (n + 1) as f64;
    if b < 0.5 {
        1. - (1. - b)
    } else {
        b
    }
}
