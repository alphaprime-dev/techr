import json
from functools import partial
from pathlib import Path
from typing import Callable, cast

import polars as pl
import pytest
import techr as ta

ROOT = Path(__file__).resolve().parents[2]
DATA_DIR = ROOT / "data"
EXPECTED_DIR = DATA_DIR / "expected"
SYMBOLS = ("TSLA", "005930")


def load_ohlcv(symbol: str) -> pl.DataFrame:
    rows = json.loads((DATA_DIR / f"{symbol}.json").read_text())
    return pl.DataFrame(
        {
            "open": [row[1] for row in rows],
            "high": [row[2] for row in rows],
            "low": [row[3] for row in rows],
            "close": [row[4] for row in rows],
            "volume": [row[5] for row in rows],
        },
        schema={
            "open": pl.Float64,
            "high": pl.Float64,
            "low": pl.Float64,
            "close": pl.Float64,
            "volume": pl.Float64,
        },
    )


def load_expected(name: str, symbol: str) -> list[float | None]:
    return json.loads((EXPECTED_DIR / f"{name}_{symbol}.json").read_text())


def assert_values_close(
    actual: list[float | None],
    expected: list[float | None],
    abs_tol: float = 1e-8,
) -> None:
    assert len(actual) == len(expected)

    for actual_value, expected_value in zip(actual, expected):
        if actual_value is None or expected_value is None:
            assert actual_value is expected_value
            continue
        assert actual_value == pytest.approx(expected_value, abs=abs_tol)


def test_column_expressions_keep_options_and_aliases_independent() -> None:
    frame = pl.DataFrame({"price": [2.0, 4.0, 6.0]})
    result = frame.select(
        ta.sma("price", period=2).alias("short"),
        ta.sma("price", period=3).alias("long"),
        ta.sma("price", period=2),
    )
    assert result.row(-1, named=True) == {"short": 5.0, "long": 4.0, "price": 5.0}
    assert frame.select(ta.sma(pl.col("price") * 2, period=2)).item(-1, 0) == 10.0


def select_expr(df: pl.DataFrame, expr: pl.Expr, alias: str, lazy: bool) -> pl.Series:
    if lazy:
        result = cast(pl.DataFrame, df.lazy().select(expr.alias(alias)).collect())
        return result.get_column(alias)
    return df.select(expr.alias(alias)).get_column(alias)


SeriesExprBuilder = Callable[[], pl.Expr]
CASE_TOLERANCES = {
    "ad": 1e-4,
    "co": 1e-4,
    "stochrsi_percent_d": 1e-4,
    "stochrsi_percent_k": 1e-4,
}

CANDLE_CASES: list[tuple[str, SeriesExprBuilder, str]] = [
    (fn.__name__, partial(fn, "open", "high", "low", "close"), fn.__name__)
    for fn in (
        ta.cdl2crows,
        ta.cdl3blackcrows,
        ta.cdl3inside,
        ta.cdl3linestrike,
        ta.cdl3starsinsouth,
        ta.cdl3whitesoldiers,
        ta.cdlabandonedbaby,
        ta.cdladvanceblock,
        ta.cdlbreakaway,
        ta.cdlconcealbabyswall,
        ta.cdlcounterattack,
        ta.cdldarkcloudcover,
        ta.cdleveningdojistar,
        ta.cdleveningstar,
        ta.cdlgapsidesidewhite,
        ta.cdlhikkake,
        ta.cdlhikkakemod,
        ta.cdlidentical3crows,
        ta.cdlkicking,
        ta.cdlkickingbylength,
        ta.cdlladderbottom,
        ta.cdlmathold,
        ta.cdlmorningdojistar,
        ta.cdlmorningstar,
        ta.cdlrisefall3methods,
        ta.cdlseparatinglines,
        ta.cdlstalledpattern,
        ta.cdltasukigap,
        ta.cdltristar,
        ta.cdlunique3river,
        ta.cdlupsidegap2crows,
        ta.cdldoji,
        ta.cdldragonflydoji,
        ta.cdlgravestonedoji,
        ta.cdllongleggeddoji,
        ta.cdlrickshawman,
        ta.cdltakuri,
        ta.cdlspinningtop,
        ta.cdlhighwave,
        ta.cdllongline,
        ta.cdlshortline,
        ta.cdlmarubozu,
        ta.cdlclosingmarubozu,
        ta.cdlbelthold,
        ta.cdlhammer,
        ta.cdlhangingman,
        ta.cdlinvertedhammer,
        ta.cdlshootingstar,
        ta.cdlengulfing,
        ta.cdlharami,
        ta.cdlharamicross,
        ta.cdldojistar,
        ta.cdlhomingpigeon,
        ta.cdlmatchinglow,
        ta.cdlsticksandwich,
        ta.cdlpiercing,
        ta.cdlonneck,
        ta.cdlinneck,
        ta.cdlthrusting,
        ta.cdl3outside,
        ta.cdlxsidegap3methods,
    )
]

REFERENCE_CASES: list[tuple[str, SeriesExprBuilder, str]] = [
    ("ao", lambda: ta.ao("high", "low"), "ao"),
    ("ac", lambda: ta.ac("high", "low"), "ac"),
    ("er", lambda: ta.er("close"), "er"),
    ("imi", lambda: ta.imi("open", "close"), "imi"),
    ("qstick", lambda: ta.qstick("open", "close"), "qstick"),
    ("adr", lambda: ta.adr("high", "low"), "adr"),
    ("rvol", lambda: ta.rvol("volume"), "rvol"),
    ("pvt", lambda: ta.pvt("close", "volume"), "pvt"),
    ("ibs", lambda: ta.ibs("high", "low", "close"), "ibs"),
    ("wad", lambda: ta.wad("high", "low", "close"), "wad"),
    ("alma", lambda: ta.alma("close"), "alma"),
    ("zlema", lambda: ta.zlema("close"), "zlema"),
    ("rma", lambda: ta.rma("close"), "rma"),
    ("ssf", lambda: ta.ssf("close"), "ssf"),
    ("dpo", lambda: ta.dpo("close"), "dpo"),
    ("tsi", lambda: ta.tsi("close"), "tsi"),
    ("cmou", lambda: ta.cmou("close"), "cmou"),
    ("linearreg_angle", lambda: ta.linearreg_angle("close"), "linearreg_angle"),
    (
        "linearreg_intercept",
        lambda: ta.linearreg_intercept("close"),
        "linearreg_intercept",
    ),
    ("marketfi", lambda: ta.marketfi("high", "low", "volume"), "marketfi"),
    ("avgprice", lambda: ta.avgprice("open", "high", "low", "close"), "avgprice"),
    ("medprice", lambda: ta.medprice("high", "low"), "medprice"),
    ("typprice", lambda: ta.typprice("high", "low", "close"), "typprice"),
    ("wclprice", lambda: ta.wclprice("high", "low", "close"), "wclprice"),
    ("trange", lambda: ta.trange("high", "low", "close"), "trange"),
    ("midpoint", lambda: ta.midpoint("close"), "midpoint"),
    ("midprice", lambda: ta.midprice("high", "low"), "midprice"),
    ("rocp", lambda: ta.rocp("close"), "rocp"),
    ("rocr", lambda: ta.rocr("close"), "rocr"),
    ("rocr100", lambda: ta.rocr100("close"), "rocr100"),
    ("plus_dm", lambda: ta.plus_dm("high", "low"), "plus_dm"),
    ("minus_dm", lambda: ta.minus_dm("high", "low"), "minus_dm"),
    ("dx", lambda: ta.dx("high", "low", "close"), "dx"),
    ("cg", lambda: ta.cg("close"), "cg"),
    ("cti", lambda: ta.cti("close"), "cti"),
    ("fosc", lambda: ta.fosc("close"), "fosc"),
    ("vhf", lambda: ta.vhf("close"), "vhf"),
    ("avgdev", lambda: ta.avgdev("close"), "avgdev"),
    ("median", lambda: ta.median("close"), "median"),
    ("percentile", lambda: ta.percentile("close"), "percentile"),
    ("percentrank", lambda: ta.percentrank("close"), "percentrank"),
    ("correl", lambda: ta.correl("close", "high"), "correl"),
    ("beta", lambda: ta.beta("close", "high"), "beta"),
    ("var", lambda: ta.var("close"), "var"),
    ("bbw", lambda: ta.bbw("close"), "bbw"),
    ("percentb", lambda: ta.percentb("close"), "percentb"),
    ("ulcer", lambda: ta.ulcer("close"), "ulcer"),
    ("ulcer_roll", lambda: ta.ulcer_roll("close"), "ulcer_roll"),
    ("coppock", lambda: ta.coppock("close"), "coppock"),
    ("vidya", lambda: ta.vidya("close"), "vidya"),
    ("cmo", lambda: ta.cmo("close"), "cmo"),
    ("kama", lambda: ta.kama("close"), "kama"),
    ("trima", lambda: ta.trima("close"), "trima"),
    ("linearreg", lambda: ta.linearreg("close"), "linearreg"),
    ("linearreg_slope", lambda: ta.linearreg_slope("close"), "linearreg_slope"),
    ("tsf", lambda: ta.tsf("close"), "tsf"),
    ("apo", lambda: ta.apo("close"), "apo"),
    ("bop", lambda: ta.bop("open", "high", "low", "close"), "bop"),
    ("t3", lambda: ta.t3("close"), "t3"),
    ("mama", lambda: ta.mama("close"), "mama"),
    ("fama", lambda: ta.fama("close"), "fama"),
]

# Indicators whose expected fixture length matches the input row count.
CORE_EXPECTED_CASES: list[tuple[str, SeriesExprBuilder, str]] = [
    *REFERENCE_CASES,
    *CANDLE_CASES,
    (
        "ad",
        lambda: ta.ad(pl.col("high"), pl.col("low"), pl.col("close"), pl.col("volume")),
        "ad",
    ),
    (
        "adx",
        lambda: ta.adx(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            dmi_period=14,
            adx_period=14,
        ),
        "adx",
    ),
    (
        "adxr",
        lambda: ta.adxr(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            dmi_period=14,
            adx_period=14,
            adxr_period=14,
        ),
        "adxr",
    ),
    (
        "aroon_up",
        lambda: ta.aroon_up(pl.col("high"), pl.col("low"), period=25),
        "aroon_up",
    ),
    (
        "aroon_down",
        lambda: ta.aroon_down(pl.col("high"), pl.col("low"), period=25),
        "aroon_down",
    ),
    (
        "aroonosc",
        lambda: ta.aroonosc(pl.col("high"), pl.col("low"), period=25),
        "aroonosc",
    ),
    (
        "atr",
        lambda: ta.atr(pl.col("high"), pl.col("low"), pl.col("close"), period=20),
        "atr",
    ),
    ("sma", lambda: ta.sma(pl.col("close"), period=20), "sma"),
    # Reference period: 20. NATR, KC and Supertrend use Techr's earlier
    # ATR seed. KC uses the full typical-price EMA history.
    ("hma", lambda: ta.hma(pl.col("close"), period=20), "hma"),
    ("vwma", lambda: ta.vwma(pl.col("close"), pl.col("volume"), period=20), "vwma"),
    ("stddev", lambda: ta.stddev(pl.col("close"), period=20), "stddev"),
    (
        "chop",
        lambda: ta.chop(pl.col("high"), pl.col("low"), pl.col("close"), period=20),
        "chop",
    ),
    (
        "vwap",
        lambda: ta.vwap(
            pl.col("high"), pl.col("low"), pl.col("close"), pl.col("volume")
        ),
        "vwap",
    ),
    (
        "supertrend",
        lambda: ta.supertrend(
            pl.col("high"), pl.col("low"), pl.col("close"), period=20, multiplier=3.0
        ),
        "supertrend",
    ),
    (
        "natr",
        lambda: ta.natr(pl.col("high"), pl.col("low"), pl.col("close"), period=20),
        "natr",
    ),
    (
        "kc_upper",
        lambda: ta.kc_upper(
            pl.col("high"), pl.col("low"), pl.col("close"), period=20, multiplier=2.0
        ),
        "kc_upper",
    ),
    (
        "kc_middle",
        lambda: ta.kc_middle(pl.col("high"), pl.col("low"), pl.col("close"), period=20),
        "kc_middle",
    ),
    (
        "kc_lower",
        lambda: ta.kc_lower(
            pl.col("high"), pl.col("low"), pl.col("close"), period=20, multiplier=2.0
        ),
        "kc_lower",
    ),
    ("dema", lambda: ta.dema(pl.col("close"), period=20), "dema"),
    ("tema", lambda: ta.tema(pl.col("close"), period=20), "tema"),
    ("wma", lambda: ta.wma(pl.col("close"), period=20), "wma"),
    ("ema", lambda: ta.ema(pl.col("close"), period=20), "ema"),
    ("disparity", lambda: ta.disparity(pl.col("close"), period=20), "disparity"),
    (
        "cci",
        lambda: ta.cci(pl.col("high"), pl.col("low"), pl.col("close"), period=20),
        "cci",
    ),
    (
        "cci_line",
        lambda: ta.cci_line(pl.col("high"), pl.col("low"), pl.col("close"), period=20),
        "cci",
    ),
    (
        "cmf",
        lambda: ta.cmf(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            pl.col("volume"),
            period=21,
        ),
        "cmf",
    ),
    (
        "co",
        lambda: ta.co(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            pl.col("volume"),
            period_short=3,
            period_long=10,
        ),
        "co",
    ),
    ("cv", lambda: ta.cv(pl.col("high"), pl.col("low"), period=10), "cv"),
    (
        "dmi_plus",
        lambda: ta.dmi_plus(pl.col("high"), pl.col("low"), pl.col("close"), period=14),
        "dmi_plus",
    ),
    (
        "dmi_minus",
        lambda: ta.dmi_minus(pl.col("high"), pl.col("low"), pl.col("close"), period=14),
        "dmi_minus",
    ),
    (
        "efi",
        lambda: ta.efi(pl.col("close"), pl.col("volume"), period=14),
        "efi",
    ),
    (
        "env_upper",
        lambda: ta.env_upper(pl.col("close"), period=20, shift_percentage=10.0),
        "env_upper",
    ),
    (
        "env_middle",
        lambda: ta.env_middle(pl.col("close"), period=20, shift_percentage=10.0),
        "sma",
    ),
    (
        "env_lower",
        lambda: ta.env_lower(pl.col("close"), period=20, shift_percentage=10.0),
        "env_lower",
    ),
    (
        "eom_line",
        lambda: ta.eom_line(
            pl.col("high"),
            pl.col("low"),
            pl.col("volume"),
            period=14,
            scale=10000.0,
        ),
        "eom_line",
    ),
    (
        "eom_signal",
        lambda: ta.eom_signal(
            pl.col("high"),
            pl.col("low"),
            pl.col("volume"),
            period=14,
            signal_period=3,
            scale=10000.0,
        ),
        "eom_signal",
    ),
    (
        "erbear",
        lambda: ta.erbear(pl.col("low"), pl.col("close"), period=13),
        "erbear",
    ),
    (
        "erbull",
        lambda: ta.erbull(pl.col("high"), pl.col("close"), period=13),
        "erbull",
    ),
    (
        "macd",
        lambda: ta.macd(pl.col("close"), fast_period=12, slow_period=26),
        "macd_line",
    ),
    (
        "macd_line",
        lambda: ta.macd_line(pl.col("close"), fast_period=12, slow_period=26),
        "macd_line",
    ),
    (
        "macd_signal",
        lambda: ta.macd_signal(
            pl.col("close"),
            fast_period=12,
            slow_period=26,
            signal_period=9,
        ),
        "macd_signal",
    ),
    (
        "macd_hist",
        lambda: ta.macd_hist(
            pl.col("close"),
            fast_period=12,
            slow_period=26,
            signal_period=9,
        ),
        "macd_histogram",
    ),
    (
        "macd_histogram",
        lambda: ta.macd_histogram(
            pl.col("close"),
            fast_period=12,
            slow_period=26,
            signal_period=9,
        ),
        "macd_histogram",
    ),
    (
        "massi_line",
        lambda: ta.massi_line(
            pl.col("high"), pl.col("low"), period_ema=9, period_sum=25
        ),
        "massi_line",
    ),
    (
        "massi_signal",
        lambda: ta.massi_signal(
            pl.col("high"),
            pl.col("low"),
            period_ema=9,
            period_sum=25,
            period_signal=9,
        ),
        "massi_signal",
    ),
    (
        "mfi",
        lambda: ta.mfi(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            pl.col("volume"),
            period=14,
        ),
        "mfi",
    ),
    ("mom", lambda: ta.mom(pl.col("close"), period=10), "mom"),
    (
        "nvi_line",
        lambda: ta.nvi_line(pl.col("close"), pl.col("volume")),
        "nvi_line",
    ),
    (
        "nvi_signal",
        lambda: ta.nvi_signal(pl.col("close"), pl.col("volume"), signal_period=255),
        "nvi_signal",
    ),
    (
        "obv_line",
        lambda: ta.obv_line(pl.col("close"), pl.col("volume")),
        "obv_line",
    ),
    (
        "obv_signal",
        lambda: ta.obv_signal(pl.col("close"), pl.col("volume"), signal_period=9),
        "obv_signal",
    ),
    (
        "pchan_upper",
        lambda: ta.pchan_upper(pl.col("high"), pl.col("low"), period=20),
        "pchan_upper",
    ),
    (
        "pchan_middle",
        lambda: ta.pchan_middle(pl.col("high"), pl.col("low"), period=20),
        "pchan_middle",
    ),
    (
        "pchan_lower",
        lambda: ta.pchan_lower(pl.col("high"), pl.col("low"), period=20),
        "pchan_lower",
    ),
    (
        "ppo_line",
        lambda: ta.ppo_line(pl.col("close"), fast_period=12, slow_period=26),
        "ppo_line",
    ),
    (
        "ppo_signal",
        lambda: ta.ppo_signal(
            pl.col("close"),
            fast_period=12,
            slow_period=26,
            signal_period=9,
        ),
        "ppo_signal",
    ),
    (
        "ppo_histogram",
        lambda: ta.ppo_histogram(
            pl.col("close"),
            fast_period=12,
            slow_period=26,
            signal_period=9,
        ),
        "ppo_histogram",
    ),
    (
        "psar",
        lambda: ta.psar(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            increment=0.02,
            initial_acceleration_factor=0.02,
            max_acceleration_factor=0.2,
        ),
        "psar",
    ),
    ("psl", lambda: ta.psl(pl.col("close"), period=12), "psl"),
    (
        "pvi_line",
        lambda: ta.pvi_line(pl.col("close"), pl.col("volume")),
        "pvi_line",
    ),
    (
        "pvi_signal",
        lambda: ta.pvi_signal(pl.col("close"), pl.col("volume"), signal_period=255),
        "pvi_signal",
    ),
    (
        "pvo_line",
        lambda: ta.pvo_line(pl.col("volume"), fast_period=12, slow_period=26),
        "pvo_line",
    ),
    (
        "pvo_signal",
        lambda: ta.pvo_signal(
            pl.col("volume"),
            fast_period=12,
            slow_period=26,
            signal_period=9,
        ),
        "pvo_signal",
    ),
    (
        "pvo_histogram",
        lambda: ta.pvo_histogram(
            pl.col("volume"),
            fast_period=12,
            slow_period=26,
            signal_period=9,
        ),
        "pvo_histogram",
    ),
    ("roc", lambda: ta.roc(pl.col("close"), period=20), "roc"),
    ("rsi", lambda: ta.rsi(pl.col("close"), period=14), "rsi"),
    ("rsi_line", lambda: ta.rsi_line(pl.col("close"), period=14), "rsi"),
    ("bband_middle", lambda: ta.bband_middle(pl.col("close"), period=20), "sma"),
    (
        "bband_lower",
        lambda: ta.bband_lower(pl.col("close"), period=20, sigma=2),
        "bband_lower",
    ),
    (
        "bband_upper",
        lambda: ta.bband_upper(pl.col("close"), period=20, sigma=2),
        "bband_upper",
    ),
    (
        "stochf_percent_k",
        lambda: ta.stochf_percent_k(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            fastk_period=14,
            fastd_period=3,
        ),
        "stochf_K",
    ),
    (
        "stochf_percent_d",
        lambda: ta.stochf_percent_d(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            fastk_period=14,
            fastd_period=3,
        ),
        "stochf_D",
    ),
    (
        "stoch_percent_k",
        lambda: ta.stoch_percent_k(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            fastk_period=14,
            slowk_period=3,
            slowd_period=3,
        ),
        "stochs_K",
    ),
    (
        "stoch_percent_d",
        lambda: ta.stoch_percent_d(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            fastk_period=14,
            slowk_period=3,
            slowd_period=3,
        ),
        "stochs_D",
    ),
    (
        "ichimoku_base_line",
        lambda: ta.ichimoku_base_line(pl.col("high"), pl.col("low"), period=26),
        "ichimoku_base_line",
    ),
    (
        "ichimoku_conversion_line",
        lambda: ta.ichimoku_conversion_line(pl.col("high"), pl.col("low"), period=9),
        "ichimoku_conversion_line",
    ),
    (
        "ichimoku_lagging_span",
        lambda: ta.ichimoku_lagging_span(pl.col("close"), base_line_period=26),
        "ichimoku_lagging_span",
    ),
    (
        "sonar_line",
        lambda: ta.sonar_line(pl.col("close"), period=9, step=6),
        "sonar_line",
    ),
    (
        "sonar_signal",
        lambda: ta.sonar_signal(pl.col("close"), period=9, step=6, signal_period=5),
        "sonar_signal",
    ),
    ("trix_line", lambda: ta.trix_line(pl.col("close"), period=12), "trix_line"),
    (
        "trix_signal",
        lambda: ta.trix_signal(pl.col("close"), period=12, signal_period=9),
        "trix_signal",
    ),
    (
        "stochrsi_percent_k",
        lambda: ta.stochrsi_percent_k(
            pl.col("close"), period_rsi=14, period_k=14, period_d=3
        ),
        "stochrsi_K",
    ),
    (
        "stochrsi_percent_d",
        lambda: ta.stochrsi_percent_d(
            pl.col("close"), period_rsi=14, period_k=14, period_d=3
        ),
        "stochrsi_D",
    ),
    (
        "ultosc",
        lambda: ta.ultosc(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            period_short=7,
            period_medium=14,
            period_long=28,
        ),
        "ultosc",
    ),
    (
        "vr",
        lambda: ta.vr(pl.col("close"), pl.col("volume"), period=20),
        "vr",
    ),
    (
        "willr",
        lambda: ta.willr(pl.col("high"), pl.col("low"), pl.col("close"), period=14),
        "willr",
    ),
]

# Leading spans are forward-projected in core fixtures, so Polars compares a
# truncated prefix that matches the input row count.
TRUNCATED_CORE_EXPECTED_CASES: list[tuple[str, SeriesExprBuilder, str]] = [
    (
        "ichimoku_leading_span_a",
        lambda: ta.ichimoku_leading_span_a(
            pl.col("high"),
            pl.col("low"),
            base_line_period=26,
            conversion_line_period=9,
        ),
        "ichimoku_leading_span_a",
    ),
    (
        "ichimoku_leading_span_b",
        lambda: ta.ichimoku_leading_span_b(
            pl.col("high"),
            pl.col("low"),
            period=52,
            base_line_period=26,
        ),
        "ichimoku_leading_span_b",
    ),
]


@pytest.mark.parametrize(("name", "expr_builder", "expected_name"), CANDLE_CASES)
def test_candle_scores_restart_after_a_missing_chunk(
    name: str, expr_builder: SeriesExprBuilder, expected_name: str
) -> None:
    df = load_ohlcv("TSLA")
    expected = load_expected(expected_name, "TSLA")
    prices = pl.concat([df, df.clear(1), df], rechunk=False)

    scores = prices.select(expr_builder().alias(name)).to_series()

    assert scores.dtype == pl.Int16
    assert scores.to_list() == [*expected, None, *expected]


@pytest.mark.parametrize(("name", "expr_builder", "expected_name"), REFERENCE_CASES)
def test_indicator_keeps_warmup_and_recovers_after_a_missing_chunk(
    name: str, expr_builder: SeriesExprBuilder, expected_name: str
) -> None:
    df = load_ohlcv("TSLA")
    expected = load_expected(expected_name, "TSLA")
    first = next(i for i, value in enumerate(expected) if value is not None)
    gap = df.clear(1)
    prices = pl.concat([df.head(first + 1), gap, df], rechunk=False)

    scores = prices.select(expr_builder().alias(name)).to_series()

    assert len(scores) == prices.height
    assert_values_close(scores.head(first + 1).to_list(), expected[: first + 1])
    assert scores[first + 1] is None
    assert scores[-1] is not None


@pytest.mark.parametrize("symbol", SYMBOLS)
@pytest.mark.parametrize("lazy", [False, True])
@pytest.mark.parametrize(("name", "expr_builder", "expected_name"), CORE_EXPECTED_CASES)
def test_indicator_matches_core_expected(
    symbol: str,
    lazy: bool,
    name: str,
    expr_builder: SeriesExprBuilder,
    expected_name: str,
) -> None:
    """Match core expected fixtures for non-truncated indicator outputs."""
    # given
    df = load_ohlcv(symbol)
    expected = load_expected(expected_name, symbol)

    # when
    result = select_expr(df, expr_builder(), name, lazy)

    # then
    assert_values_close(
        result.to_list(),
        expected,
        abs_tol=CASE_TOLERANCES.get(name, 1e-8),
    )


@pytest.mark.parametrize("symbol", SYMBOLS)
@pytest.mark.parametrize("lazy", [False, True])
@pytest.mark.parametrize(
    ("name", "expr_builder", "expected_name"),
    TRUNCATED_CORE_EXPECTED_CASES,
)
def test_indicator_matches_truncated_core_expected(
    symbol: str,
    lazy: bool,
    name: str,
    expr_builder: SeriesExprBuilder,
    expected_name: str,
) -> None:
    """Truncate longer core fixtures to the Polars output height before comparing."""
    # given
    df = load_ohlcv(symbol)
    expected = load_expected(expected_name, symbol)

    # when
    result = select_expr(df, expr_builder(), name, lazy)

    # then
    assert len(expected) > df.height
    expected = expected[: df.height]
    assert_values_close(result.to_list(), expected)


@pytest.mark.parametrize("dtype", [pl.Int8, pl.Int16, pl.Int64])
def test_single_input_integer_columns_are_cast_to_float(
    dtype: type[pl.DataType],
) -> None:
    """Cast integer single-input columns to float before indicator evaluation."""
    # given
    df = pl.DataFrame({"close": [1, 2, 3, 4, 5]}, schema={"close": dtype})

    # when
    result = df.select(ta.sma(pl.col("close"), period=2).alias("sma")).get_column("sma")

    # then
    assert_values_close(result.to_list(), [None, 1.5, 2.5, 3.5, 4.5])


def test_multi_input_integer_columns_are_cast_to_float() -> None:
    """Cast integer multi-input columns to float before indicator evaluation."""
    # given
    df = pl.DataFrame(
        {
            "high": [11, 12, 13, 14, 15],
            "low": [1, 2, 3, 4, 5],
            "close": [6, 7, 8, 9, 10],
        }
    )

    # when
    result = df.select(
        ta.stochf_percent_k(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            fastk_period=3,
            fastd_period=2,
        ).alias("value")
    ).get_column("value")

    # then
    assert_values_close(
        result.to_list(),
        [
            None,
            None,
            58.33333333,
            58.33333333,
            58.33333333,
        ],
    )


@pytest.mark.parametrize("lazy", [False, True])
def test_single_input_null_values_follow_core_gap_semantics(lazy: bool) -> None:
    """Accept null values for single-input indicators."""
    # given
    df = pl.DataFrame({"close": [1.0, None, 3.0, 4.0]})

    # when
    result = select_expr(df, ta.sma(pl.col("close"), period=2), "sma", lazy)

    # then
    assert_values_close(result.to_list(), [None, None, None, 3.5])


@pytest.mark.parametrize("lazy", [False, True])
def test_rsi_signal_matches_ema_of_rsi(lazy: bool) -> None:
    """RSI signal is the EMA of the RSI line."""
    # given
    df = load_ohlcv("TSLA")

    # when
    signal = select_expr(
        df,
        ta.rsi_signal(pl.col("close"), period=14, signal_period=9),
        "signal",
        lazy,
    )
    expected = select_expr(
        df,
        ta.ema(ta.rsi(pl.col("close"), period=14), period=9),
        "expected",
        lazy,
    )

    # then
    assert_values_close(signal.to_list(), expected.to_list())


@pytest.mark.parametrize("lazy", [False, True])
def test_cci_signal_matches_ema_of_cci(lazy: bool) -> None:
    """CCI signal is the EMA of the CCI line."""
    # given
    df = load_ohlcv("TSLA")

    # when
    signal = select_expr(
        df,
        ta.cci_signal(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            period=20,
            signal_period=9,
        ),
        "signal",
        lazy,
    )
    expected = select_expr(
        df,
        ta.ema(
            ta.cci(pl.col("high"), pl.col("low"), pl.col("close"), period=20),
            period=9,
        ),
        "expected",
        lazy,
    )

    # then
    assert_values_close(signal.to_list(), expected.to_list())


@pytest.mark.parametrize("lazy", [False, True])
def test_multi_input_null_values_follow_core_gap_semantics(lazy: bool) -> None:
    """Accept null values for multi-input indicators."""
    # given
    df = pl.DataFrame(
        {
            "high": [5.0, 7.0, None, 10.0, 12.0],
            "low": [1.0, 3.0, None, 6.0, 8.0],
            "close": [4.0, 5.0, None, 8.0, 11.0],
        }
    )

    # when
    result = select_expr(
        df,
        ta.stochf_percent_k(
            pl.col("high"),
            pl.col("low"),
            pl.col("close"),
            fastk_period=2,
            fastd_period=2,
        ),
        "value",
        lazy,
    )

    # then
    assert_values_close(
        result.to_list(),
        [None, 66.66666666666666, None, None, 83.33333333333334],
    )


@pytest.mark.parametrize("lazy", [False, True])
def test_volume_averages_broadcast_literal_inputs(lazy: bool) -> None:
    frame = pl.DataFrame({"p": [1, 2, 3], "v": [1, 1, 1]})
    vwma = ta.vwma("p", pl.lit(1.0), period=2)
    vwap = ta.vwap("p", "p", "p", "v", trading_value=pl.lit(0.0))
    assert select_expr(frame, vwma, "vwma", lazy).to_list() == [None, 1.5, 2.5]
    assert select_expr(frame, vwap, "vwap", lazy).to_list() == [1, 1.5, 2]


@pytest.mark.parametrize("invalid", [float("inf"), float("nan")])
def test_atr_indicators_recover_after_non_finite_high(invalid: float) -> None:
    frame = pl.DataFrame({"h": [11.0, 11.0, invalid, 11.0, 11.0]})
    low, close = pl.lit(9.0), pl.lit(10.0)
    result = frame.select(
        ta.atr("h", low, close, period=2).alias("atr"),
        ta.natr("h", low, close, period=2).alias("natr"),
        ta.kc_upper("h", low, close, period=2, multiplier=1.0).alias("upper"),
        ta.supertrend("h", low, close, period=2, multiplier=1.0).alias("trend"),
    )
    assert result.rows() == [
        (None, None, None, None),
        (2, 20, 12, 8),
        (None, None, None, None),
        (2, 20, 12, 8),
        (2, 20, 12, 8),
    ]


@pytest.mark.parametrize("lazy", [False, True])
def test_vwap_with_trading_value_resets_per_session_and_skips_zero_volume(
    lazy: bool,
) -> None:
    frame = pl.DataFrame(
        {
            "session": [1, 1, 2, 2, 2],
            "high": [14] * 5,
            "low": [9] * 5,
            "close": [10] * 5,
            "volume": [2, 3, 1, 0, 2],
            "value": [28, None, 15, 100, 0],
        }
    )
    expr = ta.vwap(
        "high", "low", "close", "volume", trading_value=pl.col("value")
    ).over("session")
    result = select_expr(frame, expr, "vwap", lazy)
    assert result.to_list() == [14.0, 61 / 5, 15.0, None, 37 / 3]


def test_supertrend_public_expression_distinguishes_equal_and_crossed_bands() -> None:
    frame = pl.DataFrame(
        {
            "h": [11.0, 11.0, 9.0, 8.0, 10.0, 11.0],
            "l": [9.0, 9.0, 7.0, 6.0, 8.0, 9.0],
            "c": [10.0, 10.0, 8.0, 7.0, 9.0, 10.0],
        }
    )
    result = (
        frame.select(ta.supertrend("h", "l", "c", period=1, multiplier=1.0))
        .to_series()
        .to_list()
    )
    assert result == [None, 8.0, 8.0, 9.0, 9.0, 8.0]


@pytest.mark.parametrize(
    ("expression", "expected"),
    [
        (ta.dema("p", period=2), [None, None, None, 4.0, 136 / 27]),
        (ta.tema("p", period=2), [None, None, None, None, 136 / 27]),
        (ta.hma("p", period=2), [None, None, None, 13 / 3, 16 / 3]),
        (ta.vwma("p", "v", period=2), [None, None, None, 3.5, 4.5]),
        (ta.stddev("p", period=2), [None, None, None, 0.5, 0.5]),
        (ta.vwap("p", "p", "p", "v"), [1.0, None, 2.0, 8 / 3, 3.25]),
        (ta.chop("p", "p", "p", period=2), [None, None, None, None, 100.0]),
    ],
)
def test_gaps_keep_indicator_specific_recovery(
    expression: pl.Expr, expected: list[float | None]
) -> None:
    frame = pl.DataFrame(
        {"p": [1.0, None, 3.0, 4.0, 5.0], "v": [1.0, 1.0, 1.0, 1.0, 1.0]}
    )
    assert frame.select(expression).to_series().to_list() == pytest.approx(expected)


def test_rolling_means_recover_after_a_large_observation_expires() -> None:
    prices = [1.0] * 40_000
    prices[100] = 1e30
    df = pl.DataFrame({"x": prices, "zero": [0.0] * len(prices)})

    result = df.select(
        ta.adr("x", "zero", period=4).alias("adr"),
        ta.qstick("zero", "x", period=4).alias("qstick"),
        ta.rvol("x", period=4).alias("rvol"),
    )

    assert result.row(99) == (1.0, 1.0, 1.0)
    assert result.row(104) == pytest.approx((1.0, 1.0, 4e-30), rel=1e-14, abs=0.0)
    assert result.row(105) == (1.0, 1.0, 1.0)
    assert result.row(-1) == (1.0, 1.0, 1.0)


def test_bop_keeps_overflowing_ratios_and_masks_invalid_price_differences() -> None:
    df = pl.DataFrame(
        {
            "open": [0.0, -1e308, 0.0, 0.0],
            "high": [1e-308, 1.0, 1e308, 1.0],
            "low": [0.0, 0.0, -1e308, 1.0],
            "close": [10.0, 1e308, 1.0, 2.0],
        }
    )
    result = df.select(ta.bop("open", "high", "low", "close"))
    assert result.to_series().to_list() == [float("inf"), None, None, 0.0]


def test_bop_broadcasts_integer_prices_and_preserves_missing_bars() -> None:
    df = pl.DataFrame({"open": [2, 3, None], "close": [3, 1, 3]})
    result = df.select(ta.bop("open", pl.lit(4), pl.lit(0), "close"))
    assert result.to_series().to_list() == [0.25, -0.5, None]


def test_dense_filters_match_chunked_inputs_at_first_valid_row() -> None:
    prices = load_ohlcv("TSLA")["close"].head(65).rechunk()
    chunked = pl.concat([prices.head(9), prices.slice(9)], rechunk=False)
    expressions = [
        ta.apo("close", fast_period=7, slow_period=3).alias("apo"),
        ta.t3("close", period=3).alias("t3"),
        ta.ssf("close", period=2).alias("ssf"),
        ta.dpo("close", period=2).alias("dpo"),
        ta.zlema("close", period=5).alias("zlema"),
    ]
    dense = prices.to_frame().select(expressions)
    assert dense.null_count().row(0) == (6, 12, 3, 2, 6)
    assert dense.equals(chunked.to_frame().select(expressions))


def test_apo_and_t3_resume_after_gaps_across_chunks() -> None:
    prices = pl.concat(
        [pl.Series("x", [1, None, 2, 3]), pl.Series("x", [4, 5, 6, 7, None, 8])],
        rechunk=False,
    )
    result = prices.to_frame().select(
        ta.apo("x", fast_period=2, slow_period=3).alias("apo"),
        ta.t3("x", period=2, vfactor=0.0).alias("t3"),
    )
    assert result["apo"].to_list() == [None] * 3 + [0.5] * 5 + [None, 0.5]
    assert result["t3"].to_list() == [None] * 7 + [5.5, None, 6.5]


@pytest.mark.parametrize("name", ["alma", "ssf"])
def test_filters_restart_after_gaps_but_continue_across_chunks(name: str) -> None:
    prices = load_ohlcv("TSLA")["close"].head(41)
    expected = load_expected(name, "TSLA")[:41]
    series = pl.concat(
        [prices.head(17), prices.slice(17), pl.Series([None, float("nan")]), prices],
        rechunk=False,
    )
    result = series.to_frame().select(getattr(ta, name)("close")).to_series()
    assert_values_close(result.to_list(), expected + [None, None] + expected)


def test_asymmetric_bands_and_percentiles_use_custom_parameters() -> None:
    frame = pl.DataFrame({"x": [1, 2, 3, 4]})
    result = frame.select(
        ta.percentb("x", period=2, dev_up=1.0, dev_down=3.0).alias("position"),
        ta.percentile("x", period=4, percentile=75.0).alias("upper"),
        ta.midprice("x", pl.lit(0), period=2).alias("mid"),
    )
    assert result["position"].to_list() == [None, 1.0, 1.0, 1.0]
    assert result["upper"].to_list() == [None, None, None, 3.0]
    assert result["mid"].to_list() == [None, 1.0, 1.5, 2.0]


def test_price_averages_distinguish_finite_overflow_from_invalid_inputs() -> None:
    prices = pl.DataFrame({"x": [1e308, float("inf"), float("nan"), 2.0]})
    result = prices.select(
        ta.avgprice("x", "x", "x", "x").alias("average"),
        ta.medprice("x", "x").alias("median"),
        ta.typprice("x", "x", "x").alias("typical"),
        ta.wclprice("x", "x", "x").alias("weighted"),
    )
    for column in result:
        assert column.to_list() == [float("inf"), None, None, 2.0]


def test_price_transforms_preserve_lags_and_zero_bases_on_dense_columns() -> None:
    prices = pl.DataFrame({"x": [0.0, 4.0, 2.0, 8.0]})
    result = prices.select(
        ta.trange("x", "x", "x").alias("range"),
        ta.rocp("x", period=2).alias("change"),
        ta.rocr100("x", period=1).alias("ratio"),
    )
    assert result["range"].to_list() == [None, 4.0, 2.0, 6.0]
    assert result["change"].to_list() == [None, None, 0.0, 1.0]
    assert result["ratio"].to_list() == [None, 0.0, 50.0, 400.0]


def test_price_transforms_broadcast_and_exclude_only_invalid_endpoints() -> None:
    prices = pl.DataFrame({"x": [2.0, float("nan"), 4.0, float("inf"), 8.0]})
    result = prices.select(
        ta.avgprice("x", pl.lit(6), pl.lit(2), "x").alias("price"),
        ta.medprice("x", "x").alias("median"),
        ta.rocr("x", period=2).alias("ratio"),
        ta.dx("x", "x", "x", period=2).alias("dx"),
    )
    assert result["price"].to_list() == [3.0, None, 4.0, None, 6.0]
    assert result["median"].to_list() == [2.0, None, 4.0, None, 8.0]
    assert result["ratio"].to_list() == [None, None, 2.0, None, 2.0]
    assert result["dx"].to_list() == [None] * 5


def test_doji_restarts_after_nonfinite_bars_and_accepts_literal_prices() -> None:
    close = pl.Series("close", [5.0] * 11 + [float("inf")] + [5.0] * 11)
    result = close.to_frame().select(
        ta.cdldoji(pl.lit(5), pl.lit(10), pl.lit(0), "close")
    )
    assert result.to_series().to_list() == [None] * 10 + [100] + [None] * 11 + [100]


@pytest.mark.parametrize(
    ("pattern", "bars"),
    [
        (
            ta.cdlsticksandwich,
            [(5, 6, 4, 5)] * 5 + [(5, 5, 3, 3), (4, 6, 4, 6), (5, 5, 3, 3)],
        ),
        (ta.cdlxsidegap3methods, [(1, 3, 1, 3), (5, 7, 5, 7), (6, 6, 2, 2)]),
    ],
)
def test_three_candle_patterns_signal_on_the_first_eligible_bar(
    pattern: Callable[..., pl.Expr], bars: list[tuple[int, int, int, int]]
) -> None:
    columns = ["open", "high", "low", "close"]
    df = pl.DataFrame(bars, schema=columns, orient="row")
    result = df.select(pattern(*columns))
    assert result.to_series().to_list() == [None] * (len(bars) - 1) + [100]


@pytest.mark.parametrize("gap", [float("nan"), None])
def test_candles_distinguish_warmup_gaps_and_neutral_scores(gap: float | None) -> None:
    n = 40
    close: list[float | None] = [5.0] * n
    close[15] = gap
    close[26] = 7.0
    df = pl.DataFrame({"o": [5.0] * n, "h": [10.0] * n, "l": [0.0] * n, "c": close})
    result = df.select(ta.cdldoji("o", "h", "l", "c")).to_series()
    assert result.dtype == pl.Int16
    assert result.to_list() == (
        [None] * 10 + [100] * 5 + [None] * 11 + [0] + [100] * 13
    )


def test_engulfing_preserves_signed_int16_scores_in_lazy_queries() -> None:
    df = pl.DataFrame({"o": [4, 5, 4, 6, 2, 8, 1], "c": [4, 4, 6, 3, 7, 1, 8]}).cast(
        pl.Int8
    )
    expr = ta.cdlengulfing("o", pl.lit(8), pl.lit(1), "c").alias("score")
    query = df.lazy().select(expr)
    assert query.collect_schema()["score"] == pl.Int16
    scores = cast(pl.DataFrame, query.collect())["score"]
    assert scores.dtype == pl.Int16
    assert scores.to_list() == [None, None, 80, -80, 100, -100, 0]


def test_doji_reuses_column_names_without_reusing_prices() -> None:
    df = pl.DataFrame(
        {"o": [5.0] * 11, "h": [8.0] * 11, "l": [1.0] * 11, "c": [5.0] * 11}
    )
    assert df.select(ta.cdldoji("o", "h", "l", "c").alias("doji")).item(-1, 0) == 100
    changed = df.with_columns(c=pl.lit(7.0))
    assert changed.select(ta.cdldoji("o", "h", "l", "c")).item(-1, 0) == 0
    assert changed.select(ta.cdldoji("o", "h", "l", df["c"])).item(-1, 0) == 100


@pytest.mark.parametrize("symbol", SYMBOLS)
def test_candle_patterns_selects_all_named_scores(symbol: str) -> None:
    scores = load_ohlcv(symbol).select(
        ta.candle_patterns("open", "high", "low", "close")
    )
    assert scores.dtypes == [pl.Int16] * 61
    for name in scores.columns:
        assert scores[name].to_list() == load_expected(name, symbol)


def test_candle_patterns_sum_preserves_overlapping_signals() -> None:
    frame = pl.DataFrame(
        {"o": [5.0] * 20, "h": [10.0] * 20, "l": [0.0] * 20, "c": [5.0] * 20}
    )
    scores = frame.select(ta.candle_patterns("o", "h", "l", "c"))
    total = scores.select(pl.sum_horizontal(pl.all(), ignore_nulls=False)).to_series()
    assert total[0] is None
    assert total[-1] == 300


def test_morning_star_uses_custom_penetration_from_a_float_subclass() -> None:
    class Scalar(float):
        pass

    bars = [(8, 15, 5, 12)] * 10 + [(20, 21, 9, 10), (7, 8, 6, 7), (9, 16, 8, 15)]
    frame = pl.DataFrame(bars, schema=["o", "h", "l", "c"], orient="row")
    result = frame.select(
        ta.cdlmorningstar("o", "h", "l", "c").alias("default"),
        ta.cdlmorningstar("o", "h", "l", "c", penetration=Scalar(0.8)).alias("deep"),
    )
    assert result.row(-1) == (100, 0)
    with pytest.raises(ValueError, match="penetration"):
        ta.cdlmorningstar("o", "h", "l", "c", penetration=True)


def test_dark_cloud_cover_requires_the_selected_body_penetration() -> None:
    bars = [(8, 15, 5, 12)] * 10 + [(21, 28, 21, 28), (30, 31, 21, 23)]
    df = pl.DataFrame(bars, schema=["o", "h", "l", "c"], orient="row")
    result = df.select(
        ta.cdldarkcloudcover("o", "h", "l", "c").alias("default"),
        ta.cdldarkcloudcover("o", "h", "l", "c", penetration=0.8).alias("deep"),
    )
    assert result.row(-1) == (-100, 0)
    with pytest.raises(ValueError, match="penetration"):
        ta.cdldarkcloudcover("o", "h", "l", "c", penetration=-0.1)


def test_hikkake_preserves_the_first_confirmation_score_in_lazy_queries() -> None:
    bars = [
        (8, 15, 5, 12),
        (15, 19, 8, 10),
        (16, 16, 13, 13),
        (28, 31, 19, 21),
        (18, 22, 17, 17),
        (15, 19, 8, 10),
    ]
    df = pl.DataFrame(bars, schema=["o", "h", "l", "c"], orient="row")
    scores = select_expr(df, ta.cdlhikkake("o", "h", "l", "c"), "score", lazy=True)
    assert scores.dtype == pl.Int16
    assert scores.to_list() == [None] * 5 + [-200]


def test_candle_patterns_keeps_selections_independent() -> None:
    patterns = ta.candle_patterns("o", "h", "l", "c")
    patterns.pop()
    df = pl.DataFrame(
        {"o": [5.0] * 11, "h": [8.0] * 11, "l": [1.0] * 11, "c": [5.0] * 11}
    )
    scores = df.select(ta.candle_patterns("o", "h", "l", "c"))
    assert scores.width == 61
    assert scores["cdldoji"][-1] == 100
    shifted = df.select(ta.candle_patterns("o", "h", "l", pl.col("c") + 2))
    assert shifted["cdldoji"][-1] == 0


@pytest.mark.parametrize(
    ("values", "rvol", "means"),
    [
        ([0.1, 0.2, 0.0, 1e-30, 1e-30], [None, None, 0.0, 1e-29, 2.0], [5e-31, 1e-30]),
        (
            [0.1, 0.2, 0.0, 0.0, 1e-30, 1e-30],
            [None, None, 0.0, 0.0, None, 2.0],
            [0.0, 5e-31, 1e-30],
        ),
        ([1e9, 1e-8, 1e-8, 1e-8], [None, None, 2e-17, 1.0], [1e-8]),
    ],
)
def test_expired_fractions_leave_tiny_values_intact(
    values: list[float], rvol: list[float | None], means: list[float]
) -> None:
    df = pl.DataFrame({"v": values})
    result = df.select(
        ta.rvol("v", period=2).alias("rvol"),
        ta.adr("v", pl.lit(0.0), period=2).alias("adr"),
        ta.qstick(pl.lit(0.0), "v", period=2).alias("qstick"),
    )
    assert result["rvol"].to_list() == pytest.approx(rvol, abs=0.0)
    for name in ("adr", "qstick"):
        assert result[name].slice(3).to_list() == means


@pytest.mark.parametrize("symbol", SYMBOLS)
@pytest.mark.parametrize(
    ("expression", "names"),
    [
        (ta.asi("open", "high", "low", "close"), ["asi"]),
        (ta.choptr("high", "low", "close"), ["choptr"]),
        (ta.crsi("close"), ["crsi"]),
        (ta.dosc("close"), ["dosc"]),
        (ta.fisher("high", "low").struct.unnest(), ["fisher_fisher", "fisher_trigger"]),
        (
            ta.fractal("high", "low").struct.unnest(),
            ["fractal_swinghigh", "fractal_swinglow"],
        ),
        (ta.kdj("high", "low", "close").struct.unnest(), ["kdj_k", "kdj_d", "kdj_j"]),
        (
            ta.macdext("close").struct.unnest(),
            ["macdext_macd", "macdext_macdsignal", "macdext_macdhist"],
        ),
        (
            ta.macdfix("close").struct.unnest(),
            ["macdfix_macd", "macdfix_macdsignal", "macdfix_macdhist"],
        ),
        (
            ta.macdv("high", "low", "close").struct.unnest(),
            ["macdv_macdv", "macdv_macdvsignal", "macdv_macdvhist"],
        ),
        (ta.pso("high", "low", "close"), ["pso"]),
        (ta.si("open", "high", "low", "close"), ["si"]),
        (ta.smi("high", "low", "close").struct.unnest(), ["smi_smi", "smi_smisignal"]),
        (
            ta.vortex("high", "low", "close").struct.unnest(),
            ["vortex_plusvi", "vortex_minusvi"],
        ),
        (
            ta.accbands("high", "low", "close").struct.unnest(),
            ["accbands_upperband", "accbands_middleband", "accbands_lowerband"],
        ),
        (ta.ce("high", "low", "close").struct.unnest(), ["ce_long", "ce_short"]),
        (
            ta.cksp("high", "low", "close").struct.unnest(),
            ["cksp_highstop", "cksp_lowstop"],
        ),
        (
            ta.cpr("high", "low", "close").struct.unnest(),
            ["cpr_upperband", "cpr_middleband", "cpr_lowerband"],
        ),
        (ta.ma("close"), ["ma"]),
        (ta.mavp("close", "periods"), ["mavp"]),
        (ta.mcgd("close"), ["mcgd"]),
        (
            ta.ha("open", "high", "low", "close").struct.unnest(),
            ["ha_haopen", "ha_hahigh", "ha_halow", "ha_haclose"],
        ),
        (ta.kurtosis("close"), ["kurtosis"]),
        (ta.sharpe("close"), ["sharpe"]),
        (ta.skew("close"), ["skew"]),
        (ta.sortino("close"), ["sortino"]),
        (ta.rogerssatchell("open", "high", "low", "close"), ["rogerssatchell"]),
        (ta.rvi("close"), ["rvi"]),
        (ta.rvir("high", "low"), ["rvir"]),
        (
            ta.kvo("high", "low", "close", "volume").struct.unnest(),
            ["kvo_kvo", "kvo_kvosignal"],
        ),
    ],
)
def test_talib_columns_match_daily_values_and_restart_after_a_gap(
    symbol: str, expression: pl.Expr, names: list[str]
) -> None:
    frame = load_ohlcv(symbol).with_columns(
        ((pl.int_range(pl.len()) % 29) + 2).cast(pl.Float64).alias("periods")
    )
    series = pl.concat([frame, frame.clear(1), frame], rechunk=False)
    result = cast(pl.DataFrame, series.lazy().select(expression).collect())
    dense = frame.cast(pl.Float64).rechunk().select(expression)
    assert dense.columns == result.columns
    assert result.width == len(names)
    for column, contiguous, name in zip(result, dense, names, strict=True):
        expected = load_expected(name, symbol)
        assert_values_close(contiguous.to_list(), expected, 1e-7)
        assert_values_close(column.head(frame.height).to_list(), expected, 1e-7)
        assert_values_close(column.tail(frame.height).to_list(), expected, 1e-7)


def test_fractal_keeps_asymmetric_windows_across_input_paths() -> None:
    frame = pl.DataFrame(
        {"h": [6.0, 9.0, 5.0, 7.0, 8.0], "l": [3.0, 4.0, 1.0, 2.0, 3.0]}
    )
    expr = ta.fractal("h", "l", left_bars=1, right_bars=2).struct.unnest()
    expected = [(None, None)] * 3 + [(100.0, 0.0), (0.0, 100.0)]
    assert frame.select(expr).rows() == expected
    gapped = pl.concat([frame, frame.clear(1), frame], rechunk=False)
    assert gapped.select(expr).rows() == expected + [(None, None)] + expected


def test_pivot_levels_accept_literal_lows() -> None:
    df = pl.DataFrame({"h": [6.0, 4.0], "c": [0.0, 2.0]})
    levels = df.select(ta.cpr("h", pl.lit(0.0), "c").struct.unnest())
    assert levels.columns == ["upperband", "middleband", "lowerband"]
    assert levels.row(1) == (3.0, 2.0, 1.0)


def test_apo_moving_average_selector() -> None:
    df = pl.DataFrame({"x": [1.0, 2.0, 4.0, 8.0]})

    def values(code: int) -> list[float | None]:
        return (
            df.select(ta.apo("x", fast_period=2, slow_period=3, ma_type=code))
            .to_series()
            .to_list()
        )

    assert values(0) == [None, None, 3.0 - 7.0 / 3.0, 6.0 - 14.0 / 3.0]
    assert values(1) == values(11)
    assert values(10) == [0.0] * 4
    with pytest.raises(ValueError, match="ma_type"):
        ta.apo("x", ma_type=17)


def test_band_ma_selector_preserves_price_dispersion() -> None:
    df = pl.DataFrame({"x": [1.0, 2.0, 4.0, 8.0]})
    scores = df.select(
        ta.bbw("x", period=3, ma_type=1).alias("width"),
        ta.percentb("x", period=3, ma_type=1).alias("position"),
        ta.percentb("x", period=3, ma_type=3).alias("dema"),
    )
    mean = (7.0 / 3.0 + 8.0) / 2.0
    std = (56.0 / 9.0) ** 0.5
    assert scores["width"][-1] == pytest.approx(400.0 * std / mean)
    assert scores["position"][-1] == pytest.approx(0.5 + (8.0 - mean) / (4.0 * std))
    assert scores["dema"].null_count() == 4


def test_mavp_reseeds_ema_after_gap() -> None:
    prices = [1.0, 2.0, 5.0, 9.0]
    df = pl.DataFrame({"price": [*prices, None, *prices], "periods": [2.0] * 9})
    expr = ta.mavp("price", "periods", max_period=4, ma_type=1)
    expected = [None, None, None, 7.0]
    assert df.select(expr).to_series().to_list() == [*expected, None, *expected]


def test_optional_parameters_reject_invalid_ranges_before_evaluation() -> None:
    with pytest.raises(ValueError, match="limit_move"):
        ta.si("open", "high", "low", "close", limit_move=0.0)
    with pytest.raises(ValueError, match="rank_period"):
        ta.crsi("close", rank_period=10_001)
    with pytest.raises(ValueError, match="min_period"):
        ta.mavp("close", "period", min_period=10, max_period=9)
    with pytest.raises(ValueError, match="annualization"):
        ta.sharpe("close", annualization=float("nan"))


def test_sharpe_normalizes_numeric_options() -> None:
    class Count(int):
        pass

    class Scalar(float):
        pass

    frame = pl.DataFrame({"price": [float(i) for i in range(1, 41)]})
    with pytest.raises(ValueError):
        ta.sharpe("price", annualization=True)
    expr = ta.sharpe("price", period=Count(20), annualization=Scalar(252.0))
    assert frame.select(expr).equals(frame.select(ta.sharpe("price")))


def test_macdext_recovers_when_the_large_close_expires() -> None:
    frame = pl.DataFrame({"c": [1e20, 1.0, 1.0, 1.0, 1.0]})
    result = frame.select(
        ta.macdext("c", fast_period=2, slow_period=3, signal_period=1).struct.unnest()
    )
    assert result.tail(2).rows() == [(0.0, 0.0, 0.0)] * 2


def test_vortex_recovers_when_the_large_range_expires() -> None:
    frame = pl.DataFrame(
        {"h": [1.0, 1e20, 3.0, 4.0, 5.0, 6.0], "x": [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]}
    )
    result = frame.select(ta.vortex("h", "x", "x", period=2).struct.unnest())
    assert result["minusvi"].tail(3).to_list() == [5e19, 1.0, 1.0]
