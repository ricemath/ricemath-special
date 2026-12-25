# Copyright (c) 2026 Kevin J. Rice
"""Given the reference files of tests/data for the Fresnel, trig integral and Ei functions."""

import math
from pathlib import Path

import pyrmathspecial as special
import pytest

_DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
_EPS = 2.0**-52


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
        assert len(gots) == len(wants), name
        slack = 2e-16 if zero == "z" else 0.0
        for g, w in zip(gots, wants, strict=True):
            floor = 1e-300 if abs(w) < 2.3e-308 else 0.0
            assert abs(g - w) <= 1e-15 * abs(w) + slack + floor, (name, x_text, g, w)
        count += 1
    assert count >= 3000


def test_ei_rows() -> None:
    """When each row is replayed, then the value or the error class matches."""
    count = 0
    for name, x_text, error, o, _peer, scale, k in _lines("ei/ei.tsv")[1:]:
        function = getattr(special, name)
        x = float(x_text)
        if error == "-":
            assert abs(function(x) - float(o)) / float(scale) <= float(k) * _EPS, (name, x_text)
        elif error == "-inf":
            assert function(x) == -math.inf
        elif error == "NoValue":
            with pytest.raises(special.NoValueError):
                function(x)
        else:
            with pytest.raises(special.InvalidInputError):
                function(x)
        count += 1
    assert count >= 1000


def test_invalid_input_and_pair_shape() -> None:
    """When the input is not valid, then the error is raised; a pair is a 2-tuple."""
    with pytest.raises(special.InvalidInputError):
        special.fresnel_c(math.nan)
    with pytest.raises(special.InvalidInputError):
        special.sin_cos_integral(-1.0)
    s, c = special.fresnel(1.0)
    assert abs(s - 0.4382591473903548) < 1e-15
    assert abs(c - 0.7798934003768228) < 1e-15
    assert isinstance(special.sin_cos_integral_f32(1.0), tuple)
