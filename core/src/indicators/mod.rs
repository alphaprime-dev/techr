#[macro_use]
mod streaming;
mod history;
mod rolling;

type Series = Vec<Option<f64>>;

mod ac;
mod accbands;
mod ad;
mod adr;
mod adx;
mod adxr;
mod alligator;
mod alma;
mod ao;
mod apo;
mod aroon;
mod aroonosc;
mod asi;
mod atr;
mod avgdev;
mod avgprice;
mod bands;
mod bband;
mod bbw;
mod beta;
mod bop;
mod candles;
mod cci;
mod ce;
mod cg;
mod chop;
mod choptr;
mod cksp;
mod cmf;
mod cmo;
mod cmou;
mod co;
mod coppock;
mod correl;
mod cpr;
mod crsi;
mod cti;
mod cv;
mod dema;
mod directional;
mod disparity;
mod distribution;
mod dmi;
mod dosc;
mod dpo;
mod dx;
mod efficiency;
mod efi;
mod ema;
mod env;
mod eom;
mod er;
mod erbear;
mod erbull;
mod fisher;
mod fosc;
mod fractal;
mod frama;
mod gator;
mod ha;
mod hma;
mod ht_cycle;
mod ht_dcperiod;
mod ht_dcphase;
mod ht_phasor;
mod ht_sine;
mod ht_trendline;
mod ht_trendmode;
mod ibs;
mod ichimoku;
mod imi;
mod kama;
mod kc;
mod kdj;
mod kst;
mod kstext;
mod kurtosis;
mod kvo;
mod linearreg;
mod linearreg_angle;
mod linearreg_intercept;
mod linearreg_slope;
mod ma;
mod macd;
mod macdext;
mod macdfix;
mod macdv;
mod mama;
mod marketfi;
mod massi;
mod mavp;
mod mcgd;
mod median;
mod medprice;
mod mfi;
mod midpoint;
mod midprice;
mod minus_dm;
mod mom;
mod momentum;
mod natr;
mod nvi;
mod obv;
mod paired;
mod pchan;
mod percentb;
mod percentile;
mod percentrank;
mod plus_dm;
mod ppo;
mod price;
mod psar;
mod psl;
mod pso;
mod pvi;
mod pvo;
mod pvt;
mod qstick;
mod rma;
mod roc;
mod rocp;
mod rocr;
mod rocr100;
mod rogerssatchell;
mod rsi;
mod rvi;
mod rvir;
mod rvol;
mod sarext;
mod sharpe;
mod si;
mod skew;
mod sma;
mod smi;
mod sonar;
mod sortino;
mod sqzmom;
mod ssf;
mod statistics;
mod stc;
mod stddev;
mod stochf;
mod stochrsi;
mod stochs;
mod study;
mod supertrend;
mod swak;
mod swak_2php;
mod swak_bp;
mod swak_butter;
mod swak_gauss;
mod swak_hp;
mod t3;
mod tema;
mod trange;
mod trima;
mod trix;
mod tsf;
mod tsi;
mod typprice;
mod ulcer;
mod ulcer_roll;
mod ultosc;
mod var;
mod vhf;
mod vidya;
mod vortex;
mod vr;
mod vwap;
mod vwma;
mod wad;
mod wavetrend;
mod wclprice;
mod willr;
mod wma;
mod zigzag;
mod zlema;

pub use ac::*;
pub use accbands::*;
pub use ad::*;
pub use adr::*;
pub use adx::*;
pub use adxr::*;
pub use alligator::*;
pub use alma::*;
pub use ao::*;
pub use apo::*;
pub use aroon::*;
pub use aroonosc::*;
pub use asi::*;
pub use atr::*;
pub use avgdev::*;
pub use avgprice::*;
pub use bband::*;
pub use bbw::*;
pub use beta::*;
pub use bop::*;
pub use candles::*;
pub use cci::*;
pub use ce::*;
pub use cg::*;
pub use chop::*;
pub use choptr::*;
pub use cksp::*;
pub use cmf::*;
pub use cmo::*;
pub use cmou::*;
pub use co::*;
pub use coppock::*;
pub use correl::*;
pub use cpr::*;
pub use crsi::*;
pub use cti::*;
pub use cv::*;
pub use dema::*;
pub use disparity::*;
pub use dmi::*;
pub use dosc::*;
pub use dpo::*;
pub use dx::*;
pub use efi::*;
pub use ema::*;
pub use env::*;
pub use eom::*;
pub use er::*;
pub use erbear::*;
pub use erbull::*;
pub use fisher::*;
pub use fosc::*;
pub use fractal::*;
pub use frama::*;
pub use gator::*;
pub use ha::*;
pub use hma::*;
pub use ht_dcperiod::*;
pub use ht_dcphase::*;
pub use ht_phasor::*;
pub use ht_sine::*;
pub use ht_trendline::*;
pub use ht_trendmode::*;
pub use ibs::*;
pub use ichimoku::*;
pub use imi::*;
pub use kama::*;
pub use kc::*;
pub use kdj::*;
pub use kst::*;
pub use kstext::*;
pub use kurtosis::*;
pub use kvo::*;
pub use linearreg::*;
pub use linearreg_angle::*;
pub use linearreg_intercept::*;
pub use linearreg_slope::*;
pub use ma::*;
pub use macd::*;
pub use macdext::*;
pub use macdfix::*;
pub use macdv::*;
pub use mama::*;
pub use marketfi::*;
pub use massi::*;
pub use mavp::*;
pub use mcgd::*;
pub use median::*;
pub use medprice::*;
pub use mfi::*;
pub use midpoint::*;
pub use midprice::*;
pub use minus_dm::*;
pub use mom::*;
pub use natr::*;
pub use nvi::*;
pub use obv::*;
pub use pchan::*;
pub use percentb::*;
pub use percentile::*;
pub use percentrank::*;
pub use plus_dm::*;
pub use ppo::*;
pub use psar::*;
pub use psl::*;
pub use pso::*;
pub use pvi::*;
pub use pvo::*;
pub use pvt::*;
pub use qstick::*;
pub use rma::*;
pub use roc::*;
pub use rocp::*;
pub use rocr::*;
pub use rocr100::*;
pub use rogerssatchell::*;
pub use rsi::*;
pub use rvi::*;
pub use rvir::*;
pub use rvol::*;
pub use sarext::*;
pub use sharpe::*;
pub use si::*;
pub use skew::*;
pub use sma::*;
pub use smi::*;
pub use sonar::*;
pub use sortino::*;
pub use sqzmom::*;
pub use ssf::*;
pub use stc::*;
pub use stddev::*;
pub use stochf::*;
pub use stochrsi::*;
pub use stochs::*;
pub use study::StudyColumn;
pub use supertrend::*;
pub use swak_2php::*;
pub use swak_bp::*;
pub use swak_butter::*;
pub use swak_gauss::*;
pub use swak_hp::*;
pub use t3::*;
pub use tema::*;
pub use trange::*;
pub use trima::*;
pub use trix::*;
pub use tsf::*;
pub use tsi::*;
pub use typprice::*;
pub use ulcer::*;
pub use ulcer_roll::*;
pub use ultosc::*;
pub use var::*;
pub use vhf::*;
pub use vidya::*;
pub use vortex::*;
pub use vr::*;
pub use vwap::*;
pub use vwma::*;
pub use wad::*;
pub use wavetrend::*;
pub use wclprice::*;
pub use willr::*;
pub use wma::*;
pub use zigzag::*;
pub use zlema::*;

/// A gap-free price slice. Filter methods return values and the number of leading slots to mask.
pub struct FinitePrices<'a>(&'a [f64], bool);

// Leave room for sums and products in filters without another pass over normal inputs.
const LARGE_PRICE: f64 = 1e150;

impl<'a> FinitePrices<'a> {
    /// Borrow a price series only when every value is finite.
    pub fn new(data: &'a [f64]) -> Option<Self> {
        if data
            .iter()
            .fold(true, |ok, x| ok & (x.abs() <= LARGE_PRICE))
        {
            Some(Self(data, false))
        } else {
            data.iter()
                .all(|x| x.is_finite())
                .then_some(Self(data, true))
        }
    }

    fn from_finite(data: &'a [f64]) -> Self {
        Self(
            data,
            data.iter()
                .fold(false, |any, v| any | (v.abs() > LARGE_PRICE)),
        )
    }

    fn has_large_prices(&self) -> bool {
        self.1
    }
}

pub mod stream {
    pub use super::ac::stream::Ac;
    pub use super::accbands::stream::Accbands;
    pub use super::ad::stream::Ad;
    pub use super::adr::stream::Adr;
    pub use super::adx::stream::Adx;
    pub use super::adxr::stream::Adxr;
    pub use super::alligator::stream::Alligator;
    pub use super::alma::stream::Alma;
    pub use super::ao::stream::Ao;
    pub use super::apo::stream::Apo;
    pub use super::aroon::stream::Aroon;
    pub use super::aroonosc::stream::Aroonosc;
    pub use super::asi::stream::Asi;
    pub use super::atr::stream::Atr;
    pub use super::avgdev::stream::Avgdev;
    pub use super::avgprice::stream::Avgprice;
    pub use super::bband::stream::Bband;
    pub use super::bbw::stream::Bbw;
    pub use super::beta::stream::Beta;
    pub use super::bop::stream::Bop;
    pub use super::candles::stream::*;
    pub use super::cci::stream::Cci;
    pub use super::ce::stream::Ce;
    pub use super::cg::stream::Cg;
    pub use super::chop::stream::Chop;
    pub use super::choptr::stream::Choptr;
    pub use super::cksp::stream::Cksp;
    pub use super::cmf::stream::Cmf;
    pub use super::cmo::stream::Cmo;
    pub use super::cmou::stream::Cmou;
    pub use super::co::stream::Co;
    pub use super::coppock::stream::Coppock;
    pub use super::correl::stream::Correl;
    pub use super::cpr::stream::Cpr;
    pub use super::crsi::stream::Crsi;
    pub use super::cti::stream::Cti;
    pub use super::cv::stream::Cv;
    pub use super::dema::stream::Dema;
    pub use super::disparity::stream::Disparity;
    pub use super::dmi::stream::Dmi;
    pub use super::dosc::stream::Dosc;
    pub use super::dpo::stream::Dpo;
    pub use super::dx::stream::Dx;
    pub use super::efi::stream::Efi;
    pub use super::ema::stream::Ema;
    pub use super::env::stream::Env;
    pub use super::eom::stream::Eom;
    pub use super::er::stream::Er;
    pub use super::erbear::stream::Erbear;
    pub use super::erbull::stream::Erbull;
    pub use super::fisher::stream::Fisher;
    pub use super::fosc::stream::Fosc;
    pub use super::fractal::stream::Fractal;
    pub use super::frama::stream::Frama;
    pub use super::gator::stream::Gator;
    pub use super::ha::stream::Ha;
    pub use super::hma::stream::Hma;
    pub use super::ht_dcperiod::stream::HtDcperiod;
    pub use super::ht_dcphase::stream::HtDcphase;
    pub use super::ht_phasor::stream::HtPhasor;
    pub use super::ht_sine::stream::HtSine;
    pub use super::ht_trendline::stream::HtTrendline;
    pub use super::ht_trendmode::stream::HtTrendmode;
    pub use super::ibs::stream::Ibs;
    pub use super::ichimoku::stream::Ichimoku;
    pub use super::imi::stream::Imi;
    pub use super::kama::stream::Kama;
    pub use super::kc::stream::Kc;
    pub use super::kdj::stream::Kdj;
    pub use super::kst::stream::Kst;
    pub use super::kstext::stream::Kstext;
    pub use super::kurtosis::stream::Kurtosis;
    pub use super::kvo::stream::Kvo;
    pub use super::linearreg::stream::Linearreg;
    pub use super::linearreg_angle::stream::LinearregAngle;
    pub use super::linearreg_intercept::stream::LinearregIntercept;
    pub use super::linearreg_slope::stream::LinearregSlope;
    pub use super::ma::stream::Ma;
    pub use super::macd::stream::Macd;
    pub use super::macdext::stream::Macdext;
    pub use super::macdfix::stream::Macdfix;
    pub use super::macdv::stream::Macdv;
    pub use super::mama::stream::Mama;
    pub use super::marketfi::stream::Marketfi;
    pub use super::massi::stream::Massi;
    pub use super::mavp::stream::Mavp;
    pub use super::mcgd::stream::Mcgd;
    pub use super::median::stream::Median;
    pub use super::medprice::stream::Medprice;
    pub use super::mfi::stream::Mfi;
    pub use super::midpoint::stream::Midpoint;
    pub use super::midprice::stream::Midprice;
    pub use super::minus_dm::stream::MinusDm;
    pub use super::mom::stream::Mom;
    pub use super::natr::stream::Natr;
    pub use super::nvi::stream::Nvi;
    pub use super::obv::stream::Obv;
    pub use super::pchan::stream::Pchan;
    pub use super::percentb::stream::Percentb;
    pub use super::percentile::stream::Percentile;
    pub use super::percentrank::stream::Percentrank;
    pub use super::plus_dm::stream::PlusDm;
    pub use super::ppo::stream::Ppo;
    pub use super::psar::stream::Psar;
    pub use super::psl::stream::Psl;
    pub use super::pso::stream::Pso;
    pub use super::pvi::stream::Pvi;
    pub use super::pvo::stream::Pvo;
    pub use super::pvt::stream::Pvt;
    pub use super::qstick::stream::Qstick;
    pub use super::rma::stream::Rma;
    pub use super::roc::stream::Roc;
    pub use super::rocp::stream::Rocp;
    pub use super::rocr::stream::Rocr;
    pub use super::rocr100::stream::Rocr100;
    pub use super::rogerssatchell::stream::Rogerssatchell;
    pub use super::rsi::stream::Rsi;
    pub use super::rvi::stream::Rvi;
    pub use super::rvir::stream::Rvir;
    pub use super::rvol::stream::Rvol;
    pub use super::sarext::stream::Sarext;
    pub use super::sharpe::stream::Sharpe;
    pub use super::si::stream::Si;
    pub use super::skew::stream::Skew;
    pub use super::sma::stream::Sma;
    pub use super::smi::stream::Smi;
    pub use super::sonar::stream::Sonar;
    pub use super::sortino::stream::Sortino;
    pub use super::sqzmom::stream::Sqzmom;
    pub use super::ssf::stream::Ssf;
    pub use super::stc::stream::Stc;
    pub use super::stddev::stream::Stddev;
    pub use super::stochf::stream::Stochf;
    pub use super::stochrsi::stream::Stochrsi;
    pub use super::stochs::stream::Stochs;
    pub use super::supertrend::stream::Supertrend;
    pub use super::swak_2php::stream::Swak2php;
    pub use super::swak_bp::stream::SwakBp;
    pub use super::swak_butter::stream::SwakButter;
    pub use super::swak_gauss::stream::SwakGauss;
    pub use super::swak_hp::stream::SwakHp;
    pub use super::t3::stream::T3;
    pub use super::tema::stream::Tema;
    pub use super::trange::stream::Trange;
    pub use super::trima::stream::Trima;
    pub use super::trix::stream::Trix;
    pub use super::tsf::stream::Tsf;
    pub use super::tsi::stream::Tsi;
    pub use super::typprice::stream::Typprice;
    pub use super::ulcer::stream::Ulcer;
    pub use super::ulcer_roll::stream::UlcerRoll;
    pub use super::ultosc::stream::Ultosc;
    pub use super::var::stream::Var;
    pub use super::vhf::stream::Vhf;
    pub use super::vidya::stream::Vidya;
    pub use super::vortex::stream::Vortex;
    pub use super::vr::stream::Vr;
    pub use super::vwap::stream::Vwap;
    pub use super::vwma::stream::Vwma;
    pub use super::wad::stream::Wad;
    pub use super::wavetrend::stream::Wavetrend;
    pub use super::wclprice::stream::Wclprice;
    pub use super::willr::stream::Willr;
    pub use super::wma::stream::Wma;
    pub use super::zigzag::stream::Zigzag;
    pub use super::zlema::stream::Zlema;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutils::{assert_indicator, load_data_nullable, load_expected};

    #[test]
    fn volume_streams_resume_from_history_across_price_and_volume_gaps() {
        const HISTORY: usize = 30;
        for symbol in ["TSLA", "005930"] {
            let path = format!("../data/{symbol}.json");
            let [h, l, mut c, mut v] =
                ["h", "l", "c", "v"].map(|key| load_data_nullable(&path, key));
            c[35] = None;
            v[53] = None;

            macro_rules! check {
                ($state:expr, $expected:expr, $($column:ident),+) => {{
                    let mut state = $state;
                    state.initialize($(&$column[..HISTORY]),+);
                    for (i, point) in $expected.into_iter().enumerate().skip(HISTORY) {
                        assert_eq!(state.preview($($column[i]),+), point, "{symbol} preview at {i}");
                        assert_eq!(state.commit($($column[i]),+), point, "{symbol} commit at {i}");
                    }
                }};
            }

            check!(stream::Ad::new(), ad(&h, &l, &c, &v), h, l, c, v);
            check!(stream::Cmf::new(2), cmf(&h, &l, &c, &v, 2), h, l, c, v);
            check!(stream::Co::new(2, 3), co(&h, &l, &c, &v, 2, 3), h, l, c, v);
            check!(stream::Mfi::new(2), mfi(&h, &l, &c, &v, 2), h, l, c, v);
            check!(stream::Efi::new(2), efi(&c, &v, 2), c, v);
            let (line, signal) = eom(&h, &l, &v, 2, 2, 10000.);
            check!(
                stream::Eom::new(2, 2, 10000.),
                line.into_iter().zip(signal),
                h,
                l,
                v
            );
        }
    }

    #[test]
    fn indicators_match_expected_daily_values() {
        for symbol in ["TSLA", "005930"] {
            // Given
            let path = format!("../data/{symbol}.json");
            let [o, h, l, c, v] =
                ["o", "h", "l", "c", "v"].map(|key| load_data_nullable(&path, key));
            // When
            let (main, following) = mama(&c, 0.5, 0.05);
            // Then
            for (name, values) in [
                ("cdl2crows", cdl2crows(&o, &h, &l, &c)),
                ("cdl3blackcrows", cdl3blackcrows(&o, &h, &l, &c)),
                ("cdl3inside", cdl3inside(&o, &h, &l, &c)),
                ("cdl3linestrike", cdl3linestrike(&o, &h, &l, &c)),
                ("cdl3starsinsouth", cdl3starsinsouth(&o, &h, &l, &c)),
                ("cdl3whitesoldiers", cdl3whitesoldiers(&o, &h, &l, &c)),
                ("cdlabandonedbaby", cdlabandonedbaby(&o, &h, &l, &c, 0.3)),
                ("cdladvanceblock", cdladvanceblock(&o, &h, &l, &c)),
                ("cdlbreakaway", cdlbreakaway(&o, &h, &l, &c)),
                ("cdlconcealbabyswall", cdlconcealbabyswall(&o, &h, &l, &c)),
                ("cdlcounterattack", cdlcounterattack(&o, &h, &l, &c)),
                ("cdldarkcloudcover", cdldarkcloudcover(&o, &h, &l, &c, 0.5)),
                (
                    "cdleveningdojistar",
                    cdleveningdojistar(&o, &h, &l, &c, 0.3),
                ),
                ("cdleveningstar", cdleveningstar(&o, &h, &l, &c, 0.3)),
                ("cdlgapsidesidewhite", cdlgapsidesidewhite(&o, &h, &l, &c)),
                ("cdlidentical3crows", cdlidentical3crows(&o, &h, &l, &c)),
                ("cdlkicking", cdlkicking(&o, &h, &l, &c)),
                ("cdlkickingbylength", cdlkickingbylength(&o, &h, &l, &c)),
                ("cdlladderbottom", cdlladderbottom(&o, &h, &l, &c)),
                ("cdlmathold", cdlmathold(&o, &h, &l, &c, 0.5)),
                (
                    "cdlmorningdojistar",
                    cdlmorningdojistar(&o, &h, &l, &c, 0.3),
                ),
                ("cdlmorningstar", cdlmorningstar(&o, &h, &l, &c, 0.3)),
                ("cdlrisefall3methods", cdlrisefall3methods(&o, &h, &l, &c)),
                ("cdlseparatinglines", cdlseparatinglines(&o, &h, &l, &c)),
                ("cdlstalledpattern", cdlstalledpattern(&o, &h, &l, &c)),
                ("cdltasukigap", cdltasukigap(&o, &h, &l, &c)),
                ("cdltristar", cdltristar(&o, &h, &l, &c)),
                ("cdlunique3river", cdlunique3river(&o, &h, &l, &c)),
                ("cdlupsidegap2crows", cdlupsidegap2crows(&o, &h, &l, &c)),
                ("cdldoji", cdldoji(&o, &h, &l, &c)),
                ("cdldragonflydoji", cdldragonflydoji(&o, &h, &l, &c)),
                ("cdlgravestonedoji", cdlgravestonedoji(&o, &h, &l, &c)),
                ("cdllongleggeddoji", cdllongleggeddoji(&o, &h, &l, &c)),
                ("cdlrickshawman", cdlrickshawman(&o, &h, &l, &c)),
                ("cdltakuri", cdltakuri(&o, &h, &l, &c)),
                ("cdlspinningtop", cdlspinningtop(&o, &h, &l, &c)),
                ("cdlhighwave", cdlhighwave(&o, &h, &l, &c)),
                ("cdllongline", cdllongline(&o, &h, &l, &c)),
                ("cdlshortline", cdlshortline(&o, &h, &l, &c)),
                ("cdlmarubozu", cdlmarubozu(&o, &h, &l, &c)),
                ("cdlclosingmarubozu", cdlclosingmarubozu(&o, &h, &l, &c)),
                ("cdlbelthold", cdlbelthold(&o, &h, &l, &c)),
                ("cdlhammer", cdlhammer(&o, &h, &l, &c)),
                ("cdlhangingman", cdlhangingman(&o, &h, &l, &c)),
                ("cdlinvertedhammer", cdlinvertedhammer(&o, &h, &l, &c)),
                ("cdlshootingstar", cdlshootingstar(&o, &h, &l, &c)),
                ("cdlengulfing", cdlengulfing(&o, &h, &l, &c)),
                ("cdlharami", cdlharami(&o, &h, &l, &c)),
                ("cdlharamicross", cdlharamicross(&o, &h, &l, &c)),
                ("cdldojistar", cdldojistar(&o, &h, &l, &c)),
                ("cdlhomingpigeon", cdlhomingpigeon(&o, &h, &l, &c)),
                ("cdlmatchinglow", cdlmatchinglow(&o, &h, &l, &c)),
                ("cdlsticksandwich", cdlsticksandwich(&o, &h, &l, &c)),
                ("cdlpiercing", cdlpiercing(&o, &h, &l, &c)),
                ("cdlonneck", cdlonneck(&o, &h, &l, &c)),
                ("cdlinneck", cdlinneck(&o, &h, &l, &c)),
                ("cdlthrusting", cdlthrusting(&o, &h, &l, &c)),
                ("cdl3outside", cdl3outside(&o, &h, &l, &c)),
                ("cdlxsidegap3methods", cdlxsidegap3methods(&o, &h, &l, &c)),
                ("cdlhikkake", cdlhikkake(&o, &h, &l, &c)),
                ("cdlhikkakemod", cdlhikkakemod(&o, &h, &l, &c)),
            ] {
                let expected =
                    load_expected::<Option<i16>>(&format!("../data/expected/{name}_{symbol}.json"));
                assert_eq!(values, expected, "{name} {symbol}");
            }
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

    fn assert_window_restart(
        first: usize,
        expected: f64,
        calculate: impl Fn(&[Option<f64>]) -> Vec<Option<f64>>,
    ) {
        for gap in [None, Some(f64::NAN)] {
            let run = [1., 2., 4., 5.].map(Some);
            let prices = [&run[..], &[gap], &run].concat();
            assert_eq!(calculate(&prices[..first]), vec![None; first]);
            let values = calculate(&prices);
            assert_eq!(calculate(&prices[..=first]), values[..=first]);
            assert!(values[..first].iter().all(Option::is_none));
            assert!((values[first].unwrap() - expected).abs() < 1e-12);
            assert_eq!(values[4], None);
            assert_eq!(values[..4], values[5..]);
        }
    }

    #[test]
    fn alma_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, 2.274068619061197, |p| alma(p, 3, 3., 0.5));
    }

    #[test]
    fn cmou_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, 100., |p| cmou(p, 2));
    }

    #[test]
    fn linearreg_angle_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, 1.5_f64.atan().to_degrees(), |p| linearreg_angle(p, 3));
    }

    #[test]
    fn linearreg_intercept_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, 5. / 6., |p| linearreg_intercept(p, 3));
    }

    #[test]
    fn dpo_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, -2., |p| dpo(p, 2));
    }

    #[test]
    fn cmo_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, 100., |p| cmo(p, 2));
    }

    #[test]
    fn kama_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, 2. + 8. / 9., |p| kama(p, 2));
    }

    #[test]
    fn linearreg_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, 23. / 6., |p| linearreg(p, 3));
    }

    #[test]
    fn linearreg_slope_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, 1.5, |p| linearreg_slope(p, 3));
    }

    #[test]
    fn tsf_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, 16. / 3., |p| tsf(p, 3));
    }

    #[test]
    fn trima_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, 2.25, |p| trima(p, 3));
    }

    #[test]
    fn ao_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, 2. / 3., |p| ao(p, p, 2, 3));
    }

    #[test]
    fn ac_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(3, 1. / 12., |p| ac(p, p, 2, 3, 2));
    }

    #[test]
    fn er_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, 1., |p| er(p, 2));
    }

    #[test]
    fn imi_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(1, 100., |p| imi(&[Some(1.); 9][..p.len()], p, 2));
    }

    #[test]
    fn adr_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(1, 0.5, |p| adr(p, &[Some(1.); 9][..p.len()], 2));
    }

    #[test]
    fn qstick_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(1, -0.5, |p| qstick(p, &[Some(1.); 9][..p.len()], 2));
    }

    #[test]
    fn rvol_restarts_after_missing_or_nonfinite_input() {
        assert_window_restart(2, 8. / 3., |p| rvol(p, 2));
    }

    fn prices_with_gaps_during_and_after_warmup() -> Vec<Option<f64>> {
        let mut prices: Vec<_> = (1..=8).map(|i| Some(i as f64)).collect();
        prices.insert(1, None);
        prices.insert(8, None);
        prices
    }

    #[test]
    fn apo_skips_gaps_during_and_after_warmup() {
        let oscillator = apo(&prices_with_gaps_during_and_after_warmup(), 2, 3);
        assert_eq!(&oscillator[..4], &[None, None, None, Some(0.5)]);
        assert_eq!(&oscillator[8..], &[None, Some(0.5)]);
    }

    #[test]
    fn t3_skips_gaps_during_and_after_warmup() {
        let average = t3(&prices_with_gaps_during_and_after_warmup(), 2, 0.);
        assert_eq!(&average[..7], &[None; 7]);
        assert_eq!(&average[7..], &[Some(5.5), None, Some(6.5)]);
    }

    #[test]
    fn mama_applies_the_fixed_gain_to_the_first_eligible_impulse() {
        let mut prices = [Some(0.); 33];
        prices[32] = Some(8.);
        assert_eq!(mama(&prices, 0.5, 0.5).0[32], Some(4.));
    }

    #[test]
    fn fama_follows_the_first_mama_impulse_at_half_the_gain() {
        let mut prices = [Some(0.); 33];
        prices[32] = Some(8.);
        assert_eq!(mama(&prices, 0.5, 0.5).1[32], Some(1.));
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
    fn cmo_preserves_zero_and_retains_the_direction_of_small_changes() {
        // Given
        let mut prices = [Some(10.0); 64];
        prices[3] = Some(11.0);
        // When
        let momentum = cmo(&prices, 2);
        // Then
        assert_eq!(momentum[2], Some(0.0));
        assert!((momentum[63].unwrap() + 100.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn bop_returns_zero_for_a_flat_bar_and_none_for_a_gap() {
        let bars = [Some(1.0), None, Some(1.0)];
        let power = bop(&bars, &bars, &bars, &bars);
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
    fn pvt_keeps_the_total_without_bridging_missing_closes() {
        let prices = [
            Some(1.),
            Some(2.),
            None,
            Some(4.),
            Some(2.),
            Some(0.),
            Some(5.),
        ];
        assert_eq!(
            pvt(&prices, &[Some(10.); 7]),
            [
                Some(0.),
                Some(10.),
                None,
                Some(10.),
                Some(5.),
                Some(-5.),
                Some(-5.)
            ]
        );
    }

    #[test]
    fn wad_keeps_the_total_without_bridging_missing_closes() {
        let prices = [Some(1.), Some(2.), None, Some(4.), Some(2.)];
        assert_eq!(
            wad(&prices, &prices, &prices),
            [Some(0.), Some(1.), None, Some(1.), Some(-1.)]
        );
    }

    #[test]
    fn ibs_distinguishes_flat_bars_from_missing_prices_and_closes_at_the_low() {
        let high = [Some(1.), None, Some(2.)];
        let low = [Some(1.); 3];
        assert_eq!(ibs(&high, &low, &low), [Some(0.5), None, Some(0.)]);
    }

    #[test]
    fn flat_bars_have_neutral_momentum_and_zero_average_volume_is_unavailable() {
        let flat = [Some(2.0); 3];
        let volumes = [Some(0.0), Some(0.0), Some(3.0), Some(0.0)];
        assert_eq!(imi(&flat, &flat, 2), [None, Some(50.0), Some(50.0)]);
        assert_eq!(er(&flat, 2), [None, None, Some(1.0)]);
        assert_eq!(rvol(&volumes, 2), [None, None, None, Some(0.0)]);
    }

    const PRICES_WITH_GAP: [Option<f64>; 7] = [
        Some(1.),
        Some(2.),
        Some(3.),
        Some(4.),
        None,
        Some(5.),
        Some(6.),
    ];

    #[test]
    fn rma_resumes_with_the_previous_average_after_a_gap() {
        assert_eq!(
            rma(&PRICES_WITH_GAP, 2),
            [
                None,
                Some(1.5),
                Some(2.25),
                Some(3.125),
                None,
                Some(4.0625),
                Some(5.03125)
            ]
        );
    }

    #[test]
    fn zlema_waits_for_the_lagged_price_after_a_gap() {
        assert_eq!(
            zlema(&PRICES_WITH_GAP, 3),
            [None, None, None, Some(4.), None, None, Some(5.5)]
        );
    }

    #[test]
    fn tsi_waits_for_a_complete_change_after_a_gap() {
        assert_eq!(
            tsi(&PRICES_WITH_GAP, 2, 2),
            [None, None, None, Some(100.), None, None, Some(100.)]
        );
    }

    #[test]
    fn ssf_restarts_after_a_gap_even_for_short_periods() {
        let mut prices = [Some(5.0); 9];
        prices[4] = None;
        let values = ssf(&prices, 2);
        assert_eq!(&values[..3], &[None; 3]);
        assert!((values[3].unwrap() - 5.0).abs() < 1e-12);
        assert_eq!(values[4], None);
        assert_eq!(values[..4], values[5..]);
    }

    #[test]
    fn tsi_and_cmou_return_zero_for_flat_prices() {
        let flat = [Some(1.0); 4];
        assert_eq!(tsi(&flat, 2, 2), [None, None, None, Some(0.0)]);
        assert_eq!(cmou(&flat, 2), [None, None, Some(0.0), Some(0.0)]);
    }

    #[test]
    fn marketfi_distinguishes_zero_volume_from_missing_or_nonfinite_volume() {
        let flat = [Some(1.0); 4];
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
