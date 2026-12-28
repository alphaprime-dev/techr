mod ad;
mod adr;
mod adx;
mod adxr;
mod alma;
mod ao;
mod apo;
mod aroon;
mod aroonosc;
mod atr;
mod bband;
mod bop;
mod cci;
mod chop;
mod cmf;
mod cmo;
mod co;
mod cv;
mod dema;
mod directional;
mod disparity;
mod distribution;
mod dmi;
mod dpo;
mod efi;
mod ema;
mod env;
mod eom;
mod erbear;
mod erbull;
mod hma;
mod ibs;
mod ichimoku;
mod imi;
mod kama;
mod kc;
mod linearreg;
mod macd;
mod mama;
mod marketfi;
mod massi;
mod mfi;
mod mom;
mod natr;
mod nvi;
mod obv;
mod oscillators;
mod pchan;
mod ppo;
mod price;
mod psar;
mod psl;
mod pvi;
mod pvo;
mod pvt;
mod risk;
mod roc;
mod rsi;
mod rvol;
mod sma;
mod sonar;
mod ssf;
mod stddev;
mod stochf;
mod stochrsi;
mod stochs;
mod supertrend;
mod t3;
mod tema;
mod trima;
mod trix;
mod tsi;
mod ultosc;
mod vr;
mod vwap;
mod vwma;
mod wad;
mod willr;
mod wma;

pub use ad::*;
pub use adr::*;
pub use adx::*;
pub use adxr::*;
pub use alma::*;
pub use ao::*;
pub use apo::*;
pub use aroon::*;
pub use aroonosc::*;
pub use atr::*;
pub use bband::*;
pub use bop::*;
pub use cci::*;
pub use chop::*;
pub use cmf::*;
pub use cmo::*;
pub use co::*;
pub use cv::*;
pub use dema::*;
pub use directional::*;
pub use disparity::*;
pub use distribution::*;
pub use dmi::*;
pub use dpo::*;
pub use efi::*;
pub use ema::*;
pub use env::*;
pub use eom::*;
pub use erbear::*;
pub use erbull::*;
pub use hma::*;
pub use ibs::*;
pub use ichimoku::*;
pub use imi::*;
pub use kama::*;
pub use kc::*;
pub use linearreg::*;
pub use macd::*;
pub use mama::*;
pub use marketfi::*;
pub use massi::*;
pub use mfi::*;
pub use mom::*;
pub use natr::*;
pub use nvi::*;
pub use obv::*;
pub use oscillators::*;
pub use pchan::*;
pub use ppo::*;
pub use price::*;
pub use psar::*;
pub use psl::*;
pub use pvi::*;
pub use pvo::*;
pub use pvt::*;
pub use risk::*;
pub use roc::*;
pub use rsi::*;
pub use rvol::*;
pub use sma::*;
pub use sonar::*;
pub use ssf::*;
pub use stddev::*;
pub use stochf::*;
pub use stochrsi::*;
pub use stochs::*;
pub use supertrend::*;
pub use t3::*;
pub use tema::*;
pub use trima::*;
pub use trix::*;
pub use tsi::*;
pub use ultosc::*;
pub use vr::*;
pub use vwap::*;
pub use vwma::*;
pub use wad::*;
pub use willr::*;
pub use wma::*;

/// A gap-free price slice. Filter methods return values and the number of leading slots to mask.
pub struct FinitePrices<'a>(&'a [f64]);

impl<'a> FinitePrices<'a> {
    /// Borrow a price series only when every value is finite.
    pub fn new(data: &'a [f64]) -> Option<Self> {
        data.iter()
            .fold(true, |ok, x| ok & x.is_finite())
            .then_some(Self(data))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable};

    #[test]
    fn indicators_match_talib_on_daily_prices() {
        for symbol in ["TSLA", "005930"] {
            // Given
            let path = format!("../data/{symbol}.json");
            let [o, h, l, c, v] =
                ["o", "h", "l", "c", "v"].map(|key| load_data_nullable(&path, key));
            // When
            let (main, following) = mama(&c, 0.5, 0.05);
            // Then
            for (name, values) in [
                ("avgprice", avgprice(&o, &h, &l, &c)),
                ("medprice", medprice(&h, &l)),
                ("typprice", typprice(&h, &l, &c)),
                ("wclprice", wclprice(&h, &l, &c)),
                ("trange", trange(&h, &l, &c)),
                ("midpoint", midpoint(&c, 14)),
                ("midprice", midprice(&h, &l, 14)),
                ("rocp", rocp(&c, 10)),
                ("rocr", rocr(&c, 10)),
                ("rocr100", rocr100(&c, 10)),
                ("plus_dm", plus_dm(&h, &l, 14)),
                ("minus_dm", minus_dm(&h, &l, 14)),
                ("dx", dx(&h, &l, &c, 14)),
                ("cg", cg(&c, 10)),
                ("cti", cti(&c, 20)),
                ("fosc", fosc(&c, 5)),
                ("vhf", vhf(&c, 28)),
                ("avgdev", avgdev(&c, 14)),
                ("median", median(&c, 30)),
                ("percentile", percentile(&c, 100, 50.0)),
                ("percentrank", percentrank(&c, 100)),
                ("correl", correl(&c, &h, 30)),
                ("beta", beta(&c, &h, 5)),
                ("var", var(&c, 5)),
                ("bbw", bbw(&c, 20, 2.0, 2.0)),
                ("percentb", percentb(&c, 20, 2.0, 2.0)),
                ("ulcer", ulcer(&c, 14)),
                ("ulcer_roll", ulcer_roll(&c, 14)),
                ("coppock", coppock(&c, 10, 11, 14)),
                ("vidya", vidya(&c, 12, 9)),
                ("alma", alma(&c, 9, 6.0, 0.85)),
                ("zlema", zlema(&c, 30)),
                ("rma", rma(&c, 30)),
                ("ssf", ssf(&c, 10)),
                ("dpo", dpo(&c, 20)),
                ("tsi", tsi(&c, 25, 13)),
                ("cmou", cmou(&c, 14)),
                ("linearreg_angle", linearreg_angle(&c, 14)),
                ("linearreg_intercept", linearreg_intercept(&c, 14)),
                ("marketfi", marketfi(&h, &l, &v)),
                ("ao", ao(&h, &l, 5, 34)),
                ("ac", ac(&h, &l, 5, 34, 5)),
                ("er", er(&c, 10)),
                ("imi", imi(&o, &c, 14)),
                ("qstick", qstick(&o, &c, 10)),
                ("adr", adr(&h, &l, 14)),
                ("rvol", rvol(&v, 20)),
                ("pvt", pvt(&c, &v)),
                ("ibs", ibs(&h, &l, &c)),
                ("wad", wad(&h, &l, &c)),
                ("apo", apo(&c, 12, 26)),
                ("bop", bop(&o, &h, &l, &c)),
                ("cmo", cmo(&c, 14)),
                ("kama", kama(&c, 30)),
                ("trima", trima(&c, 30)),
                ("t3", t3(&c, 5, 0.7)),
                ("linearreg", linearreg(&c, 14)),
                ("linearreg_slope", linearreg_slope(&c, 14)),
                ("tsf", tsf(&c, 14)),
                ("mama", main),
                ("fama", following),
            ] {
                assert_indicator(name, symbol, &values);
            }
        }
    }

    #[test]
    fn rolling_indicators_restart_after_missing_prices() {
        // Given
        for gap in [None, Some(f64::NAN)] {
            let prices = [
                Some(1.0),
                Some(2.0),
                Some(4.0),
                gap,
                Some(1.0),
                Some(2.0),
                Some(4.0),
            ];
            // When
            let results = [
                (alma(&prices, 3, 3.0, 0.5), 2.274068619061197),
                (cmou(&prices, 2), 100.0),
                (linearreg_angle(&prices, 3), 1.5_f64.atan().to_degrees()),
                (linearreg_intercept(&prices, 3), 5.0 / 6.0),
                (dpo(&prices, 2), -2.0),
                (cmo(&prices, 2), 100.0),
                (kama(&prices, 2), 2.0 + 8.0 / 9.0),
                (linearreg(&prices, 3), 23.0 / 6.0),
                (linearreg_slope(&prices, 3), 1.5),
                (tsf(&prices, 3), 16.0 / 3.0),
                (trima(&prices, 3), 2.25),
            ];
            // Then
            for (values, expected) in results {
                assert_eq!(&values[..2], &[None; 2]);
                assert!((values[2].unwrap() - expected).abs() < 1e-12);
                assert_eq!(values[3], None);
                assert_eq!(values[..3], values[4..]);
            }
        }
    }

    #[test]
    fn ema_based_indicators_skip_gaps_during_and_after_warmup() {
        // Given
        let mut prices: Vec<_> = (1..=8).map(|i| Some(i as f64)).collect();
        prices.insert(1, None);
        prices.insert(8, None);
        // When
        let oscillator = apo(&prices, 2, 3);
        let average = t3(&prices, 2, 0.0);
        // Then
        assert_eq!(&oscillator[..4], &[None, None, None, Some(0.5)]);
        assert_eq!(&oscillator[8..], &[None, Some(0.5)]);
        assert_eq!(&average[..7], &[None; 7]);
        assert_eq!(&average[7..], &[Some(5.5), None, Some(6.5)]);
    }

    #[test]
    fn mama_and_fama_need_33_consecutive_prices_after_a_gap() {
        // Given
        let mut prices = [Some(10.0); 67];
        prices[33] = Some(f64::NAN);
        // When
        let (main, following) = mama(&prices, 0.5, 0.05);
        // Then
        for values in [main, following] {
            assert!(values[32].is_some());
            assert_eq!(values[33], None);
            assert_eq!(values[..33], values[34..]);
            assert_eq!(&values[..32], &[None; 32]);
        }
    }

    #[test]
    fn flat_prices_preserve_zero_and_small_changes_retain_direction() {
        // Given
        let mut prices = [Some(10.0); 64];
        prices[3] = Some(11.0);
        let bars = [Some(1.0), None, Some(1.0)];
        // When
        let momentum = cmo(&prices, 2);
        let power = bop(&bars, &bars, &bars, &bars);
        // Then
        assert_eq!(momentum[2], Some(0.0));
        assert!((momentum[63].unwrap() + 100.0 / 3.0).abs() < 1e-12);
        assert_eq!(power, [Some(0.0), None, Some(0.0)]);
    }

    #[test]
    fn kama_recovers_zero_volatility_after_decimal_prices_flatten() {
        // Given
        let prices = [1.0, 2.7, 1.3, 1.3, 1.3].map(Some);
        // When
        let values = kama(&prices, 2);
        // Then
        assert!((values[4].unwrap() - 1.7255839777771604).abs() < 1e-12);
    }

    #[test]
    fn one_period_averages_keep_finite_prices_and_gaps() {
        let prices = [Some(2.0), None, Some(f64::NAN), Some(0.0)];
        let expected = [Some(2.0), None, None, Some(0.0)];
        assert_eq!(rma(&prices, 1), expected);
        assert_eq!(zlema(&prices, 1), expected);
        assert_eq!(ssf(&prices, 1), expected);
        assert_eq!(alma(&prices, 1, 6.0, 0.85), expected);
        assert_eq!(kama(&prices, 1), expected);
        assert_eq!(t3(&prices, 1, 0.7), expected);
        assert_eq!(trima(&prices, 1), expected);
    }

    #[test]
    fn price_and_volume_windows_restart_at_the_first_bar_after_a_gap() {
        // Given
        let prices = [
            Some(1.0),
            Some(2.0),
            Some(4.0),
            Some(5.0),
            None,
            Some(1.0),
            Some(2.0),
            Some(4.0),
            Some(5.0),
        ];
        let base = [Some(1.0); 9];
        // When
        let results = [
            (ao(&prices, &prices, 2, 3), 2, 2.0 / 3.0),
            (ac(&prices, &prices, 2, 3, 2), 3, 1.0 / 12.0),
            (er(&prices, 2), 2, 1.0),
            (imi(&base, &prices, 2), 1, 100.0),
            (adr(&prices, &base, 2), 1, 0.5),
            (qstick(&prices, &base, 2), 1, -0.5),
            (rvol(&prices, 2), 2, 8.0 / 3.0),
        ];
        // Then
        for (values, first, expected) in results {
            assert!(values[..first].iter().all(Option::is_none));
            assert!((values[first].unwrap() - expected).abs() < 1e-12);
            assert_eq!(values[4], None);
            assert_eq!(values[..4], values[5..]);
        }
    }

    #[test]
    fn cumulative_lines_keep_totals_without_bridging_missing_closes() {
        let prices = [Some(1.0), Some(2.0), None, Some(4.0), Some(2.0)];
        let volumes = [Some(10.0); 5];
        assert_eq!(
            pvt(&prices, &volumes),
            [Some(0.0), Some(10.0), None, Some(10.0), Some(5.0)]
        );
        assert_eq!(
            wad(&prices, &prices, &prices),
            [Some(0.0), Some(1.0), None, Some(1.0), Some(-1.0)]
        );
        assert_eq!(
            ibs(&prices, &prices, &prices),
            [Some(0.5), Some(0.5), None, Some(0.5), Some(0.5)]
        );
    }

    #[test]
    fn flat_bars_have_neutral_momentum_and_zero_average_volume_is_unavailable() {
        let flat = [Some(2.0); 3];
        let volumes = [Some(0.0), Some(0.0), Some(3.0), Some(0.0)];
        assert_eq!(imi(&flat, &flat, 2), [None, Some(50.0), Some(50.0)]);
        assert_eq!(er(&flat, 2), [None, None, Some(1.0)]);
        assert_eq!(rvol(&volumes, 2), [None, None, None, Some(0.0)]);
    }

    #[test]
    fn moving_averages_resume_when_their_inputs_are_available() {
        // Given
        let data = [
            Some(1.0),
            Some(2.0),
            Some(3.0),
            Some(4.0),
            None,
            Some(5.0),
            Some(6.0),
        ];
        // When
        let wilder = rma(&data, 2);
        let zero_lag = zlema(&data, 3);
        let strength = tsi(&data, 2, 2);
        // Then
        assert_eq!(&wilder[4..], &[None, Some(4.0625), Some(5.03125)]);
        assert_eq!(&zero_lag[3..], &[Some(4.0), None, None, Some(5.5)]);
        assert_eq!(&strength[3..], &[Some(100.0), None, None, Some(100.0)]);
    }

    #[test]
    fn super_smoother_restarts_after_a_gap_even_for_short_periods() {
        let mut prices = [Some(5.0); 9];
        prices[4] = None;
        let values = ssf(&prices, 2);
        assert_eq!(&values[..3], &[None; 3]);
        assert!((values[3].unwrap() - 5.0).abs() < 1e-12);
        assert_eq!(values[4], None);
        assert_eq!(values[..4], values[5..]);
    }

    #[test]
    fn flat_momentum_and_zero_volume_return_zero() {
        let flat = [Some(1.0); 4];
        assert_eq!(tsi(&flat, 2, 2), [None, None, None, Some(0.0)]);
        assert_eq!(cmou(&flat, 2), [None, None, Some(0.0), Some(0.0)]);
        let volumes = [Some(0.0), None, Some(2.0), Some(f64::INFINITY)];
        assert_eq!(
            marketfi(&flat, &[Some(0.0); 4], &volumes),
            [Some(0.0), None, Some(0.5), None]
        );
    }

    #[test]
    fn tsi_returns_to_zero_after_a_single_rise_and_a_long_flat_stretch() {
        // Given
        let mut prices = vec![Some(2.0); 1501];
        prices[0] = Some(1.0);
        // When
        let strength = tsi(&prices, 2, 4);
        // Then
        assert_eq!(strength[1388], Some(100.0));
        assert!(strength[1389..].iter().all(|v| *v == Some(0.0)));
    }
}
