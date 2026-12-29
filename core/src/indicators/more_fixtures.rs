use super::*;
use crate::testutils::{assert_indicator, load_data_nullable};

#[test]
fn indicators_follow_talib_on_both_markets() {
    for symbol in ["TSLA", "005930"] {
        let path = format!("../data/{symbol}.json");
        let [o, h, l, c, v] =
            ["o", "h", "l", "c", "v"].map(|field| load_data_nullable(&path, field));
        let periods: Vec<_> = (0..c.len()).map(|i| Some((2 + i % 29) as f64)).collect();
        assert_indicator("asi", symbol, &asi(&o, &h, &l, &c, 3.0));
        assert_indicator("choptr", symbol, &choptr(&h, &l, &c, 14));
        assert_indicator("crsi", symbol, &crsi(&c, 3, 2, 100));
        assert_indicator("dosc", symbol, &dosc(&c, 14, 5, 3, 9));
        let (fisher, trigger) = fisher(&h, &l, 10);
        assert_indicator("fisher_fisher", symbol, &fisher);
        assert_indicator("fisher_trigger", symbol, &trigger);
        let (swinghigh, swinglow) = fractal(&h, &l, 2, 2);
        assert_indicator("fractal_swinghigh", symbol, &swinghigh);
        assert_indicator("fractal_swinglow", symbol, &swinglow);
        let (k, d, j) = kdj(&h, &l, &c, 9, 3, MaType::Rma, 3, MaType::Rma);
        assert_indicator("kdj_k", symbol, &k);
        assert_indicator("kdj_d", symbol, &d);
        assert_indicator("kdj_j", symbol, &j);
        let (macd, macdsignal, macdhist) =
            macdext(&c, 12, MaType::Sma, 26, MaType::Sma, 9, MaType::Sma);
        assert_indicator("macdext_macd", symbol, &macd);
        assert_indicator("macdext_macdsignal", symbol, &macdsignal);
        assert_indicator("macdext_macdhist", symbol, &macdhist);
        let (macd, macdsignal, macdhist) = macdfix(&c, 9);
        assert_indicator("macdfix_macd", symbol, &macd);
        assert_indicator("macdfix_macdsignal", symbol, &macdsignal);
        assert_indicator("macdfix_macdhist", symbol, &macdhist);
        let (macdv, macdvsignal, macdvhist) = macdv(&h, &l, &c, 12, 26, 9);
        assert_indicator("macdv_macdv", symbol, &macdv);
        assert_indicator("macdv_macdvsignal", symbol, &macdvsignal);
        assert_indicator("macdv_macdvhist", symbol, &macdvhist);
        assert_indicator("pso", symbol, &pso(&h, &l, &c, 8, 5));
        assert_indicator("si", symbol, &si(&o, &h, &l, &c, 3.0));
        let (smi, smisignal) = smi(&h, &l, &c, 13, 2, 25, 9);
        assert_indicator("smi_smi", symbol, &smi);
        assert_indicator("smi_smisignal", symbol, &smisignal);
        let (plusvi, minusvi) = vortex(&h, &l, &c, 14);
        assert_indicator("vortex_plusvi", symbol, &plusvi);
        assert_indicator("vortex_minusvi", symbol, &minusvi);
        let (upperband, middleband, lowerband) = accbands(&h, &l, &c, 20);
        assert_indicator("accbands_upperband", symbol, &upperband);
        assert_indicator("accbands_middleband", symbol, &middleband);
        assert_indicator("accbands_lowerband", symbol, &lowerband);
        let (long, short) = ce(&h, &l, &c, 22, 3.0);
        assert_indicator("ce_long", symbol, &long);
        assert_indicator("ce_short", symbol, &short);
        let (highstop, lowstop) = cksp(&h, &l, &c, 10, 1.0, 9);
        assert_indicator("cksp_highstop", symbol, &highstop);
        assert_indicator("cksp_lowstop", symbol, &lowstop);
        let (upperband, middleband, lowerband) = cpr(&h, &l, &c);
        assert_indicator("cpr_upperband", symbol, &upperband);
        assert_indicator("cpr_middleband", symbol, &middleband);
        assert_indicator("cpr_lowerband", symbol, &lowerband);
        assert_indicator("ma", symbol, &ma(&c, 30, MaType::Sma));
        assert_indicator("mavp", symbol, &mavp(&c, &periods, 2, 30, MaType::Sma));
        assert_indicator("mcgd", symbol, &mcgd(&c, 14));
        let (haopen, hahigh, halow, haclose) = ha(&o, &h, &l, &c);
        assert_indicator("ha_haopen", symbol, &haopen);
        assert_indicator("ha_hahigh", symbol, &hahigh);
        assert_indicator("ha_halow", symbol, &halow);
        assert_indicator("ha_haclose", symbol, &haclose);
        assert_indicator("kurtosis", symbol, &kurtosis(&c, 30));
        assert_indicator("sharpe", symbol, &sharpe(&c, 20, 0.0, 252.0));
        assert_indicator("skew", symbol, &skew(&c, 30));
        assert_indicator("sortino", symbol, &sortino(&c, 20, 0.0, 252.0));
        assert_indicator(
            "rogerssatchell",
            symbol,
            &rogerssatchell(&o, &h, &l, &c, 10, 252.0),
        );
        assert_indicator("rvi", symbol, &rvi(&c, 14, 10));
        assert_indicator("rvir", symbol, &rvir(&h, &l, 14, 10));
        let (kvo, kvosignal) = kvo(&h, &l, &c, &v, 34, 55, 13);
        assert_indicator("kvo_kvo", symbol, &kvo);
        assert_indicator("kvo_kvosignal", symbol, &kvosignal);
    }
}
