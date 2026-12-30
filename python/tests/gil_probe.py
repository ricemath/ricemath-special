#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON.

Run it in a fresh process: `python3 python/tests/gil_probe.py` with PYTHONPATH set.
"""

import json
import sys


def gil_states() -> tuple[bool, bool]:
    """Return the GIL state before and after the import of the package."""
    check = getattr(sys, "_is_gil_enabled", lambda: True)
    before = bool(check())
    __import__("pyrmathspecial")
    return before, bool(check())


def states_fit(pair: tuple[bool, bool], *, free_threaded: bool) -> bool:
    """Return True when the import left the GIL as it was; both False on a free-threaded build."""
    if free_threaded:
        return pair == (False, False)
    return pair[0] == pair[1]


if __name__ == "__main__":
    print(json.dumps(gil_states()))
