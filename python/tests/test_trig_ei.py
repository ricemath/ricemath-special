#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the reference files of tests/data for the Fresnel, trig integral and Ei functions."""

import math
from pathlib import Path

import pyrmathspecial as special
import pytest

_DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
_EPS = 2.0**-52
_REL = 1e-15
_ZERO_SLACK = 2e-16
_SUBNORMAL = 2.3e-308
_MIN_TRIG_ROWS = 3000
_MIN_EI_ROWS = 1000
_FRESNEL_S1 = 0.4382591473903548
_FRESNEL_C1 = 0.7798934003768228


def _lines(name: str) -> list[list[str]]:
    text = (_DATA / name).read_text(encoding="utf-8")
    return [x.split("\t") for x in text.splitlines() if not x.startswith("#")]


def test_fresnel_trig_rows() -> None:
    """When each row is replayed, then the result is within 1e-15 relative (2e-16 at a zero)."""
    count = 0
    for name, x_text, value, zero in _lines("fresnel_trig/fresnel_trig.tsv")[1:]:
        got = getattr(special, name)(float(x_text))
        wants = [float(v) for v in value.split(",")]
        gots = list(got) if isinstance(got, tuple) else [got]
        if len(gots) != len(wants):
            pytest.fail(f"{name}: wrong result length")
        slack = _ZERO_SLACK if zero == "z" else 0.0
        for g, w in zip(gots, wants, strict=True):
            floor = 1e-300 if abs(w) < _SUBNORMAL else 0.0
            if abs(g - w) > _REL * abs(w) + slack + floor:
                pytest.fail(f"{name}({x_text}): {g!r} != {w!r}")
        count += 1
    if count < _MIN_TRIG_ROWS:
        pytest.fail("too few rows")


def test_ei_rows() -> None:
    """When each row is replayed, then the value or the error class matches."""
    count = 0
    for name, x_text, error, o, _peer, scale, k in _lines("ei/ei.tsv")[1:]:
        function = getattr(special, name)
        x = float(x_text)
        if error == "-":
            if abs(function(x) - float(o)) / float(scale) > float(k) * _EPS:
                pytest.fail(f"{name}({x_text})")
        elif error == "-inf":
            if function(x) != -math.inf:
                pytest.fail(f"{name}({x_text}) is not -inf")
        elif error == "NoValue":
            with pytest.raises(special.NoValueError):
                function(x)
        else:
            with pytest.raises(special.InvalidInputError):
                function(x)
        count += 1
    if count < _MIN_EI_ROWS:
        pytest.fail("too few rows")


def test_invalid_input_and_pair_shape() -> None:
    """When the input is not valid, then the error is raised; a pair is a 2-tuple."""
    with pytest.raises(special.InvalidInputError):
        special.fresnel_c(math.nan)
    with pytest.raises(special.InvalidInputError):
        special.sin_cos_integral(-1.0)
    s, c = special.fresnel(1.0)
    if abs(s - _FRESNEL_S1) > _REL or abs(c - _FRESNEL_C1) > _REL:
        pytest.fail("fresnel(1.0)")
    if not isinstance(special.sin_cos_integral_f32(1.0), tuple):
        pytest.fail("pair is not a tuple")
