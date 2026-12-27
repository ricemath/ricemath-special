# Copyright (c) 2026 Kevin J. Rice
<<<<<<< HEAD
# ruff: noqa: INP001, RUF100
=======
>>>>>>> 0356db24b13373358c17de4c48119e77ad5cd615
"""Given the reference files of tests/data for the Bessel functions of real order and the zeros."""

import math
from pathlib import Path

import pyrmathspecial as special
import pytest

_DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
_MIN_VALUES = 800
_MIN_ZEROS = 3000
_MIN_JY = 450
_WHOLE = 1e-12
_TINY = 1e-15
_MIN_REFUSED = 100
_ULP = 4.0 * 2.220446049250313e-16
_SCALAR = ("bessel_j_nu", "bessel_y_nu", "bessel_i_nu", "bessel_k_nu")


def _require(ok: object, message: object = "") -> None:
    if not ok:
        raise AssertionError(message)


def _rows(path: str) -> list[list[str]]:
    text = (_DATA / path).read_text(encoding="utf-8").splitlines()
    return [line.split("\t") for line in text if line and not line.startswith(("#", "function\t"))]


def _bound(nu: float, x: float) -> float:
    if abs(nu - round(nu)) < _WHOLE:
        return 1e-14
    if abs(nu) >= 1.0 and 0.5 * abs(nu) <= x <= 2.0 * abs(nu):
        return 1e-13
    return 2.2e-15


def _near(got: float, want: float, bound: float) -> bool:
    return abs(got - want) <= bound * abs(want) or abs(got - want) <= _TINY


def test_when_ik_rows_replay_then_each_value_matches() -> None:
    """Test when ik rows replay then each value matches."""
    checked = 0
    for row in _rows("bessel_real/ik.tsv"):
        name, nu, x = row[0], float(row[1]), float(row[2])
        if name == "bessel_ik_nu":
            continue
        column = (2 if name.endswith("scaled") else 0) + int("bessel_k" in name)
        if row[3 + column] == "-":
            continue
        want = float(row[3 + column])
        got = getattr(special, name)(nu, x)
        _require(_near(got, want, 1e-13), row)
        checked += 1
    _require(checked >= _MIN_VALUES, checked)


def test_when_jy_rows_replay_then_each_value_matches_and_pairs_agree() -> None:
    """Test when jy rows replay then each value matches and the pair equals the singles."""
    checked = refused = 0
    for row in _rows("bessel_real/jy.tsv"):
        name, nu, x = row[0], float(row[1]), float(row[2])
        if name not in _SCALAR[:2] or row[3] == "-":
            continue
        want = float(row[3 if name == "bessel_j_nu" else 4])
        try:
            got = getattr(special, name)(nu, x)
        except special.SpecialError:
            refused += 1  # a refusal is an error, never a NaN
            continue
        _require(_near(got, want, _bound(nu, x)), row)
        checked += 1
    _require(checked >= _MIN_JY, checked)
    _require(refused >= _MIN_REFUSED, refused)
    j, y = special.bessel_jy_nu(0.5, 2.0)
    _require(j == special.bessel_j_nu(0.5, 2.0) and y == special.bessel_y_nu(0.5, 2.0))
    i, k = special.bessel_ik_nu(0.5, 2.0)
    _require(i == special.bessel_i_nu(0.5, 2.0) and k == special.bessel_k_nu(0.5, 2.0))


def test_when_zero_rows_replay_then_each_zero_is_within_four_ulp() -> None:
    """Test when zero rows replay then each zero is within four ulp."""
    checked = 0
    for row in _rows("bessel_zeros/zeros.tsv"):
        want = float(row[3])
        n, k = int(row[1]), int(row[2])
        if row[0] == "bessel_j_zeros":
            got = special.bessel_j_zeros(n, k)[k - 1]
        else:
            got = getattr(special, row[0])(n, k)
        _require(abs(got - want) <= _ULP * want, row)
        checked += 1
    _require(checked >= _MIN_ZEROS, checked)
    _require(
        special.bessel_j_zeros(0, 3) == [special.bessel_j_zero(0, k) for k in (1, 2, 3)],
    )


def test_when_f32_is_called_then_it_agrees_with_f64() -> None:
    """Test when f32 is called then it agrees with f64 to single precision."""
    single, double = special.bessel_j_nu_f32(0.5, 2.0), special.bessel_j_nu(0.5, 2.0)
    _require(math.isclose(single, double, rel_tol=1e-5))
    _require(
        math.isclose(
            special.bessel_j_zero_f32(0, 1),
            special.bessel_j_zero(0, 1),
            rel_tol=1e-6,
        ),
    )


def test_when_input_is_invalid_then_the_usual_error_is_raised() -> None:
    """Test when input is invalid then InvalidInputError is raised."""
    with pytest.raises(special.InvalidInputError):
        special.bessel_j_nu(0.5, math.nan)
    with pytest.raises(special.InvalidInputError):
        special.bessel_jy_nu(math.nan, 1.0)


def test_when_a_zero_is_not_supported_then_a_special_error_with_text_is_raised() -> None:
    """Test when a zero is not supported then an error with text is raised."""
    with pytest.raises(special.SpecialError, match="not supported"):
        special.bessel_j_zero(101, 1)
    with pytest.raises(OverflowError):
        special.bessel_j_zero(-1, 1)
