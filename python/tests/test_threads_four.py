#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Prove four threads give the serial bits, and that the import keeps the GIL off."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
from test_replay import read_fixture_rows
from test_threads import _outcome

_THREADS = 4


def test_four_threads_match_one_thread() -> None:
    """Given all fixture rows, four threads give the same bits as one thread."""
    rows, _ = read_fixture_rows()
    serial = [_outcome(row) for row in rows]

    def replay(worker: int) -> list[object]:
        return [_outcome(rows[index]) for index in range(worker, len(rows), _THREADS)]

    with ThreadPoolExecutor(max_workers=_THREADS) as pool:
        parts = list(pool.map(replay, range(_THREADS)))
    for worker, part in enumerate(parts):
        if part != serial[worker::_THREADS]:
            pytest.fail(f"thread {worker} differs from the serial run")


@pytest.mark.skipif(not hasattr(sys, "_is_gil_enabled"), reason="no sys._is_gil_enabled")
def test_import_keeps_the_gil_off() -> None:
    """Given the GIL is off before the import, it is still off after it."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            "import sys; b = sys._is_gil_enabled(); import pyrmathspecial; print(b, sys._is_gil_enabled())",
        ],
        capture_output=True,
        text=True,
        check=True,
        timeout=20,
    )
    before, after = result.stdout.split()
    if before == "True":
        pytest.skip("this Python runs with the GIL")
    if after != "False":
        pytest.fail("the import turned the GIL on")
