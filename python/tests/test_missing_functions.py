#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the reference files of tests/data."""

import math
import re
import struct
from collections.abc import Iterator
from pathlib import Path

import pyrmathspecial as special
import pytest
from pyrmathspecial import _functions

_DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
_ARITY = {name: len(arguments) for name, *arguments in _functions.TABLE}
_EPS = {"": 2.0**-52, "_f32": 2.0**-23}
_FILES = (
    "beta_distributions",
    "beta_inc_c",
    "binomial",
    "dilog",
    "erfi_normal",
    "expint",
    "normal_quantile",
    "polygamma_n",
    "zeta",
)
_ERRORS = {
    "InvalidInput": special.InvalidInputError,
    "NoValue": special.NoValueError,
    "NoConvergence": special.NoConvergenceError,
}


def _equal(actual: object, expected: object) -> None:
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def _rows(path: Path) -> Iterator[tuple[str, list[str], str, float, float]]:
    """Yield name, arguments, error class name ("" if none), expected, tolerance factor."""
    lines = [line for line in path.read_text().splitlines() if line and not line.startswith("#")]
    header = lines[0].split("\t") if lines[0].startswith("function\t") else None
    for line in lines[1:] if header else lines:
        fields = line.split("\t")
        name = fields[0]
        if header:
            first_error = header.index("error")
            args = fields[1:first_error]
            error = fields[first_error]
            expected, scale, factor = (fields[header.index(key)] for key in ("o", "scale", "k"))
            error = "" if error == "-" else error
        else:
            args = fields[1:-5]
            if len(args) == 1:
                args = args[0].split()
            expected, scale, factor, _, error = fields[-5:]
            error = "" if error == "-" else error
        if name not in _ARITY:
            continue
        if error:
            yield name, args, re.split("[_:]", error)[0], 0.0, 0.0
        elif expected != "-":
            yield name, args, "", float(expected), float(factor) * float(scale)


def _call(function: object, name: str, args: list[str]) -> float:
    values: list[object] = [float(a) for a in args[: _ARITY[name]]]
    if name in _functions.INTEGER_FIRST:
        values[0] = int(float(args[0]))
    return function(*values)  # type: ignore[operator]


def _reference_close(actual: float, expected: float, tolerance: float, suffix: str) -> bool:
    """Require exact f32 rounding below its normal range; otherwise use the row bound."""
    if suffix == "_f32" and abs(expected) < 2.0**-126:
        # Relative bounds vanish below the normal range. Check caller-type rounding
        # exactly instead of adding an absolute tolerance that could hide a bad tail.
        rounded = struct.unpack("f", struct.pack("f", expected))[0]
        return actual == rounded
    return abs(actual - expected) <= tolerance


def test_underflow_reference_rounding() -> None:
    """Given the tiny log-CDF row, accept rounded zero and reject a nonzero f32 result."""
    row = next(
        row
        for row in _rows(_DATA / "erfi_normal_f32.tsv")
        if row[0] == "ln_normal_cdf" and row[1] == ["26.0"]
    )
    _, _, _, expected, bound = row
    tolerance = bound * _EPS["_f32"]
    _equal(_reference_close(-0.0, expected, tolerance, "_f32"), expected=True)
    _equal(_reference_close(-(2.0**-149), expected, tolerance, "_f32"), expected=False)
    _equal(_reference_close(0.0, expected, tolerance, ""), expected=False)


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("stem", _FILES)
def test_reference_rows(stem: str, suffix: str) -> None:
    """Given a reference file."""
    path = _DATA / f"{stem}{suffix}.tsv"
    count = 0
    for name, args, error, expected, bound in _rows(path):
        function = getattr(special, name + suffix)
        if error:
            with pytest.raises(_ERRORS[error]):
                _call(function, name, args)
            continue
        actual = _call(function, name, args)
        tolerance = bound * _EPS[suffix]
        if not _reference_close(actual, expected, tolerance, suffix):
            pytest.fail(f"{name}{suffix}{args}: {actual!r} vs {expected!r}, tol {tolerance!r}")
        count += 1
    if count == 0:
        pytest.fail(f"no value rows in {path.name}")


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize(
    ("name", "args", "kind"),
    [
        ("beta_inc_c", (1.0, 1.0, 2.0), special.InvalidInputError),
        ("binomial", (2.0, 3.0), special.InvalidInputError),
        ("binomial_cdf", (1.0, 2.0, 2.0), special.InvalidInputError),
        ("dilog", (math.nan,), special.InvalidInputError),
        ("dirichlet_eta", (math.nan,), special.InvalidInputError),
        ("expint_e1", (-1.0,), special.InvalidInputError),
        ("expint_en", (2, -1.0), special.InvalidInputError),
        ("f_cdf", (0.0, 1.0, 1.0), special.InvalidInputError),
        ("f_sf", (0.0, 1.0, 1.0), special.InvalidInputError),
        ("hurwitz_zeta", (0.5, 1.0), special.InvalidInputError),
        ("ln_binomial", (2.0, 3.0), special.InvalidInputError),
        ("ln_erfc", (math.nan,), special.InvalidInputError),
        ("ln_normal_cdf", (math.nan,), special.InvalidInputError),
        ("ln_normal_quantile", (1.0,), special.InvalidInputError),
        ("ln_pochhammer", (-1.0, 1.0), special.InvalidInputError),
        ("normal_cdf", (math.nan,), special.InvalidInputError),
        ("normal_quantile", (2.0,), special.InvalidInputError),
        ("normal_quantile_upper", (-1.0,), special.InvalidInputError),
        ("polygamma", (1, math.nan), special.InvalidInputError),
        ("student_t_cdf", (0.0, 1.0), special.InvalidInputError),
        ("zeta", (math.nan,), special.InvalidInputError),
        ("zetac", (math.nan,), special.InvalidInputError),
    ],
)
def test_invalid_input(name: str, args: tuple[float, ...], kind: type, suffix: str) -> None:
    """Given one invalid input, each new function raises the error class of the C status."""
    with pytest.raises(kind):
        getattr(special, name + suffix)(*args)


def test_integer_order_range() -> None:
    """Given an order outside the unsigned 32-bit range, the call raises OverflowError."""
    with pytest.raises(OverflowError):
        special.polygamma(-1, 1.0)
    with pytest.raises(OverflowError):
        special.expint_en(2**32, 1.0)


class _Measured:
    def __init__(self, nominal: float, std_dev: float) -> None:
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other: float) -> float:
        return self.nominal - other


@pytest.mark.parametrize(
    ("name", "lead"),
    [("zeta", ()), ("expint_en", (2,)), ("polygamma", (1,)), ("binomial_cdf", (1.0, 5.0))],
)
def test_uncertain_forms(name: str, lead: tuple[float, ...]) -> None:
    """Given a measured last argument."""
    nominal = 0.4 if name == "binomial_cdf" else 3.0
    plain = getattr(special, name)(*lead, nominal)
    measured = _Measured(nominal, 0.0)
    _equal(getattr(special, name)(*lead, measured), plain)
    if lead:
        with pytest.raises(TypeError):
            getattr(special, name)(_Measured(lead[0], 0.1), *lead[1:], nominal)
    with pytest.raises(TypeError):
        getattr(special, name)(*lead, "text")
