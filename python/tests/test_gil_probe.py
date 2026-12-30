# Copyright (c) 2026 Kevin J. Rice
"""Prove the import of the package does not turn the GIL on again."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

import pytest

from .gil_probe import states_fit

_ROOT = Path(__file__).resolve().parents[2]


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state does not change."""
    done = subprocess.run(
        [sys.executable, "python/tests/gil_probe.py"],
        cwd=_ROOT,
        env=os.environ.copy(),
        capture_output=True,
        text=True,
        check=True,
        timeout=60,
    )
    pair = tuple(json.loads(done.stdout))
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    if not states_fit(pair, free_threaded=free):
        pytest.fail(f"the GIL state is not as expected: {pair}, free-threaded build: {free}")


def test_compare_rejects_a_wrong_pair() -> None:
    """Given a changed or an enabled pair, when compared, then the answer is False."""
    good = [((True, True), False), ((False, False), True)]
    bad = [((False, True), False), ((True, True), True), ((False, True), True)]
    if not all(states_fit(pair, free_threaded=free) for pair, free in good):
        pytest.fail("a good pair was rejected")
    if any(states_fit(pair, free_threaded=free) for pair, free in bad):
        pytest.fail("a wrong pair was accepted")
