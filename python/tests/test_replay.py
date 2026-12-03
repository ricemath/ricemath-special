#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Replay every Rust fixture result through the public Python functions."""

import os
from collections import Counter
from collections.abc import Callable
from pathlib import Path
from typing import NamedTuple

import pytest
import ricemath_special as special

FUNCTIONS: dict[str, tuple[Callable[..., float], Callable[..., float]]] = {}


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
        if len(fields) != 8 or fields[0] != "R":
            pytest.fail(f"invalid R record at line {number}")
        row = FixtureRow(*fields[1:])
        if row.precision not in {"f64", "f32"}:
            pytest.fail(f"unknown precision at line {number}: {row.precision}")
        rows.append(row)
    if end is None:
        pytest.fail("missing END record")
    return rows, end


def test_every_function_covered() -> None:
    """Given Rust results, every function and precision has all expected rows."""
    rows, end = read_fixture_rows()
    actual = (len(rows), end, Counter(row.precision for row in rows))
    expected = (7196, 7196, {"f64": 4057, "f32": 3139})
    if actual != expected:
        pytest.fail(f"fixture counts: {actual!r} != {expected!r}")
    for precision in ("f64", "f32"):
        seen = {row.name for row in rows if row.precision == precision}
        if len(FUNCTIONS) != 21 or seen != set(FUNCTIONS):
            pytest.fail(f"{precision} function coverage: {seen!r} != {set(FUNCTIONS)!r}")
