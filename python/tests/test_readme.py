# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: INP001  (pytest collects python/tests/ as a folder of test files, not a package)
"""Check the PyPI readme: its example output, its links and the pyproject readme key."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

_PYTHON = Path(__file__).resolve().parents[1]
_README = _PYTHON / "README.md"
_FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")
_SECTIONS = (
    "## Install",
    "## Example",
    "## What you can calculate",
    "## Errors and number types",
    "## Accuracy",
    "## Rust core",
    "## Licence",
)


def _block(lines: list[str], fence: str, start: int) -> tuple[str, int]:
    """Return the text of the first block that opens with fence at or after start, and its end."""
    first = lines.index(fence, start) + 1
    end = lines.index("```", first)
    return "\n".join(lines[first:end]) + "\n", end


def test_readme_example_prints_its_documented_output() -> None:
    """Given the readme, the first python block prints the text block after it."""
    lines = _README.read_text().splitlines()
    code, end = _block(lines, "```python", 0)
    expected, _ = _block(lines, "```text", end)
    # The code is the readme of this repository, not outside input.
    result = subprocess.run(  # noqa: S603
        [sys.executable, "-c", code],
        cwd=_PYTHON.parent,
        env=os.environ.copy(),
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    if result.stdout != expected:
        pytest.fail(f"readme example output differs: {result.stdout!r} != {expected!r}")


def test_readme_has_sections_absolute_links_and_no_work_text() -> None:
    """Given the readme, it has the sections in order, absolute links and no forbidden text."""
    text = _README.read_text()
    if not text.startswith("# pyrmathspecial\n"):
        pytest.fail("first line must be # pyrmathspecial")
    if "pip install pyrmathspecial" not in text:
        pytest.fail("missing pip install command")
    positions = [text.find(f"\n{section}\n") for section in _SECTIONS]
    if -1 in positions or positions != sorted(positions):
        pytest.fail(f"sections missing or out of order: {positions}")
    for link in re.findall(r"\]\(([^)]*)\)", text):
        if not link.startswith("https://"):
            pytest.fail(f"link is not absolute: {link}")
    for word in _FORBIDDEN:
        if word in text:
            pytest.fail(f"forbidden text in readme: {word}")


def test_pyproject_uses_readme_file_and_project_urls() -> None:
    """Given pyproject.toml, the readme is README.md and the four project urls are present."""
    source = (_PYTHON / "pyproject.toml").read_text()
    if 'readme = "README.md"' not in source:
        pytest.fail('pyproject.toml must have readme = "README.md"')
    project = tomllib.loads(source)["project"]
    if project["readme"] != "README.md":
        pytest.fail("readme must be the file name, not inline text")
    if len(project["description"]) > 120:  # noqa: PLR2004 - the PyPI summary limit of the task
        pytest.fail("description is longer than 120 characters")
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        if not project["urls"].get(key, "").startswith("https://"):
            pytest.fail(f"missing project url: {key}")
