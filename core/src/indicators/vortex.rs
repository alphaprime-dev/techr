use crate::utils::{finite_window, WindowValue};

/// Positive and negative vortex movement relative to total true range.
pub fn vortex(
    h: &[Option<f64>],
    l: &[Option<f64>],
    c: &[Option<f64>],
    period: usize,
) -> (Vec<Option<f64>>, Vec<Option<f64>>) {
    vortex_impl(h, l, c, period)
}

/// Return [`vortex`] values and their warm-up length, or `None` to use the nullable path.
pub fn vortex_dense(
    h: &[f64],
    l: &[f64],
    c: &[f64],
    period: usize,
) -> Option<([Vec<f64>; 2], usize)> {
    if !(1..=100_000).contains(&period) {
        return None;
    }
    let warmup = period;
    if !finite_window(&[h, l, c], warmup.checked_add(1)?) {
        return None;
    }
    let values = vortex_impl(h, l, c, period);
    Some(([values.0, values.1], warmup))
}

fn vortex_impl<T: WindowValue>(h: &[T], l: &[T], c: &[T], period: usize) -> (Vec<T>, Vec<T>) {
    let mut plus = vec![T::default(); h.len()];
    let mut minus = plus.clone();
    if !(1..=100_000).contains(&period) || period >= h.len() {
        return (plus, minus);
    }
    if h.len() != l.len() || h.len() != c.len() {
        return (plus, minus);
    }
    let mut ring = vec![(0., 0., 0.); period];
    let mut prev = None;
    let (mut tr, mut pos, mut neg) = (0., 0., 0.);
    let (mut count, mut index, mut zeros) = (0, 0, 0);
    for i in 0..h.len() {
        let (Some(hi), Some(lo), Some(close)) = (h[i].finite(), l[i].finite(), c[i].finite())
        else {
            prev = None;
            continue;
        };

        let Some((ph, pl, pc)) = prev.replace((hi, lo, close)) else {
            (tr, pos, neg) = (0., 0., 0.);
            (count, index, zeros) = (0, 0, 0);
            continue;
        };
        let t = (hi - lo).max((hi - pc).abs()).max((lo - pc).abs());
        let p = (hi - pl).abs();
        let n = (lo - ph).abs();
        tr += t;
        pos += p;
        neg += n;
        zeros = if t == 0. { zeros + 1 } else { 0 };
        ring[index] = (t, p, n);
        index += 1;
        if index == period {
            index = 0;
        }
        count += 1;
        if count >= period {
            if zeros >= period {
                tr = 0.;
            }
            plus[i] = T::from(if tr == 0. { 0. } else { pos / tr });
            minus[i] = T::from(if tr == 0. { 0. } else { neg / tr });
            let (t, p, n) = ring[index];
            tr -= t;
            pos -= p;
            neg -= n;
            if crate::utils::needs_rebuild(tr, t)
                | crate::utils::needs_rebuild(pos, p)
                | crate::utils::needs_rebuild(neg, n)
            {
                (tr, pos, neg) = remaining_moves(&ring, index);
            }
        }
    }
    (plus, minus)
}

#[cold]
fn remaining_moves(ring: &[(f64, f64, f64)], index: usize) -> (f64, f64, f64) {
    ring[index + 1..]
        .iter()
        .chain(&ring[..index])
        .fold((0., 0., 0.), |(tr, pos, neg), &(t, p, n)| {
            (tr + t, pos + p, neg + n)
        })
}

window_stream!(Vortex, vortex, (high,low,close), (period: usize = 14 => DEFAULT_PERIOD), period, 2);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn recovers_after_dominant_value_expires() {
        let h = [1., 1e20, 3., 4., 5., 6.];
        let x = [1., 2., 3., 4., 5., 6.];
        let ([plus, minus], _) = vortex_dense(&h, &x, &x, 2).unwrap();
        assert_eq!(minus[3], 5e19);
        assert_eq!(&minus[4..], &[1., 1.]);
        assert_eq!(&plus[3..], &[1., 1., 1.]);
        let (p, m) = vortex(&h.map(Some), &x.map(Some), &x.map(Some), 2);
        assert_eq!(
            &p[2..],
            &plus[2..].iter().copied().map(Some).collect::<Vec<_>>()
        );
        assert_eq!(
            &m[2..],
            &minus[2..].iter().copied().map(Some).collect::<Vec<_>>()
        );
    }

    #[test]
    fn matches_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [h, l, c] = ["h", "l", "c"].map(|field| load_data_nullable(&path, field));
            let (plusvi, minusvi) = vortex(&h, &l, &c, 14);
            assert_indicator("vortex_plusvi", symbol, &plusvi);
            assert_indicator("vortex_minusvi", symbol, &minusvi);
        }
    }

    super::super::momentum::flat_after_gap!(vortex_returns_zero_for_zero_true_range, 2, 0., |x| {
        vortex(&x, &x, &x, 2).0
    });
}
