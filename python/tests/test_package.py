#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the package, verify its public interface and loader behavior."""

import ast
import inspect
import os
import subprocess
import sys
from pathlib import Path

import pyrmathspecial as special
import pytest

_ROOT = Path(__file__).resolve().parents[2]


def _equal(actual: object, expected: object) -> None:
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def test_public_stubs() -> None:
    """Given each export, its stub declares the same parameter names."""
    tree = ast.parse((_ROOT / "python/pyrmathspecial/__init__.pyi").read_text())
    declarations = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            declarations[node.name] = tuple(arg.arg for arg in node.args.args)
        elif isinstance(node, ast.ImportFrom):
            declarations.update((alias.asname or alias.name, None) for alias in node.names)
        elif (
            isinstance(node, ast.AnnAssign)
            and isinstance(node.target, ast.Name)
            and (node.target.id.startswith("__") or not node.target.id.startswith("_"))
        ):
            declarations[node.target.id] = None
    _equal(set(vars(special)["__all__"]), set(declarations))
    for name, arguments in declarations.items():
        if arguments is not None:
            function = getattr(special, name)
            _equal(tuple(inspect.signature(function).parameters), arguments)
            _equal(function.__name__, name)
            _equal(function.__qualname__, name)


def test_version() -> None:
    """Given Cargo.toml, the native version equals the package version."""
    version = next(
        line
        for line in (_ROOT / "Cargo.toml").read_text().splitlines()
        if line.startswith("version = ")
    ).split('"')[1]
    _equal(special.__version__, version)


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing explicit library, import raises LibraryNotFoundError."""
    missing = str(tmp_path / "missing-library")
    python_path = str(_ROOT / "python")
    environment = os.environ | {"RICEMATH_SPECIAL_LIB": missing, "PYTHONPATH": python_path}
    result = subprocess.run(
        [sys.executable, "-c", "import pyrmathspecial"],
        env=environment,
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    _equal(result.returncode == 0, expected=False)
    _equal("LibraryNotFoundError" in result.stderr, expected=True)
    _equal(missing in result.stderr, expected=True)
    _equal("target/release" in result.stderr, expected=True)
    _equal("_lib" in result.stderr, expected=True)
