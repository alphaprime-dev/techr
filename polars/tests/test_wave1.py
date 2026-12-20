import polars as pl
import pytest
import techr as ta


@pytest.mark.parametrize(
    ("expression", "expected"),
    [
        (ta.hma("close", period=2), [None, 7 / 3, 10 / 3, 13 / 3, 16 / 3]),
        (ta.vwma("close", "volume", period=2), [None, 1.5, 2.5, 3.5, 4.5]),
        (ta.dema("close", period=2), [None, None, 3.0, 4.0, 5.0]),
        (ta.tema("close", period=2), [None, None, None, 4.0, 5.0]),
        (ta.stddev("close", period=2), [None, 0.5, 0.5, 0.5, 0.5]),
        (ta.natr("high", "low", "close", period=2), [None, 100.0, 200 / 3, 50.0, 40.0]),
        (ta.kc_upper("high", "low", "close", period=2), [None, 5.5, 6.5, 7.5, 8.5]),
        (ta.kc_middle("high", "low", "close", period=2), [None, 1.5, 2.5, 3.5, 4.5]),
        (ta.kc_lower("high", "low", "close", period=2), [None, -2.5, -1.5, -0.5, 0.5]),
        (
            ta.chop("high", "low", "close", period=2),
            [None, None, 41.50374992788437, 41.50374992788437, 41.50374992788437],
        ),
        (ta.vwap("high", "low", "close", "volume"), [1.0, 1.5, 2.0, 2.5, 3.0]),
        (ta.supertrend("high", "low", "close", period=2), [None, -2.0, -1.0, 0.0, 1.0]),
    ],
)
def test_wave1_public_expressions_align_values_and_warmup(expression, expected):
    frame = pl.DataFrame(
        {
            "high": [2.0, 3.0, 4.0, 5.0, 6.0],
            "low": [0.0, 1.0, 2.0, 3.0, 4.0],
            "close": [1.0, 2.0, 3.0, 4.0, 5.0],
            "volume": [1.0, 1.0, 1.0, 1.0, 1.0],
        }
    )
    eager = frame.select(expression).to_series().to_list()
    lazy = frame.lazy().select(expression).collect().to_series().to_list()
    assert eager == pytest.approx(expected)
    assert lazy == pytest.approx(expected)


def test_vwap_grouping_starts_an_independent_anchor():
    frame = pl.DataFrame(
        {"session": [1, 1, 2, 2], "p": [2.0, 4.0, 8.0, 10.0], "v": [1.0, 1.0, 1.0, 1.0]}
    )
    result = (
        frame.select(ta.vwap("p", "p", "p", "v").over("session")).to_series().to_list()
    )
    assert result == [2.0, 3.0, 8.0, 9.0]


def test_supertrend_public_expression_distinguishes_equal_and_crossed_bands():
    frame = pl.DataFrame(
        {
            "h": [11.0, 11.0, 9.0, 8.0, 10.0, 11.0],
            "l": [9.0, 9.0, 7.0, 6.0, 8.0, 9.0],
            "c": [10.0, 10.0, 8.0, 7.0, 9.0, 10.0],
        }
    )
    result = (
        frame.select(ta.supertrend("h", "l", "c", period=1, sigma=1.0))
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
def test_gaps_keep_indicator_specific_recovery(expression, expected):
    frame = pl.DataFrame(
        {"p": [1.0, None, 3.0, 4.0, 5.0], "v": [1.0, 1.0, 1.0, 1.0, 1.0]}
    )
    assert frame.select(expression).to_series().to_list() == pytest.approx(expected)
