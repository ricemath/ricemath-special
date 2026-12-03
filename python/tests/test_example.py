#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the documented Python example and complete public API table."""

import os
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_special as special

_ROOT = Path(__file__).resolve().parents[2]


def _expected(document: str, example: str) -> str:
    lines = document.splitlines()
    marker = lines.index(f"<!-- expected output of {example} -->")
    start = lines.index("```text", marker + 1) + 1
    end = lines.index("```", start)
    output = "\n".join(lines[start:end]) + "\n"
    if not output.strip():
        pytest.fail("expected output must not be empty")
    return output


def test_example_matches_python_and_c_documentation() -> None:
    """Given the example, its output equals both documented output blocks."""
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=_ROOT,
        env=os.environ.copy(),
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    expected = _expected((_ROOT / "docs/python.md").read_text(), "python/examples/example.py")
    if result.stdout != expected:
        pytest.fail(f"example output differs: {result.stdout!r} != {expected!r}")
    c_expected = _expected((_ROOT / "docs/c-api.md").read_text(), "capi/examples/example.c")
    if expected != c_expected:
        pytest.fail("Python and C example output blocks differ")


def test_document_has_sections_and_every_public_name() -> None:
    """Given the guide, required sections and all exports appear in its API tables."""
    document = (_ROOT / "docs/python.md").read_text()
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        if f"## {section}\n" not in document:
            pytest.fail(f"missing section: {section}")
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    tables = "\n".join(line for line in api.splitlines() if line.startswith("|"))
    for name in vars(special)["__all__"]:
        if f"`{name}`" not in tables:
            pytest.fail(f"missing public API table entry: {name}")
