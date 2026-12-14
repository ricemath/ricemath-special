#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI readme: sections, function sections, examples, links and the pyproject keys."""

import ast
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
_FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3")
_SECTIONS = (
    "## Install",
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Number types",
    "## Accuracy",
    "## Release notes",
    "## Help",
)
_FIELDS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")
_BLOCK = re.compile(r"^( *)```(\w+)\n(.*?)^\1```$", re.MULTILINE | re.DOTALL)


def _blocks(text: str) -> list[tuple[str, str]]:
    """Return (language, code) for each fenced block, without the indent of a list item."""
    found = []
    for match in _BLOCK.finditer(text):
        indent = match.group(1)
        code = "".join(
            line.removeprefix(indent) + "\n" for line in match.group(3).splitlines()
        )
        found.append((match.group(2), code))
    return found


def _stub_functions() -> dict[str, list[str]]:
    tree = ast.parse((_PYTHON / "pyrmathspecial" / "__init__.pyi").read_text())
    return {
        node.name: [arg.arg for arg in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }


def test_readme_examples_print_their_documented_output(tmp_path: Path) -> None:
    """Given the readme, each python block runs and prints the text block after it."""
    blocks = _blocks(_README.read_text())
    pairs = 0
    for index, (language, code) in enumerate(blocks):
        if language != "python":
            continue
        script = tmp_path / f"example_{index}.py"
        script.write_text(code)
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            runpy.run_path(str(script), run_name="__main__")
        if index + 1 < len(blocks) and blocks[index + 1][0] == "text":
            pairs += 1
            if output.getvalue() != blocks[index + 1][1]:
                expected = blocks[index + 1][1]
                got = output.getvalue()
                pytest.fail(f"example {index} output differs: {got!r} != {expected!r}")
    if pairs < len(_stub_functions()) // 2 + 3:
        pytest.fail(f"too few examples with output: {pairs}")


def test_readme_has_sections_absolute_links_and_no_work_text() -> None:
    """Given the readme, it has the sections in order, good links and no forbidden text."""
    text = _README.read_text()
    if not text.startswith("# pyrmathspecial\n"):
        pytest.fail("first line must be # pyrmathspecial")
    if "pip install pyrmathspecial" not in text:
        pytest.fail("missing pip install command")
    positions = [text.find(f"\n{section}\n") for section in _SECTIONS]
    if -1 in positions or positions != sorted(positions):
        pytest.fail(f"sections missing or out of order: {positions}")
    heads = re.findall(r"^#+ (.*)$", text, re.MULTILINE)
    anchors = {re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-") for h in heads}
    for link in re.findall(r"\]\(([^)]*)\)", text):
        if link.startswith("#"):
            if link[1:] not in anchors:
                pytest.fail(f"in-page link has no heading: {link}")
        elif not link.startswith("https://"):
            pytest.fail(f"link is not absolute: {link}")
    for word in _FORBIDDEN:
        if word in text:
            pytest.fail(f"forbidden text in readme: {word}")


def test_readme_has_one_complete_section_for_each_function() -> None:
    """Given the type stubs, each public function has a section with all fields and its f32 form."""
    text = _README.read_text()
    stubs = _stub_functions()
    functions = {n: a for n, a in stubs.items() if not n.endswith("_f32")}
    for name, args in functions.items():
        match = re.search(
            rf"^### `{name}`\n(.*?)(?=^### |^## )",
            text,
            re.MULTILINE | re.DOTALL,
        )
        if match is None:
            pytest.fail(f"no section for {name}")
        body = match.group(1)
        for field in _FIELDS:
            if f"- **{field}:**" not in body:
                pytest.fail(f"{name}: missing field {field}")
        if f"`{name}_f32`" not in body:
            pytest.fail(f"{name}: f32 form not named")
        for arg in args:
            if f"| `{arg}` | `float` |" not in body:
                pytest.fail(f"{name}: argument {arg} not in the inputs table")
        if "Error` (also `" not in body:
            pytest.fail(f"{name}: no exception class with its built-in base class")


def test_pyproject_uses_readme_file_and_project_urls() -> None:
    """Given pyproject.toml, the readme is README.md and the project metadata is complete."""
    project = tomllib.loads((_PYTHON / "pyproject.toml").read_text())["project"]
    if project["readme"] != "README.md":
        pytest.fail("readme must be the file name, not inline text")
    if len(project["description"]) > _DESCRIPTION_LIMIT:
        pytest.fail("description is longer than 120 characters")
    if not project["keywords"]:
        pytest.fail("keywords are missing")
    if any(item.startswith("License ::") for item in project["classifiers"]):
        pytest.fail("a licence classifier must not be used with a licence expression")
    for key in ("Homepage", "Documentation", "Repository", "Issues", "Changelog"):
        if (
            not project["urls"]
            .get(key, "")
            .startswith("https://github.com/ricemath/ricemath-special")
        ):
            pytest.fail(f"missing project url: {key}")
