#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Prove the import of the package does not turn the GIL on again."""

import json
import os
import subprocess
import sys
import sysconfig
from pathlib import Path

from .gil_probe import states_fit

_PROBE = Path(__file__).with_name("gil_probe.py")


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state does not change."""
    done = subprocess.run(
        [sys.executable, str(_PROBE)],
        capture_output=True,
        text=True,
        check=True,
        env=os.environ,
        timeout=60,
    )
    pair = tuple(json.loads(done.stdout))
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert states_fit(pair, free_threaded=free), pair


def test_compare_rejects_a_wrong_pair() -> None:
    """Given a changed or an enabled pair, when compared, then the answer is False."""
    assert states_fit((True, True), free_threaded=False)
    assert not states_fit((False, True), free_threaded=False)
    assert not states_fit((True, True), free_threaded=True)
    assert not states_fit((False, True), free_threaded=True)
    assert states_fit((False, False), free_threaded=True)
