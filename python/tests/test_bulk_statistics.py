# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: S101, S102, PLR2004, INP001, E501, ANN401, RUF100
"""Given bulk calls with statistics, verify them against a second pass over the stored results.

Plain pytest (this project has no pytest-bdd). Each test names its Given / When / Then criterion.
"""

import array
import math
import operator
import re
import threading
from pathlib import Path
from typing import Any

import pyrmathspecial
import pytest

np = pytest.importorskip("numpy")

_ROWS = 4000
_TOL = 1e-9


def _x(rows: int = _ROWS) -> Any:
    base = np.linspace(-3.0, 3.0, rows)
    base[::7] = np.nan  # failed rows: erf of NaN is not a result
    return base


def _second_pass(values: Any, first: int = 0) -> dict:
    ok = np.isfinite(values)
    good = values[ok]
    rows = np.nonzero(ok)[0] + first
    return {
        "count": int(ok.sum()),
        "failed": int((~ok).sum()),
        "mean": float(good.mean()) if good.size else math.nan,
        "std": float(good.std(ddof=1)) if good.size > 1 else math.nan,
        "min": float(good.min()) if good.size else math.nan,
        "max": float(good.max()) if good.size else math.nan,
        "min_row": int(rows[good.argmin()]) if good.size else 0,
        "max_row": int(rows[good.argmax()]) if good.size else 0,
    }


def test_summary_equals_second_pass() -> None:
    """Given failed rows, when summary=True, then the summary equals a second pass; failures counted."""
    x = _x()
    values, _status, stats = pyrmathspecial.call_array("erf", [x], summary=True)
    ref = _second_pass(values)
    s = stats.summary
    assert s is not None
    assert (s.count, s.failed) == (ref["count"], ref["failed"])
    assert s.failed > 0
    assert math.isclose(s.mean, ref["mean"], rel_tol=_TOL, abs_tol=_TOL)
    assert math.isclose(s.std_dev, ref["std"], rel_tol=_TOL)
    assert (s.min, s.max) == (ref["min"], ref["max"])
    assert (s.min_row, s.max_row) == (ref["min_row"], ref["max_row"])
    # call_batch gives the same
    out = array.array("d", bytes(8 * _ROWS))
    status = array.array("i", bytes(4 * _ROWS))
    again = pyrmathspecial.call_batch(
        "erf",
        [array.array("d", x.tolist())],
        [out],
        status,
        summary=True,
    )
    assert again is not None
    assert again.summary == s


def test_all_failed_and_zero_rows() -> None:
    """Given all rows failed, and zero rows, when summary=True, then the counts are right."""
    _v, _s, stats = pyrmathspecial.call_array("erf", [np.full(5, np.nan)], summary=True)
    assert stats.summary is not None
    assert (stats.summary.count, stats.summary.failed) == (0, 5)
    assert math.isnan(stats.summary.mean)
    _v, _s, empty = pyrmathspecial.call_array("erf", [np.empty(0)], summary=True)
    assert (empty.summary.count, empty.summary.failed) == (0, 0)


def test_statistics_only() -> None:
    """Given values=False, when the call runs, then no result array is made and statistics agree."""
    x = _x()
    values, status, full = pyrmathspecial.call_array("erf", [x], summary=True)
    none, no_status, only = pyrmathspecial.call_array("erf", [x], summary=True, values=False)
    assert none is None
    assert no_status is None
    assert only.summary == full.summary
    assert values is not None
    assert status is not None


def test_plain_call_unchanged() -> None:
    """Given no statistics parameter, when called, then the return type and bits are the plain ones."""
    x = _x(100)
    result = pyrmathspecial.call_array("erf", [x])
    assert isinstance(result, tuple)
    assert len(result) == 2
    values, status = result
    assert values.dtype == np.float64
    assert status.dtype == np.int32
    for k, v in enumerate(x):
        want = pyrmathspecial.erf(float(v)) if math.isfinite(v) else None
        if want is not None:
            assert values[k].tobytes() == np.float64(want).tobytes()
    out = array.array("d", bytes(8 * 100))
    codes = array.array("i", bytes(4 * 100))
    assert pyrmathspecial.call_batch("erf", [array.array("d", x.tolist())], [out], codes) is None
    assert np.array_equal(np.asarray(out), values, equal_nan=True)


def test_chunks_keep_file_row() -> None:
    """Given chunks with first_row, when statistics continue, then rows are the rows of the file."""
    x = _x()
    whole = pyrmathspecial.call_array(
        "erf",
        [x],
        summary=True,
        limits=[0.0],
        histogram=(-1.0, 1.0, 8),
    )[2]
    stats = None
    for start in range(0, _ROWS, 1000):
        stats = pyrmathspecial.call_array(
            "erf",
            [x[start : start + 1000]],
            first_row=start,
            values=False,
            **(
                {"stats": stats}
                if stats
                else {"summary": True, "limits": [0.0], "histogram": (-1.0, 1.0, 8)}
            ),
        )[2]
    assert stats is not None
    assert stats.summary is not None
    assert whole.summary is not None
    assert stats.summary.max_row == whole.summary.max_row
    assert stats.summary.min_row == whole.summary.min_row
    assert (stats.summary.count, stats.summary.failed) == (
        whole.summary.count,
        whole.summary.failed,
    )
    assert stats.limits == whole.limits
    assert stats.histogram == whole.histogram


def test_groups_have_their_summary() -> None:
    """Given a group number for each row, when the call runs, then each group has its summary."""
    x = _x()
    ids = [k % 3 for k in range(_ROWS)]
    values, _s, stats = pyrmathspecial.call_array("erf", [x], groups=ids)
    assert len(stats.groups) == 3
    for g in range(3):
        mask = np.array(ids) == g
        ref = _second_pass(values[mask])
        got = stats.groups[g]
        assert (got.count, got.failed) == (ref["count"], ref["failed"])
        assert math.isclose(got.mean, ref["mean"], rel_tol=_TOL, abs_tol=_TOL)
        assert (got.min, got.max) == (ref["min"], ref["max"])


def test_limits_and_histogram() -> None:
    """Given limits and a histogram, when the call runs, then counts equal a second pass."""
    x = _x()
    values, _s, stats = pyrmathspecial.call_array(
        "erf",
        [x],
        limits=[-0.5, 0.5],
        histogram=(-0.8, 0.8, 4),
    )
    good = values[np.isfinite(values)]
    for lim in stats.limits:
        assert lim.below == int((good < lim.limit).sum())
        assert lim.at_or_above == int((good >= lim.limit).sum())
    h = stats.histogram
    assert h.below == int((good < -0.8).sum())
    assert h.above == int((good >= 0.8).sum())
    inside = good[(good >= -0.8) & (good < 0.8)]
    ref, _ = np.histogram(inside, bins=4, range=(-0.8, 0.8))
    assert h.counts == tuple(int(c) for c in ref)
    low, high = h.quantile_bounds(0.5)
    assert low <= 0.0 <= high


def test_threads_with_merge() -> None:
    """Given four threads, when the statistics are merged, then they equal one call."""
    x = _x()
    parts = []
    lock = threading.Lock()

    def work(k: int) -> None:
        start = k * 1000
        _v, _s, st = pyrmathspecial.call_array(
            "erf",
            [x[start : start + 1000]],
            summary=True,
            first_row=start,
            values=False,
        )
        with lock:
            parts.append((k, st))

    threads = [threading.Thread(target=work, args=(k,)) for k in range(4)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()
    parts.sort(key=operator.itemgetter(0))
    joined = parts[0][1]
    for _k, st in parts[1:]:
        joined.merge(st)
    one = pyrmathspecial.call_array("erf", [x], summary=True, values=False)[2].summary
    s = joined.summary
    assert (s.count, s.failed, s.min, s.max, s.min_row, s.max_row) == (
        one.count,
        one.failed,
        one.min,
        one.max,
        one.min_row,
        one.max_row,
    )
    assert math.isclose(s.mean, one.mean, rel_tol=_TOL, abs_tol=_TOL)
    assert math.isclose(s.std_dev, one.std_dev, rel_tol=_TOL)


def test_guide_example_and_facts() -> None:
    """Given the guide, when its Python statistics example runs, then it passes; the facts have it."""
    root = Path(__file__).resolve().parents[2]
    guide = (root / "docs" / "guide" / "bulk-data.md").read_text(encoding="utf-8")
    section = guide.split("### Python", 1)[1].split("### What the statistics mean", 1)[0]
    block = re.search(r"```python\n(.*?)```", section, re.DOTALL)
    assert block is not None
    exec(compile(block.group(1), "bulk-data.md", "exec"), {})
    facts = (root / "docs" / "bulk-facts.json").read_text(encoding="utf-8")
    assert '"statistics"' in facts
