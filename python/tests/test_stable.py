#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the reference files of tests/data, replay the stable helpers through the C library."""

import math
from pathlib import Path

import pyrmathspecial as special
import pytest

_DATA = Path(__file__).resolve().parents[2] / "tests" / "data"
_F64 = (2.0**-52, 2.0**-1022)
_F32 = (2.0**-23, 2.0**-126)
_ROWS_F64 = 3000
_ROWS_F32 = 2000
_TIGHT = 1e-15


def _check(ok: object, message: str) -> None:
    if not ok:
        pytest.fail(message)


def _replay(file: str, suffix: str, eps: float, tiny: float) -> int:
    rows = 0
    lines = [x for x in (_DATA / file).read_text().splitlines() if not x.startswith("#")][1:]
    for line in lines:
        name, raw, want_text = line.split("\t")
        args = [float(v) for v in raw.split(",")]
        function = getattr(special, name + suffix)
        rows += 1
        if want_text == "ERR":
            with pytest.raises(special.InvalidInputError):
                function(args) if name == "logsumexp" else function(*args)
            continue
        got = function(args) if name == "logsumexp" else function(*args)
        want = float(want_text)
        if math.isnan(want):
            _check(math.isnan(got), line)
        elif not math.isfinite(want) or math.isinf(got):
            _check(got == want, line)
        else:
            scale = (
                max(abs(v) for v in args)
                if name in {"logsumexp", "logaddexp", "logsubexp"}
                else 0.0
            )
            _check(abs(got - want) <= 2 * eps * abs(want) + tiny * eps + eps * scale, line)
    return rows


def test_replay_f64() -> None:
    """Given stable.dat, every row agrees within the tolerance of tests/stable.rs."""
    _check(_replay("stable.dat", "", *_F64) >= _ROWS_F64, "too few rows")


def test_replay_f32() -> None:
    """Given stable_f32.dat, every row agrees within the tolerance of tests/stable.rs."""
    _check(_replay("stable_f32.dat", "_f32", *_F32) >= _ROWS_F32, "too few rows")


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_invalid_input(suffix: str) -> None:
    """Given p = 2, logit raises InvalidInputError with the argument name."""
    with pytest.raises(special.InvalidInputError) as caught:
        getattr(special, "logit" + suffix)(2.0)
    _check(caught.value.name == "p", "argument name")


def test_logsumexp_sequences_and_weighted() -> None:
    """Given a tuple, a generator or an array, logsumexp gives ln 2; weights give the sign."""
    _check(abs(special.logsumexp((0.0, 0.0)) - math.log(2)) < _TIGHT, "tuple")
    _check(abs(special.logsumexp(x for x in (0.0, 0.0)) - math.log(2)) < _TIGHT, "generator")
    _check(special.logsumexp([]) == -math.inf, "empty")
    value, sign = special.logsumexp_weighted([0.0, 0.0], [1.0, -3.0])
    _check(abs(value - math.log(2)) < _TIGHT, "weighted value")
    _check(sign == -1.0, "weighted sign")
    with pytest.raises(ValueError, match="values"):
        special.logsumexp_weighted([0.0], [1.0, 2.0])
    array = pytest.importorskip("numpy").zeros(2)
    _check(abs(special.logsumexp(array) - math.log(2)) < _TIGHT, "array")
