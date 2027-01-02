use super::momentum::{extrema, runs, Average};
use super::MaType;
use super::Series;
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
) -> (Series, Series, Series) {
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
    let warmup = period - 1 + k_type.lookback(k) + d_type.lookback(d);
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
        let a = select(k_type).smooth(&raw, k);
        let Some(start) = a.iter().position(Option::is_some) else {
            return;
        };
        let b = select(d_type).smooth(&a[start..], d);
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
    fn provisional_k_is_visible_without_seeding_d() {
        let high = [Some(10.); 6];
        let low = [Some(0.); 6];
        let close = [1., 7., 4., 2., 5., 8.].map(Some);
        let mut state = stream::Kdj::new(2, 3, MaType::Wma, 2, MaType::Wma);
        for n in 1..=close.len() {
            let (k, d, j) = kdj(
                &high[..n],
                &low[..n],
                &close[..n],
                2,
                3,
                MaType::Wma,
                2,
                MaType::Wma,
            );
            let i = n - 1;
            assert_eq!(state.commit(high[i], low[i], close[i]), (k[i], d[i], j[i]));
        }
    }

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

#[derive(Clone)]
enum Leg {
    Wilder(Average),
    Selected(super::momentum::Smoother),
}
impl Leg {
    fn new(period: usize, kind: MaType, other: MaType) -> Self {
        let normalize = |k| if k == MaType::Default { MaType::Rma } else { k };
        if normalize(kind) == MaType::Rma && normalize(other) == MaType::Rma {
            Self::Wilder(Average::wilder(period))
        } else {
            Self::Selected(super::momentum::Smoother::new(normalize(kind), period))
        }
    }
    fn update(&mut self, x: f64) -> Option<f64> {
        match self {
            Self::Wilder(a) => a.update(x),
            Self::Selected(a) => a.update(Some(x)),
        }
    }
}

composite_stream!(
    Kdj, batch kdj;
    use super::super::rolling::RangeWindow;
    use crate::MaType;
    (high, low, close),
    (fastk_period: usize = 9 => DEFAULT_FASTK_PERIOD,
     slowk_period: usize = 3 => DEFAULT_SLOWK_PERIOD,
     slowk_ma_type: MaType = MaType::Rma => DEFAULT_SLOWK_MA_TYPE,
     slowd_period: usize = 3 => DEFAULT_SLOWD_PERIOD,
     slowd_ma_type: MaType = MaType::Rma => DEFAULT_SLOWD_MA_TYPE), 3,
    {
        window: RangeWindow = RangeWindow::default(),
        k: super::Leg = super::Leg::new(slowk_period, slowk_ma_type, slowd_ma_type),
        d: super::Leg = super::Leg::new(slowd_period, slowd_ma_type, slowk_ma_type),
    },
    |s| {
        let (Some(high), Some(low), Some(close)) = (
            high.filter(|x| x.is_finite()),
            low.filter(|x| x.is_finite()),
            close.filter(|x| x.is_finite()),
        ) else {
            s.reset();
            return (None, None, None);
        };
        if !((1..=100_000).contains(&s.fastk_period)
            && (1..=10000).contains(&s.slowk_period)
            && (1..=10000).contains(&s.slowd_period))
        {
            return (None, None, None);
        }

        let Some((hi, lo)) = s.window.update(high, low, s.fastk_period) else {
            return (None, None, None);
        };
        let value = if hi == lo {
            0.
        } else {
            (close - lo) / (hi - lo) * 100.
        };
        let Some(k) = s.k.update(value) else {
            return (None, None, None);
        };
        // A provisional K can be displayed, but must not seed future D values.
        let d = match &s.k {
            super::Leg::Selected(k_state) if k_state.is_provisional() => s.d.clone().update(k),
            _ => s.d.update(k),
        };
        let Some(d) = d else {
            return (None, None, None);
        };
        (Some(k), Some(d), Some(3. * k - 2. * d))
    }
);
