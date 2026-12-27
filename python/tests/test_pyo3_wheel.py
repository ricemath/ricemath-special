#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given the package with and without pyrmathspecial._native_pyo3, verify the backend choice.

Plain pytest (this project has no pytest-bdd). Each test names its Given / When / Then criterion.
"""

import ast
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path

import pyrmathspecial as special
import pytest
from pyrmathspecial import _bessel, _errors, _functions, _stable
<<<<<<< HEAD
from test_replay import backend
=======

from .test_replay import backend
>>>>>>> 0356db24b13373358c17de4c48119e77ad5cd615

_ROOT = Path(__file__).resolve().parents[2]
_ERROR_NAMES = ("SpecialError", "InvalidInputError", "NoValueError", "NoConvergenceError")
# The pinned template supplies the platform matrix and direct maturin builds.
_PLATFORMS = (
    "linux-x86_64",
    "linux-aarch64",
    "linux-i686",
    "musllinux-x86_64",
    "musllinux-aarch64",
    "macos-x86_64",
    "macos-arm64",
    "windows-x64",
    "windows-arm64",
)


def _equal(actual: object, expected: object) -> None:
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def _parameters(function: object) -> list[tuple[str, str, object]]:
    """Return name, kind and default of each parameter; compiled functions carry no annotations."""
    return [
        (parameter.name, parameter.kind.name, parameter.default)
        for parameter in inspect.signature(function).parameters.values()  # type: ignore[arg-type]
    ]


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when pyrmathspecial is imported, then _native_pyo3 is in use."""
    native = backend("pyo3")
    _equal(vars(special)["_NATIVE_PYO3"], native)
    _equal(vars(special)["_BACKEND_NAME"], "pyo3")
    _equal(Path(native.__file__ or "").suffix in {".so", ".pyd"}, expected=True)  # compiled
    for name in _functions.NAMES:
        if name.removesuffix("_f32") in _functions.PLAIN_ONLY or name.startswith("ln_hyp1f1"):
            _equal(getattr(special, name), getattr(native, name))  # no measured form: not wrapped
            continue
        # The uncertain wrapper keeps the compiled function as __wrapped__ and calls it first.
        _equal(getattr(special, name).__wrapped__, getattr(native, name))
    for name in _ERROR_NAMES:
        _equal(getattr(special, name), getattr(native, name))


def test_fallback_to_the_ctypes_layer() -> None:
    """Given _native_pyo3 is missing, when pyrmathspecial is imported, then ctypes is used."""
    environment = os.environ | {"PYTHONPATH": str(Path(special.__file__).resolve().parents[1])}
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys\n"
                "sys.modules['pyrmathspecial._native_pyo3'] = None\n"
                "import pyrmathspecial\n"
                "from pyrmathspecial import _errors, _functions\n"
                "assert vars(pyrmathspecial)['_BACKEND_NAME'] == 'ctypes'\n"
                "assert vars(pyrmathspecial)['_NATIVE_PYO3'] is None\n"
                "missing = [n for n in pyrmathspecial.__all__ if not hasattr(pyrmathspecial, n)]\n"
                "assert not missing, missing\n"
                "names = _functions.NAMES\n"
                "assert all(getattr(pyrmathspecial, n) is getattr(_functions, n) for n in names)\n"
                "assert pyrmathspecial.SpecialError is _errors.SpecialError\n"
                "assert pyrmathspecial.gamma(5.0) == 24.0\n"
            ),
        ],
        capture_output=True,
        text=True,
        check=False,
        env=environment,
        timeout=60,
    )
    _equal((result.returncode, result.stderr), (0, ""))


def test_public_api_and_stubs_match() -> None:
    """Given both backends, when names are compared, then names, signatures and errors match."""
    native = backend("pyo3")
    for name in _functions.NAMES:
        ours = _parameters(getattr(native, name))
        _equal((name, ours), (name, _parameters(getattr(_functions, name))))
    for name in _ERROR_NAMES:
        ours, theirs = getattr(native, name), getattr(_errors, name)
        _equal([base.__name__ for base in ours.__mro__], [base.__name__ for base in theirs.__mro__])
    stub = ast.parse((Path(_functions.__file__).parent / "__init__.pyi").read_text("utf-8"))
    stubbed = {node.name for node in stub.body if isinstance(node, ast.FunctionDef)}
    _equal(stubbed, set(_functions.NAMES) | set(_stable.NAMES) | set(_bessel.NAMES))
<<<<<<< HEAD
    # The stable and Bessel helpers come from the ctypes layer in both backends.
    ctypes_only = set(_stable.NAMES) | set(_bessel.NAMES)
    _equal({name for name in stubbed - ctypes_only if not hasattr(native, name)}, set())
=======
    for name in _bessel.NAMES:
        _equal(getattr(special, name), getattr(_bessel, name))
        _equal(_parameters(getattr(special, name)), _parameters(getattr(_bessel, name)))
    # Stable and Bessel helpers use ctypes in both backends.
    ctypes_names = set(_stable.NAMES) | set(_bessel.NAMES)
    _equal({name for name in stubbed - ctypes_names if not hasattr(native, name)}, set())
>>>>>>> 0356db24b13373358c17de4c48119e77ad5cd615


def test_workflow_builds_the_same_platforms_and_publishes_by_trusted_publishing() -> None:
    """Given wheels.yml, when read, then the same platforms build and only publish has id-token."""
    workflow = (_ROOT / ".github" / "workflows" / "wheels.yml").read_text("utf-8")
    _equal("python -m maturin build --release --locked" in workflow, expected=True)
    _equal(tuple(re.findall(r"name: ([a-z0-9_-]+),", workflow)), _PLATFORMS)
    # The publish job (trusted publishing, pinned pypa action) replaces the old no-publish rule.
    _equal(bool(re.search(r"^  publish:\n", workflow, re.MULTILINE)), expected=True)
    pypi_pin = r"uses: pypa/gh-action-pypi-publish@[0-9a-f]{40} # v"
    _equal(bool(re.search(pypi_pin, workflow)), expected=True)
    _equal(workflow.count("id-token: write"), 1)
    for forbidden in ("secrets", "upload-pypi", "twine", "cibuildwheel"):
        _equal((forbidden, forbidden in workflow.lower()), (forbidden, False))


def test_docs_name_the_compiled_module() -> None:
    """Given docs/python.md, when it is read, then it names the pyo3 module and the overhead."""
    text = (_ROOT / "docs" / "python.md").read_text("utf-8")
    for needle in ("pyrmathspecial._native_pyo3", "call overhead", "ctypes", "maturin"):
        _equal((needle, needle in text.lower()), (needle, True))
