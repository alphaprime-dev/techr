use super::momentum::{average, extrema, runs, Average};
use super::MaType;
use crate::utils::{finite_window, WindowValue};

/// Stochastic K and D with a J line equal to three times K minus twice D.
#[allow(clippy::too_many_arguments)]
pub fn kdj(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
    k: usize,
    k_type: MaType,
    d: usize,
    d_type: MaType,
) -> (Vec<Option<f64>>, Vec<Option<f64>>, Vec<Option<f64>>) {
    kdj_impl(h, l, c, period, k, k_type, d, d_type)
}

/// Return [`kdj`] values and their warm-up length, or `None` to use the nullable path.
#[allow(clippy::too_many_arguments)]
pub fn kdj_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
    k: usize,
    k_type: MaType,
    d: usize,
    d_type: MaType,
) -> Option<([Vec<f64>; 3], usize)> {
    if !(1..=100_000).contains(&period)
        || k.min(d) == 0
        || k.max(d) > 10000
        || !matches!(k_type, MaType::Rma | MaType::Default)
        || !matches!(d_type, MaType::Rma | MaType::Default)
    {
        return None;
    }
    let warmup = (period - 1).checked_add(k - 1)?.checked_add(d - 1)?;
    if !finite_window(&[h, l, c], warmup.checked_add(1)?) {
        return None;
    }
    let values = kdj_impl(h, l, c, period, k, k_type, d, d_type);
    Some(([values.0, values.1, values.2], warmup))
}

#[allow(clippy::too_many_arguments)]
fn kdj_impl<T: WindowValue>(
    h: &[T],
    l: &[T],
    c: &[T],
    period: usize,
    k: usize,
    k_type: MaType,
    d: usize,
    d_type: MaType,
) -> (Vec<T>, Vec<T>, Vec<T>) {
    let mut out = (
        vec![T::default(); c.len()],
        vec![T::default(); c.len()],
        vec![T::default(); c.len()],
    );
    if !(1..=100_000).contains(&period) || k.min(d) == 0 || k.max(d) > 10000 {
        return out;
    }
    let select = |ma| {
        if ma == MaType::Default {
            MaType::Rma
        } else {
            ma
        }
    };
    runs([h, l, c], |r| {
        if r.len() < period {
            return;
        }
        let stochastic = |i: usize, hi: f64, lo: f64| {
            if hi == lo {
                0.
            } else {
                (c[i].into().unwrap() - lo) / (hi - lo) * 100.
            }
        };
        if select(k_type) == MaType::Rma && select(d_type) == MaType::Rma {
            let mut a = Average::wilder(k);
            let mut b = Average::wilder(d);
            extrema(h, l, r, period, |i, hi, lo| {
                if let Some(x) = a.update(stochastic(i, hi, lo)) {
                    if let Some(y) = b.update(x) {
                        out.0[i] = T::from(x);
                        out.1[i] = T::from(y);
                        out.2[i] = T::from(3. * x - 2. * y);
                    }
                }
            });
            return;
        }
        let mut raw = vec![None; r.len() + 1 - period];
        extrema(h, l, r.clone(), period, |i, hi, lo| {
            raw[i + 1 - period - r.start] = Some(stochastic(i, hi, lo));
        });
        let a = average(&raw, k, select(k_type));
        let Some(start) = a.iter().position(Option::is_some) else {
            return;
        };
        let b = average(&a[start..], d, select(d_type));
        for (j, (&x, y)) in a[start..].iter().zip(b).enumerate() {
            if let (Some(x), Some(y)) = (x, y) {
                let i = r.start + period - 1 + start + j;
                out.0[i] = T::from(x);
                out.1[i] = T::from(y);
                out.2[i] = T::from(3. * x - 2. * y);
            }
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [h, l, c] = ["h", "l", "c"].map(|field| load_data_nullable(&path, field));
            let (k, d, j) = kdj(&h, &l, &c, 9, 3, MaType::Rma, 3, MaType::Rma);
            assert_indicator("kdj_k", symbol, &k);
            assert_indicator("kdj_d", symbol, &d);
            assert_indicator("kdj_j", symbol, &j);
        }
    }

    super::super::momentum::flat_after_gap!(kdj_keeps_zero_j_on_flat_prices, 4, 0., |x| kdj(
        &x,
        &x,
        &x,
        3,
        2,
        MaType::Rma,
        2,
        MaType::Rma
    )
    .2);
}
