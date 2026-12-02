#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the package, verify its public interface and loader behavior."""

import ast
import inspect
import os
import subprocess
import sys
from pathlib import Path
from unittest import TestCase

import ricemath_special as special

_ROOT = Path(__file__).resolve().parents[2]


def test_public_stubs() -> None:
    """Given each export, its stub declares the same parameter names."""
    tree = ast.parse((_ROOT / "python/ricemath_special/__init__.pyi").read_text())
    declarations = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            declarations[node.name] = tuple(arg.arg for arg in node.args.args)
        elif isinstance(node, ast.ImportFrom):
            declarations.update((alias.asname or alias.name, None) for alias in node.names)
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            declarations[node.target.id] = None
    TestCase().assertEqual(set(special.__all__), set(declarations))
    for name, arguments in declarations.items():
        if arguments is not None:
            function = getattr(special, name)
            TestCase().assertEqual(tuple(inspect.signature(function).parameters), arguments)
            TestCase().assertEqual(function.__name__, name)
            TestCase().assertEqual(function.__qualname__, name)


def test_version() -> None:
    """Given Cargo.toml, the native version equals the package version."""
    version = next(
        line
        for line in (_ROOT / "Cargo.toml").read_text().splitlines()
        if line.startswith("version = ")
    ).split('"')[1]
    TestCase().assertEqual(special.__version__, version)


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing explicit library, import raises LibraryNotFoundError."""
    missing = str(tmp_path / "missing-library")
    environment = dict(os.environ, RICEMATH_SPECIAL_LIB=missing, PYTHONPATH=str(_ROOT / "python"))
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_special"],
        env=environment,
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    TestCase().assertNotEqual(result.returncode, 0)
    TestCase().assertIn("LibraryNotFoundError", result.stderr)
    TestCase().assertIn(missing, result.stderr)
    TestCase().assertIn("target/release", result.stderr)
