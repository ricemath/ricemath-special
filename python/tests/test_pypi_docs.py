#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the documents that the PyPI sidebar links: their text, links and Python examples."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pytest

_ROOT = Path(__file__).resolve().parents[2]
_BASE = "https://github.com/ricemath/ricemath-special/blob/main/"
_INSTALL = "docs/python-install.md"
_WHEELS = "docs/python-wheels.md"
_NOTES = "docs/python-notes.md"
_DOCS = (_INSTALL, _WHEELS, _NOTES)
_FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def _read(name: str) -> str:
    return (_ROOT / name).read_text("utf-8")


def _require(text: str, needles: tuple[str, ...]) -> None:
    missing = [needle for needle in needles if needle not in text]
    if missing:
        pytest.fail(f"missing text: {missing}")


@pytest.mark.parametrize("name", _DOCS)
def test_document_has_title_valid_links_and_no_work_text(name: str) -> None:
    """Given a document, it has a title, its relative links exist and it has no work text."""
    text = _read(name)
    if not text.startswith("# "):
        pytest.fail("first line must be a title")
    for link in re.findall(r"\]\(([^)]*)\)", text):
        target = link.split("#")[0]
        if "://" not in link and target and not ((_ROOT / name).parent / target).is_file():
            pytest.fail(f"broken link: {link}")
    found = [word for word in _FORBIDDEN if word in text]
    if found:
        pytest.fail(f"forbidden text: {found}")


def test_install_guide() -> None:
    """Given the install guide, it has the install, environment, build and library facts."""
    _require(
        _read(_INSTALL),
        (
            "pip install pyrmathspecial",
            "CPython 3.11",
            "cp311-abi3",
            ". .venv/bin/activate",
            ".venv\\Scripts\\Activate.ps1",
            "maturin build --release --locked",
            "RICEMATH_SPECIAL_LIB",
            "LibraryNotFoundError",
            "pip uninstall pyrmathspecial",
        ),
    )


def test_wheel_table_lists_each_workflow_platform() -> None:
    """Given wheels.yml, the table has one row with the tag for each matrix entry."""
    names = re.findall(r"name: ([a-z0-9_-]+),", _read(".github/workflows/wheels.yml"))
    text = _read(_WHEELS)
    rows = [line for line in text.splitlines() if line.endswith(("| yes |", "| no |"))]
    if not names or len(rows) != len(names):
        pytest.fail(f"{len(rows)} table rows for {len(names)} workflow platforms")
    for name in names:
        system, cpu, *libc = name.split("-")
        tag = {"linux": "".join(libc), "macos": "macosx", "windows": "win"}[system]
        if not any(tag in row and cpu in row and "cp311-abi3" in row for row in rows):
            pytest.fail(f"no table row for {name}")
    _require(text, ("_native_pyo3", "_lib/", "ctypes", "py.typed", ".pyi", "py-v<version>"))


def test_notes_cover_the_python_topics() -> None:
    """Given the notes, they cover types, errors, threads, the backend and the Rust API."""
    _require(
        _read(_NOTES),
        (
            "## Number types",
            "## Exceptions",
            "## Threads and the GIL",
            "## pyo3 module or ctypes layer",
            "## Differences from the Rust API",
        ),
    )


def test_pyproject_urls_and_readme_links() -> None:
    """Given pyproject.toml and the readme, both link the documents with absolute URLs."""
    urls = tomllib.loads(_read("python/pyproject.toml"))["project"]["urls"]
    expected = (
        ("Install", _INSTALL),
        ("Wheels", _WHEELS),
        ("Python notes", _NOTES),
        ("Changelog", "CHANGELOG.md"),
    )
    for key, name in expected:
        if urls.get(key) != _BASE + name:
            pytest.fail(f"wrong project url {key}: {urls.get(key)}")
    _require(_read("python/README.md"), tuple(f"]({_BASE}{name})" for name in _DOCS))


@pytest.mark.parametrize("name", [_INSTALL, _NOTES])
def test_python_blocks_run(name: str, tmp_path: Path) -> None:
    """Given a document, each python block runs unless its first line is `# not run`."""
    blocks = re.findall(r"^```python\n(.*?)^```$", _read(name), re.MULTILINE | re.DOTALL)
    if not blocks:
        pytest.fail("no python block")
    for index, code in enumerate(blocks):
        if code.startswith("# not run\n"):
            continue
        script = tmp_path / f"block_{index}.py"
        script.write_text(code)
        with contextlib.redirect_stdout(io.StringIO()):
            runpy.run_path(str(script), run_name="__main__")
