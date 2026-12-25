#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the reference files of tests/data for 1F1, U, 2F1, polylog and Fermi-Dirac."""

import math
from pathlib import Path

import pyrmathspecial as special
import pytest

_FULL = 6
_MIN_GAUSS = 1000
_MIN_KUMMER = 2000
_MIN_POLYLOG = 500
_NEEDS_FLAG = 4
_DATA = Path(__file__).resolve().parents[2] / "tests" / "data"


def _require(ok: object, message: object = "") -> None:
    if not ok:
        raise AssertionError(message)


def _close(got: float, want: float, tol: float) -> bool:
    return abs(got - want) <= tol * max(abs(want), 1e-300)


def _lines(path: str) -> list[str]:
    text = (_DATA / path).read_text(encoding="utf-8").splitlines()
    return [line for line in text if line and not line.startswith("#")]


def test_when_gauss_rows_replay_then_each_value_matches() -> None:
    """Test when gauss rows replay then each value matches."""
    checked = 0
    for line in _lines("hyp2f1/hyp2f1_core.tsv")[1:]:
        c = line.split("\t")
        args = [float(v) for v in c[1:5]]
        try:
            got = getattr(special, c[0])(*args)
        except special.NoValueError:
            continue
        _require(_close(got, float(c[5]), 1e-12), line)
        checked += 1
    _require(checked > _MIN_GAUSS)


def test_when_kummer_and_tricomi_rows_replay_then_each_value_matches() -> None:
    """Test when kummer and tricomi rows replay then each value matches."""
    checked = 0
    for path in ("hyp1f1/hyp1f1.tsv", "hyperu/hyperu.tsv"):
        for line in _lines(path):
            kind, points = line.split("\t", 1)
            if kind == "ln_hyp1f1":
                continue
            for point in points.split(";"):
                v = [float(f) for f in point.split(",")]
                if len(v) > _NEEDS_FLAG and v[4] != 0.0:
                    continue
                try:
                    got = getattr(special, kind)(v[0], v[1], v[2])
                except special.NoValueError:
                    continue
                _require(_close(got, v[3], 1e-12), (kind, point))
                checked += 1
    _require(checked > _MIN_KUMMER)


def test_when_polylog_rows_replay_then_each_value_matches() -> None:
    """Test when polylog rows replay then each value matches."""
    checked = 0
    for line in _lines("polylog/polylog.tsv")[1:]:
        c = line.split("\t")
        if len(c) < _FULL or c[3] != "-" or not hasattr(special, c[0]):
            continue
        try:
            named = c[0].startswith("fermi_dirac_")
            args = (float(c[2]),) if named else (float(c[1]), float(c[2]))
            got = getattr(special, c[0])(*args)
        except special.NoValueError:
            continue
        _require(_close(got, float(c[4]), float(c[5])), line)
        checked += 1
    _require(checked > _MIN_POLYLOG)


def test_when_input_is_invalid_then_the_error_class_is_raised() -> None:
    """Test when input is invalid then the error class is raised."""
    with pytest.raises(special.InvalidInputError):
        special.hyp1f1(math.nan, 1.0, 1.0)
    with pytest.raises(special.NoValueError):
        special.polylog(-1.5, -5.0)


def test_when_ln_hyp1f1_is_called_then_value_and_sign_return() -> None:
    """Test when ln hyp1f1 is called then value and sign return."""
    value, sign = special.ln_hyp1f1(1.0, 2.0, 3.0)
    _require(sign == 1.0)
    _require(_close(value, math.log(abs(special.hyp1f1(1.0, 2.0, 3.0))), 1e-13))
