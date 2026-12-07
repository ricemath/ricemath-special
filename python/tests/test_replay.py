#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay every Rust fixture result through the public Python functions."""

import importlib
import os
import struct
from collections import Counter
from collections.abc import Callable
from pathlib import Path
from types import ModuleType
from typing import NamedTuple

import pyrmspecial as special
import pytest

_FUNCTION_COUNT = 21

_NAMES = (
        "gamma",
        "ln_gamma",
        "gamma_sign",
        "digamma",
        "trigamma",
        "beta",
        "ln_beta",
        "gamma_ratio",
        "pochhammer",
        "erf",
        "erfc",
        "erfcx",
        "erf_inv",
        "erfc_inv",
        "dawson",
        "gamma_p",
        "gamma_q",
        "gamma_p_inv",
        "gamma_q_inv",
        "beta_inc",
    "beta_inc_inv",
)
FUNCTIONS: dict[str, tuple[Callable[..., float], Callable[..., float]]] = {
    name: (getattr(special, name), getattr(special, name + "_f32")) for name in _NAMES
}


def backend(name: str) -> ModuleType:
    """Return the module with the functions and error classes of one backend.

    "ctypes" is the ctypes layer; "pyo3" is pyrmspecial._native_pyo3, which is skipped when it is
    not importable unless RICEMATH_SPECIAL_REQUIRE_PYO3=1 (the gate's wheel step) makes it a failure.
    """
    if name == "ctypes":
        merged = ModuleType("ctypes_backend")
        for part in ("_errors", "_functions"):
            vars(merged).update(vars(importlib.import_module("pyrmspecial." + part)))
        return merged
    try:
        return importlib.import_module("pyrmspecial._native_pyo3")
    except ImportError as error:
        if os.environ.get("RICEMATH_SPECIAL_REQUIRE_PYO3") == "1":
            pytest.fail(f"pyrmspecial._native_pyo3 is required: {error}")
        pytest.skip("pyrmspecial._native_pyo3 is not importable")


class FixtureRow(NamedTuple):
    """One Rust result, with arguments and result encoded as f64 bits."""

    precision: str
    name: str
    row_id: str
    arguments: str
    code: str
    result: str
    field: str


def read_fixture_rows() -> tuple[list[FixtureRow], int]:
    """Read the gate's result file, requiring a single final END record."""
    path = os.environ.get("RICEMATH_SPECIAL_RESULTS")
    if not path:
        pytest.fail("RICEMATH_SPECIAL_RESULTS must name the Rust fixture results file")
    rows = []
    end = None
    for number, line in enumerate(Path(path).read_text(encoding="utf-8").splitlines(), 1):
        if end is not None:
            pytest.fail(f"record after END at line {number}")
        if line.startswith("END "):
            end = int(line.removeprefix("END "))
            continue
        fields = line.split("\t")
        if len(fields) != len(FixtureRow._fields) + 1 or fields[0] != "R":
            pytest.fail(f"invalid R record at line {number}")
        row = FixtureRow(*fields[1:])
        if row.precision not in {"f64", "f32"}:
            pytest.fail(f"unknown precision at line {number}: {row.precision}")
        rows.append(row)
    if end is None:
        pytest.fail("missing END record")
    return rows, end


def _equal(actual: object, expected: object, label: str) -> None:
    if actual != expected:
        pytest.fail(f"{label}: {actual!r} != {expected!r}")


def compare_row(row: FixtureRow, module: ModuleType = special) -> None:
    """Require equal bits or equal error code, class, and invalid-input field.

    The functions and error classes come from ``module``: the public package by default, or one
    backend. This helper is also available to the threaded replay tests.
    """
    function = getattr(module, row.name + ("_f32" if row.precision == "f32" else ""))
    arguments = [
        struct.unpack("<d", int(bits, 16).to_bytes(8, "little"))[0]
        for bits in row.arguments.split(",")
    ]
    code = int(row.code)
    if code:
        error_class = {
            1: module.InvalidInputError,
            2: module.NoValueError,
            3: module.NoConvergenceError,
        }[code & 0xFF]
        with pytest.raises(error_class) as raised:
            function(*arguments)
        error = raised.value
        _equal(error.code, code, "error code")
        _equal(type(error), error_class, "error class")
        if code & 0xFF == 1:
            field = "" if row.field == "-" else row.field
            _equal(error.name, field, "invalid-input field")
    else:
        result = function(*arguments)
        actual = int.from_bytes(struct.pack("<d", result), "little")
        expected = int(row.result, 16)
        _equal(f"{actual:016x}", f"{expected:016x}", "result bits")


@pytest.mark.parametrize("backend_name", ["package", "ctypes", "pyo3"])
def test_fixture_rows_replay(backend_name: str) -> None:
    """Given every Rust result, each backend returns equal bits or the same error (f64 and f32)."""
    module = special if backend_name == "package" else backend(backend_name)
    rows, _ = read_fixture_rows()
    differences = []
    for row in rows:
        try:
            compare_row(row, module)
        except (
            pytest.fail.Exception,
            module.SpecialError,
            KeyError,
            ValueError,
            TypeError,
            OverflowError,
            struct.error,
        ) as error:
            differences.append(f"{row.precision} {row.name} {row.row_id}: {error}")
    if differences:
        pytest.fail(f"{len(differences)} replay differences:\n" + "\n".join(differences[:10]))


def test_every_function_covered() -> None:
    """Given Rust results, every function and precision has all expected rows."""
    rows, end = read_fixture_rows()
    actual = (len(rows), end, Counter(row.precision for row in rows))
    expected = (7196, 7196, {"f64": 4057, "f32": 3139})
    if actual != expected:
        pytest.fail(f"fixture counts: {actual!r} != {expected!r}")
    for precision in ("f64", "f32"):
        seen = {row.name for row in rows if row.precision == precision}
        if len(FUNCTIONS) != _FUNCTION_COUNT or seen != set(FUNCTIONS):
            pytest.fail(f"{precision} function coverage: {seen!r} != {set(FUNCTIONS)!r}")


def test_results_variable_required(monkeypatch: pytest.MonkeyPatch) -> None:
    """Given an unset result path, reading fails and names the missing variable."""
    monkeypatch.delenv("RICEMATH_SPECIAL_RESULTS", raising=False)
    with pytest.raises(pytest.fail.Exception, match="RICEMATH_SPECIAL_RESULTS"):
        read_fixture_rows()


@pytest.mark.parametrize("precision", ["f64", "f32"])
@pytest.mark.parametrize("change", ["bits", "code", "field"])
def test_comparison_rejects_differences(precision: str, change: str) -> None:
    """Given a changed expected result, the shared comparison detects it."""
    rows, _ = read_fixture_rows()
    row = next(
        row
        for row in rows
        if row.precision == precision
        and (int(row.code) & 0xFF == 1 if change == "field" else row.code == "0")
    )
    if change == "bits":
        row = row._replace(result=f"{int(row.result, 16) ^ 1:016x}")
    elif change == "code":
        row = row._replace(code="2")
    else:
        row = row._replace(field="wrong_field")
    with pytest.raises(pytest.fail.Exception):
        compare_row(row)
