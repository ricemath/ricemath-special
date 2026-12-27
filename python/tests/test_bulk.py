# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: S101, S603, PLR2004, INP001, SLF001, PT018, E501, RUF100
"""Given the bulk calls, verify bits, bad rows, the NumPy extra, four threads and the lock.

Plain pytest (this project has no pytest-bdd). Each test names its Given / When / Then criterion.
"""

import array
import math
import os
import subprocess
import sys
import threading
from collections.abc import Callable
from pathlib import Path

import pyrmathspecial
import pytest
from pyrmathspecial import _bulk, _functions

from .test_replay import backend

_SPECIAL = (0.0, -0.0, 1.0, -1.0, 0.5, math.nan, math.inf, -1e300, 1e-300, 2.5)
_ROOT = Path(__file__).resolve().parents[1]


def _column(seed: int, rows: int) -> list[float]:
    """Call arguments from a Weyl sequence, with special values on every fourth row."""
    step = (math.sqrt(5.0) - 1.0) / 2.0
    return [
        _SPECIAL[(k // 4 + seed) % len(_SPECIAL)]
        if k % 4 == 0
        else -5.0 + 45.0 * ((k * (seed + 3) * step) % 1.0)
        for k in range(rows)
    ]


def _arity(name: str) -> int:
    return int(_bulk.LIB.rm_special_function_arity(_bulk.function_id(name)))


def _run(
    call: Callable[..., int],
    name: str,
    rows: int = 61,
) -> tuple[array.array, array.array]:
    columns = [array.array("d", _column(j, rows)) for j in range(_arity(name))]
    out = array.array("d", [0.0] * rows)
    status = array.array("i", [0] * rows)
    code = call(name, columns, [out], status)
    assert code == 0, name
    return out, status


def _backends() -> list[Callable[..., int]]:
    calls = [_bulk._ctypes_call]
    try:
        native = backend("pyo3")
    except pytest.skip.Exception:
        return calls
    if hasattr(native, "bulk_call_batch"):
        calls.append(_bulk._pyo3_call)
    return calls


def _bits(values: array.array) -> list[int]:
    return [int.from_bytes(array.array("d", [v]).tobytes(), "little") for v in values]


def test_every_function_has_the_bits_of_the_plain_call_in_both_forms() -> None:
    """Given every function of the table, when call_batch runs, then the bits equal the plain call."""
    names = _bulk.function_names()
    assert len(names) == _bulk.LIB.rm_special_function_count() > 0
    plain = {n: getattr(_functions, n) for n, *_ in _functions.TABLE if n in names}
    assert plain
    reference = {name: _run(_bulk._ctypes_call, name) for name in names}
    for call in _backends():
        for name in names:
            out, status = _run(call, name)
            assert _bits(out) == _bits(reference[name][0]), name
            assert list(status) == list(reference[name][1]), name
    for name, function in plain.items():
        columns = [_column(j, 61) for j in range(_arity(name))]
        out, status = reference[name]
        for k in range(61):
            try:
                want = function(*(c[k] for c in columns))
            except (ValueError, ArithmeticError):
                assert math.isnan(out[k]) and status[k] != 0, (name, k)
            else:
                assert _bits(array.array("d", [want])) == _bits(
                    array.array("d", [out[k]]),
                ), name
                assert status[k] == 0, (name, k)


def test_a_bad_row_gives_nan_and_a_status_and_the_others_are_unchanged() -> None:
    """Given a column with one bad row, then that row is NaN with a status, the rest unchanged."""
    clean = [0.1, 0.2, 0.3, 0.4]
    bad = [0.1, 0.2, math.nan, 0.4]
    for call in _backends():
        a, sa = _run_columns(call, [clean])
        b, sb = _run_columns(call, [bad])
        assert math.isnan(b[2]) and sb[2] != 0
        assert [_bits(a)[k] for k in (0, 1, 3)] == [_bits(b)[k] for k in (0, 1, 3)]
        assert [sb[k] for k in (0, 1, 3)] == [0, 0, 0]
        assert list(sa) == [0, 0, 0, 0]


def _run_columns(
    call: Callable[..., int],
    columns: list[list[float]],
) -> tuple[array.array, array.array]:
    rows = len(columns[0])
    out = array.array("d", [0.0] * rows)
    status = array.array("i", [0] * rows)
    assert call("erf", [array.array("d", c) for c in columns], [out], status) == 0
    return out, status


def test_a_wrong_call_is_found_before_a_write() -> None:
    """Given a wrong column count, when the call runs, then it fails and nothing is written."""
    for call in _backends():
        out = array.array("d", [9.0] * 3)
        status = array.array("i", [9] * 3)
        two = [array.array("d", [0.5] * 3)] * 2
        assert call("erf", two, [out], status) != 0
        assert list(out) == [9.0] * 3 and list(status) == [9] * 3
    with pytest.raises(KeyError):
        _bulk.function_id("no_such_function")


def test_without_numpy_call_batch_works_and_call_array_names_the_extra() -> None:
    """Given Python without NumPy, then call_batch works and call_array raises ImportError."""
    script = (
        "import sys; sys.modules['numpy'] = None\n"
        "import array, pyrmathspecial as p\n"
        "x = array.array('d', [0.5]); o = array.array('d', [0.0]); s = array.array('i', [9])\n"
        "p.call_batch('erf', [x], [o], s)\n"
        "assert s[0] == 0 and 0.5 < o[0] < 0.6\n"
        "try:\n    p.call_array('erf', [[0.5]])\nexcept ImportError as e:\n"
        "    assert 'numpy' in str(e) and 'pyrmathspecial[numpy]' in str(e)\n"
        "else:\n    raise SystemExit('no ImportError')\n"
    )
    env = os.environ | {"PYTHONPATH": os.pathsep.join([str(_ROOT), *sys.path[:1]])}
    done = subprocess.run(
        [sys.executable, "-c", script],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert done.returncode == 0, done.stderr


def test_call_array_takes_lists_numpy_arrays_and_pandas_columns() -> None:
    """Given lists, NumPy arrays and pandas columns, then call_array gives the same values."""
    np = pytest.importorskip("numpy")
    values = _column(0, 40)
    want, want_status = pyrmathspecial.call_array("erf", [values])
    inputs = [np.array(values), array.array("d", values)]
    try:
        pd = pytest.importorskip("pandas")
    except pytest.skip.Exception:
        pd = None
    if pd is not None:
        inputs.append(pd.Series(values))
    for item in inputs:
        got, status = pyrmathspecial.call_array("erf", [item])
        assert got.tobytes() == want.tobytes()
        assert status.tolist() == want_status.tolist()
    assert want.dtype == np.float64 and want_status.dtype == np.int32
    assert [pyrmathspecial.erf(v) for v in values if math.isfinite(v)][:3]


def test_four_parts_on_four_threads_equal_one_call() -> None:
    """Given the rows cut into four parts on four threads, then the join equals one call."""
    rows = 4000
    columns = [array.array("d", _column(j, rows)) for j in range(_arity("gamma_p"))]
    for call in _backends():
        whole = array.array("d", [0.0] * rows)
        whole_status = array.array("i", [0] * rows)
        call("gamma_p", columns, [whole], whole_status)
        out = array.array("d", [0.0] * rows)
        status = array.array("i", [0] * rows)

        def part(
            p: int,
            call: Callable[..., int] = call,
            out: array.array = out,
            status: array.array = status,
        ) -> None:
            lo, hi = p * 1000, (p + 1) * 1000
            view_out, view_status = memoryview(out)[lo:hi], memoryview(status)[lo:hi]
            ins = [memoryview(c)[lo:hi] for c in columns]
            assert call("gamma_p", ins, [view_out], view_status) == 0

        threads = [threading.Thread(target=part, args=(p,)) for p in range(4)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        assert _bits(out) == _bits(whole)
        assert list(status) == list(whole_status)


def test_another_thread_runs_during_a_long_call() -> None:
    """Given a long call in one thread, then another thread is not blocked (the lock is free)."""
    rows = 3_000_000
    columns = [array.array("d", [0.3 + (k % 50) * 0.2 for k in range(rows)]) for _ in range(2)]
    for call in _backends():
        out = array.array("d", [0.0] * rows)
        status = array.array("i", [0] * rows)
        started, done = threading.Event(), threading.Event()
        counted = []

        def work(
            call: Callable[..., int] = call,
            out: array.array = out,
            status: array.array = status,
            started: threading.Event = started,
            done: threading.Event = done,
        ) -> None:
            started.set()
            call("gamma_p", columns, [out], status)
            done.set()

        worker = threading.Thread(target=work)
        worker.start()
        started.wait()
        count = 0
        while not done.is_set():
            count += 1
            if count % 1000 == 0:
                counted.append(count)
        worker.join()
        assert count > 1000, "the other thread was blocked during the call"
