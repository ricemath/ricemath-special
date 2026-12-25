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


def _replay(file: str, suffix: str, eps: float, tiny: float) -> int:
    rows = 0
    lines = [
        x for x in (_DATA / file).read_text().splitlines() if not x.startswith("#")
    ][1:]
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
            assert math.isnan(got), line
        elif not math.isfinite(want) or math.isinf(got):
            assert got == want, line
        else:
            scale = (
                max(abs(v) for v in args)
                if name in {"logsumexp", "logaddexp", "logsubexp"}
                else 0.0
            )
            assert abs(got - want) <= 2 * eps * abs(want) + tiny * eps + eps * scale, (
                line
            )
    return rows


def test_replay_f64() -> None:
    """Given stable.dat, every row agrees within the tolerance of tests/stable.rs."""
    assert _replay("stable.dat", "", *_F64) >= 3000


def test_replay_f32() -> None:
    """Given stable_f32.dat, every row agrees within the tolerance of tests/stable.rs."""
    assert _replay("stable_f32.dat", "_f32", *_F32) >= 2000


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_invalid_input(suffix: str) -> None:
    """Given p = 2, logit raises InvalidInputError with the argument name."""
    with pytest.raises(special.InvalidInputError) as caught:
        getattr(special, "logit" + suffix)(2.0)
    assert caught.value.name == "p"


def test_logsumexp_sequences_and_weighted() -> None:
    """Given a tuple, a generator or an array, logsumexp gives ln 2; weights give the sign."""
    assert abs(special.logsumexp((0.0, 0.0)) - math.log(2)) < 1e-15
    assert abs(special.logsumexp(x for x in (0.0, 0.0)) - math.log(2)) < 1e-15
    assert special.logsumexp([]) == -math.inf
    value, sign = special.logsumexp_weighted([0.0, 0.0], [1.0, -3.0])
    assert abs(value - math.log(2)) < 1e-15
    assert sign == -1.0
    with pytest.raises(ValueError, match="values"):
        special.logsumexp_weighted([0.0], [1.0, 2.0])
    numpy = pytest.importorskip("numpy")
    array = numpy.zeros(2)
    assert abs(special.logsumexp(array) - math.log(2)) < 1e-15
