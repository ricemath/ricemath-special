#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay the Rust results for the Struve fixtures through the Python functions."""

import os
from collections import Counter
from pathlib import Path

import pyrmathspecial as special
import pytest

from .test_replay import FixtureRow, backend, compare_row

_NAMES = ("struve_h0", "struve_h1", "struve_l0", "struve_l1")
_ROWS_PER_FUNCTION = 38


def _rows() -> list[FixtureRow]:
    """Read the stream that `fixture_results --struve` writes."""
    path = os.environ.get("RICEMATH_SPECIAL_STRUVE_RESULTS")
    if not path:
        pytest.fail("RICEMATH_SPECIAL_STRUVE_RESULTS must name the Rust Struve results file")
    lines = Path(path).read_text(encoding="utf-8").splitlines()
    rows = [FixtureRow(*line.split("\t")[1:]) for line in lines if line.startswith("R\t")]
    if lines[-1] != f"END {len(rows)}":
        pytest.fail("missing or wrong END record")
    return rows


@pytest.mark.parametrize("backend_name", ["package", "ctypes", "pyo3"])
def test_struve_rows_replay(backend_name: str) -> None:
    """Given the Rust Struve results, each backend returns equal bits or the same error."""
    module = special if backend_name == "package" else backend(backend_name)
    differences = []
    for row in _rows():
        try:
            compare_row(row, module)
        except (pytest.fail.Exception, module.SpecialError) as error:
            differences.append(f"{row.precision} {row.name} {row.row_id}: {error}")
    if differences:
        pytest.fail(f"{len(differences)} differences:\n" + "\n".join(differences[:10]))


def test_struve_rows_cover_every_function() -> None:
    """Given the Rust Struve results, each function has rows in both precisions."""
    counts = Counter((row.precision, row.name) for row in _rows())
    expected = {(p, n): _ROWS_PER_FUNCTION for p in ("f64", "f32") for n in _NAMES}
    if counts != expected:
        pytest.fail(f"row counts: {counts!r}")


def test_struve_overflow_and_invalid_input() -> None:
    """Given a huge or non-finite point, the functions raise the documented errors."""
    with pytest.raises(special.NoValueError):
        special.struve_l0(800.0)
    with pytest.raises(special.InvalidInputError):
        special.struve_h0(float("nan"))
    with pytest.raises(special.InvalidInputError):
        special.struve_l1_f32(float("inf"))
