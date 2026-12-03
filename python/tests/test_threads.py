#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Prove concurrent calls preserve serial bits and per-call error details."""

import struct
from concurrent.futures import ThreadPoolExecutor
from threading import Barrier
from time import monotonic

import pytest
import ricemath_special as special
from test_replay import FUNCTIONS, FixtureRow, compare_row, read_fixture_rows


_MAX_SECONDS = 20


def _outcome(row: FixtureRow) -> bytes | tuple[type[special.SpecialError], int, str]:
    arguments = [
        struct.unpack("<d", int(bits, 16).to_bytes(8, "little"))[0]
        for bits in row.arguments.split(",")
    ]
    function = FUNCTIONS[row.name][row.precision == "f32"]
    try:
        return struct.pack("<d", function(*arguments))
    except special.SpecialError as error:
        return type(error), error.code, error.name


def test_threaded_fixture_replay() -> None:
    """Given all fixture calls, eight threads repeat serial outcomes four times."""
    start = monotonic()
    rows, _ = read_fixture_rows()
    serial = []
    for row in rows:
        compare_row(row)
        serial.append(_outcome(row))

    def replay(worker: int) -> None:
        for _ in range(4):
            for index in range(worker, len(rows), 8):
                row = rows[index]
                compare_row(row)
                if _outcome(row) != serial[index]:
                    pytest.fail(f"serial difference: {row.precision} {row.name} {row.row_id}")

    # docs/c-api.md, Thread rule: the C library has no state. Each call owns its
    # ErrorDetail, and ctypes releases the Python lock during the C call.
    with ThreadPoolExecutor(max_workers=8) as pool:
        list(pool.map(replay, range(8)))
    if monotonic() - start >= _MAX_SECONDS:
        pytest.fail("thread replay exceeded 20 seconds")


def test_failing_calls_keep_their_own_details() -> None:
    """Given simultaneous distinct failures, each keeps its own code and name."""
    barrier = Barrier(2, timeout=5)

    def fail(position: int) -> None:
        arguments = (-1.0, 1.5) if position == 0 else (2.5, float("nan"))
        name = "a" if position == 0 else "x"
        code = 1 + 256 * (position + 1)
        for _ in range(200):
            barrier.wait()
            with pytest.raises(special.InvalidInputError) as raised:
                special.gamma_p(*arguments)
            if (raised.value.code, raised.value.name) != (code, name):
                pytest.fail("concurrent error detail belongs to another call")

    with ThreadPoolExecutor(max_workers=2) as pool:
        list(pool.map(fail, range(2)))
