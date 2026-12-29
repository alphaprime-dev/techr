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
    for line in result:
        expected = json.loads(
            (data / "expected" / f"{line.name}_{symbol}.json").read_text()
        )
        assert line.head(len(rows)).to_list() == pytest.approx(
            expected, abs=1e-7, rel=1e-8
        )
        assert line.slice(len(rows), warmup + 1).null_count() == warmup + 1
        assert line[len(rows) + 1 + warmup] is not None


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
