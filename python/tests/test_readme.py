# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: INP001  # pytest collects this file from python/tests, which has no __init__.py.
"""Check the PyPI readme: its example output, its links and the pyproject readme key."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pytest

_PYTHON = Path(__file__).resolve().parents[1]
_README = _PYTHON / "README.md"
_DESCRIPTION_LIMIT = 120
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


def test_readme_example_prints_its_documented_output(tmp_path: Path) -> None:
    """Given the readme, the first python block prints the text block after it."""
    lines = _README.read_text().splitlines()
    code, end = _block(lines, "```python", 0)
    expected, _ = _block(lines, "```text", end)
    script = tmp_path / "readme_example.py"
    script.write_text(code)
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        runpy.run_path(str(script), run_name="__main__")
    if output.getvalue() != expected:
        pytest.fail(f"readme example output differs: {output.getvalue()!r} != {expected!r}")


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
    if len(project["description"]) > _DESCRIPTION_LIMIT:
        pytest.fail("description is longer than 120 characters")
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        if not project["urls"].get(key, "").startswith("https://"):
            pytest.fail(f"missing project url: {key}")
