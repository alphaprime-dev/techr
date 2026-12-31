import json
from pathlib import Path
import polars as pl
import pytest
import techr as ta


@pytest.mark.parametrize(
    ("name", "inputs", "warmup", "fields"),
    [
        ("ht_dcperiod", ["close"], 32, []),
        ("ht_dcphase", ["close"], 63, []),
        ("ht_phasor", ["close"], 32, ["inphase", "quadrature"]),
        ("ht_sine", ["close"], 63, ["sine", "leadsine"]),
        ("ht_trendmode", ["close"], 63, []),
        ("ht_trendline", ["close"], 63, []),
        ("swak_2php", ["close"], 0, []),
        ("swak_bp", ["close"], 0, []),
        ("swak_hp", ["close"], 0, []),
        ("swak_butter", ["close"], 0, []),
        ("swak_gauss", ["close"], 0, []),
        ("sarext", ["high", "low"], 1, []),
        ("zigzag", ["high", "low"], 1, ["zigzag", "trend", "pivotidx"]),
        ("frama", ["high", "low"], 16, []),
        ("alligator", ["high", "low"], 12, ["jaw", "teeth", "lips"]),
        ("gator", ["high", "low"], 15, ["upper", "lower"]),
        ("kst", ["close"], 52, ["kst", "kstsignal"]),
        ("kstext", ["close"], 52, ["kst", "kstsignal"]),
        ("stc", ["close"], 67, []),
        ("sqzmom", ["high", "low", "close"], 38, ["momentum", "squeeze"]),
        ("wavetrend", ["high", "low", "close"], 41, ["wt1", "wt2"]),
    ],
)
@pytest.mark.parametrize("symbol", ["TSLA", "005930"])
def test_study_restarts_after_gap(
    name: str, inputs: list[str], warmup: int, fields: list[str], symbol: str
) -> None:
    data = Path(__file__).resolve().parents[2] / "data"
    rows = json.loads((data / f"{symbol}.json").read_text())
    frame = pl.DataFrame(
        {key: [r[i] for r in rows] for i, key in enumerate(("high", "low", "close"), 2)}
    )
    gap = pl.DataFrame(
        {"high": [None], "low": [None], "close": [None]}, schema=frame.schema
    )
    expr = getattr(ta, name)(*inputs)
    columns = [
        expr.struct.field(field).alias(name + "_" + field) for field in fields
    ] or [expr.alias(name)]
    result = (
        pl.concat([frame, gap, frame], rechunk=False).lazy().select(columns).collect()
    )
    assert isinstance(result, pl.DataFrame)
    dense = frame.rechunk().select(columns)
    assert dense.equals(result.head(len(rows)))
    offsets = {"zigzag_pivotidx": len(rows) + 1}
    for line in result:
        expected = json.loads(
            (data / "expected" / f"{line.name}_{symbol}.json").read_text()
        )
        assert line.head(len(rows)).to_list() == pytest.approx(
            expected, abs=1e-7, rel=1e-8
        )
        assert line.slice(len(rows), warmup + 1).null_count() == warmup + 1
        assert line.tail(len(rows)).equals(dense[line.name] + offsets.get(line.name, 0))


def test_sqzmom_flat_decimal_after_gap() -> None:
    frame = pl.DataFrame({"x": [50000.1] * 45})
    split = pl.concat([frame, frame.clear(1), frame], rechunk=False)
    for df in (frame, split):
        result = df.select(ta.sqzmom("x", "x", "x").struct.unnest())
        assert result.tail(45).head(38).null_count().row(0) == (38, 38)
        assert result.tail(7).rows() == [(0.0, 0.0)] * 7


def test_sqzmom_overflow_keeps_prior_values() -> None:
    df = pl.DataFrame(
        {"x": [1.0, 1.0, 1.0, 1.7976931348623157e308, 1.7976931348623157e308]}
    )
    result = df.select(
        ta.sqzmom("x", "x", "x", bb_period=2, kc_period=2).struct.unnest()
    )
    assert result["momentum"][2] == 0.0
    assert result["momentum"][4] is None
    assert result["squeeze"][2] == 0.0
    assert result["squeeze"][4] == 0.0
    split = pl.concat([df, df.clear(1), df], rechunk=False)
    recovered = split.select(
        ta.sqzmom("x", "x", "x", bb_period=2, kc_period=2).struct.unnest()
    )
    assert recovered.tail(df.height).equals(result)


def test_alligator_display_shifts_preserve_calculation_rows() -> None:
    frame = pl.DataFrame({"x": [1.0, 2.0, 4.0, 8.0]})
    expr = ta.alligator(
        "x",
        "x",
        jaw_period=1,
        teeth_period=2,
        lips_period=3,
        jaw_shift=0,
        teeth_shift=100_000,
        lips_shift=1,
    )
    output = frame.select(expr.struct.unnest())
    assert output.row(1) == (None, None, None)
    assert output.row(2) == pytest.approx((4.0, 3.0, 7.0 / 3.0))
    with pytest.raises(ValueError, match="jaw_shift"):
        ta.alligator("x", "x", jaw_shift=-1)


def test_kst_and_kstext_have_different_smoothing_limits() -> None:
    frame = pl.DataFrame({"x": [1.0] * 10_019})
    values = frame.select(ta.kst("x", sma1_period=10_001).struct.unnest())
    assert values.row(-2) == (None, None)
    assert values.row(-1) == (0.0, 0.0)
    with pytest.raises(ValueError, match="ma1_period"):
        ta.kstext("x", ma1_period=10_001)


def test_study_parameters_reject_invalid_ranges() -> None:
    with pytest.raises(ValueError, match="even"):
        ta.frama("high", "low", period=5)
    with pytest.raises(ValueError, match="factor_normal"):
        ta.sqzmom("high", "low", "close", factor_normal=3.0)
    with pytest.raises(ValueError, match="delta"):
        ta.swak_bp("close", delta=0.51)


def test_zigzag_normalizes_numeric_options() -> None:
    class Count(int):
        pass

    class Scalar(float):
        pass

    frame = pl.DataFrame({"price": [float(i) for i in range(1, 41)]})
    with pytest.raises(ValueError):
        ta.zigzag("price", "price", sensitivity=True)
    expr = ta.zigzag(
        "price", "price", sensitivity=Scalar(5.0), min_trend_length=Count(1)
    )
    assert frame.select(expr).equals(frame.select(ta.zigzag("price", "price")))
