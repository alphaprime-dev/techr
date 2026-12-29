use polars_core::export::arrow::bitmap::{Bitmap, MutableBitmap};
use polars_core::prelude::*;
use pyo3_polars::derive::polars_expr;
use serde::Deserialize;
use techr_core as core;
use techr_core::{
    bband_lower as techr_bband_lower, bband_middle as techr_bband_middle,
    bband_upper as techr_bband_upper, disparity as techr_disparity, ema as techr_ema,
    ichimoku_base_line as techr_ichimoku_base_line,
    ichimoku_conversion_line_for_base as techr_ichimoku_conversion_line,
    ichimoku_lagging_span as techr_ichimoku_lagging_span,
    ichimoku_leading_span_a as techr_ichimoku_leading_span_a,
    ichimoku_leading_span_b as techr_ichimoku_leading_span_b,
    macd_histogram as techr_macd_histogram, macd_line as techr_macd_line,
    macd_signal as techr_macd_signal, sma as techr_sma, stoch_percent_d as techr_stoch_percent_d,
    stoch_percent_k as techr_stoch_percent_k, stochf_percent_d as techr_stochf_percent_d,
    stochf_percent_k as techr_stochf_percent_k, wma as techr_wma,
};

fn dense_studies<const N: usize, const M: usize>(
    inputs: &[Series],
    compute: impl FnOnce([core::FinitePrices<'_>; N]) -> Option<([Vec<f64>; M], usize)>,
) -> Option<[Series; M]> {
    let cols = dense_columns::<N>(inputs)?;
    let finite = cols.map(core::FinitePrices::new);
    if finite.iter().any(Option::is_none) {
        return None;
    }
    let (values, warmup) = compute(finite.map(Option::unwrap))?;
    Some(values.map(|v| {
        if v.iter().fold(false, |missing, x| missing | x.is_nan()) {
            return v
                .into_iter()
                .enumerate()
                .map(|(i, x)| (i >= warmup && !x.is_nan()).then_some(x))
                .collect();
        }
        with_warmup(v, warmup)
    }))
}

macro_rules! study_fields {
    ($schema:ident, $convert:ident, $( $key:ident ),+) => {
        fn $schema(inputs: &[Field]) -> PolarsResult<Field> {
            Ok(Field::new(inputs[0].name().clone(), DataType::Struct(vec![
                $(Field::new(stringify!($key).into(), DataType::Float64)),+
            ])))
        }
        fn $convert(($($key),+): ($(study_fields!(@column $key)),+)) -> PolarsResult<Series> {
            let fields = [$($key.with_name(stringify!($key).into())),+];
            Ok(StructChunked::from_series("".into(), &fields)?.into_series())
        }
    };
    (@column $name:ident) => { Series };
}
#[polars_expr(output_type=Float64)]
fn ht_dcperiod(inputs: &[Series]) -> PolarsResult<Series> {
    if let Some([a]) = dense_studies(inputs, |[x]| x.ht_dcperiod()) {
        return Ok(a);
    }
    let column = broadcast_columns(inputs);
    let result = core::ht_dcperiod(&column(&inputs[0])?);
    Ok(option_vec_to_series(result))
}
#[polars_expr(output_type=Float64)]
fn ht_dcphase(inputs: &[Series]) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let result = core::ht_dcphase(&column(&inputs[0])?);
    Ok(option_vec_to_series(result))
}
study_fields!(ht_phasor_fields, ht_phasor_output, inphase, quadrature);
#[polars_expr(output_type_func=ht_phasor_fields)]
fn ht_phasor(inputs: &[Series]) -> PolarsResult<Series> {
    if let Some([a, b]) = dense_studies(inputs, |[x]| x.ht_phasor()) {
        return ht_phasor_output((a, b));
    }
    let column = broadcast_columns(inputs);
    let result = core::ht_phasor(&column(&inputs[0])?);
    ht_phasor_output((
        option_vec_to_series(result.0),
        option_vec_to_series(result.1),
    ))
}
study_fields!(ht_sine_fields, ht_sine_output, sine, leadsine);
#[polars_expr(output_type_func=ht_sine_fields)]
fn ht_sine(inputs: &[Series]) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let result = core::ht_sine(&column(&inputs[0])?);
    ht_sine_output((
        option_vec_to_series(result.0),
        option_vec_to_series(result.1),
    ))
}
#[polars_expr(output_type=Float64)]
fn ht_trendmode(inputs: &[Series]) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let result = core::ht_trendmode(&column(&inputs[0])?);
    Ok(option_vec_to_series(result))
}
#[polars_expr(output_type=Float64)]
fn ht_trendline(inputs: &[Series]) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let result = core::ht_trendline(&column(&inputs[0])?);
    Ok(option_vec_to_series(result))
}
#[polars_expr(output_type=Float64)]
fn swak_2php(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.swak_2php(kwargs.period as usize)) {
        return Ok(series);
    }
    let column = broadcast_columns(inputs);
    let result = core::swak_2php(&column(&inputs[0])?, kwargs.period as usize);
    Ok(option_vec_to_series(result))
}
#[derive(Deserialize)]
struct SwakBpKwargs {
    period: u32,
    delta: f64,
}
#[polars_expr(output_type=Float64)]
fn swak_bp(inputs: &[Series], kwargs: SwakBpKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.swak_bp(kwargs.period as usize, kwargs.delta))
    {
        return Ok(series);
    }
    let column = broadcast_columns(inputs);
    let result = core::swak_bp(&column(&inputs[0])?, kwargs.period as usize, kwargs.delta);
    Ok(option_vec_to_series(result))
}
#[polars_expr(output_type=Float64)]
fn swak_hp(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.swak_hp(kwargs.period as usize)) {
        return Ok(series);
    }
    let column = broadcast_columns(inputs);
    let result = core::swak_hp(&column(&inputs[0])?, kwargs.period as usize);
    Ok(option_vec_to_series(result))
}
#[polars_expr(output_type=Float64)]
fn swak_butter(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.swak_butter(kwargs.period as usize)) {
        return Ok(series);
    }
    let column = broadcast_columns(inputs);
    let result = core::swak_butter(&column(&inputs[0])?, kwargs.period as usize);
    Ok(option_vec_to_series(result))
}
#[polars_expr(output_type=Float64)]
fn swak_gauss(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.swak_gauss(kwargs.period as usize)) {
        return Ok(series);
    }
    let column = broadcast_columns(inputs);
    let result = core::swak_gauss(&column(&inputs[0])?, kwargs.period as usize);
    Ok(option_vec_to_series(result))
}
#[derive(Deserialize)]
struct SarextKwargs {
    start_value: f64,
    offset_on_reverse: f64,
    acceleration_init_long: f64,
    acceleration_long: f64,
    acceleration_max_long: f64,
    acceleration_init_short: f64,
    acceleration_short: f64,
    acceleration_max_short: f64,
}
#[polars_expr(output_type=Float64)]
fn sarext(inputs: &[Series], kwargs: SarextKwargs) -> PolarsResult<Series> {
    let start_value = kwargs.start_value;
    let offset_on_reverse = kwargs.offset_on_reverse;
    let long = [
        kwargs.acceleration_init_long,
        kwargs.acceleration_long,
        kwargs.acceleration_max_long,
    ];
    let short = [
        kwargs.acceleration_init_short,
        kwargs.acceleration_short,
        kwargs.acceleration_max_short,
    ];
    if let Some([a]) = dense_studies(inputs, |[x, low]| {
        x.sarext(&low, start_value, offset_on_reverse, long, short)
    }) {
        return Ok(a);
    }
    let column = broadcast_columns(inputs);
    let result = core::sarext(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        start_value,
        offset_on_reverse,
        long,
        short,
    );
    Ok(option_vec_to_series(result))
}
#[derive(Deserialize)]
struct ZigzagKwargs {
    sensitivity: f64,
    min_trend_length: u32,
}
study_fields!(zigzag_fields, zigzag_output, zigzag, trend, pivotidx);
#[polars_expr(output_type_func=zigzag_fields)]
fn zigzag(inputs: &[Series], kwargs: ZigzagKwargs) -> PolarsResult<Series> {
    let sensitivity = kwargs.sensitivity;
    let min_trend_length = kwargs.min_trend_length as usize;
    if let Some([a, b, c]) = dense_studies(inputs, |[x, low]| {
        x.zigzag(&low, sensitivity, min_trend_length)
    }) {
        return zigzag_output((a, b, c));
    }
    let column = broadcast_columns(inputs);
    let result = core::zigzag(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        sensitivity,
        min_trend_length,
    );
    zigzag_output((
        option_vec_to_series(result.0),
        option_vec_to_series(result.1),
        option_vec_to_series(result.2),
    ))
}
#[polars_expr(output_type=Float64)]
fn frama(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let period = kwargs.period as usize;
    if let Some([a]) = dense_studies(inputs, |[x, low]| x.frama(&low, period)) {
        return Ok(a);
    }
    let column = broadcast_columns(inputs);
    let result = core::frama(&column(&inputs[0])?, &column(&inputs[1])?, period);
    Ok(option_vec_to_series(result))
}
#[derive(Deserialize)]
struct AlligatorKwargs {
    jaw_period: u32,
    teeth_period: u32,
    lips_period: u32,
}
study_fields!(alligator_fields, alligator_output, jaw, teeth, lips);
#[polars_expr(output_type_func=alligator_fields)]
fn alligator(inputs: &[Series], kwargs: AlligatorKwargs) -> PolarsResult<Series> {
    let periods = [
        kwargs.jaw_period as usize,
        kwargs.teeth_period as usize,
        kwargs.lips_period as usize,
    ];
    if let Some([a, b, c]) = dense_studies(inputs, |[x, low]| x.alligator(&low, periods)) {
        return alligator_output((a, b, c));
    }
    let column = broadcast_columns(inputs);
    let result = core::alligator(&column(&inputs[0])?, &column(&inputs[1])?, periods);
    alligator_output((
        option_vec_to_series(result.0),
        option_vec_to_series(result.1),
        option_vec_to_series(result.2),
    ))
}
#[derive(Deserialize)]
struct GatorKwargs {
    jaw_period: u32,
    jaw_shift: u32,
    teeth_period: u32,
    teeth_shift: u32,
    lips_period: u32,
    lips_shift: u32,
}
study_fields!(gator_fields, gator_output, upper, lower);
#[polars_expr(output_type_func=gator_fields)]
fn gator(inputs: &[Series], kwargs: GatorKwargs) -> PolarsResult<Series> {
    let periods = [
        kwargs.jaw_period as usize,
        kwargs.teeth_period as usize,
        kwargs.lips_period as usize,
    ];
    let shifts = [
        kwargs.jaw_shift as usize,
        kwargs.teeth_shift as usize,
        kwargs.lips_shift as usize,
    ];
    if let Some([a, b]) = dense_studies(inputs, |[x, low]| x.gator(&low, periods, shifts)) {
        return gator_output((a, b));
    }
    let column = broadcast_columns(inputs);
    let result = core::gator(&column(&inputs[0])?, &column(&inputs[1])?, periods, shifts);
    gator_output((
        option_vec_to_series(result.0),
        option_vec_to_series(result.1),
    ))
}
#[derive(Deserialize)]
struct KstKwargs {
    roc1_period: u32,
    roc2_period: u32,
    roc3_period: u32,
    roc4_period: u32,
    sma1_period: u32,
    sma2_period: u32,
    sma3_period: u32,
    sma4_period: u32,
    signal_period: u32,
}
study_fields!(kst_fields, kst_output, kst, kstsignal);
#[polars_expr(output_type_func=kst_fields)]
fn kst(inputs: &[Series], kwargs: KstKwargs) -> PolarsResult<Series> {
    let roc = [
        kwargs.roc1_period as usize,
        kwargs.roc2_period as usize,
        kwargs.roc3_period as usize,
        kwargs.roc4_period as usize,
    ];
    let periods = [
        kwargs.sma1_period as usize,
        kwargs.sma2_period as usize,
        kwargs.sma3_period as usize,
        kwargs.sma4_period as usize,
    ];
    let signal_period = kwargs.signal_period as usize;
    if let Some([a, b]) = dense_studies(inputs, |[x]| {
        x.kstext(
            roc,
            periods,
            signal_period,
            core::MaType::Sma,
            core::MaType::Sma,
        )
    }) {
        return kst_output((a, b));
    }
    let column = broadcast_columns(inputs);
    let result = core::kst(&column(&inputs[0])?, roc, periods, signal_period);
    kst_output((
        option_vec_to_series(result.0),
        option_vec_to_series(result.1),
    ))
}
#[derive(Deserialize)]
struct KstextKwargs {
    roc1_period: u32,
    roc2_period: u32,
    roc3_period: u32,
    roc4_period: u32,
    ma1_period: u32,
    ma2_period: u32,
    ma3_period: u32,
    ma4_period: u32,
    signal_period: u32,
    roc_ma_type: u8,
    signal_ma_type: u8,
}
study_fields!(kstext_fields, kstext_output, kst, kstsignal);
#[polars_expr(output_type_func=kstext_fields)]
fn kstext(inputs: &[Series], kwargs: KstextKwargs) -> PolarsResult<Series> {
    let roc = [
        kwargs.roc1_period as usize,
        kwargs.roc2_period as usize,
        kwargs.roc3_period as usize,
        kwargs.roc4_period as usize,
    ];
    let periods = [
        kwargs.ma1_period as usize,
        kwargs.ma2_period as usize,
        kwargs.ma3_period as usize,
        kwargs.ma4_period as usize,
    ];
    let signal_period = kwargs.signal_period as usize;
    let roc_ma = core::MaType::from_code(kwargs.roc_ma_type)
        .ok_or_else(|| polars_err!(ComputeError:"invalid ma_type"))?;
    let signal_ma = core::MaType::from_code(kwargs.signal_ma_type)
        .ok_or_else(|| polars_err!(ComputeError:"invalid ma_type"))?;
    if let Some([a, b]) = dense_studies(inputs, |[x]| {
        x.kstext(roc, periods, signal_period, roc_ma, signal_ma)
    }) {
        return kstext_output((a, b));
    }
    let column = broadcast_columns(inputs);
    let result = core::kstext(
        &column(&inputs[0])?,
        roc,
        periods,
        signal_period,
        roc_ma,
        signal_ma,
    );
    kstext_output((
        option_vec_to_series(result.0),
        option_vec_to_series(result.1),
    ))
}
#[derive(Deserialize)]
struct StcKwargs {
    fast_period: u32,
    slow_period: u32,
    cycle_period: u32,
}
#[polars_expr(output_type=Float64)]
fn stc(inputs: &[Series], kwargs: StcKwargs) -> PolarsResult<Series> {
    let fast_period = kwargs.fast_period as usize;
    let slow_period = kwargs.slow_period as usize;
    let cycle_period = kwargs.cycle_period as usize;
    if let Some([a]) = dense_studies(inputs, |[x]| x.stc(fast_period, slow_period, cycle_period)) {
        return Ok(a);
    }
    let column = broadcast_columns(inputs);
    let result = core::stc(&column(&inputs[0])?, fast_period, slow_period, cycle_period);
    Ok(option_vec_to_series(result))
}
#[derive(Deserialize)]
struct SqzmomKwargs {
    bb_period: u32,
    nb_dev: f64,
    kc_period: u32,
    factor_wide: f64,
    factor_normal: f64,
    factor_narrow: f64,
}
study_fields!(sqzmom_fields, sqzmom_output, momentum, squeeze);
#[polars_expr(output_type_func=sqzmom_fields)]
fn sqzmom(inputs: &[Series], kwargs: SqzmomKwargs) -> PolarsResult<Series> {
    let bb_period = kwargs.bb_period as usize;
    let nb_dev = kwargs.nb_dev;
    let kc_period = kwargs.kc_period as usize;
    let factors = [
        kwargs.factor_wide,
        kwargs.factor_normal,
        kwargs.factor_narrow,
    ];
    if let Some([a, b]) = dense_studies(inputs, |[x, low, close]| {
        x.sqzmom(&low, &close, bb_period, nb_dev, kc_period, factors)
    }) {
        return sqzmom_output((a, b));
    }
    let column = broadcast_columns(inputs);
    let result = core::sqzmom(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        &column(&inputs[2])?,
        bb_period,
        nb_dev,
        kc_period,
        factors,
    );
    sqzmom_output((
        option_vec_to_series(result.0),
        option_vec_to_series(result.1),
    ))
}
#[derive(Deserialize)]
struct WavetrendKwargs {
    channel_period: u32,
    average_period: u32,
    signal_period: u32,
}
study_fields!(wavetrend_fields, wavetrend_output, wt1, wt2);
#[polars_expr(output_type_func=wavetrend_fields)]
fn wavetrend(inputs: &[Series], kwargs: WavetrendKwargs) -> PolarsResult<Series> {
    let channel_period = kwargs.channel_period as usize;
    let average_period = kwargs.average_period as usize;
    let signal_period = kwargs.signal_period as usize;
    if let Some([a, b]) = dense_studies(inputs, |[x, low, close]| {
        x.wavetrend(&low, &close, channel_period, average_period, signal_period)
    }) {
        return wavetrend_output((a, b));
    }
    let column = broadcast_columns(inputs);
    let result = core::wavetrend(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        &column(&inputs[2])?,
        channel_period,
        average_period,
        signal_period,
    );
    wavetrend_output((
        option_vec_to_series(result.0),
        option_vec_to_series(result.1),
    ))
}
#[derive(Deserialize)]
struct VidyaKwargs {
    period: u32,
    cmo_period: u32,
}
#[derive(Deserialize)]
struct CoppockKwargs {
    wma_period: u32,
    roc1_period: u32,
    roc2_period: u32,
}
#[derive(Deserialize)]
struct PercentileKwargs {
    period: u32,
    percentile: f64,
}
#[derive(Deserialize)]
struct BandWidthKwargs {
    ma_type: u8,
    period: u32,
    dev_up: f64,
    dev_down: f64,
}

#[derive(Deserialize)]
struct PeriodKwargs {
    period: u32,
}

#[derive(Deserialize)]
struct PeriodSignalKwargs {
    period: u32,
    signal_period: u32,
}

#[derive(Deserialize)]
struct BBandKwargs {
    period: u32,
    sigma: f64,
}

#[derive(Deserialize)]
struct AtrMultiplierKwargs {
    period: u32,
    multiplier: f64,
}

#[derive(Deserialize)]
struct ApoKwargs {
    fast_period: u32,
    slow_period: u32,
    ma_type: u8,
}
#[derive(Deserialize)]
struct FastSlowKwargs {
    fast_period: u32,
    slow_period: u32,
}

#[derive(Deserialize)]
struct FastSlowSignalKwargs {
    fast_period: u32,
    slow_period: u32,
    signal_period: u32,
}

#[derive(Deserialize)]
struct StochFKwargs {
    fastk_period: u32,
    fastd_period: u32,
}

#[derive(Deserialize)]
struct StochKwargs {
    fastk_period: u32,
    slowk_period: u32,
    slowd_period: u32,
}

#[derive(Deserialize)]
struct IchimokuConversionKwargs {
    period: u32,
    base_line_period: Option<u32>,
}

#[derive(Deserialize)]
struct IchimokuLeadingSpanAKwargs {
    base_line_period: u32,
    conversion_line_period: u32,
}

#[derive(Deserialize)]
struct IchimokuLeadingSpanBKwargs {
    period: u32,
    base_line_period: u32,
}

#[derive(Deserialize)]
struct IchimokuLaggingSpanKwargs {
    base_line_period: u32,
}

#[derive(Deserialize)]
struct DmiAdxKwargs {
    dmi_period: u32,
    adx_period: u32,
}

#[derive(Deserialize)]
struct AdxrKwargs {
    dmi_period: u32,
    adx_period: u32,
    adxr_period: u32,
}

#[derive(Deserialize)]
struct EnvKwargs {
    period: u32,
    shift_percentage: f64,
}

#[derive(Deserialize)]
struct EomLineKwargs {
    period: u32,
    scale: f64,
}

#[derive(Deserialize)]
struct EomSignalKwargs {
    period: u32,
    signal_period: u32,
    scale: f64,
}

#[derive(Deserialize)]
struct MassiLineKwargs {
    period_ema: u32,
    period_sum: u32,
}

#[derive(Deserialize)]
struct MassiSignalKwargs {
    period_ema: u32,
    period_sum: u32,
    period_signal: u32,
}

#[derive(Deserialize)]
struct SignalKwargs {
    signal_period: u32,
}

#[derive(Deserialize)]
struct PeriodShortLongKwargs {
    period_short: u32,
    period_long: u32,
}

#[derive(Deserialize)]
struct PsarKwargs {
    increment: f64,
    initial_acceleration_factor: f64,
    max_acceleration_factor: f64,
}

#[derive(Deserialize)]
struct SonarLineKwargs {
    period: u32,
    step: u32,
}

#[derive(Deserialize)]
struct SonarSignalKwargs {
    period: u32,
    step: u32,
    signal_period: u32,
}

#[derive(Deserialize)]
struct StochRsiKwargs {
    period_rsi: u32,
    period_k: u32,
    period_d: u32,
}

#[derive(Deserialize)]
struct UltOscKwargs {
    period_short: u32,
    period_medium: u32,
    period_long: u32,
}

#[derive(Deserialize)]
struct AlmaKwargs {
    period: u32,
    sigma: f64,
    offset: f64,
}

#[derive(Deserialize)]
struct TsiKwargs {
    first_period: u32,
    second_period: u32,
}

#[derive(Deserialize)]
struct T3Kwargs {
    period: u32,
    vfactor: f64,
}

#[derive(Deserialize)]
struct MamaKwargs {
    fast_limit: f64,
    slow_limit: f64,
}

fn series_to_f64_vec(series: &Series) -> PolarsResult<Vec<Option<f64>>> {
    let casted = series.cast(&DataType::Float64)?;
    Ok(casted.f64()?.to_vec())
}

fn broadcast_columns(inputs: &[Series]) -> impl Fn(&Series) -> PolarsResult<Vec<Option<f64>>> {
    let len = inputs.iter().find(|s| s.len() != 1).map_or(1, |s| s.len());
    move |series| {
        let mut values = series_to_f64_vec(series)?;
        if values.len() == 1 {
            values.resize(len, values[0]);
        }
        Ok(values)
    }
}

fn option_vec_to_series(values: Vec<Option<f64>>) -> Series {
    values.into_iter().collect()
}

fn truncate(values: Vec<Option<f64>>, len: usize) -> Vec<Option<f64>> {
    values.into_iter().take(len).collect()
}

#[polars_expr(output_type=Float64)]
fn sma(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    let out = techr_sma(&input, kwargs.period as usize);
    Ok(option_vec_to_series(out))
}

#[polars_expr(output_type=Float64)]
fn wma(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    let out = techr_wma(&input, kwargs.period as usize);
    Ok(option_vec_to_series(out))
}

#[polars_expr(output_type=Float64)]
fn ema(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    let out = techr_ema(&input, kwargs.period as usize);
    Ok(option_vec_to_series(out))
}

#[polars_expr(output_type=Float64)]
fn hma(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::hma(
        &input,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn dema(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::dema(
        &input,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn tema(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::tema(
        &input,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn vwma(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let input = column(&inputs[0])?;
    let volume = column(&inputs[1])?;
    Ok(option_vec_to_series(core::vwma(
        &input,
        &volume,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn stddev(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::stddev(
        &input,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn disparity(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    let out = techr_disparity(&input, kwargs.period as usize);
    Ok(option_vec_to_series(out))
}

#[polars_expr(output_type=Float64)]
fn macd(inputs: &[Series], kwargs: FastSlowKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    let macd_line = techr_macd_line(
        &input,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
    );
    Ok(option_vec_to_series(macd_line))
}

#[polars_expr(output_type=Float64)]
fn macd_line(inputs: &[Series], kwargs: FastSlowKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(techr_macd_line(
        &input,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn macd_signal(inputs: &[Series], kwargs: FastSlowSignalKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    let signal_line = techr_macd_signal(
        &input,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
        kwargs.signal_period as usize,
    );
    Ok(option_vec_to_series(signal_line))
}

#[polars_expr(output_type=Float64)]
fn macd_hist(inputs: &[Series], kwargs: FastSlowSignalKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    let histogram = techr_macd_histogram(
        &input,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
        kwargs.signal_period as usize,
    );
    Ok(option_vec_to_series(histogram))
}

#[polars_expr(output_type=Float64)]
fn macd_histogram(inputs: &[Series], kwargs: FastSlowSignalKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(techr_macd_histogram(
        &input,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
        kwargs.signal_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn bband_middle(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    let middle = techr_bband_middle(&input, kwargs.period as usize);
    Ok(option_vec_to_series(middle))
}

#[polars_expr(output_type=Float64)]
fn bband_lower(inputs: &[Series], kwargs: BBandKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    let lower = techr_bband_lower(&input, kwargs.period as usize, Some(kwargs.sigma));
    Ok(option_vec_to_series(lower))
}

#[polars_expr(output_type=Float64)]
fn bband_upper(inputs: &[Series], kwargs: BBandKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    let upper = techr_bband_upper(&input, kwargs.period as usize, Some(kwargs.sigma));
    Ok(option_vec_to_series(upper))
}

#[polars_expr(output_type=Float64)]
fn stochf_percent_k(inputs: &[Series], kwargs: StochFKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    let percent_k = techr_stochf_percent_k(&highs, &lows, &closes, kwargs.fastk_period as usize);
    Ok(option_vec_to_series(percent_k))
}

#[polars_expr(output_type=Float64)]
fn stochf_percent_d(inputs: &[Series], kwargs: StochFKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    let percent_k = techr_stochf_percent_k(&highs, &lows, &closes, kwargs.fastk_period as usize);
    let percent_d = techr_stochf_percent_d(
        &percent_k,
        kwargs.fastk_period as usize,
        kwargs.fastd_period as usize,
    );
    Ok(option_vec_to_series(percent_d))
}

#[polars_expr(output_type=Float64)]
fn stoch_percent_k(inputs: &[Series], kwargs: StochKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    let percent_k = techr_stoch_percent_k(
        &highs,
        &lows,
        &closes,
        kwargs.fastk_period as usize,
        kwargs.slowk_period as usize,
    );
    Ok(option_vec_to_series(percent_k))
}

#[polars_expr(output_type=Float64)]
fn stoch_percent_d(inputs: &[Series], kwargs: StochKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    let percent_d = techr_stoch_percent_d(
        &highs,
        &lows,
        &closes,
        kwargs.fastk_period as usize,
        kwargs.slowk_period as usize,
        kwargs.slowd_period as usize,
    );
    Ok(option_vec_to_series(percent_d))
}

#[polars_expr(output_type=Float64)]
fn ichimoku_base_line(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(techr_ichimoku_base_line(
        &highs,
        &lows,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn ichimoku_conversion_line(
    inputs: &[Series],
    kwargs: IchimokuConversionKwargs,
) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(techr_ichimoku_conversion_line(
        &highs,
        &lows,
        kwargs.period as usize,
        kwargs.base_line_period.map(|value| value as usize),
    )))
}

#[polars_expr(output_type=Float64)]
fn ichimoku_leading_span_a(
    inputs: &[Series],
    kwargs: IchimokuLeadingSpanAKwargs,
) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let len = highs.len();
    Ok(option_vec_to_series(truncate(
        techr_ichimoku_leading_span_a(
            &highs,
            &lows,
            kwargs.conversion_line_period as usize,
            kwargs.base_line_period as usize,
        ),
        len,
    )))
}

#[polars_expr(output_type=Float64)]
fn ichimoku_leading_span_b(
    inputs: &[Series],
    kwargs: IchimokuLeadingSpanBKwargs,
) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let len = highs.len();
    Ok(option_vec_to_series(truncate(
        techr_ichimoku_leading_span_b(
            &highs,
            &lows,
            kwargs.period as usize,
            kwargs.base_line_period as usize,
        ),
        len,
    )))
}

#[polars_expr(output_type=Float64)]
fn ichimoku_lagging_span(
    inputs: &[Series],
    kwargs: IchimokuLaggingSpanKwargs,
) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(techr_ichimoku_lagging_span(
        &closes,
        kwargs.base_line_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn ad(inputs: &[Series]) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    let volumes = series_to_f64_vec(&inputs[3])?;
    Ok(option_vec_to_series(core::ad(
        &highs, &lows, &closes, &volumes,
    )))
}

#[polars_expr(output_type=Float64)]
fn adx(inputs: &[Series], kwargs: DmiAdxKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    Ok(option_vec_to_series(core::adx(
        &highs,
        &lows,
        &closes,
        kwargs.dmi_period as usize,
        kwargs.adx_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn adxr(inputs: &[Series], kwargs: AdxrKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    Ok(option_vec_to_series(core::adxr(
        &highs,
        &lows,
        &closes,
        kwargs.dmi_period as usize,
        kwargs.adx_period as usize,
        kwargs.adxr_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn aroon_up(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::aroon_up(
        &highs,
        &lows,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn aroon_down(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::aroon_down(
        &highs,
        &lows,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn aroonosc(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::aroonosc(
        &highs,
        &lows,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn atr(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let highs = column(&inputs[0])?;
    let lows = column(&inputs[1])?;
    let closes = column(&inputs[2])?;
    Ok(option_vec_to_series(core::atr(
        &highs,
        &lows,
        &closes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn natr(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let high = column(&inputs[0])?;
    let low = column(&inputs[1])?;
    let close = column(&inputs[2])?;
    Ok(option_vec_to_series(core::natr(
        &high,
        &low,
        &close,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn chop(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let high = column(&inputs[0])?;
    let low = column(&inputs[1])?;
    let close = column(&inputs[2])?;
    Ok(option_vec_to_series(core::chop(
        &high,
        &low,
        &close,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn kc_upper(inputs: &[Series], kwargs: AtrMultiplierKwargs) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let high = column(&inputs[0])?;
    let low = column(&inputs[1])?;
    let close = column(&inputs[2])?;
    Ok(option_vec_to_series(core::kc_upper(
        &high,
        &low,
        &close,
        kwargs.period as usize,
        kwargs.multiplier,
    )))
}

#[polars_expr(output_type=Float64)]
fn kc_middle(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let high = column(&inputs[0])?;
    let low = column(&inputs[1])?;
    let close = column(&inputs[2])?;
    Ok(option_vec_to_series(core::kc_middle(
        &high,
        &low,
        &close,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn kc_lower(inputs: &[Series], kwargs: AtrMultiplierKwargs) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let high = column(&inputs[0])?;
    let low = column(&inputs[1])?;
    let close = column(&inputs[2])?;
    Ok(option_vec_to_series(core::kc_lower(
        &high,
        &low,
        &close,
        kwargs.period as usize,
        kwargs.multiplier,
    )))
}

#[polars_expr(output_type=Float64)]
fn supertrend(inputs: &[Series], kwargs: AtrMultiplierKwargs) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let high = column(&inputs[0])?;
    let low = column(&inputs[1])?;
    let close = column(&inputs[2])?;
    Ok(option_vec_to_series(core::supertrend(
        &high,
        &low,
        &close,
        kwargs.period as usize,
        kwargs.multiplier,
    )))
}

#[polars_expr(output_type=Float64)]
fn cci(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    Ok(option_vec_to_series(core::cci_line(
        &highs,
        &lows,
        &closes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn cci_line(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    Ok(option_vec_to_series(core::cci_line(
        &highs,
        &lows,
        &closes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn cci_signal(inputs: &[Series], kwargs: PeriodSignalKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    Ok(option_vec_to_series(core::cci_signal(
        &highs,
        &lows,
        &closes,
        kwargs.period as usize,
        kwargs.signal_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn cmf(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    let volumes = series_to_f64_vec(&inputs[3])?;
    Ok(option_vec_to_series(core::cmf(
        &highs,
        &lows,
        &closes,
        &volumes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn co(inputs: &[Series], kwargs: PeriodShortLongKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    let volumes = series_to_f64_vec(&inputs[3])?;
    Ok(option_vec_to_series(core::co(
        &highs,
        &lows,
        &closes,
        &volumes,
        kwargs.period_short as usize,
        kwargs.period_long as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn cv(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::cv(
        &highs,
        &lows,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn dmi_plus(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    Ok(option_vec_to_series(core::dmi_plus(
        &highs,
        &lows,
        &closes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn dmi_minus(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    Ok(option_vec_to_series(core::dmi_minus(
        &highs,
        &lows,
        &closes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn efi(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    let volumes = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::efi(
        &closes,
        &volumes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn env_upper(inputs: &[Series], kwargs: EnvKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::env_upper(
        &input,
        kwargs.period as usize,
        kwargs.shift_percentage,
    )))
}

#[polars_expr(output_type=Float64)]
fn env_middle(inputs: &[Series], kwargs: EnvKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::env_middle(
        &input,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn env_lower(inputs: &[Series], kwargs: EnvKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::env_lower(
        &input,
        kwargs.period as usize,
        kwargs.shift_percentage,
    )))
}

#[polars_expr(output_type=Float64)]
fn eom_line(inputs: &[Series], kwargs: EomLineKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let volumes = series_to_f64_vec(&inputs[2])?;
    Ok(option_vec_to_series(core::eom_line(
        &highs,
        &lows,
        &volumes,
        kwargs.period as usize,
        kwargs.scale,
    )))
}

#[polars_expr(output_type=Float64)]
fn eom_signal(inputs: &[Series], kwargs: EomSignalKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let volumes = series_to_f64_vec(&inputs[2])?;
    Ok(option_vec_to_series(core::eom_signal(
        &highs,
        &lows,
        &volumes,
        kwargs.period as usize,
        kwargs.signal_period as usize,
        kwargs.scale,
    )))
}

#[polars_expr(output_type=Float64)]
fn erbear(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let lows = series_to_f64_vec(&inputs[0])?;
    let closes = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::erbear(
        &lows,
        &closes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn erbull(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let closes = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::erbull(
        &highs,
        &closes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn massi_line(inputs: &[Series], kwargs: MassiLineKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::massi_line(
        &highs,
        &lows,
        kwargs.period_ema as usize,
        kwargs.period_sum as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn massi_signal(inputs: &[Series], kwargs: MassiSignalKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::massi_signal(
        &highs,
        &lows,
        kwargs.period_ema as usize,
        kwargs.period_sum as usize,
        kwargs.period_signal as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn mfi(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    let volumes = series_to_f64_vec(&inputs[3])?;
    Ok(option_vec_to_series(core::mfi(
        &highs,
        &lows,
        &closes,
        &volumes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn mom(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::mom(
        &closes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn nvi_line(inputs: &[Series]) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    let volumes = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::nvi_line(&closes, &volumes)))
}

#[polars_expr(output_type=Float64)]
fn nvi_signal(inputs: &[Series], kwargs: SignalKwargs) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    let volumes = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::nvi_signal(
        &closes,
        &volumes,
        kwargs.signal_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn vwap(inputs: &[Series]) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let high = column(&inputs[0])?;
    let low = column(&inputs[1])?;
    let close = column(&inputs[2])?;
    let volume = column(&inputs[3])?;
    let trading_value = inputs.get(4).map(column).transpose()?;
    Ok(option_vec_to_series(core::vwap(
        &high,
        &low,
        &close,
        &volume,
        trading_value.as_deref(),
    )))
}

#[polars_expr(output_type=Float64)]
fn obv_line(inputs: &[Series]) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    let volumes = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::obv_line(&closes, &volumes)))
}

#[polars_expr(output_type=Float64)]
fn obv_signal(inputs: &[Series], kwargs: SignalKwargs) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    let volumes = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::obv_signal(
        &closes,
        &volumes,
        kwargs.signal_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn pchan_upper(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::pchan_upper(
        &highs,
        &lows,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn pchan_middle(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::pchan_middle(
        &highs,
        &lows,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn pchan_lower(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::pchan_lower(
        &highs,
        &lows,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn ppo_line(inputs: &[Series], kwargs: FastSlowKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::ppo_line(
        &input,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn ppo_signal(inputs: &[Series], kwargs: FastSlowSignalKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::ppo_signal(
        &input,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
        kwargs.signal_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn ppo_histogram(inputs: &[Series], kwargs: FastSlowSignalKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::ppo_histogram(
        &input,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
        kwargs.signal_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn psar(inputs: &[Series], kwargs: PsarKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    Ok(option_vec_to_series(core::psar(
        &highs,
        &lows,
        &closes,
        kwargs.increment,
        kwargs.initial_acceleration_factor,
        kwargs.max_acceleration_factor,
    )))
}

#[polars_expr(output_type=Float64)]
fn psl(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::psl(
        &closes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn pvi_line(inputs: &[Series]) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    let volumes = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::pvi_line(&closes, &volumes)))
}

#[polars_expr(output_type=Float64)]
fn pvi_signal(inputs: &[Series], kwargs: SignalKwargs) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    let volumes = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::pvi_signal(
        &closes,
        &volumes,
        kwargs.signal_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn pvo_line(inputs: &[Series], kwargs: FastSlowKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::pvo_line(
        &input,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn pvo_signal(inputs: &[Series], kwargs: FastSlowSignalKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::pvo_signal(
        &input,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
        kwargs.signal_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn pvo_histogram(inputs: &[Series], kwargs: FastSlowSignalKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::pvo_histogram(
        &input,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
        kwargs.signal_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn roc(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::roc(
        &closes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn rsi(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::rsi_line(
        &input,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn rsi_line(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::rsi_line(
        &input,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn rsi_signal(inputs: &[Series], kwargs: PeriodSignalKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::rsi_signal(
        &input,
        kwargs.period as usize,
        kwargs.signal_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn trix_line(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::trix_line(
        &input,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn trix_signal(inputs: &[Series], kwargs: PeriodSignalKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::trix_signal(
        &input,
        kwargs.period as usize,
        kwargs.signal_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn sonar_line(inputs: &[Series], kwargs: SonarLineKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::sonar_line(
        &input,
        kwargs.period as usize,
        kwargs.step as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn sonar_signal(inputs: &[Series], kwargs: SonarSignalKwargs) -> PolarsResult<Series> {
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::sonar_signal(
        &input,
        kwargs.period as usize,
        kwargs.step as usize,
        kwargs.signal_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn stochrsi_percent_k(inputs: &[Series], kwargs: StochRsiKwargs) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::stochrsi_percent_k(
        &closes,
        kwargs.period_rsi as usize,
        kwargs.period_k as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn stochrsi_percent_d(inputs: &[Series], kwargs: StochRsiKwargs) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    let (_, percent_d) = core::stochrsi(
        &closes,
        kwargs.period_rsi as usize,
        kwargs.period_k as usize,
        kwargs.period_d as usize,
    );
    Ok(option_vec_to_series(percent_d))
}

#[polars_expr(output_type=Float64)]
fn ultosc(inputs: &[Series], kwargs: UltOscKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    Ok(option_vec_to_series(core::ultosc(
        &highs,
        &lows,
        &closes,
        kwargs.period_short as usize,
        kwargs.period_medium as usize,
        kwargs.period_long as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn vr(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let closes = series_to_f64_vec(&inputs[0])?;
    let volumes = series_to_f64_vec(&inputs[1])?;
    Ok(option_vec_to_series(core::vr(
        &closes,
        &volumes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn willr(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let highs = series_to_f64_vec(&inputs[0])?;
    let lows = series_to_f64_vec(&inputs[1])?;
    let closes = series_to_f64_vec(&inputs[2])?;
    Ok(option_vec_to_series(core::willr(
        &highs,
        &lows,
        &closes,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn cmo(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.cmo(kwargs.period as usize)) {
        return Ok(series);
    }
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::cmo(
        &input,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn kama(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.kama(kwargs.period as usize)) {
        return Ok(series);
    }
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::kama(
        &input,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn trima(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.trima(kwargs.period as usize)) {
        return Ok(series);
    }
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(core::trima(
        &input,
        kwargs.period as usize,
    )))
}

fn dense_filter(
    inputs: &[Series],
    compute: impl FnOnce(core::FinitePrices<'_>) -> Option<(Vec<f64>, usize)>,
) -> Option<Series> {
    let [x] = dense_columns(inputs)?;
    let (values, warmup) = compute(core::FinitePrices::new(x)?)?;
    Some(with_warmup(values, warmup))
}

fn with_warmup(values: Vec<f64>, warmup: usize) -> Series {
    let validity = warmup_mask(values.len(), warmup);
    Float64Chunked::from_vec_validity("".into(), values, Some(validity)).into_series()
}

fn warmup_mask(len: usize, warmup: usize) -> Bitmap {
    let mut mask = MutableBitmap::with_capacity(len);
    mask.extend_constant(warmup, false);
    mask.extend_constant(len - warmup, true);
    mask.into()
}

macro_rules! regression_expr {
    ($name:ident,$kind:ident) => {
        #[polars_expr(output_type=Float64)]
        fn $name(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
            let period = kwargs.period as usize;
            if let Some([x]) = dense_columns(inputs) {
                if let Some((out, warmup)) = core::Regression::$kind.dense(x, period) {
                    return Ok(with_warmup(out, warmup));
                }
            }
            Ok(option_vec_to_series(core::$name(
                &series_to_f64_vec(&inputs[0])?,
                period,
            )))
        }
    };
}
regression_expr!(linearreg, Value);
regression_expr!(linearreg_slope, Slope);
regression_expr!(linearreg_angle, Angle);
regression_expr!(linearreg_intercept, Intercept);
regression_expr!(tsf, Forecast);

#[polars_expr(output_type=Float64)]
fn apo(inputs: &[Series], kwargs: ApoKwargs) -> PolarsResult<Series> {
    let ma = core::MaType::from_code(kwargs.ma_type)
        .ok_or_else(|| polars_err!(ComputeError: "invalid ma_type"))?;
    if !matches!(ma, core::MaType::Default | core::MaType::Ema) {
        return Ok(option_vec_to_series(core::apo_with_ma(
            &series_to_f64_vec(&inputs[0])?,
            kwargs.fast_period as usize,
            kwargs.slow_period as usize,
            ma,
        )));
    }
    if let Some(series) = dense_filter(inputs, |x| {
        x.apo(kwargs.fast_period as usize, kwargs.slow_period as usize)
    }) {
        return Ok(series);
    }
    let casted = inputs[0].cast(&DataType::Float64)?;
    Ok(option_vec_to_series(core::apo_from_iter(
        casted.f64()?.into_iter(),
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
    )))
}

// Dense Float64 columns can be borrowed without materializing nullable inputs.
fn dense_columns<const N: usize>(inputs: &[Series]) -> Option<[&[f64]; N]> {
    let inputs: &[Series; N] = inputs.try_into().ok()?;
    let mut cols: [&[f64]; N] = [&[]; N];
    for (col, input) in cols.iter_mut().zip(inputs) {
        *col = input.f64().ok()?.cont_slice().ok()?;
        if col.len() != inputs[0].len() {
            return None;
        }
    }
    Some(cols)
}

fn dense_price<const N: usize>(
    columns: [&[f64]; N],
    calc: impl Fn([f64; N]) -> f64,
) -> Option<Series> {
    let mut finite = true;
    let values = (0..columns[0].len())
        .map(|i| {
            let row = columns.map(|col| col[i]);
            finite &= row.iter().fold(true, |ok, x| ok & x.is_finite());
            calc(row)
        })
        .collect::<Vec<_>>();
    finite.then(|| Series::from_vec("".into(), values))
}

#[polars_expr(output_type=Float64)]
fn bop(inputs: &[Series]) -> PolarsResult<Series> {
    if let Some([o, h, l, c]) = dense_columns(inputs) {
        let mut valid = true;
        let values = (0..o.len())
            .map(|i| {
                let value = core::calc_bop(o[i], h[i], l[i], c[i]);
                valid &= value.is_some();
                value.unwrap_or(f64::NAN)
            })
            .collect::<Vec<_>>();
        if valid {
            return Ok(Series::from_vec("".into(), values));
        }
        // A finite body divided by a positive finite range cannot produce NaN.
        return Ok(values
            .into_iter()
            .map(|v| (!v.is_nan()).then_some(v))
            .collect());
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::bop(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        &column(&inputs[2])?,
        &column(&inputs[3])?,
    )))
}

#[polars_expr(output_type=Float64)]
fn t3(inputs: &[Series], kwargs: T3Kwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.t3(kwargs.period as usize, kwargs.vfactor)) {
        return Ok(series);
    }
    let casted = inputs[0].cast(&DataType::Float64)?;
    Ok(option_vec_to_series(core::t3_from_iter(
        casted.f64()?.into_iter(),
        kwargs.period as usize,
        kwargs.vfactor,
    )))
}

#[polars_expr(output_type=Float64)]
fn mama(inputs: &[Series], kwargs: MamaKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| {
        x.mama(kwargs.fast_limit, kwargs.slow_limit, false)
    }) {
        return Ok(series);
    }
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(
        core::mama(&input, kwargs.fast_limit, kwargs.slow_limit).0,
    ))
}

#[polars_expr(output_type=Float64)]
fn fama(inputs: &[Series], kwargs: MamaKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| {
        x.mama(kwargs.fast_limit, kwargs.slow_limit, true)
    }) {
        return Ok(series);
    }
    let input = series_to_f64_vec(&inputs[0])?;
    Ok(option_vec_to_series(
        core::mama(&input, kwargs.fast_limit, kwargs.slow_limit).1,
    ))
}

#[polars_expr(output_type=Float64)]
fn ao(inputs: &[Series], kwargs: FastSlowKwargs) -> PolarsResult<Series> {
    if let Some([h, l]) = dense_columns(inputs) {
        if let (Some(high), Some(low)) = (core::FinitePrices::new(h), core::FinitePrices::new(l)) {
            if let Some((values, warmup)) = high.ao(
                &low,
                kwargs.fast_period as usize,
                kwargs.slow_period as usize,
            ) {
                return Ok(with_warmup(values, warmup));
            }
        }
        return Ok(option_vec_to_series(core::ao_slices(
            h,
            l,
            kwargs.fast_period as usize,
            kwargs.slow_period as usize,
        )));
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::ao(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn ac(inputs: &[Series], kwargs: FastSlowSignalKwargs) -> PolarsResult<Series> {
    if let Some([h, l]) = dense_columns(inputs) {
        if let (Some(high), Some(low)) = (core::FinitePrices::new(h), core::FinitePrices::new(l)) {
            if let Some((values, warmup)) = high.ac(
                &low,
                kwargs.fast_period as usize,
                kwargs.slow_period as usize,
                kwargs.signal_period as usize,
            ) {
                return Ok(with_warmup(values, warmup));
            }
        }
        return Ok(option_vec_to_series(core::ac_slices(
            h,
            l,
            kwargs.fast_period as usize,
            kwargs.slow_period as usize,
            kwargs.signal_period as usize,
        )));
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::ac(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
        kwargs.signal_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn er(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.er(kwargs.period as usize)) {
        return Ok(series);
    }
    Ok(option_vec_to_series(core::er(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn imi(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some([o, c]) = dense_columns(inputs) {
        return Ok(option_vec_to_series(core::imi_slices(
            o,
            c,
            kwargs.period as usize,
        )));
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::imi(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn qstick(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some([o, c]) = dense_columns(inputs) {
        let period = kwargs.period as usize;
        if let Some((values, warmup)) = core::average_difference_dense(c, o, period) {
            return Ok(with_warmup(values, warmup));
        }
        return Ok(core::average_difference_iter(c, o, period).collect());
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::qstick(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn adr(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some([h, l]) = dense_columns(inputs) {
        let period = kwargs.period as usize;
        if let Some((values, warmup)) = core::average_difference_dense(h, l, period) {
            return Ok(with_warmup(values, warmup));
        }
        return Ok(core::average_difference_iter(h, l, period).collect());
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::adr(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn rvol(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some([x]) = dense_columns(inputs) {
        let period = kwargs.period as usize;
        if let Some((values, warmup)) = core::rvol_dense(x, period) {
            return Ok(with_warmup(values, warmup));
        }
        return Ok(core::rvol_iter(x, period).collect());
    }
    Ok(option_vec_to_series(core::rvol(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn pvt(inputs: &[Series]) -> PolarsResult<Series> {
    if let Some([c, v]) = dense_columns(inputs) {
        return Ok(core::pvt_iter(c, v).collect());
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::pvt(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
    )))
}

#[polars_expr(output_type=Float64)]
fn ibs(inputs: &[Series]) -> PolarsResult<Series> {
    if let Some([h, l, c]) = dense_columns(inputs) {
        if let Some(series) = dense_price([h, l, c], core::ibs_finite) {
            return Ok(series);
        }
        return Ok((0..h.len())
            .map(|i| core::calc_ibs(h[i], l[i], c[i]))
            .collect());
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::ibs(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        &column(&inputs[2])?,
    )))
}

#[polars_expr(output_type=Float64)]
fn wad(inputs: &[Series]) -> PolarsResult<Series> {
    if let Some([h, l, c]) = dense_columns(inputs) {
        return Ok(core::wad_iter(h, l, c).collect());
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::wad(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        &column(&inputs[2])?,
    )))
}

#[polars_expr(output_type=Float64)]
fn alma(inputs: &[Series], kwargs: AlmaKwargs) -> PolarsResult<Series> {
    let casted = inputs[0].cast(&DataType::Float64)?;
    let prices = casted.f64()?;
    let period = kwargs.period as usize;
    let values = if let Ok(slice) = prices.cont_slice() {
        core::alma_dense(slice, period, kwargs.sigma, kwargs.offset)
    } else {
        let values: Vec<_> = prices.into_iter().map(|v| v.unwrap_or(f64::NAN)).collect();
        core::alma_dense(&values, period, kwargs.sigma, kwargs.offset)
    };
    Ok(option_vec_to_series(values))
}

#[polars_expr(output_type=Float64)]
fn zlema(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.zlema(kwargs.period as usize)) {
        return Ok(series);
    }
    Ok(option_vec_to_series(core::zlema(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn rma(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.rma(kwargs.period as usize)) {
        return Ok(series);
    }
    Ok(option_vec_to_series(core::rma(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn ssf(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.ssf(kwargs.period as usize)) {
        return Ok(series);
    }
    let casted = inputs[0].cast(&DataType::Float64)?;
    Ok(option_vec_to_series(core::ssf_from_iter(
        casted.f64()?.into_iter(),
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn dpo(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.dpo(kwargs.period as usize)) {
        return Ok(series);
    }
    Ok(option_vec_to_series(core::dpo(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn tsi(inputs: &[Series], kwargs: TsiKwargs) -> PolarsResult<Series> {
    if let Some([x]) = dense_columns(inputs) {
        return Ok(core::tsi_iter(
            x,
            kwargs.first_period as usize,
            kwargs.second_period as usize,
        )
        .collect());
    }
    Ok(option_vec_to_series(core::tsi(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.first_period as usize,
        kwargs.second_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn cmou(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.cmou(kwargs.period as usize)) {
        return Ok(series);
    }
    Ok(option_vec_to_series(core::cmou(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn marketfi(inputs: &[Series]) -> PolarsResult<Series> {
    if let Some([h, l, v]) = dense_columns(inputs) {
        if let Some(series) = dense_price([h, l, v], core::marketfi_finite) {
            return Ok(series);
        }
        return Ok((0..h.len())
            .map(|i| core::calc_marketfi(h[i], l[i], v[i]))
            .collect());
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::marketfi(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        &column(&inputs[2])?,
    )))
}

fn prepend_nulls(values: Series, period: usize) -> PolarsResult<Series> {
    let mut result = Series::full_null("".into(), period, &DataType::Float64);
    result.append(&values)?;
    Ok(result)
}

// For these four weighted means, a finite result guarantees finite inputs.
// Recheck individual inputs through the nullable path on arithmetic overflow.
fn dense_average<const N: usize>(
    inputs: &[Series],
    calc: impl Fn([f64; N]) -> f64,
) -> Option<Series> {
    let columns = dense_columns::<N>(inputs)?;
    let mut finite = true;
    let values = (0..columns[0].len())
        .map(|i| {
            let average = calc(columns.map(|col| col[i]));
            finite &= average.is_finite();
            average
        })
        .collect::<Vec<_>>();
    finite.then(|| Series::from_vec("".into(), values))
}

#[polars_expr(output_type=Float64)]
fn avgprice(inputs: &[Series]) -> PolarsResult<Series> {
    if let Some(values) = dense_average(inputs, core::calc_avgprice) {
        return Ok(values);
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::avgprice(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        &column(&inputs[2])?,
        &column(&inputs[3])?,
    )))
}

#[polars_expr(output_type=Float64)]
fn medprice(inputs: &[Series]) -> PolarsResult<Series> {
    if let Some(values) = dense_average(inputs, core::calc_medprice) {
        return Ok(values);
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::medprice(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
    )))
}

#[polars_expr(output_type=Float64)]
fn typprice(inputs: &[Series]) -> PolarsResult<Series> {
    if let Some(values) = dense_average(inputs, core::calc_typprice) {
        return Ok(values);
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::typprice(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        &column(&inputs[2])?,
    )))
}

#[polars_expr(output_type=Float64)]
fn wclprice(inputs: &[Series]) -> PolarsResult<Series> {
    if let Some(values) = dense_average(inputs, core::calc_wclprice) {
        return Ok(values);
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::wclprice(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        &column(&inputs[2])?,
    )))
}

#[polars_expr(output_type=Float64)]
fn trange(inputs: &[Series]) -> PolarsResult<Series> {
    if let Some([h, l, c]) = dense_columns(inputs) {
        if !h.is_empty() {
            if let Some(values) =
                dense_price([&h[1..], &l[1..], &c[..c.len() - 1]], core::calc_trange)
            {
                return prepend_nulls(values, 1);
            }
        }
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::trange(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        &column(&inputs[2])?,
    )))
}

#[polars_expr(output_type=Float64)]
fn midpoint(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let period = kwargs.period as usize;
    if let Some([x]) = dense_columns(inputs) {
        if let Some((values, warmup)) = core::midprice_dense(x, x, period) {
            return Ok(with_warmup(values, warmup));
        }
    }
    Ok(option_vec_to_series(core::midpoint(
        &series_to_f64_vec(&inputs[0])?,
        period,
    )))
}

#[polars_expr(output_type=Float64)]
fn midprice(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let period = kwargs.period as usize;
    if let Some([h, l]) = dense_columns(inputs) {
        if let Some((values, warmup)) = core::midprice_dense(h, l, period) {
            return Ok(with_warmup(values, warmup));
        }
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::midprice(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        period,
    )))
}

fn dense_ratio(
    inputs: &[Series],
    period: usize,
    calc: impl Fn([f64; 2]) -> f64,
) -> Option<PolarsResult<Series>> {
    let [x] = dense_columns(inputs)?;
    if period == 0 || period >= x.len() {
        return None;
    }
    let values = dense_price([&x[period..], &x[..x.len() - period]], calc)?;
    Some(prepend_nulls(values, period))
}

#[polars_expr(output_type=Float64)]
fn rocp(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(values) = dense_ratio(inputs, kwargs.period as usize, core::calc_rocp) {
        return values;
    }
    Ok(option_vec_to_series(core::rocp(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn rocr(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(values) = dense_ratio(inputs, kwargs.period as usize, core::calc_rocr) {
        return values;
    }
    Ok(option_vec_to_series(core::rocr(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn rocr100(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(values) = dense_ratio(inputs, kwargs.period as usize, core::calc_rocr100) {
        return values;
    }
    Ok(option_vec_to_series(core::rocr100(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn plus_dm(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some([high, low]) = dense_columns(inputs) {
        if let (Some(high), Some(low)) =
            (core::FinitePrices::new(high), core::FinitePrices::new(low))
        {
            if let Some((values, warmup)) = high.plus_dm(&low, kwargs.period as usize) {
                return Ok(with_warmup(values, warmup));
            }
        }
        return Ok(option_vec_to_series(core::plus_dm_dense(
            high,
            low,
            kwargs.period as usize,
        )));
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::plus_dm(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn minus_dm(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some([high, low]) = dense_columns(inputs) {
        if let (Some(high), Some(low)) =
            (core::FinitePrices::new(high), core::FinitePrices::new(low))
        {
            if let Some((values, warmup)) = high.minus_dm(&low, kwargs.period as usize) {
                return Ok(with_warmup(values, warmup));
            }
        }
        return Ok(option_vec_to_series(core::minus_dm_dense(
            high,
            low,
            kwargs.period as usize,
        )));
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::minus_dm(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn dx(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some([high, low, close]) = dense_columns(inputs) {
        if let (Some(high), Some(low), Some(close)) = (
            core::FinitePrices::new(high),
            core::FinitePrices::new(low),
            core::FinitePrices::new(close),
        ) {
            if let Some((values, warmup)) = high.dx(&low, &close, kwargs.period as usize) {
                return Ok(with_warmup(values, warmup));
            }
        }
        return Ok(option_vec_to_series(core::dx_dense(
            high,
            low,
            close,
            kwargs.period as usize,
        )));
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::dx(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        &column(&inputs[2])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn cg(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.cg(kwargs.period as usize)) {
        return Ok(series);
    }
    Ok(option_vec_to_series(core::cg(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn cti(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.cti(kwargs.period as usize)) {
        return Ok(series);
    }
    Ok(option_vec_to_series(core::cti(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn fosc(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.fosc(kwargs.period as usize)) {
        return Ok(series);
    }
    Ok(option_vec_to_series(core::fosc(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn vhf(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| x.vhf(kwargs.period as usize)) {
        return Ok(series);
    }
    Ok(option_vec_to_series(core::vhf(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn avgdev(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let period = kwargs.period as usize;
    if let Some([x]) = dense_columns(inputs) {
        if let Some((values, warmup)) = core::avgdev_dense(x, period) {
            return Ok(with_warmup(values, warmup));
        }
    }
    Ok(option_vec_to_series(core::avgdev(
        &series_to_f64_vec(&inputs[0])?,
        period,
    )))
}

#[polars_expr(output_type=Float64)]
fn median(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let period = kwargs.period as usize;
    if let Some([x]) = dense_columns(inputs) {
        if let Some((values, warmup)) = core::median_dense(x, period) {
            return Ok(with_warmup(values, warmup));
        }
    }
    Ok(option_vec_to_series(core::median(
        &series_to_f64_vec(&inputs[0])?,
        period,
    )))
}

#[polars_expr(output_type=Float64)]
fn percentile(inputs: &[Series], kwargs: PercentileKwargs) -> PolarsResult<Series> {
    let period = kwargs.period as usize;
    if let Some([x]) = dense_columns(inputs) {
        if let Some((values, warmup)) = core::percentile_dense(x, period, kwargs.percentile) {
            return Ok(with_warmup(values, warmup));
        }
    }
    Ok(option_vec_to_series(core::percentile(
        &series_to_f64_vec(&inputs[0])?,
        period,
        kwargs.percentile,
    )))
}

#[polars_expr(output_type=Float64)]
fn percentrank(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let period = kwargs.period as usize;
    if let Some([x]) = dense_columns(inputs) {
        if let Some((values, warmup)) = core::percentrank_dense(x, period) {
            return Ok(with_warmup(values, warmup));
        }
    }
    Ok(option_vec_to_series(core::percentrank(
        &series_to_f64_vec(&inputs[0])?,
        period,
    )))
}

#[polars_expr(output_type=Float64)]
fn correl(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let period = kwargs.period as usize;
    if let Some([x, y]) = dense_columns(inputs) {
        if let Some((values, warmup)) = core::correl_dense(x, y, period) {
            return Ok(with_warmup(values, warmup));
        }
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::correl(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        period,
    )))
}

#[polars_expr(output_type=Float64)]
fn beta(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let period = kwargs.period as usize;
    if let Some([x, y]) = dense_columns(inputs) {
        if let Some((values, warmup)) = core::beta_dense(x, y, period) {
            return Ok(with_warmup(values, warmup));
        }
    }
    let column = broadcast_columns(inputs);
    Ok(option_vec_to_series(core::beta(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        period,
    )))
}

#[polars_expr(output_type=Float64)]
fn var(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let period = kwargs.period as usize;
    if let Some([x]) = dense_columns(inputs) {
        if let Some((values, warmup)) = core::var_dense(x, period) {
            return Ok(with_warmup(values, warmup));
        }
    }
    Ok(option_vec_to_series(core::var(
        &series_to_f64_vec(&inputs[0])?,
        period,
    )))
}

#[polars_expr(output_type=Float64)]
fn bbw(inputs: &[Series], kwargs: BandWidthKwargs) -> PolarsResult<Series> {
    let period = kwargs.period as usize;
    let ma = core::MaType::from_code(kwargs.ma_type)
        .ok_or_else(|| polars_err!(ComputeError: "invalid ma_type"))?;
    if !matches!(ma, core::MaType::Sma | core::MaType::Default) {
        return Ok(option_vec_to_series(core::bbw_with_ma(
            &series_to_f64_vec(&inputs[0])?,
            period,
            kwargs.dev_up,
            kwargs.dev_down,
            ma,
        )));
    }
    if let Some([x]) = dense_columns(inputs) {
        if let Some((values, warmup)) = core::bbw_dense(x, period, kwargs.dev_up, kwargs.dev_down) {
            return Ok(with_warmup(values, warmup));
        }
    }
    Ok(option_vec_to_series(core::bbw(
        &series_to_f64_vec(&inputs[0])?,
        period,
        kwargs.dev_up,
        kwargs.dev_down,
    )))
}

#[polars_expr(output_type=Float64)]
fn percentb(inputs: &[Series], kwargs: BandWidthKwargs) -> PolarsResult<Series> {
    let period = kwargs.period as usize;
    let ma = core::MaType::from_code(kwargs.ma_type)
        .ok_or_else(|| polars_err!(ComputeError: "invalid ma_type"))?;
    if !matches!(ma, core::MaType::Sma | core::MaType::Default) {
        return Ok(option_vec_to_series(core::percentb_with_ma(
            &series_to_f64_vec(&inputs[0])?,
            period,
            kwargs.dev_up,
            kwargs.dev_down,
            ma,
        )));
    }
    if let Some([x]) = dense_columns(inputs) {
        if let Some((values, warmup)) =
            core::percentb_dense(x, period, kwargs.dev_up, kwargs.dev_down)
        {
            return Ok(with_warmup(values, warmup));
        }
    }
    Ok(option_vec_to_series(core::percentb(
        &series_to_f64_vec(&inputs[0])?,
        period,
        kwargs.dev_up,
        kwargs.dev_down,
    )))
}

#[polars_expr(output_type=Float64)]
fn ulcer(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    Ok(option_vec_to_series(core::ulcer(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn ulcer_roll(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    Ok(option_vec_to_series(core::ulcer_roll(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn coppock(inputs: &[Series], kwargs: CoppockKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| {
        x.coppock(
            kwargs.wma_period as usize,
            kwargs.roc1_period as usize,
            kwargs.roc2_period as usize,
        )
    }) {
        return Ok(series);
    }
    Ok(option_vec_to_series(core::coppock(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.wma_period as usize,
        kwargs.roc1_period as usize,
        kwargs.roc2_period as usize,
    )))
}

#[polars_expr(output_type=Float64)]
fn vidya(inputs: &[Series], kwargs: VidyaKwargs) -> PolarsResult<Series> {
    if let Some(series) = dense_filter(inputs, |x| {
        x.vidya(kwargs.period as usize, kwargs.cmo_period as usize)
    }) {
        return Ok(series);
    }
    if let Some([prices]) = dense_columns(inputs) {
        return Ok(option_vec_to_series(core::vidya_dense(
            prices,
            kwargs.period as usize,
            kwargs.cmo_period as usize,
        )));
    }
    Ok(option_vec_to_series(core::vidya(
        &series_to_f64_vec(&inputs[0])?,
        kwargs.period as usize,
        kwargs.cmo_period as usize,
    )))
}

fn candle_scores(pattern: core::CandlePattern, cols: [&[f64]; 4]) -> Series {
    // All valid signals are in -100..=100. Untouched slots become null.
    const MISSING: i8 = i8::MIN;
    let mut scores = vec![MISSING; cols[0].len()];
    let validity = match pattern.write_dense(cols, &mut scores) {
        Some(warmup) => warmup_mask(scores.len(), warmup),
        None => Bitmap::from_trusted_len_iter(scores.iter().map(|&s| s != MISSING)),
    };
    Int8Chunked::from_vec_validity("".into(), scores, Some(validity)).into_series()
}

fn candle_series(pattern: core::CandlePattern, inputs: &[Series]) -> PolarsResult<Series> {
    if let Some(cols) = dense_columns(inputs) {
        return Ok(candle_scores(pattern, cols));
    }
    // The candle scanner treats null and non-finite bars as identical gaps.
    // Only materialize columns that cannot be borrowed as-is.
    let len = inputs.iter().find(|s| s.len() != 1).map_or(1, |s| s.len());
    let mut buffers: [Vec<f64>; 4] = std::array::from_fn(|_| Vec::new());
    let mut cols: [&[f64]; 4] = [&[]; 4];
    for ((col, buffer), input) in cols.iter_mut().zip(&mut buffers).zip(inputs) {
        if input.len() == len {
            if let Some(values) = input.f64().ok().and_then(|x| x.cont_slice().ok()) {
                *col = values;
                continue;
            }
        }
        let cast = input.cast(&DataType::Float64)?;
        let values = cast.f64()?;
        if values.len() == 1 {
            buffer.resize(len, values.get(0).unwrap_or(f64::NAN));
        } else {
            buffer.reserve(values.len());
            for (chunk, validity) in values.data_views().zip(values.iter_validities()) {
                let start = buffer.len();
                buffer.extend_from_slice(chunk);
                if let Some(valid) = validity {
                    for i in (!valid).true_idx_iter() {
                        buffer[start + i] = f64::NAN;
                    }
                }
            }
        }
        *col = buffer;
    }
    Ok(candle_scores(pattern, cols))
}

macro_rules! candle_expr {
    ($name:ident, $pattern:ident) => {
        #[polars_expr(output_type=Int8)]
        fn $name(inputs: &[Series]) -> PolarsResult<Series> {
            candle_series(core::CandlePattern::$pattern, inputs)
        }
    };
}

candle_expr!(cdldoji, Doji);
candle_expr!(cdldragonflydoji, DragonflyDoji);
candle_expr!(cdlgravestonedoji, GravestoneDoji);
candle_expr!(cdllongleggeddoji, LongLeggedDoji);
candle_expr!(cdlrickshawman, RickshawMan);
candle_expr!(cdltakuri, Takuri);
candle_expr!(cdlspinningtop, SpinningTop);
candle_expr!(cdlhighwave, HighWave);
candle_expr!(cdllongline, LongLine);
candle_expr!(cdlshortline, ShortLine);
candle_expr!(cdlmarubozu, Marubozu);
candle_expr!(cdlclosingmarubozu, ClosingMarubozu);
candle_expr!(cdlbelthold, BeltHold);
candle_expr!(cdlhammer, Hammer);
candle_expr!(cdlhangingman, HangingMan);
candle_expr!(cdlinvertedhammer, InvertedHammer);
candle_expr!(cdlshootingstar, ShootingStar);
candle_expr!(cdlengulfing, Engulfing);
candle_expr!(cdlharami, Harami);
candle_expr!(cdlharamicross, HaramiCross);
candle_expr!(cdldojistar, DojiStar);
candle_expr!(cdlhomingpigeon, HomingPigeon);
candle_expr!(cdlmatchinglow, MatchingLow);
candle_expr!(cdlsticksandwich, StickSandwich);
candle_expr!(cdlpiercing, Piercing);
candle_expr!(cdlonneck, OnNeck);
candle_expr!(cdlinneck, InNeck);
candle_expr!(cdlthrusting, Thrusting);
candle_expr!(cdl3outside, ThreeOutside);
candle_expr!(cdlxsidegap3methods, SideGapThreeMethods);

// Borrow contiguous inputs. Keep the nullable path for casts, gaps and scalar broadcasting.
macro_rules! borrowed_indicator {
    ($inputs:expr, [$($col:ident),+], $dense:ident, $nullable:ident $(, $param:expr)* $(,)?) => {{
        if let Some([$($col),+]) = dense_columns($inputs) {
            core::$dense($($col),+ $(, $param)*)
        } else {
            borrowed_indicator!(@fallback $inputs, [$($col),+], $nullable $(, $param)*)
        }
    }};
    ($inputs:expr, [$($col:ident),+], ($dense:expr, $convert:ident), $nullable:ident $(, $param:expr)* $(,)?) => {{
        if let Some([$($col),+]) = dense_columns($inputs) {
            if let Some((values, warmup)) = ($dense)($($col),+ $(, $param)*) {
                return $convert(values, warmup);
            }
        }
        borrowed_indicator!(@fallback $inputs, [$($col),+], $nullable $(, $param)*)
    }};
    (@fallback $inputs:expr, [$($col:ident),+], $nullable:ident $(, $param:expr)*) => {{
        let column = broadcast_columns($inputs);
        let [$($col),+] = $inputs else {polars_bail!(ComputeError: "incorrect number of columns")};
        core::$nullable($(&column($col)?),+ $(, $param)*)
    }};
}

fn dense_line(values: Vec<f64>, warmup: usize) -> PolarsResult<Series> {
    Ok(with_warmup(values, warmup))
}

macro_rules! result_fields {
    ($schema:ident, $convert:ident, $dense:ident; $($key:ident),+) => {
        result_fields!($schema, $convert, $($key),+);
        fn $dense(columns: [Vec<f64>; [$(stringify!($key)),+].len()], warmup: usize) -> PolarsResult<Series> {
            let mask = warmup_mask(columns[0].len(), warmup);
            let [$($key),+] = columns;
            let fields = [$(Float64Chunked::from_vec_validity(
                stringify!($key).into(), $key, Some(mask.clone()),
            ).into_series()),+];
            Ok(StructChunked::from_series("".into(), &fields)?.into_series())
        }
    };
    ($schema:ident, $convert:ident, $( $key:ident ),+) => {
        fn $schema(inputs: &[Field]) -> PolarsResult<Field> {
            Ok(Field::new(inputs[0].name().clone(), DataType::Struct(vec![
                $(Field::new(stringify!($key).into(), DataType::Float64)),+
            ])))
        }
        fn $convert(($($key),+): ($(result_fields!(@column $key)),+)) -> PolarsResult<Series> {
            let fields = [$(option_vec_to_series($key).with_name(stringify!($key).into())),+];
            Ok(StructChunked::from_series("".into(), &fields)?.into_series())
        }
    };
    (@column $name:ident) => { Vec<Option<f64>> };
}

#[derive(Deserialize)]
struct AsiKwargs {
    limit_move: f64,
}

#[polars_expr(output_type=Float64)]
fn asi(inputs: &[Series], kwargs: AsiKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [open, high, low, close],
        (core::asi_dense, dense_line),
        asi,
        kwargs.limit_move,
    );
    Ok(option_vec_to_series(result))
}

#[polars_expr(output_type=Float64)]
fn choptr(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low, close],
        choptr_dense,
        choptr,
        kwargs.period as usize,
    );
    Ok(option_vec_to_series(result))
}

#[derive(Deserialize)]
struct CrsiKwargs {
    period: u32,
    streak_period: u32,
    rank_period: u32,
}

#[polars_expr(output_type=Float64)]
fn crsi(inputs: &[Series], kwargs: CrsiKwargs) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let result = core::crsi(
        &column(&inputs[0])?,
        kwargs.period as usize,
        kwargs.streak_period as usize,
        kwargs.rank_period as usize,
    );
    Ok(option_vec_to_series(result))
}

#[derive(Deserialize)]
struct DoscKwargs {
    period: u32,
    first_period: u32,
    second_period: u32,
    signal_period: u32,
}

#[polars_expr(output_type=Float64)]
fn dosc(inputs: &[Series], kwargs: DoscKwargs) -> PolarsResult<Series> {
    if let Some(values) = dense_filter(inputs, |x| {
        x.dosc(
            kwargs.period as usize,
            kwargs.first_period as usize,
            kwargs.second_period as usize,
            kwargs.signal_period as usize,
        )
    }) {
        return Ok(values);
    }
    let column = broadcast_columns(inputs);
    let result = core::dosc(
        &column(&inputs[0])?,
        kwargs.period as usize,
        kwargs.first_period as usize,
        kwargs.second_period as usize,
        kwargs.signal_period as usize,
    );
    Ok(option_vec_to_series(result))
}

result_fields!(fisher_schema, fisher_series, fisher_dense_series; fisher, trigger);

#[polars_expr(output_type_func=fisher_schema)]
fn fisher(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low],
        (core::fisher_dense, fisher_dense_series),
        fisher,
        kwargs.period as usize,
    );
    fisher_series(result)
}

#[derive(Deserialize)]
struct FractalKwargs {
    left_bars: u32,
    right_bars: u32,
}

result_fields!(fractal_schema, fractal_series, fractal_dense_series; swinghigh, swinglow);

#[polars_expr(output_type_func=fractal_schema)]
fn fractal(inputs: &[Series], kwargs: FractalKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low],
        (core::fractal_dense, fractal_dense_series),
        fractal,
        kwargs.left_bars as usize,
        kwargs.right_bars as usize,
    );
    fractal_series(result)
}

#[derive(Deserialize)]
struct KdjKwargs {
    fastk_period: u32,
    slowk_period: u32,
    slowk_ma_type: u8,
    slowd_period: u32,
    slowd_ma_type: u8,
}

result_fields!(kdj_schema, kdj_series, kdj_dense_series; k, d, j);

#[polars_expr(output_type_func=kdj_schema)]
fn kdj(inputs: &[Series], kwargs: KdjKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low, close],
        (core::kdj_dense, kdj_dense_series),
        kdj,
        kwargs.fastk_period as usize,
        kwargs.slowk_period as usize,
        core::MaType::from_code(kwargs.slowk_ma_type)
            .ok_or_else(|| polars_err!(ComputeError: "invalid ma_type"))?,
        kwargs.slowd_period as usize,
        core::MaType::from_code(kwargs.slowd_ma_type)
            .ok_or_else(|| polars_err!(ComputeError: "invalid ma_type"))?,
    );
    kdj_series(result)
}

#[derive(Deserialize)]
struct MacdextKwargs {
    fast_period: u32,
    fast_ma_type: u8,
    slow_period: u32,
    slow_ma_type: u8,
    signal_period: u32,
    signal_ma_type: u8,
}

result_fields!(macdext_schema, macdext_series,macdext_dense_series; macd, macdsignal, macdhist);

#[polars_expr(output_type_func=macdext_schema)]
fn macdext(inputs: &[Series], kwargs: MacdextKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [close],
        (core::macdext_dense, macdext_dense_series),
        macdext,
        kwargs.fast_period as usize,
        core::MaType::from_code(kwargs.fast_ma_type)
            .ok_or_else(|| polars_err!(ComputeError: "invalid ma_type"))?,
        kwargs.slow_period as usize,
        core::MaType::from_code(kwargs.slow_ma_type)
            .ok_or_else(|| polars_err!(ComputeError: "invalid ma_type"))?,
        kwargs.signal_period as usize,
        core::MaType::from_code(kwargs.signal_ma_type)
            .ok_or_else(|| polars_err!(ComputeError: "invalid ma_type"))?,
    );
    macdext_series(result)
}

#[derive(Deserialize)]
struct MacdfixKwargs {
    signal_period: u32,
}

result_fields!(macdfix_schema, macdfix_series, macdfix_dense_series; macd, macdsignal, macdhist);

#[polars_expr(output_type_func=macdfix_schema)]
fn macdfix(inputs: &[Series], kwargs: MacdfixKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [prices],
        (
            |prices, period| core::FinitePrices::new(prices).and_then(|x| x.macdfix(period)),
            macdfix_dense_series
        ),
        macdfix,
        kwargs.signal_period as usize
    );
    macdfix_series(result)
}

result_fields!(macdv_schema, macdv_series, macdv_dense_series; macdv, macdvsignal, macdvhist);

#[polars_expr(output_type_func=macdv_schema)]
fn macdv(inputs: &[Series], kwargs: FastSlowSignalKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low, close],
        (core::macdv_dense, macdv_dense_series),
        macdv,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
        kwargs.signal_period as usize,
    );
    macdv_series(result)
}

#[derive(Deserialize)]
struct PsoKwargs {
    fastk_period: u32,
    ema_period: u32,
}

#[polars_expr(output_type=Float64)]
fn pso(inputs: &[Series], kwargs: PsoKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low, close],
        (core::pso_dense, dense_line),
        pso,
        kwargs.fastk_period as usize,
        kwargs.ema_period as usize,
    );
    Ok(option_vec_to_series(result))
}

#[polars_expr(output_type=Float64)]
fn si(inputs: &[Series], kwargs: AsiKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [open, high, low, close],
        (core::si_dense, dense_line),
        si,
        kwargs.limit_move,
    );
    Ok(option_vec_to_series(result))
}

#[derive(Deserialize)]
struct SmiKwargs {
    period: u32,
    fast_period: u32,
    slow_period: u32,
    signal_period: u32,
}

result_fields!(smi_schema, smi_series, smi_dense_series; smi, smisignal);

#[polars_expr(output_type_func=smi_schema)]
fn smi(inputs: &[Series], kwargs: SmiKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low, close],
        (core::smi_dense, smi_dense_series),
        smi,
        kwargs.period as usize,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
        kwargs.signal_period as usize,
    );
    smi_series(result)
}

result_fields!(vortex_schema, vortex_series, vortex_dense_series; plusvi, minusvi);

#[polars_expr(output_type_func=vortex_schema)]
fn vortex(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low, close],
        (core::vortex_dense, vortex_dense_series),
        vortex,
        kwargs.period as usize,
    );
    vortex_series(result)
}

result_fields!(
    accbands_schema,
    accbands_series, accbands_dense_series;
    upperband,
    middleband,
    lowerband
);

#[polars_expr(output_type_func=accbands_schema)]
fn accbands(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low, close],
        (core::accbands_dense, accbands_dense_series),
        accbands,
        kwargs.period as usize,
    );
    accbands_series(result)
}

result_fields!(ce_schema, ce_series, ce_dense_series; long, short);

#[polars_expr(output_type_func=ce_schema)]
fn ce(inputs: &[Series], kwargs: AtrMultiplierKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low, close],
        (core::ce_dense, ce_dense_series),
        ce,
        kwargs.period as usize,
        kwargs.multiplier,
    );
    ce_series(result)
}

#[derive(Deserialize)]
struct CkspKwargs {
    period: u32,
    multiplier: f64,
    stop_period: u32,
}

result_fields!(cksp_schema, cksp_series, cksp_dense_series; highstop, lowstop);

#[polars_expr(output_type_func=cksp_schema)]
fn cksp(inputs: &[Series], kwargs: CkspKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low, close],
        (core::cksp_dense, cksp_dense_series),
        cksp,
        kwargs.period as usize,
        kwargs.multiplier,
        kwargs.stop_period as usize,
    );
    cksp_series(result)
}

result_fields!(cpr_schema, cpr_series, cpr_dense_series; upperband, middleband, lowerband);

#[polars_expr(output_type_func=cpr_schema)]
fn cpr(inputs: &[Series]) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low, close],
        (core::cpr_dense, cpr_dense_series),
        cpr,
    );
    cpr_series(result)
}

#[derive(Deserialize)]
struct MaKwargs {
    period: u32,
    ma_type: u8,
}

#[polars_expr(output_type=Float64)]
fn ma(inputs: &[Series], kwargs: MaKwargs) -> PolarsResult<Series> {
    let kind = core::MaType::from_code(kwargs.ma_type)
        .ok_or_else(|| polars_err!(ComputeError:"invalid ma_type"))?;
    if matches!(kind, core::MaType::Sma | core::MaType::Default)
        && (2..=10000).contains(&kwargs.period)
    {
        if let Some(values) = dense_filter(inputs, |x| x.sma(kwargs.period as usize)) {
            return Ok(values);
        }
    }
    let column = broadcast_columns(inputs);
    let result = core::ma(&column(&inputs[0])?, kwargs.period as usize, kind);
    Ok(option_vec_to_series(result))
}

#[derive(Deserialize)]
struct MavpKwargs {
    min_period: u32,
    max_period: u32,
    ma_type: u8,
}

#[polars_expr(output_type=Float64)]
fn mavp(inputs: &[Series], kwargs: MavpKwargs) -> PolarsResult<Series> {
    let column = broadcast_columns(inputs);
    let result = core::mavp(
        &column(&inputs[0])?,
        &column(&inputs[1])?,
        kwargs.min_period as usize,
        kwargs.max_period as usize,
        core::MaType::from_code(kwargs.ma_type)
            .ok_or_else(|| polars_err!(ComputeError: "invalid ma_type"))?,
    );
    Ok(option_vec_to_series(result))
}

#[polars_expr(output_type=Float64)]
fn mcgd(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [close],
        (core::mcgd_dense, dense_line),
        mcgd,
        kwargs.period as usize
    );
    Ok(option_vec_to_series(result))
}

result_fields!(ha_schema, ha_series, ha_dense_series; haopen, hahigh, halow, haclose);

#[polars_expr(output_type_func=ha_schema)]
fn ha(inputs: &[Series]) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [open, high, low, close],
        (core::ha_dense, ha_dense_series),
        ha,
    );
    ha_series(result)
}

#[polars_expr(output_type=Float64)]
fn kurtosis(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [close],
        kurtosis_dense,
        kurtosis,
        kwargs.period as usize
    );
    Ok(option_vec_to_series(result))
}

#[derive(Deserialize)]
struct SharpeKwargs {
    period: u32,
    risk_free_rate: f64,
    annualization: f64,
}

#[polars_expr(output_type=Float64)]
fn sharpe(inputs: &[Series], kwargs: SharpeKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [close],
        sharpe_dense,
        sharpe,
        kwargs.period as usize,
        kwargs.risk_free_rate,
        kwargs.annualization,
    );
    Ok(option_vec_to_series(result))
}

#[polars_expr(output_type=Float64)]
fn skew(inputs: &[Series], kwargs: PeriodKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(inputs, [close], skew_dense, skew, kwargs.period as usize);
    Ok(option_vec_to_series(result))
}

#[derive(Deserialize)]
struct SortinoKwargs {
    period: u32,
    mar: f64,
    annualization: f64,
}

#[polars_expr(output_type=Float64)]
fn sortino(inputs: &[Series], kwargs: SortinoKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [close],
        sortino_dense,
        sortino,
        kwargs.period as usize,
        kwargs.mar,
        kwargs.annualization,
    );
    Ok(option_vec_to_series(result))
}

#[derive(Deserialize)]
struct RogerssatchellKwargs {
    period: u32,
    annualization: f64,
}

#[polars_expr(output_type=Float64)]
fn rogerssatchell(inputs: &[Series], kwargs: RogerssatchellKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [open, high, low, close],
        (core::rogerssatchell_dense, dense_line),
        rogerssatchell,
        kwargs.period as usize,
        kwargs.annualization,
    );
    Ok(option_vec_to_series(result))
}

#[derive(Deserialize)]
struct RviKwargs {
    period: u32,
    stddev_period: u32,
}

#[polars_expr(output_type=Float64)]
fn rvi(inputs: &[Series], kwargs: RviKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [close],
        (core::rvi_dense, dense_line),
        rvi,
        kwargs.period as usize,
        kwargs.stddev_period as usize,
    );
    Ok(option_vec_to_series(result))
}

#[polars_expr(output_type=Float64)]
fn rvir(inputs: &[Series], kwargs: RviKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low],
        (core::rvir_dense, dense_line),
        rvir,
        kwargs.period as usize,
        kwargs.stddev_period as usize,
    );
    Ok(option_vec_to_series(result))
}

result_fields!(kvo_schema, kvo_series, kvo_dense_series; kvo, kvosignal);

#[polars_expr(output_type_func=kvo_schema)]
fn kvo(inputs: &[Series], kwargs: FastSlowSignalKwargs) -> PolarsResult<Series> {
    let result = borrowed_indicator!(
        inputs,
        [high, low, close, volume],
        (core::kvo_dense, kvo_dense_series),
        kvo,
        kwargs.fast_period as usize,
        kwargs.slow_period as usize,
        kwargs.signal_period as usize,
    );
    kvo_series(result)
}
