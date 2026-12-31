import numbers
from functools import lru_cache
from pathlib import Path
from typing import Any

import polars as pl
from polars.plugins import register_plugin_function

from .types import IntoExpr

LIB = Path(__file__).resolve().parent

__all__ = [
    "ht_dcperiod",
    "ht_dcphase",
    "ht_phasor",
    "ht_sine",
    "ht_trendmode",
    "ht_trendline",
    "swak_2php",
    "swak_bp",
    "swak_hp",
    "swak_butter",
    "swak_gauss",
    "sarext",
    "zigzag",
    "frama",
    "alligator",
    "gator",
    "kst",
    "kstext",
    "stc",
    "sqzmom",
    "wavetrend",
    "ac",
    "accbands",
    "ad",
    "adr",
    "adx",
    "adxr",
    "alma",
    "ao",
    "apo",
    "aroon_down",
    "aroon_up",
    "aroonosc",
    "asi",
    "atr",
    "avgdev",
    "avgprice",
    "bband_lower",
    "bband_middle",
    "bband_upper",
    "bbw",
    "beta",
    "bop",
    "candle_patterns",
    "cci",
    "cci_line",
    "cci_signal",
    "ce",
    "cg",
    "chop",
    "choptr",
    "cksp",
    "cmf",
    "cmo",
    "cmou",
    "co",
    "coppock",
    "correl",
    "cpr",
    "crsi",
    "cti",
    "cv",
    "dema",
    "disparity",
    "dmi_minus",
    "dmi_plus",
    "dosc",
    "dpo",
    "dx",
    "efi",
    "ema",
    "env_lower",
    "env_middle",
    "env_upper",
    "eom_line",
    "eom_signal",
    "er",
    "erbear",
    "erbull",
    "fama",
    "fisher",
    "fosc",
    "fractal",
    "ha",
    "hma",
    "ibs",
    "ichimoku_base_line",
    "ichimoku_conversion_line",
    "ichimoku_lagging_span",
    "ichimoku_leading_span_a",
    "ichimoku_leading_span_b",
    "imi",
    "kama",
    "kc_lower",
    "kc_middle",
    "kc_upper",
    "kdj",
    "kurtosis",
    "kvo",
    "linearreg",
    "linearreg_angle",
    "linearreg_intercept",
    "linearreg_slope",
    "ma",
    "macd",
    "macd_hist",
    "macd_histogram",
    "macd_line",
    "macd_signal",
    "macdext",
    "macdfix",
    "macdv",
    "mama",
    "marketfi",
    "massi_line",
    "massi_signal",
    "mavp",
    "mcgd",
    "median",
    "medprice",
    "mfi",
    "midpoint",
    "midprice",
    "minus_dm",
    "mom",
    "natr",
    "nvi_line",
    "nvi_signal",
    "obv_line",
    "obv_signal",
    "pchan_lower",
    "pchan_middle",
    "pchan_upper",
    "percentb",
    "percentile",
    "percentrank",
    "plus_dm",
    "ppo_histogram",
    "ppo_line",
    "ppo_signal",
    "psar",
    "psl",
    "pso",
    "pvi_line",
    "pvi_signal",
    "pvo_histogram",
    "pvo_line",
    "pvo_signal",
    "pvt",
    "qstick",
    "rma",
    "roc",
    "rocp",
    "rocr",
    "rocr100",
    "rogerssatchell",
    "rsi",
    "rsi_line",
    "rsi_signal",
    "rvi",
    "rvir",
    "rvol",
    "sharpe",
    "si",
    "skew",
    "sma",
    "smi",
    "sonar_line",
    "sonar_signal",
    "sortino",
    "ssf",
    "stddev",
    "stoch_percent_d",
    "stoch_percent_k",
    "stochf_percent_d",
    "stochf_percent_k",
    "stochrsi_percent_d",
    "stochrsi_percent_k",
    "supertrend",
    "t3",
    "tema",
    "trange",
    "trima",
    "trix_line",
    "trix_signal",
    "tsf",
    "tsi",
    "typprice",
    "ulcer",
    "ulcer_roll",
    "ultosc",
    "var",
    "vhf",
    "vidya",
    "vortex",
    "vr",
    "vwap",
    "vwma",
    "wad",
    "wclprice",
    "willr",
    "wma",
    "zlema",
]


def _is_integer(value: object) -> bool:
    return type(value) is int or (
        not isinstance(value, bool) and isinstance(value, numbers.Integral)
    )


def _check_int_range(minimum: int, maximum: int, **options: int) -> None:
    for name, value in options.items():
        if not _is_integer(value) or not minimum <= value <= maximum:
            raise ValueError(
                f"{name} must be an integer between {minimum} and {maximum}"
            )


def _real_option(name: str, value: float, minimum: float, maximum: float) -> float:
    if type(value) is not float:
        if isinstance(value, bool) or not isinstance(value, numbers.Real):
            raise ValueError(f"{name} must be a real number")
        value = float(value)
    if not minimum <= value <= maximum:
        raise ValueError(f"{name} must be between {minimum} and {maximum}")
    return value


def _register(
    function_name: str,
    args: list[IntoExpr],
    kwargs: dict[str, Any],
) -> pl.Expr:
    # Only retain column names and built-in scalar options, never user Series or Expr trees.
    cacheable = bool(kwargs)
    for key, value in kwargs.items():
        if type(value) is int or type(value) is float:
            continue
        if _is_integer(value):
            kwargs[key] = int(value)
        else:
            cacheable = False
    if cacheable and all(type(arg) is str for arg in args):
        return _column_plugin(function_name, tuple(args), **kwargs)
    return _plugin(function_name, tuple(args), **kwargs)


def _plugin(function_name: str, args: tuple[IntoExpr, ...], **kwargs: Any) -> pl.Expr:
    return register_plugin_function(
        plugin_path=LIB,
        function_name=function_name,
        args=args,
        kwargs=kwargs or None,
        is_elementwise=False,
    )


_column_plugin = lru_cache(maxsize=256, typed=True)(_plugin)


def sma(expr: IntoExpr, *, period: int) -> pl.Expr:
    return _register("sma", [expr], {"period": period})


def wma(expr: IntoExpr, *, period: int) -> pl.Expr:
    return _register("wma", [expr], {"period": period})


def ema(expr: IntoExpr, *, period: int) -> pl.Expr:
    return _register("ema", [expr], {"period": period})


def hma(expr: IntoExpr, *, period: int) -> pl.Expr:
    return _register("hma", [expr], {"period": period})


def dema(expr: IntoExpr, *, period: int) -> pl.Expr:
    return _register("dema", [expr], {"period": period})


def tema(expr: IntoExpr, *, period: int) -> pl.Expr:
    return _register("tema", [expr], {"period": period})


def cmo(expr: IntoExpr, *, period: int = 14) -> pl.Expr:
    """Return the Chande Momentum Oscillator using Wilder-smoothed gains and losses."""
    return _register("cmo", [expr], {"period": period})


def kama(expr: IntoExpr, *, period: int = 30) -> pl.Expr:
    """
    Return Kaufman's adaptive moving average, with smoothing driven by price efficiency.
    """
    return _register("kama", [expr], {"period": period})


def trima(expr: IntoExpr, *, period: int = 30) -> pl.Expr:
    """
    Return the triangular moving average, giving the most weight to the center of each
    window.
    """
    return _register("trima", [expr], {"period": period})


def linearreg(expr: IntoExpr, *, period: int = 14) -> pl.Expr:
    """
    Return the fitted value at the last observation of each rolling linear regression.
    """
    return _register("linearreg", [expr], {"period": period})


def linearreg_slope(expr: IntoExpr, *, period: int = 14) -> pl.Expr:
    """Return the slope of the rolling regression line in price units per bar."""
    return _register("linearreg_slope", [expr], {"period": period})


def tsf(expr: IntoExpr, *, period: int = 14) -> pl.Expr:
    """Forecast the next bar by extending each rolling regression line one step."""
    return _register("tsf", [expr], {"period": period})


def ht_dcperiod(expr: IntoExpr) -> pl.Expr:
    """Smoothed dominant cycle length in bars."""
    return _register("ht_dcperiod", [expr], {})


def ht_dcphase(expr: IntoExpr) -> pl.Expr:
    """Dominant cycle phase in degrees."""
    return _register("ht_dcphase", [expr], {})


def ht_phasor(expr: IntoExpr) -> pl.Expr:
    """In-phase and quadrature components of the Hilbert transform.

    Struct fields: inphase, quadrature."""
    return _register("ht_phasor", [expr], {})


def ht_sine(expr: IntoExpr) -> pl.Expr:
    """Dominant cycle sine wave and its 45-degree lead.

    Struct fields: sine, leadsine."""
    return _register("ht_sine", [expr], {})


def ht_trendmode(expr: IntoExpr) -> pl.Expr:
    """One in trending markets and zero during cyclic movement."""
    return _register("ht_trendmode", [expr], {})


def ht_trendline(expr: IntoExpr) -> pl.Expr:
    """Instantaneous trendline over the dominant cycle."""
    return _register("ht_trendline", [expr], {})


def swak_2php(expr: IntoExpr, *, period: int = 20) -> pl.Expr:
    """Two-pole high-pass filter."""
    _check_int_range(2, 10_000, period=period)
    return _register("swak_2php", [expr], {"period": period})


def swak_bp(expr: IntoExpr, *, period: int = 20, delta: float = 0.1) -> pl.Expr:
    """Ehlers band-pass filter centered on the requested cycle."""
    _check_int_range(5, 2_000, period=period)
    delta = _real_option("delta", delta, 0.05, 0.5)
    return _register("swak_bp", [expr], {"period": period, "delta": delta})


def swak_hp(expr: IntoExpr, *, period: int = 20) -> pl.Expr:
    """Ehlers single-pole high-pass filter."""
    _check_int_range(5, 100_000, period=period)
    return _register("swak_hp", [expr], {"period": period})


def swak_butter(expr: IntoExpr, *, period: int = 20) -> pl.Expr:
    """Two-pole Butterworth smoother."""
    _check_int_range(2, 10_000, period=period)
    return _register("swak_butter", [expr], {"period": period})


def swak_gauss(expr: IntoExpr, *, period: int = 20) -> pl.Expr:
    """Two-pole Gaussian smoother."""
    _check_int_range(2, 10_000, period=period)
    return _register("swak_gauss", [expr], {"period": period})


def sarext(
    high: IntoExpr,
    low: IntoExpr,
    *,
    start_value: float = 0.0,
    offset_on_reverse: float = 0.0,
    acceleration_init_long: float = 0.02,
    acceleration_long: float = 0.02,
    acceleration_max_long: float = 0.2,
    acceleration_init_short: float = 0.02,
    acceleration_short: float = 0.02,
    acceleration_max_short: float = 0.2,
) -> pl.Expr:
    """Signed extended parabolic SAR. Each side specifies initial, step and maximum acceleration."""
    start_value = _real_option("start_value", start_value, -3e37, 3e37)
    offset_on_reverse = _real_option("offset_on_reverse", offset_on_reverse, 0.0, 3e37)
    acceleration_init_long = _real_option(
        "acceleration_init_long", acceleration_init_long, 0.0, 3e37
    )
    acceleration_long = _real_option("acceleration_long", acceleration_long, 0.0, 3e37)
    acceleration_max_long = _real_option(
        "acceleration_max_long", acceleration_max_long, 0.0, 3e37
    )
    acceleration_init_short = _real_option(
        "acceleration_init_short", acceleration_init_short, 0.0, 3e37
    )
    acceleration_short = _real_option(
        "acceleration_short", acceleration_short, 0.0, 3e37
    )
    acceleration_max_short = _real_option(
        "acceleration_max_short", acceleration_max_short, 0.0, 3e37
    )
    return _register(
        "sarext",
        [high, low],
        {
            "start_value": start_value,
            "offset_on_reverse": offset_on_reverse,
            "acceleration_init_long": acceleration_init_long,
            "acceleration_long": acceleration_long,
            "acceleration_max_long": acceleration_max_long,
            "acceleration_init_short": acceleration_init_short,
            "acceleration_short": acceleration_short,
            "acceleration_max_short": acceleration_max_short,
        },
    )


def zigzag(
    high: IntoExpr,
    low: IntoExpr,
    *,
    sensitivity: float = 5.0,
    min_trend_length: int = 1,
) -> pl.Expr:
    """Current ZigZag pivot, direction and absolute pivot row index.

    Struct fields: zigzag, trend, pivotidx."""
    sensitivity = _real_option("sensitivity", sensitivity, 0.0, 100.0)
    _check_int_range(1, 100_000, min_trend_length=min_trend_length)
    return _register(
        "zigzag",
        [high, low],
        {"sensitivity": sensitivity, "min_trend_length": min_trend_length},
    )


def frama(high: IntoExpr, low: IntoExpr, *, period: int = 16) -> pl.Expr:
    """Fractal adaptive moving average of the midpoint over an even period."""
    _check_int_range(2, 100_000, period=period)
    if period % 2:
        raise ValueError("period must be even")
    return _register("frama", [high, low], {"period": period})


def alligator(
    high: IntoExpr,
    low: IntoExpr,
    *,
    jaw_period: int = 13,
    jaw_shift: int = 8,
    teeth_period: int = 8,
    teeth_shift: int = 5,
    lips_period: int = 5,
    lips_shift: int = 3,
) -> pl.Expr:
    """Return unshifted jaw, teeth and lips aligned with the input bars.

    For compatibility, jaw_shift, teeth_shift and lips_shift are validated
    but do not move the returned values. Apply display offsets yourself,
    for example with expr.struct.field("jaw").shift(jaw_shift).
    """
    _check_int_range(
        1,
        100_000,
        jaw_period=jaw_period,
        teeth_period=teeth_period,
        lips_period=lips_period,
    )
    _check_int_range(
        0, 100_000, jaw_shift=jaw_shift, teeth_shift=teeth_shift, lips_shift=lips_shift
    )
    return _register(
        "alligator",
        [high, low],
        {
            "jaw_period": jaw_period,
            "teeth_period": teeth_period,
            "lips_period": lips_period,
        },
    )


def gator(
    high: IntoExpr,
    low: IntoExpr,
    *,
    jaw_period: int = 13,
    jaw_shift: int = 8,
    teeth_period: int = 8,
    teeth_shift: int = 5,
    lips_period: int = 5,
    lips_shift: int = 3,
) -> pl.Expr:
    """Gator upper and lower histogram distances for displaced Alligator lines.

    Struct fields: upper, lower."""
    _check_int_range(
        1,
        100_000,
        jaw_period=jaw_period,
        teeth_period=teeth_period,
        lips_period=lips_period,
    )
    _check_int_range(
        0, 100_000, jaw_shift=jaw_shift, teeth_shift=teeth_shift, lips_shift=lips_shift
    )
    return _register(
        "gator",
        [high, low],
        {
            "jaw_period": jaw_period,
            "jaw_shift": jaw_shift,
            "teeth_period": teeth_period,
            "teeth_shift": teeth_shift,
            "lips_period": lips_period,
            "lips_shift": lips_shift,
        },
    )


def kst(
    expr: IntoExpr,
    *,
    roc1_period: int = 10,
    roc2_period: int = 15,
    roc3_period: int = 20,
    roc4_period: int = 30,
    sma1_period: int = 10,
    sma2_period: int = 10,
    sma3_period: int = 10,
    sma4_period: int = 15,
    signal_period: int = 9,
) -> pl.Expr:
    """Know Sure Thing and its simple moving average signal.

    Struct fields: kst, kstsignal."""
    _check_int_range(
        1,
        100_000,
        roc1_period=roc1_period,
        roc2_period=roc2_period,
        roc3_period=roc3_period,
        roc4_period=roc4_period,
        sma1_period=sma1_period,
        sma2_period=sma2_period,
        sma3_period=sma3_period,
        sma4_period=sma4_period,
        signal_period=signal_period,
    )
    return _register(
        "kst",
        [expr],
        {
            "roc1_period": roc1_period,
            "roc2_period": roc2_period,
            "roc3_period": roc3_period,
            "roc4_period": roc4_period,
            "sma1_period": sma1_period,
            "sma2_period": sma2_period,
            "sma3_period": sma3_period,
            "sma4_period": sma4_period,
            "signal_period": signal_period,
        },
    )


def kstext(
    expr: IntoExpr,
    *,
    roc1_period: int = 10,
    roc2_period: int = 15,
    roc3_period: int = 20,
    roc4_period: int = 30,
    ma1_period: int = 10,
    ma2_period: int = 10,
    ma3_period: int = 10,
    ma4_period: int = 15,
    signal_period: int = 9,
    roc_ma_type: int = 0,
    signal_ma_type: int = 0,
) -> pl.Expr:
    """Know Sure Thing with independent rate-of-change and signal smoothers.

    Struct fields: kst, kstsignal."""
    _check_int_range(
        1,
        100_000,
        roc1_period=roc1_period,
        roc2_period=roc2_period,
        roc3_period=roc3_period,
        roc4_period=roc4_period,
    )
    _check_int_range(
        1,
        10_000,
        ma1_period=ma1_period,
        ma2_period=ma2_period,
        ma3_period=ma3_period,
        ma4_period=ma4_period,
        signal_period=signal_period,
    )
    return _register(
        "kstext",
        [expr],
        {
            "roc1_period": roc1_period,
            "roc2_period": roc2_period,
            "roc3_period": roc3_period,
            "roc4_period": roc4_period,
            "ma1_period": ma1_period,
            "ma2_period": ma2_period,
            "ma3_period": ma3_period,
            "ma4_period": ma4_period,
            "signal_period": signal_period,
            "roc_ma_type": _ma_type(roc_ma_type),
            "signal_ma_type": _ma_type(signal_ma_type),
        },
    )


def stc(
    expr: IntoExpr,
    *,
    fast_period: int = 23,
    slow_period: int = 50,
    cycle_period: int = 10,
) -> pl.Expr:
    """Schaff Trend Cycle with two smoothed stochastic stages."""
    _check_int_range(
        2,
        100_000,
        fast_period=fast_period,
        slow_period=slow_period,
        cycle_period=cycle_period,
    )
    return _register(
        "stc",
        [expr],
        {
            "fast_period": fast_period,
            "slow_period": slow_period,
            "cycle_period": cycle_period,
        },
    )


def sqzmom(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    bb_period: int = 20,
    nb_dev: float = 2.0,
    kc_period: int = 20,
    factor_wide: float = 2.0,
    factor_normal: float = 1.5,
    factor_narrow: float = 1.0,
) -> pl.Expr:
    """Squeeze momentum and compression level using wide, normal and narrow channel factors.

    Struct fields: momentum, squeeze."""
    _check_int_range(2, 100_000, bb_period=bb_period, kc_period=kc_period)
    nb_dev = _real_option("nb_dev", nb_dev, 0.0, 3e37)
    factor_wide = _real_option("factor_wide", factor_wide, 0.0, 3e37)
    factor_normal = _real_option("factor_normal", factor_normal, 0.0, 3e37)
    factor_narrow = _real_option("factor_narrow", factor_narrow, 0.0, 3e37)
    if not factor_narrow <= factor_normal <= factor_wide:
        raise ValueError("expected factor_narrow <= factor_normal <= factor_wide")
    return _register(
        "sqzmom",
        [high, low, close],
        {
            "bb_period": bb_period,
            "nb_dev": nb_dev,
            "kc_period": kc_period,
            "factor_wide": factor_wide,
            "factor_normal": factor_normal,
            "factor_narrow": factor_narrow,
        },
    )


def wavetrend(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    channel_period: int = 10,
    average_period: int = 21,
    signal_period: int = 4,
) -> pl.Expr:
    """WaveTrend oscillator and its simple moving average.

    Struct fields: wt1, wt2."""
    _check_int_range(2, 100_000, channel_period=channel_period)
    _check_int_range(
        1, 100_000, average_period=average_period, signal_period=signal_period
    )
    return _register(
        "wavetrend",
        [high, low, close],
        {
            "channel_period": channel_period,
            "average_period": average_period,
            "signal_period": signal_period,
        },
    )


def _ma_type(value: int) -> int:
    if not _is_integer(value) or not 0 <= value <= 16:
        raise ValueError("ma_type must be a moving average code from 0 to 16")
    return value


def apo(
    expr: IntoExpr, *, fast_period: int = 12, slow_period: int = 26, ma_type: int = 1
) -> pl.Expr:
    """Subtract the long moving average from the short one using an MA code (default EMA)."""
    return _register(
        "apo",
        [expr],
        {
            "fast_period": fast_period,
            "slow_period": slow_period,
            "ma_type": _ma_type(ma_type),
        },
    )


def bop(open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr) -> pl.Expr:
    """
    Return Balance of Power as the signed candle body divided by its range, or zero for
    a nonpositive range.
    """
    return _register("bop", [open, high, low, close], {})


def t3(expr: IntoExpr, *, period: int = 5, vfactor: float = 0.7) -> pl.Expr:
    """
    Return Tillson's T3 moving average using six EMA stages and the supplied volume
    factor.
    """
    return _register("t3", [expr], {"period": period, "vfactor": vfactor})


def mama(
    expr: IntoExpr, *, fast_limit: float = 0.5, slow_limit: float = 0.05
) -> pl.Expr:
    """
    Return the MESA Adaptive Moving Average with smoothing bounded by the fast and slow
    limits.
    """
    return _register(
        "mama", [expr], {"fast_limit": fast_limit, "slow_limit": slow_limit}
    )


def fama(
    expr: IntoExpr, *, fast_limit: float = 0.5, slow_limit: float = 0.05
) -> pl.Expr:
    """
    Return the Following Adaptive Moving Average, smoothing MAMA with half its adaptive
    rate.
    """
    return _register(
        "fama", [expr], {"fast_limit": fast_limit, "slow_limit": slow_limit}
    )


def ao(
    high: IntoExpr, low: IntoExpr, *, fast_period: int = 5, slow_period: int = 34
) -> pl.Expr:
    """
    Return the Awesome Oscillator as the fast minus slow average of high-low midpoints.
    """
    return _register(
        "ao", [high, low], {"fast_period": fast_period, "slow_period": slow_period}
    )


def ac(
    high: IntoExpr,
    low: IntoExpr,
    *,
    fast_period: int = 5,
    slow_period: int = 34,
    signal_period: int = 5,
) -> pl.Expr:
    """
    Return the Accelerator Oscillator as the Awesome Oscillator minus its signal
    average.
    """
    return _register(
        "ac",
        [high, low],
        {
            "fast_period": fast_period,
            "slow_period": slow_period,
            "signal_period": signal_period,
        },
    )


def er(expr: IntoExpr, *, period: int = 10) -> pl.Expr:
    """
    Return Kaufman's efficiency ratio of absolute net movement to total price movement.
    """
    return _register("er", [expr], {"period": period})


def imi(open: IntoExpr, close: IntoExpr, *, period: int = 14) -> pl.Expr:
    """
    Return the Intraday Momentum Index as the percentage of total body length from
    rising candles.
    """
    return _register("imi", [open, close], {"period": period})


def qstick(open: IntoExpr, close: IntoExpr, *, period: int = 10) -> pl.Expr:
    """Return the Qstick indicator as the rolling mean of close minus open."""
    return _register("qstick", [open, close], {"period": period})


def adr(high: IntoExpr, low: IntoExpr, *, period: int = 14) -> pl.Expr:
    """Return the average daily range as the rolling mean of high minus low."""
    return _register("adr", [high, low], {"period": period})


def rvol(volume: IntoExpr, *, period: int = 20) -> pl.Expr:
    """
    Return volume divided by the preceding window's mean volume, excluding the current
    bar.
    """
    return _register("rvol", [volume], {"period": period})


def pvt(close: IntoExpr, volume: IntoExpr) -> pl.Expr:
    """
    Return Price Volume Trend by accumulating volume times the fractional change in
    close.
    """
    return _register("pvt", [close, volume], {})


def ibs(high: IntoExpr, low: IntoExpr, close: IntoExpr) -> pl.Expr:
    """
    Return Internal Bar Strength as the close's position in the high-low range, or 0.5
    for a flat bar.
    """
    return _register("ibs", [high, low, close], {})


def wad(high: IntoExpr, low: IntoExpr, close: IntoExpr) -> pl.Expr:
    """
    Return Williams Accumulation/Distribution by accumulating signed moves from the true
    low or high.
    """
    return _register("wad", [high, low, close], {})


def alma(
    expr: IntoExpr, *, period: int = 9, sigma: float = 6.0, offset: float = 0.85
) -> pl.Expr:
    """
    Return the Arnaud Legoux moving average using Gaussian weights with a discrete
    center.
    """
    return _register(
        "alma", [expr], {"period": period, "sigma": sigma, "offset": offset}
    )


def zlema(expr: IntoExpr, *, period: int = 30) -> pl.Expr:
    """
    Return the zero-lag EMA of prices adjusted by their change over the lag interval.
    """
    return _register("zlema", [expr], {"period": period})


def rma(expr: IntoExpr, *, period: int = 30) -> pl.Expr:
    """
    Return Wilder's moving average seeded with the first full period of valid prices.
    """
    return _register("rma", [expr], {"period": period})


def ssf(expr: IntoExpr, *, period: int = 10) -> pl.Expr:
    """Return Ehlers' two-pole Super Smoother, restarting after gaps."""
    return _register("ssf", [expr], {"period": period})


def dpo(expr: IntoExpr, *, period: int = 20) -> pl.Expr:
    """
    Return the Detrended Price Oscillator as the lagged price minus the current simple
    moving average.
    """
    return _register("dpo", [expr], {"period": period})


def tsi(expr: IntoExpr, *, first_period: int = 25, second_period: int = 13) -> pl.Expr:
    """
    Return the True Strength Index from double-smoothed changes and their absolute
    magnitudes.
    """
    return _register(
        "tsi", [expr], {"first_period": first_period, "second_period": second_period}
    )


def cmou(expr: IntoExpr, *, period: int = 14) -> pl.Expr:
    """
    Return the unsmoothed Chande Momentum Oscillator using gains and losses over the
    current window.
    """
    return _register("cmou", [expr], {"period": period})


def linearreg_angle(expr: IntoExpr, *, period: int = 14) -> pl.Expr:
    """Return the angle of the rolling regression line in degrees."""
    return _register("linearreg_angle", [expr], {"period": period})


def linearreg_intercept(expr: IntoExpr, *, period: int = 14) -> pl.Expr:
    """
    Return the fitted value at the first observation of each rolling linear regression.
    """
    return _register("linearreg_intercept", [expr], {"period": period})


def marketfi(high: IntoExpr, low: IntoExpr, volume: IntoExpr) -> pl.Expr:
    """
    Return Bill Williams' Market Facilitation Index as range divided by volume, or zero
    for zero volume.
    """
    return _register("marketfi", [high, low, volume], {})


def candle_patterns(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> list[pl.Expr]:
    """Return Int16 candlestick scores named after their lowercase functions.

    Use `ignore_nulls=False` to preserve warm-up and gap nulls.

    >>> df = pl.DataFrame({"o": [5.] * 11, "h": [10.] * 11, "l": [0.] * 11, "c": [5.] * 11})
    >>> scores = df.select(candle_patterns("o", "h", "l", "c"))
    >>> signals = pl.col("cdldoji", "cdllongleggeddoji")
    >>> total = scores.select(pl.sum_horizontal(signals, ignore_nulls=False))
    >>> total.to_series().tail(2).to_list()
    [None, 200]
    """
    columns = (open, high, low, close)
    if all(type(column) is str for column in columns):
        # Keep cached aliases independent of changes to the returned list.
        return list(_named_candles(*columns))
    return [fn(*columns).alias(fn.__name__) for fn in _CANDLE_FUNCTIONS]


@lru_cache(maxsize=4)
def _named_candles(*columns: IntoExpr) -> tuple[pl.Expr, ...]:
    return tuple(fn(*columns).alias(fn.__name__) for fn in _CANDLE_FUNCTIONS)


def _penetration(value: float) -> float:
    if type(value) is not float:
        if isinstance(value, bool) or not isinstance(value, numbers.Real):
            raise ValueError("penetration must be a real number")
        value = float(value)
    if not 0 <= value <= 3e37:
        raise ValueError("penetration must be between 0 and 3e37")
    return value


def _candle_expr(
    name: str,
    open: IntoExpr,
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    penetration: float | None,
) -> pl.Expr:
    kwargs = {} if penetration is None else {"penetration": penetration}
    return _register(name, [open, high, low, close], kwargs)


_candle_columns = lru_cache(maxsize=128)(_candle_expr)


def _candle(
    name: str,
    open: IntoExpr,
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    penetration: float | None = None,
) -> pl.Expr:
    # Reuse column-only expressions without retaining user Series or expression trees.
    if (
        type(open) is str
        and type(high) is str
        and type(low) is str
        and type(close) is str
    ):
        return _candle_columns(name, open, high, low, close, penetration)
    return _candle_expr(name, open, high, low, close, penetration)


def cdl2crows(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score two bearish crows closing back into a long bullish body (−100)."""
    return _candle("cdl2crows", open, high, low, close)


def cdl3blackcrows(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score three declining bearish candles with short lower shadows (−100)."""
    return _candle("cdl3blackcrows", open, high, low, close)


def cdl3inside(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a harami confirmed beyond the first open (±100)."""
    return _candle("cdl3inside", open, high, low, close)


def cdl3linestrike(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a reversal candle engulfing three like-colored candles in the original direction (±100)."""
    return _candle("cdl3linestrike", open, high, low, close)


def cdl3starsinsouth(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score three shrinking bearish candles with a final inside marubozu (+100)."""
    return _candle("cdl3starsinsouth", open, high, low, close)


def cdl3whitesoldiers(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score three advancing bullish candles with short upper shadows (+100)."""
    return _candle("cdl3whitesoldiers", open, high, low, close)


def cdlabandonedbaby(
    open: IntoExpr,
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    penetration: float = 0.3,
) -> pl.Expr:
    """Score an isolated doji between opposing candles using the required body penetration (±100)."""
    return _candle(
        "cdlabandonedbaby", open, high, low, close, _penetration(penetration)
    )


def cdladvanceblock(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a weakening three-candle advance (−100)."""
    return _candle("cdladvanceblock", open, high, low, close)


def cdlbreakaway(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a five-bar reversal closing inside the initial gap (±100)."""
    return _candle("cdlbreakaway", open, high, low, close)


def cdlconcealbabyswall(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score four bearish candles ending in a concealed swallow (+100)."""
    return _candle("cdlconcealbabyswall", open, high, low, close)


def cdlcounterattack(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score two long opposing bodies closing at nearly the same price (±100)."""
    return _candle("cdlcounterattack", open, high, low, close)


def cdldarkcloudcover(
    open: IntoExpr,
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    penetration: float = 0.5,
) -> pl.Expr:
    """Score a bearish gap reversal penetrating a long bullish body (−100)."""
    return _candle(
        "cdldarkcloudcover", open, high, low, close, _penetration(penetration)
    )


def cdleveningdojistar(
    open: IntoExpr,
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    penetration: float = 0.3,
) -> pl.Expr:
    """Score a gapped doji followed by a bearish reversal (−100)."""
    return _candle(
        "cdleveningdojistar", open, high, low, close, _penetration(penetration)
    )


def cdleveningstar(
    open: IntoExpr,
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    penetration: float = 0.3,
) -> pl.Expr:
    """Score a gapped short body followed by a bearish reversal (−100)."""
    return _candle("cdleveningstar", open, high, low, close, _penetration(penetration))


def cdlgapsidesidewhite(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score two similar bullish candles after a gap in the gap direction (±100)."""
    return _candle("cdlgapsidesidewhite", open, high, low, close)


def cdlhikkake(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score an inside-bar breakout (±100) and its first confirmation within three bars (±200)."""
    return _candle("cdlhikkake", open, high, low, close)


def cdlhikkakemod(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a nested inside-bar breakout (±100) and its first confirmation within three bars (±200)."""
    return _candle("cdlhikkakemod", open, high, low, close)


def cdlidentical3crows(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score three declining bearish bodies opening near preceding closes (−100)."""
    return _candle("cdlidentical3crows", open, high, low, close)


def cdlkicking(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score opposing marubozu separated by a gap in the second candle's direction (±100)."""
    return _candle("cdlkicking", open, high, low, close)


def cdlkickingbylength(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score opposing gapped marubozu in the longer candle's direction (±100)."""
    return _candle("cdlkickingbylength", open, high, low, close)


def cdlladderbottom(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a bullish breakout after four bearish candles (+100)."""
    return _candle("cdlladderbottom", open, high, low, close)


def cdlmathold(
    open: IntoExpr,
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    penetration: float = 0.5,
) -> pl.Expr:
    """Score a bullish continuation after a three-candle pullback (+100)."""
    return _candle("cdlmathold", open, high, low, close, _penetration(penetration))


def cdlmorningdojistar(
    open: IntoExpr,
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    penetration: float = 0.3,
) -> pl.Expr:
    """Score a gapped doji followed by a bullish reversal (+100)."""
    return _candle(
        "cdlmorningdojistar", open, high, low, close, _penetration(penetration)
    )


def cdlmorningstar(
    open: IntoExpr,
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    penetration: float = 0.3,
) -> pl.Expr:
    """Score a gapped short body followed by a bullish reversal (+100)."""
    return _candle("cdlmorningstar", open, high, low, close, _penetration(penetration))


def cdlrisefall3methods(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a long candle resuming the first candle's trend after three short bodies (±100)."""
    return _candle("cdlrisefall3methods", open, high, low, close)


def cdlseparatinglines(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score opposite-colored candles with nearly equal opens in the second candle's direction (±100)."""
    return _candle("cdlseparatinglines", open, high, low, close)


def cdlstalledpattern(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a short bullish body stalling a two-candle advance (−100)."""
    return _candle("cdlstalledpattern", open, high, low, close)


def cdltasukigap(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a partial gap fill in the direction of the preceding candle (±100)."""
    return _candle("cdltasukigap", open, high, low, close)


def cdltristar(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score three doji with a gapped middle body in the reversal direction (±100)."""
    return _candle("cdltristar", open, high, low, close)


def cdlunique3river(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a bullish close after a bearish candle makes a lower low and higher close (+100)."""
    return _candle("cdlunique3river", open, high, low, close)


def cdlupsidegap2crows(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score two bearish crows remaining above the preceding bullish body (−100)."""
    return _candle("cdlupsidegap2crows", open, high, low, close)


def cdl3outside(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score three outside up or down when a third close confirms the engulfing candle.

    A match scores +100 for a bullish second candle and -100 for a bearish one. A
    nonmatch scores zero. Missing or non-finite bars restart warm-up, which yields null.
    """
    return _candle("cdl3outside", open, high, low, close)


def cdlbelthold(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a belt hold when a long body has a very short opening shadow.

    A match scores +100 for a bullish current candle and -100 for a bearish one. A
    nonmatch scores zero. Missing or non-finite bars restart warm-up, which yields null.
    """
    return _candle("cdlbelthold", open, high, low, close)


def cdlclosingmarubozu(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a closing marubozu when a long body has a very short closing shadow.

    A match scores +100 for a bullish current candle and -100 for a bearish one. A
    nonmatch scores zero. Missing or non-finite bars restart warm-up, which yields null.
    """
    return _candle("cdlclosingmarubozu", open, high, low, close)


def cdldoji(open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr) -> pl.Expr:
    """Score a doji when the body is small relative to recent high-low ranges.

    A match scores +100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdldoji", open, high, low, close)


def cdldojistar(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a doji star when a doji gaps away from a long body.

    A match scores +100 after a bearish candle and -100 after a bullish one. A nonmatch
    scores zero. Missing or non-finite bars restart warm-up, which yields null.
    """
    return _candle("cdldojistar", open, high, low, close)


def cdldragonflydoji(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a dragonfly doji with a long lower shadow and very short upper shadow.

    A match scores +100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdldragonflydoji", open, high, low, close)


def cdlengulfing(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a candle whose body engulfs the preceding opposite body.

    Strict containment scores ±100 and a shared boundary scores ±80. The sign follows
    the engulfing candle. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlengulfing", open, high, low, close)


def cdlgravestonedoji(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a gravestone doji with a long upper shadow and very short lower shadow.

    A match scores +100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlgravestonedoji", open, high, low, close)


def cdlhammer(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a hammer with a small body near the prior low and a long lower shadow.

    A match scores +100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlhammer", open, high, low, close)


def cdlhangingman(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a hanging man with a small body near the prior high and a long lower shadow.

    A match scores -100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlhangingman", open, high, low, close)


def cdlharami(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a harami when a short body lies within the preceding long body.

    Strict containment scores ±100 and a shared boundary scores ±80. The sign opposes
    the preceding candle. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlharami", open, high, low, close)


def cdlharamicross(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a harami cross when a doji lies within the preceding long body.

    Strict containment scores ±100 and a shared boundary scores ±80. The sign opposes
    the preceding candle. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlharamicross", open, high, low, close)


def cdlhighwave(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a high-wave candle with a small body and two very long shadows.

    A match scores +100 for a bullish current candle and -100 for a bearish one. A
    nonmatch scores zero. Missing or non-finite bars restart warm-up, which yields null.
    """
    return _candle("cdlhighwave", open, high, low, close)


def cdlhomingpigeon(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a homing pigeon when a short bearish body lies inside a longer bearish body.

    A match scores +100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlhomingpigeon", open, high, low, close)


def cdlinneck(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score an in-neck pattern when a gap down recovers to or just above the prior bearish close.

    A match scores -100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlinneck", open, high, low, close)


def cdlinvertedhammer(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score an inverted hammer with a long upper shadow after a downward body gap.

    A match scores +100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlinvertedhammer", open, high, low, close)


def cdllongleggeddoji(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a long-legged doji when at least one shadow exceeds the doji's body.

    A match scores +100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdllongleggeddoji", open, high, low, close)


def cdllongline(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a long-line candle with a long body and two short shadows.

    A match scores +100 for a bullish current candle and -100 for a bearish one. A
    nonmatch scores zero. Missing or non-finite bars restart warm-up, which yields null.
    """
    return _candle("cdllongline", open, high, low, close)


def cdlmarubozu(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a marubozu with a long body and very short shadows at both ends.

    A match scores +100 for a bullish current candle and -100 for a bearish one. A
    nonmatch scores zero. Missing or non-finite bars restart warm-up, which yields null.
    """
    return _candle("cdlmarubozu", open, high, low, close)


def cdlmatchinglow(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score matching lows when two bearish candles close at nearly the same price.

    A match scores +100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlmatchinglow", open, high, low, close)


def cdlonneck(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score an on-neck pattern when a gap down recovers to near the prior bearish candle's low.

    A match scores -100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlonneck", open, high, low, close)


def cdlpiercing(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a piercing pattern when a bullish candle opens below the prior low and closes above the prior body's midpoint.

    A match scores +100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlpiercing", open, high, low, close)


def cdlrickshawman(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a rickshaw man when a doji lies near the middle of its range with two long shadows.

    A match scores +100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlrickshawman", open, high, low, close)


def cdlshootingstar(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a shooting star with a long upper shadow after an upward body gap.

    A match scores -100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlshootingstar", open, high, low, close)


def cdlshortline(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a short-line candle with a small body and two short shadows.

    A match scores +100 for a bullish current candle and -100 for a bearish one. A
    nonmatch scores zero. Missing or non-finite bars restart warm-up, which yields null.
    """
    return _candle("cdlshortline", open, high, low, close)


def cdlspinningtop(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a spinning top when both shadows exceed the length of a short body.

    A match scores +100 for a bullish current candle and -100 for a bearish one. A
    nonmatch scores zero. Missing or non-finite bars restart warm-up, which yields null.
    """
    return _candle("cdlspinningtop", open, high, low, close)


def cdlsticksandwich(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a stick sandwich when a bullish candle separates two bearish candles with similar closes.

    A match scores +100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlsticksandwich", open, high, low, close)


def cdltakuri(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a takuri doji with a very short upper shadow and a lower shadow exceeding twice the body.

    A match scores +100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdltakuri", open, high, low, close)


def cdlthrusting(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score a thrusting pattern when a gap down recovers into the lower half of the preceding bearish body.

    A match scores -100. A nonmatch scores zero. Missing or non-finite bars restart
    warm-up, which yields null.
    """
    return _candle("cdlthrusting", open, high, low, close)


def cdlxsidegap3methods(
    open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr
) -> pl.Expr:
    """Score upside or downside gap three methods when the third candle bridges a gap between like-colored bodies.

    A match scores +100 for a bullish first candle and -100 for a bearish one. A
    nonmatch scores zero. Missing or non-finite bars restart warm-up, which yields null.
    """
    return _candle("cdlxsidegap3methods", open, high, low, close)


def avgprice(open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr) -> pl.Expr:
    """Return the arithmetic mean of open, high, low and close for each bar."""
    return _register("avgprice", [open, high, low, close], {})


def medprice(high: IntoExpr, low: IntoExpr) -> pl.Expr:
    """Return the midpoint of each bar's high and low."""
    return _register("medprice", [high, low], {})


def typprice(high: IntoExpr, low: IntoExpr, close: IntoExpr) -> pl.Expr:
    """Return the typical price as the mean of high, low and close."""
    return _register("typprice", [high, low, close], {})


def wclprice(high: IntoExpr, low: IntoExpr, close: IntoExpr) -> pl.Expr:
    """
    Return the weighted close, giving the close twice the weight of the high or low.
    """
    return _register("wclprice", [high, low, close], {})


def trange(high: IntoExpr, low: IntoExpr, close: IntoExpr) -> pl.Expr:
    """Return the true range spanning the current high, low and previous close."""
    return _register("trange", [high, low, close], {})


def midpoint(expr: IntoExpr, *, period: int = 14) -> pl.Expr:
    """Return the midpoint between the highest and lowest values in each window."""
    return _register("midpoint", [expr], {"period": period})


def midprice(high: IntoExpr, low: IntoExpr, *, period: int = 14) -> pl.Expr:
    """Return the midpoint between the highest high and lowest low in each window."""
    return _register("midprice", [high, low], {"period": period})


def rocp(expr: IntoExpr, *, period: int = 10) -> pl.Expr:
    """
    Return the fractional change from the price one period ago, or zero if that price
    was zero.
    """
    return _register("rocp", [expr], {"period": period})


def rocr(expr: IntoExpr, *, period: int = 10) -> pl.Expr:
    """
    Return the current price divided by the price one period ago, or zero for a zero
    denominator.
    """
    return _register("rocr", [expr], {"period": period})


def rocr100(expr: IntoExpr, *, period: int = 10) -> pl.Expr:
    """
    Return the price ratio scaled to a base of 100, or zero for a zero denominator.
    """
    return _register("rocr100", [expr], {"period": period})


def plus_dm(high: IntoExpr, low: IntoExpr, *, period: int = 14) -> pl.Expr:
    """Return positive directional movement with Wilder smoothing."""
    return _register("plus_dm", [high, low], {"period": period})


def minus_dm(high: IntoExpr, low: IntoExpr, *, period: int = 14) -> pl.Expr:
    """
    Return negative directional movement as a nonnegative magnitude with Wilder
    smoothing.
    """
    return _register("minus_dm", [high, low], {"period": period})


def dx(high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int = 14) -> pl.Expr:
    """
    Return the Directional Movement Index as the absolute spread of the directional
    indicators divided by their sum, in percent.
    """
    return _register("dx", [high, low, close], {"period": period})


def cg(expr: IntoExpr, *, period: int = 10) -> pl.Expr:
    """
    Return the Center of Gravity oscillator using negative price-weighted bar positions,
    counting the newest as one.
    """
    return _register("cg", [expr], {"period": period})


def cti(expr: IntoExpr, *, period: int = 20) -> pl.Expr:
    """
    Return the Correlation Trend Indicator as the rolling Pearson correlation of price
    with time.
    """
    return _register("cti", [expr], {"period": period})


def fosc(expr: IntoExpr, *, period: int = 5) -> pl.Expr:
    """
    Return the Forecast Oscillator as the current price minus the prior forecast, in
    percent of the current price.
    """
    return _register("fosc", [expr], {"period": period})


def vhf(expr: IntoExpr, *, period: int = 28) -> pl.Expr:
    """
    Return the Vertical Horizontal Filter as the window's price range divided by total
    absolute movement.
    """
    return _register("vhf", [expr], {"period": period})


def avgdev(expr: IntoExpr, *, period: int = 14) -> pl.Expr:
    """Return the mean absolute deviation from the arithmetic mean of each window."""
    return _register("avgdev", [expr], {"period": period})


def median(expr: IntoExpr, *, period: int = 30) -> pl.Expr:
    """Return the rolling median, averaging the two middle values for even windows."""
    return _register("median", [expr], {"period": period})


def percentile(
    expr: IntoExpr, *, period: int = 100, percentile: float = 50.0
) -> pl.Expr:
    """Return the rolling nearest-rank percentile on a scale from 0 to 100."""
    return _register("percentile", [expr], {"period": period, "percentile": percentile})


def percentrank(expr: IntoExpr, *, period: int = 100) -> pl.Expr:
    """
    Return the percentage of preceding values in the window strictly below the current
    value.
    """
    return _register("percentrank", [expr], {"period": period})


def correl(first: IntoExpr, second: IntoExpr, *, period: int = 30) -> pl.Expr:
    """
    Return the rolling Pearson correlation of two series, or zero when either has zero
    variance.
    """
    return _register("correl", [first, second], {"period": period})


def beta(first: IntoExpr, second: IntoExpr, *, period: int = 5) -> pl.Expr:
    """
    Return the regression slope of the second series' fractional returns against the
    first series' returns.
    """
    return _register("beta", [first, second], {"period": period})


def var(expr: IntoExpr, *, period: int = 5) -> pl.Expr:
    """
    Return the rolling population variance using the full window size as the divisor.
    """
    return _register("var", [expr], {"period": period})


def bbw(
    expr: IntoExpr,
    *,
    period: int = 20,
    dev_up: float = 2.0,
    dev_down: float = 2.0,
    ma_type: int = 0,
) -> pl.Expr:
    """
    Return Bollinger Band width as a percentage of the moving average, or zero for a
    zero mean.
    Set ma_type to a moving average code for the center (default SMA).
    """
    return _register(
        "bbw",
        [expr],
        {
            "period": period,
            "dev_up": dev_up,
            "dev_down": dev_down,
            "ma_type": _ma_type(ma_type),
        },
    )


def percentb(
    expr: IntoExpr,
    *,
    period: int = 20,
    dev_up: float = 2.0,
    dev_down: float = 2.0,
    ma_type: int = 0,
) -> pl.Expr:
    """
    Return the price's fractional position between the Bollinger Bands, or 0.5 when they
    coincide.
    Set ma_type to a moving average code for the center (default SMA).
    """
    return _register(
        "percentb",
        [expr],
        {
            "period": period,
            "dev_up": dev_up,
            "dev_down": dev_down,
            "ma_type": _ma_type(ma_type),
        },
    )


def ulcer(expr: IntoExpr, *, period: int = 14) -> pl.Expr:
    """
    Return the Ulcer Index using drawdowns from a running peak restarted in each window.
    """
    return _register("ulcer", [expr], {"period": period})


def ulcer_roll(expr: IntoExpr, *, period: int = 14) -> pl.Expr:
    """
    Return the root mean square of percentage drawdowns from each bar's trailing peak.
    """
    return _register("ulcer_roll", [expr], {"period": period})


def coppock(
    expr: IntoExpr,
    *,
    wma_period: int = 10,
    roc1_period: int = 11,
    roc2_period: int = 14,
) -> pl.Expr:
    """
    Return the Coppock Curve as a weighted moving average of two summed percentage rates
    of change.
    """
    return _register(
        "coppock",
        [expr],
        {
            "wma_period": wma_period,
            "roc1_period": roc1_period,
            "roc2_period": roc2_period,
        },
    )


def vidya(expr: IntoExpr, *, period: int = 12, cmo_period: int = 9) -> pl.Expr:
    """
    Return the Variable Index Dynamic Average with smoothing scaled by absolute price
    efficiency.
    """
    return _register("vidya", [expr], {"period": period, "cmo_period": cmo_period})


def vwma(expr: IntoExpr, volume: IntoExpr, *, period: int) -> pl.Expr:
    return _register("vwma", [expr, volume], {"period": period})


def stddev(expr: IntoExpr, *, period: int) -> pl.Expr:
    return _register("stddev", [expr], {"period": period})


def disparity(expr: IntoExpr, *, period: int) -> pl.Expr:
    return _register("disparity", [expr], {"period": period})


def macd(expr: IntoExpr, *, fast_period: int, slow_period: int) -> pl.Expr:
    return _register(
        "macd",
        [expr],
        {"fast_period": fast_period, "slow_period": slow_period},
    )


def macd_line(expr: IntoExpr, *, fast_period: int, slow_period: int) -> pl.Expr:
    return _register(
        "macd_line",
        [expr],
        {"fast_period": fast_period, "slow_period": slow_period},
    )


def macd_signal(
    expr: IntoExpr,
    *,
    fast_period: int,
    slow_period: int,
    signal_period: int,
) -> pl.Expr:
    return _register(
        "macd_signal",
        [expr],
        {
            "fast_period": fast_period,
            "slow_period": slow_period,
            "signal_period": signal_period,
        },
    )


def macd_hist(
    expr: IntoExpr,
    *,
    fast_period: int,
    slow_period: int,
    signal_period: int,
) -> pl.Expr:
    return _register(
        "macd_hist",
        [expr],
        {
            "fast_period": fast_period,
            "slow_period": slow_period,
            "signal_period": signal_period,
        },
    )


def macd_histogram(
    expr: IntoExpr,
    *,
    fast_period: int,
    slow_period: int,
    signal_period: int,
) -> pl.Expr:
    return _register(
        "macd_histogram",
        [expr],
        {
            "fast_period": fast_period,
            "slow_period": slow_period,
            "signal_period": signal_period,
        },
    )


def bband_middle(expr: IntoExpr, *, period: int) -> pl.Expr:
    return _register("bband_middle", [expr], {"period": period})


def bband_lower(expr: IntoExpr, *, period: int, sigma: float) -> pl.Expr:
    return _register("bband_lower", [expr], {"period": period, "sigma": sigma})


def bband_upper(expr: IntoExpr, *, period: int, sigma: float) -> pl.Expr:
    return _register("bband_upper", [expr], {"period": period, "sigma": sigma})


def stochf_percent_k(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    fastk_period: int,
    fastd_period: int,
) -> pl.Expr:
    return _register(
        "stochf_percent_k",
        [high, low, close],
        {"fastk_period": fastk_period, "fastd_period": fastd_period},
    )


def stochf_percent_d(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    fastk_period: int,
    fastd_period: int,
) -> pl.Expr:
    return _register(
        "stochf_percent_d",
        [high, low, close],
        {"fastk_period": fastk_period, "fastd_period": fastd_period},
    )


def stoch_percent_k(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    fastk_period: int,
    slowk_period: int,
    slowd_period: int,
) -> pl.Expr:
    return _register(
        "stoch_percent_k",
        [high, low, close],
        {
            "fastk_period": fastk_period,
            "slowk_period": slowk_period,
            "slowd_period": slowd_period,
        },
    )


def stoch_percent_d(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    fastk_period: int,
    slowk_period: int,
    slowd_period: int,
) -> pl.Expr:
    return _register(
        "stoch_percent_d",
        [high, low, close],
        {
            "fastk_period": fastk_period,
            "slowk_period": slowk_period,
            "slowd_period": slowd_period,
        },
    )


def ichimoku_base_line(high: IntoExpr, low: IntoExpr, *, period: int) -> pl.Expr:
    """Return the Ichimoku base line for a single rolling period."""
    return _register("ichimoku_base_line", [high, low], {"period": period})


def ichimoku_conversion_line(
    high: IntoExpr, low: IntoExpr, *, period: int, base_line_period: int | None = None
) -> pl.Expr:
    """Return the conversion line, with chart visibility when the base period is supplied."""
    return _register(
        "ichimoku_conversion_line",
        [high, low],
        {"period": period, "base_line_period": base_line_period},
    )


def ichimoku_leading_span_a(
    high: IntoExpr,
    low: IntoExpr,
    *,
    base_line_period: int,
    conversion_line_period: int,
) -> pl.Expr:
    """Return leading span A, truncated to the input row count."""
    return _register(
        "ichimoku_leading_span_a",
        [high, low],
        {
            "base_line_period": base_line_period,
            "conversion_line_period": conversion_line_period,
        },
    )


def ichimoku_leading_span_b(
    high: IntoExpr,
    low: IntoExpr,
    *,
    period: int,
    base_line_period: int = 26,
) -> pl.Expr:
    """Return leading span B shifted by the base line period and truncated to the input row count."""
    return _register(
        "ichimoku_leading_span_b",
        [high, low],
        {"period": period, "base_line_period": base_line_period},
    )


def ichimoku_lagging_span(close: IntoExpr, *, base_line_period: int) -> pl.Expr:
    """Return the Ichimoku lagging span shifted by the base line period within the input row count."""
    return _register(
        "ichimoku_lagging_span",
        [close],
        {"base_line_period": base_line_period},
    )


def ad(high: IntoExpr, low: IntoExpr, close: IntoExpr, volume: IntoExpr) -> pl.Expr:
    return _register("ad", [high, low, close, volume], {})


def adx(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    dmi_period: int,
    adx_period: int,
) -> pl.Expr:
    return _register(
        "adx",
        [high, low, close],
        {"dmi_period": dmi_period, "adx_period": adx_period},
    )


def adxr(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    dmi_period: int,
    adx_period: int,
    adxr_period: int,
) -> pl.Expr:
    return _register(
        "adxr",
        [high, low, close],
        {
            "dmi_period": dmi_period,
            "adx_period": adx_period,
            "adxr_period": adxr_period,
        },
    )


def aroon_up(high: IntoExpr, low: IntoExpr, *, period: int) -> pl.Expr:
    return _register("aroon_up", [high, low], {"period": period})


def aroon_down(high: IntoExpr, low: IntoExpr, *, period: int) -> pl.Expr:
    return _register("aroon_down", [high, low], {"period": period})


def aroonosc(high: IntoExpr, low: IntoExpr, *, period: int) -> pl.Expr:
    return _register("aroonosc", [high, low], {"period": period})


def atr(high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int) -> pl.Expr:
    return _register("atr", [high, low, close], {"period": period})


def natr(high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int) -> pl.Expr:
    return _register("natr", [high, low, close], {"period": period})


def chop(high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int) -> pl.Expr:
    return _register("chop", [high, low, close], {"period": period})


def kc_upper(
    high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int, multiplier: float
) -> pl.Expr:
    return _register(
        "kc_upper", [high, low, close], {"period": period, "multiplier": multiplier}
    )


def kc_middle(
    high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int
) -> pl.Expr:
    return _register("kc_middle", [high, low, close], {"period": period})


def kc_lower(
    high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int, multiplier: float
) -> pl.Expr:
    return _register(
        "kc_lower", [high, low, close], {"period": period, "multiplier": multiplier}
    )


def supertrend(
    high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int, multiplier: float
) -> pl.Expr:
    return _register(
        "supertrend", [high, low, close], {"period": period, "multiplier": multiplier}
    )


def cci(high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int) -> pl.Expr:
    return _register("cci", [high, low, close], {"period": period})


def cci_line(high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int) -> pl.Expr:
    return _register("cci_line", [high, low, close], {"period": period})


def cci_signal(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    period: int,
    signal_period: int,
) -> pl.Expr:
    return _register(
        "cci_signal",
        [high, low, close],
        {"period": period, "signal_period": signal_period},
    )


def cmf(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    volume: IntoExpr,
    *,
    period: int,
) -> pl.Expr:
    return _register("cmf", [high, low, close, volume], {"period": period})


def co(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    volume: IntoExpr,
    *,
    period_short: int,
    period_long: int,
) -> pl.Expr:
    return _register(
        "co",
        [high, low, close, volume],
        {"period_short": period_short, "period_long": period_long},
    )


def cv(high: IntoExpr, low: IntoExpr, *, period: int) -> pl.Expr:
    return _register("cv", [high, low], {"period": period})


def dmi_plus(high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int) -> pl.Expr:
    return _register("dmi_plus", [high, low, close], {"period": period})


def dmi_minus(
    high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int
) -> pl.Expr:
    return _register("dmi_minus", [high, low, close], {"period": period})


def efi(close: IntoExpr, volume: IntoExpr, *, period: int) -> pl.Expr:
    return _register("efi", [close, volume], {"period": period})


def env_upper(
    expr: IntoExpr,
    *,
    period: int,
    shift_percentage: float,
) -> pl.Expr:
    return _register(
        "env_upper",
        [expr],
        {"period": period, "shift_percentage": shift_percentage},
    )


def env_middle(
    expr: IntoExpr,
    *,
    period: int,
    shift_percentage: float,
) -> pl.Expr:
    return _register(
        "env_middle",
        [expr],
        {"period": period, "shift_percentage": shift_percentage},
    )


def env_lower(
    expr: IntoExpr,
    *,
    period: int,
    shift_percentage: float,
) -> pl.Expr:
    return _register(
        "env_lower",
        [expr],
        {"period": period, "shift_percentage": shift_percentage},
    )


def eom_line(
    high: IntoExpr,
    low: IntoExpr,
    volume: IntoExpr,
    *,
    period: int,
    scale: float,
) -> pl.Expr:
    return _register(
        "eom_line",
        [high, low, volume],
        {"period": period, "scale": scale},
    )


def eom_signal(
    high: IntoExpr,
    low: IntoExpr,
    volume: IntoExpr,
    *,
    period: int,
    signal_period: int,
    scale: float,
) -> pl.Expr:
    return _register(
        "eom_signal",
        [high, low, volume],
        {"period": period, "signal_period": signal_period, "scale": scale},
    )


def erbear(low: IntoExpr, close: IntoExpr, *, period: int) -> pl.Expr:
    return _register("erbear", [low, close], {"period": period})


def erbull(high: IntoExpr, close: IntoExpr, *, period: int) -> pl.Expr:
    return _register("erbull", [high, close], {"period": period})


def massi_line(
    high: IntoExpr,
    low: IntoExpr,
    *,
    period_ema: int,
    period_sum: int,
) -> pl.Expr:
    return _register(
        "massi_line",
        [high, low],
        {"period_ema": period_ema, "period_sum": period_sum},
    )


def massi_signal(
    high: IntoExpr,
    low: IntoExpr,
    *,
    period_ema: int,
    period_sum: int,
    period_signal: int,
) -> pl.Expr:
    return _register(
        "massi_signal",
        [high, low],
        {
            "period_ema": period_ema,
            "period_sum": period_sum,
            "period_signal": period_signal,
        },
    )


def mfi(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    volume: IntoExpr,
    *,
    period: int,
) -> pl.Expr:
    return _register("mfi", [high, low, close, volume], {"period": period})


def mom(close: IntoExpr, *, period: int) -> pl.Expr:
    return _register("mom", [close], {"period": period})


def nvi_line(close: IntoExpr, volume: IntoExpr) -> pl.Expr:
    return _register("nvi_line", [close, volume], {})


def nvi_signal(close: IntoExpr, volume: IntoExpr, *, signal_period: int) -> pl.Expr:
    return _register("nvi_signal", [close, volume], {"signal_period": signal_period})


def vwap(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    volume: IntoExpr,
    *,
    trading_value: IntoExpr | None = None,
) -> pl.Expr:
    """Compute cumulative VWAP using typical price when trading value is missing, non-finite or nonpositive."""
    args = [high, low, close, volume]
    if trading_value is not None:
        args.append(trading_value)
    return _register("vwap", args, {})


def obv_line(close: IntoExpr, volume: IntoExpr) -> pl.Expr:
    return _register("obv_line", [close, volume], {})


def obv_signal(close: IntoExpr, volume: IntoExpr, *, signal_period: int) -> pl.Expr:
    return _register("obv_signal", [close, volume], {"signal_period": signal_period})


def pchan_upper(high: IntoExpr, low: IntoExpr, *, period: int) -> pl.Expr:
    return _register("pchan_upper", [high, low], {"period": period})


def pchan_middle(high: IntoExpr, low: IntoExpr, *, period: int) -> pl.Expr:
    return _register("pchan_middle", [high, low], {"period": period})


def pchan_lower(high: IntoExpr, low: IntoExpr, *, period: int) -> pl.Expr:
    return _register("pchan_lower", [high, low], {"period": period})


def ppo_line(expr: IntoExpr, *, fast_period: int, slow_period: int) -> pl.Expr:
    return _register(
        "ppo_line",
        [expr],
        {"fast_period": fast_period, "slow_period": slow_period},
    )


def ppo_signal(
    expr: IntoExpr,
    *,
    fast_period: int,
    slow_period: int,
    signal_period: int,
) -> pl.Expr:
    return _register(
        "ppo_signal",
        [expr],
        {
            "fast_period": fast_period,
            "slow_period": slow_period,
            "signal_period": signal_period,
        },
    )


def ppo_histogram(
    expr: IntoExpr,
    *,
    fast_period: int,
    slow_period: int,
    signal_period: int,
) -> pl.Expr:
    return _register(
        "ppo_histogram",
        [expr],
        {
            "fast_period": fast_period,
            "slow_period": slow_period,
            "signal_period": signal_period,
        },
    )


def psar(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    increment: float,
    initial_acceleration_factor: float,
    max_acceleration_factor: float,
) -> pl.Expr:
    return _register(
        "psar",
        [high, low, close],
        {
            "increment": increment,
            "initial_acceleration_factor": initial_acceleration_factor,
            "max_acceleration_factor": max_acceleration_factor,
        },
    )


def psl(close: IntoExpr, *, period: int) -> pl.Expr:
    return _register("psl", [close], {"period": period})


def pvi_line(close: IntoExpr, volume: IntoExpr) -> pl.Expr:
    return _register("pvi_line", [close, volume], {})


def pvi_signal(close: IntoExpr, volume: IntoExpr, *, signal_period: int) -> pl.Expr:
    return _register("pvi_signal", [close, volume], {"signal_period": signal_period})


def pvo_line(expr: IntoExpr, *, fast_period: int, slow_period: int) -> pl.Expr:
    return _register(
        "pvo_line",
        [expr],
        {"fast_period": fast_period, "slow_period": slow_period},
    )


def pvo_signal(
    expr: IntoExpr,
    *,
    fast_period: int,
    slow_period: int,
    signal_period: int,
) -> pl.Expr:
    return _register(
        "pvo_signal",
        [expr],
        {
            "fast_period": fast_period,
            "slow_period": slow_period,
            "signal_period": signal_period,
        },
    )


def pvo_histogram(
    expr: IntoExpr,
    *,
    fast_period: int,
    slow_period: int,
    signal_period: int,
) -> pl.Expr:
    return _register(
        "pvo_histogram",
        [expr],
        {
            "fast_period": fast_period,
            "slow_period": slow_period,
            "signal_period": signal_period,
        },
    )


def roc(close: IntoExpr, *, period: int) -> pl.Expr:
    return _register("roc", [close], {"period": period})


def rsi(expr: IntoExpr, *, period: int) -> pl.Expr:
    return _register("rsi", [expr], {"period": period})


def rsi_line(expr: IntoExpr, *, period: int) -> pl.Expr:
    return _register("rsi_line", [expr], {"period": period})


def rsi_signal(expr: IntoExpr, *, period: int, signal_period: int) -> pl.Expr:
    return _register(
        "rsi_signal",
        [expr],
        {"period": period, "signal_period": signal_period},
    )


def trix_line(expr: IntoExpr, *, period: int) -> pl.Expr:
    return _register("trix_line", [expr], {"period": period})


def trix_signal(expr: IntoExpr, *, period: int, signal_period: int) -> pl.Expr:
    return _register(
        "trix_signal",
        [expr],
        {"period": period, "signal_period": signal_period},
    )


def sonar_line(expr: IntoExpr, *, period: int, step: int) -> pl.Expr:
    return _register("sonar_line", [expr], {"period": period, "step": step})


def sonar_signal(
    expr: IntoExpr,
    *,
    period: int,
    step: int,
    signal_period: int,
) -> pl.Expr:
    return _register(
        "sonar_signal",
        [expr],
        {"period": period, "step": step, "signal_period": signal_period},
    )


def stochrsi_percent_k(
    close: IntoExpr,
    *,
    period_rsi: int,
    period_k: int,
    period_d: int,
) -> pl.Expr:
    return _register(
        "stochrsi_percent_k",
        [close],
        {"period_rsi": period_rsi, "period_k": period_k, "period_d": period_d},
    )


def stochrsi_percent_d(
    close: IntoExpr,
    *,
    period_rsi: int,
    period_k: int,
    period_d: int,
) -> pl.Expr:
    return _register(
        "stochrsi_percent_d",
        [close],
        {"period_rsi": period_rsi, "period_k": period_k, "period_d": period_d},
    )


def ultosc(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    period_short: int,
    period_medium: int,
    period_long: int,
) -> pl.Expr:
    return _register(
        "ultosc",
        [high, low, close],
        {
            "period_short": period_short,
            "period_medium": period_medium,
            "period_long": period_long,
        },
    )


def asi(
    open: IntoExpr,
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    limit_move: float = 3.0,
) -> pl.Expr:
    """Return Wilder Accumulative Swing Index."""
    limit_move = _real_option("limit_move", limit_move, 1e-08, 3e37)
    return _register("asi", [open, high, low, close], {"limit_move": limit_move})


def choptr(
    high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int = 14
) -> pl.Expr:
    """Return Choppiness Index (True Range Box)."""
    _check_int_range(2, 100_000, period=period)
    return _register("choptr", [high, low, close], {"period": period})


def crsi(
    close: IntoExpr, *, period: int = 3, streak_period: int = 2, rank_period: int = 100
) -> pl.Expr:
    """Return Connors Relative Strength Index."""
    _check_int_range(2, 100_000, period=period, streak_period=streak_period)
    _check_int_range(2, 10_000, rank_period=rank_period)
    return _register(
        "crsi",
        [close],
        {"period": period, "streak_period": streak_period, "rank_period": rank_period},
    )


def dosc(
    close: IntoExpr,
    *,
    period: int = 14,
    first_period: int = 5,
    second_period: int = 3,
    signal_period: int = 9,
) -> pl.Expr:
    """Return Derivative Oscillator."""
    _check_int_range(
        2,
        100_000,
        period=period,
        first_period=first_period,
        second_period=second_period,
        signal_period=signal_period,
    )
    return _register(
        "dosc",
        [close],
        {
            "period": period,
            "first_period": first_period,
            "second_period": second_period,
            "signal_period": signal_period,
        },
    )


def fisher(high: IntoExpr, low: IntoExpr, *, period: int = 10) -> pl.Expr:
    """Return Fisher Transform as a struct with fields fisher, trigger."""
    _check_int_range(2, 100_000, period=period)
    return _register("fisher", [high, low], {"period": period})


def fractal(
    high: IntoExpr, low: IntoExpr, *, left_bars: int = 2, right_bars: int = 2
) -> pl.Expr:
    """Return Williams Fractal as a struct with fields swinghigh, swinglow."""
    _check_int_range(1, 100_000, left_bars=left_bars, right_bars=right_bars)
    return _register(
        "fractal", [high, low], {"left_bars": left_bars, "right_bars": right_bars}
    )


def kdj(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    fastk_period: int = 9,
    slowk_period: int = 3,
    slowk_ma_type: int = 13,
    slowd_period: int = 3,
    slowd_ma_type: int = 13,
) -> pl.Expr:
    """Return KDJ Stochastic as a struct with fields k, d, j."""
    _check_int_range(1, 100_000, fastk_period=fastk_period)
    _check_int_range(1, 10_000, slowk_period=slowk_period, slowd_period=slowd_period)
    return _register(
        "kdj",
        [high, low, close],
        {
            "fastk_period": fastk_period,
            "slowk_period": slowk_period,
            "slowk_ma_type": _ma_type(slowk_ma_type),
            "slowd_period": slowd_period,
            "slowd_ma_type": _ma_type(slowd_ma_type),
        },
    )


def macdext(
    close: IntoExpr,
    *,
    fast_period: int = 12,
    fast_ma_type: int = 0,
    slow_period: int = 26,
    slow_ma_type: int = 0,
    signal_period: int = 9,
    signal_ma_type: int = 0,
) -> pl.Expr:
    """Return MACD with controllable MA type as a struct with fields macd, macdsignal, macdhist."""
    _check_int_range(2, 10_000, fast_period=fast_period, slow_period=slow_period)
    _check_int_range(1, 10_000, signal_period=signal_period)
    return _register(
        "macdext",
        [close],
        {
            "fast_period": fast_period,
            "fast_ma_type": _ma_type(fast_ma_type),
            "slow_period": slow_period,
            "slow_ma_type": _ma_type(slow_ma_type),
            "signal_period": signal_period,
            "signal_ma_type": _ma_type(signal_ma_type),
        },
    )


def macdfix(close: IntoExpr, *, signal_period: int = 9) -> pl.Expr:
    """Return Moving Average Convergence/Divergence Fix 12/26 as a struct with fields macd, macdsignal, macdhist."""
    _check_int_range(1, 100_000, signal_period=signal_period)
    return _register("macdfix", [close], {"signal_period": signal_period})


def macdv(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    fast_period: int = 12,
    slow_period: int = 26,
    signal_period: int = 9,
) -> pl.Expr:
    """Return MACD-V, Volatility Normalised Momentum as a struct with fields macdv, macdvsignal, macdvhist."""
    _check_int_range(2, 100_000, fast_period=fast_period, slow_period=slow_period)
    _check_int_range(1, 100_000, signal_period=signal_period)
    return _register(
        "macdv",
        [high, low, close],
        {
            "fast_period": fast_period,
            "slow_period": slow_period,
            "signal_period": signal_period,
        },
    )


def pso(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    fastk_period: int = 8,
    ema_period: int = 5,
) -> pl.Expr:
    """Return Premier Stochastic Oscillator."""
    _check_int_range(1, 100_000, fastk_period=fastk_period, ema_period=ema_period)
    return _register(
        "pso",
        [high, low, close],
        {"fastk_period": fastk_period, "ema_period": ema_period},
    )


def si(
    open: IntoExpr,
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    limit_move: float = 3.0,
) -> pl.Expr:
    """Return Wilder Swing Index."""
    limit_move = _real_option("limit_move", limit_move, 1e-08, 3e37)
    return _register("si", [open, high, low, close], {"limit_move": limit_move})


def smi(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    period: int = 13,
    fast_period: int = 2,
    slow_period: int = 25,
    signal_period: int = 9,
) -> pl.Expr:
    """Return Stochastic Momentum Index as a struct with fields smi, smisignal."""
    _check_int_range(
        2,
        100_000,
        period=period,
        fast_period=fast_period,
        slow_period=slow_period,
        signal_period=signal_period,
    )
    return _register(
        "smi",
        [high, low, close],
        {
            "period": period,
            "fast_period": fast_period,
            "slow_period": slow_period,
            "signal_period": signal_period,
        },
    )


def vortex(
    high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int = 14
) -> pl.Expr:
    """Return Vortex Indicator as a struct with fields plusvi, minusvi."""
    _check_int_range(1, 100_000, period=period)
    return _register("vortex", [high, low, close], {"period": period})


def accbands(
    high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int = 20
) -> pl.Expr:
    """Return Acceleration Bands as a struct with fields upperband, middleband, lowerband."""
    _check_int_range(2, 100_000, period=period)
    return _register("accbands", [high, low, close], {"period": period})


def ce(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    period: int = 22,
    multiplier: float = 3.0,
) -> pl.Expr:
    """Return Chandelier Exit as a struct with fields long, short."""
    _check_int_range(2, 100_000, period=period)
    multiplier = _real_option("multiplier", multiplier, 0.0, 3e37)
    return _register(
        "ce", [high, low, close], {"period": period, "multiplier": multiplier}
    )


def cksp(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    period: int = 10,
    multiplier: float = 1.0,
    stop_period: int = 9,
) -> pl.Expr:
    """Return Chande Kroll Stop as a struct with fields highstop, lowstop."""
    _check_int_range(2, 100_000, period=period)
    multiplier = _real_option("multiplier", multiplier, 0.0, 3e37)
    _check_int_range(1, 100_000, stop_period=stop_period)
    return _register(
        "cksp",
        [high, low, close],
        {"period": period, "multiplier": multiplier, "stop_period": stop_period},
    )


def cpr(high: IntoExpr, low: IntoExpr, close: IntoExpr) -> pl.Expr:
    """Return Central Pivot Range as a struct with fields upperband, middleband, lowerband."""
    return _register("cpr", [high, low, close], {})


def ma(close: IntoExpr, *, period: int = 30, ma_type: int = 0) -> pl.Expr:
    """Return Moving average."""
    _check_int_range(1, 10_000, period=period)
    return _register("ma", [close], {"period": period, "ma_type": _ma_type(ma_type)})


def mavp(
    close: IntoExpr,
    periods: IntoExpr,
    *,
    min_period: int = 2,
    max_period: int = 30,
    ma_type: int = 0,
) -> pl.Expr:
    """Return Moving average with variable period."""
    _check_int_range(1, 10_000, min_period=min_period, max_period=max_period)
    if min_period > max_period:
        raise ValueError("min_period must not exceed max_period")
    return _register(
        "mavp",
        [close, periods],
        {
            "min_period": min_period,
            "max_period": max_period,
            "ma_type": _ma_type(ma_type),
        },
    )


def mcgd(close: IntoExpr, *, period: int = 14) -> pl.Expr:
    """Return McGinley Dynamic."""
    _check_int_range(2, 100_000, period=period)
    return _register("mcgd", [close], {"period": period})


def ha(open: IntoExpr, high: IntoExpr, low: IntoExpr, close: IntoExpr) -> pl.Expr:
    """Return Heikin-Ashi Candles as a struct with fields haopen, hahigh, halow, haclose."""
    return _register("ha", [open, high, low, close], {})


def kurtosis(close: IntoExpr, *, period: int = 30) -> pl.Expr:
    """Return Rolling Excess Kurtosis."""
    _check_int_range(4, 10_000, period=period)
    return _register("kurtosis", [close], {"period": period})


def sharpe(
    close: IntoExpr,
    *,
    period: int = 20,
    risk_free_rate: float = 0.0,
    annualization: float = 252.0,
) -> pl.Expr:
    """Return Rolling Sharpe Ratio."""
    _check_int_range(2, 100_000, period=period)
    risk_free_rate = _real_option("risk_free_rate", risk_free_rate, -3e37, 3e37)
    annualization = _real_option("annualization", annualization, 0.0, 3e37)
    return _register(
        "sharpe",
        [close],
        {
            "period": period,
            "risk_free_rate": risk_free_rate,
            "annualization": annualization,
        },
    )


def skew(close: IntoExpr, *, period: int = 30) -> pl.Expr:
    """Return Rolling Skewness."""
    _check_int_range(3, 100_000, period=period)
    return _register("skew", [close], {"period": period})


def sortino(
    close: IntoExpr, *, period: int = 20, mar: float = 0.0, annualization: float = 252.0
) -> pl.Expr:
    """Return Rolling Sortino Ratio."""
    _check_int_range(2, 100_000, period=period)
    mar = _real_option("mar", mar, -3e37, 3e37)
    annualization = _real_option("annualization", annualization, 0.0, 3e37)
    return _register(
        "sortino",
        [close],
        {"period": period, "mar": mar, "annualization": annualization},
    )


def rogerssatchell(
    open: IntoExpr,
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    *,
    period: int = 10,
    annualization: float = 252.0,
) -> pl.Expr:
    """Return Rogers-Satchell Volatility."""
    _check_int_range(1, 100_000, period=period)
    annualization = _real_option("annualization", annualization, 0.0, 3e37)
    return _register(
        "rogerssatchell",
        [open, high, low, close],
        {"period": period, "annualization": annualization},
    )


def rvi(close: IntoExpr, *, period: int = 14, stddev_period: int = 10) -> pl.Expr:
    """Return Relative Volatility Index."""
    _check_int_range(1, 100_000, period=period)
    _check_int_range(2, 100_000, stddev_period=stddev_period)
    return _register("rvi", [close], {"period": period, "stddev_period": stddev_period})


def rvir(
    high: IntoExpr, low: IntoExpr, *, period: int = 14, stddev_period: int = 10
) -> pl.Expr:
    """Return Relative Volatility Index, refined high/low form."""
    _check_int_range(1, 100_000, period=period)
    _check_int_range(2, 100_000, stddev_period=stddev_period)
    return _register(
        "rvir", [high, low], {"period": period, "stddev_period": stddev_period}
    )


def kvo(
    high: IntoExpr,
    low: IntoExpr,
    close: IntoExpr,
    volume: IntoExpr,
    *,
    fast_period: int = 34,
    slow_period: int = 55,
    signal_period: int = 13,
) -> pl.Expr:
    """Return Klinger Volume Oscillator as a struct with fields kvo, kvosignal."""
    _check_int_range(
        2,
        100_000,
        fast_period=fast_period,
        slow_period=slow_period,
        signal_period=signal_period,
    )
    return _register(
        "kvo",
        [high, low, close, volume],
        {
            "fast_period": fast_period,
            "slow_period": slow_period,
            "signal_period": signal_period,
        },
    )


def vr(close: IntoExpr, volume: IntoExpr, *, period: int) -> pl.Expr:
    return _register("vr", [close, volume], {"period": period})


def willr(high: IntoExpr, low: IntoExpr, close: IntoExpr, *, period: int) -> pl.Expr:
    return _register("willr", [high, low, close], {"period": period})


_CANDLE_FUNCTIONS = (
    cdl3outside,
    cdlbelthold,
    cdlclosingmarubozu,
    cdldoji,
    cdldojistar,
    cdldragonflydoji,
    cdlengulfing,
    cdlgravestonedoji,
    cdlhammer,
    cdlhangingman,
    cdlharami,
    cdlharamicross,
    cdlhighwave,
    cdlhomingpigeon,
    cdlinneck,
    cdlinvertedhammer,
    cdllongleggeddoji,
    cdllongline,
    cdlmarubozu,
    cdlmatchinglow,
    cdlonneck,
    cdlpiercing,
    cdlrickshawman,
    cdlshootingstar,
    cdlshortline,
    cdlspinningtop,
    cdlsticksandwich,
    cdltakuri,
    cdlthrusting,
    cdlxsidegap3methods,
    cdl2crows,
    cdl3blackcrows,
    cdl3inside,
    cdl3linestrike,
    cdl3starsinsouth,
    cdl3whitesoldiers,
    cdlabandonedbaby,
    cdladvanceblock,
    cdlbreakaway,
    cdlconcealbabyswall,
    cdlcounterattack,
    cdldarkcloudcover,
    cdleveningdojistar,
    cdleveningstar,
    cdlgapsidesidewhite,
    cdlhikkake,
    cdlhikkakemod,
    cdlidentical3crows,
    cdlkicking,
    cdlkickingbylength,
    cdlladderbottom,
    cdlmathold,
    cdlmorningdojistar,
    cdlmorningstar,
    cdlrisefall3methods,
    cdlseparatinglines,
    cdlstalledpattern,
    cdltasukigap,
    cdltristar,
    cdlunique3river,
    cdlupsidegap2crows,
)
__all__.extend(fn.__name__ for fn in _CANDLE_FUNCTIONS)
