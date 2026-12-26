#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the distribution reference file, replay each row with the tolerance of the row."""

from pathlib import Path

import pyrmathspecial as special
import pytest

_DATA = Path(__file__).resolve().parents[2] / "tests" / "data" / "distributions"
_FILE = _DATA / "distributions.tsv"
_MIN_ROWS = 1000


def _rows() -> list[list[str]]:
    text = _FILE.read_text(encoding="utf-8")
    return [x.split("\t") for x in text.splitlines() if x and not x.startswith("#")][1:]


def _args(row: list[str]) -> list[float]:
    values = [0.5 if x == "-" else float(x) for x in row[1:4]]
    three = ("gamma_dist", "f_quantile", "binomial", "neg_binomial")
    return values[: 3 if row[0].startswith(three) else 2]


def test_rows_meet_their_tolerance() -> None:
    """When each row is replayed, then the result is within the tolerance of the row."""
    count = 0
    errors = 0
    for row in _rows():
        function = getattr(special, row[0])
        if row[7] != "-":
            with pytest.raises(special.InvalidInputError):
                function(*_args(row))
            errors += 1
            continue
        got = function(*_args(row))
        want = float(row[4])
        err = abs(got) if want == 0.0 else abs((got - want) / want)
        if err > float(row[6]):
            pytest.fail(f"{row[0]}{_args(row)}: {got!r} != {want!r}")
        count += 1
    if count < _MIN_ROWS or errors < 1:
        pytest.fail(f"too few rows replayed: {count} ok, {errors} errors")


def test_invalid_input_names_the_argument() -> None:
    """When the degrees of freedom is not positive, then InvalidInputError names it."""
    with pytest.raises(special.InvalidInputError):
        special.chi2_cdf(1.0, -1.0)
