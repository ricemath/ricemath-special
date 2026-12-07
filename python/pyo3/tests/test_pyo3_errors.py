# Copyright (c) 2026 Kevin J. Rice
"""Given pyrmspecial._native_pyo3, verify its exception classes against the ctypes layer."""

import importlib
import json
import math
import shutil
import subprocess
from pathlib import Path

import pyrmspecial
import pytest
from pyrmspecial import _errors
from pyrmspecial._native import ErrorDetail

# The compiled module has no type stub: import it by name, so its attributes are dynamic.
native = importlib.import_module("pyrmspecial._native_pyo3")

_ROOT = Path(__file__).resolve().parents[3]
_NAMES = ("SpecialError", "InvalidInputError", "NoValueError", "NoConvergenceError")
# Statuses of each kind the ctypes layer maps, with an argument position, and unknown kinds.
_KNOWN = (1, 2, 3, 1 + 256, 1 + 2 * 256)
_UNKNOWN = (4, 5, 6, 7, 99, 255)
# The test hooks of the module (underscore names, not part of the interface).
_HOOKS = vars(native)


def _equal(actual: object, expected: object) -> None:
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def _ctypes_error(code: int, field: str, reason: str) -> BaseException:
    detail = ErrorDetail()
    detail.code = code
    detail.field = field.encode()
    detail.reason = reason.encode()
    with pytest.raises(_errors.SpecialError) as caught:
        _errors.check(code, detail)
    return caught.value


def _pyo3_error(code: int, field: str, reason: str) -> BaseException:
    with pytest.raises(native.SpecialError) as caught:
        _HOOKS["_raise_status"](code, field, reason)
    return caught.value


def _same(actual: BaseException, expected: BaseException) -> None:
    _equal(type(actual).__name__, type(expected).__name__)
    _equal(type(actual), getattr(native, type(expected).__name__))
    _equal(str(actual), str(expected))
    _equal(vars(actual), vars(expected))


def test_excluded_from_root_workspace() -> None:
    """Scenario: pyo3 crate is excluded from the root workspace."""
    cargo = shutil.which("cargo")
    if cargo is None:
        pytest.fail("cargo is not on PATH")
    metadata = subprocess.run(  # noqa: S603 - cargo from PATH, fixed arguments
        [cargo, "metadata", "--no-deps", "--offline", "--format-version", "1"],
        cwd=_ROOT,
        capture_output=True,
        text=True,
        check=True,
    )
    data = json.loads(metadata.stdout)
    manifests = [package["manifest_path"] for package in data["packages"]]
    if not manifests:
        pytest.fail("cargo metadata lists no package")
    _equal([path for path in manifests if "/python/pyo3/" in path], [])
    _equal(data["workspace_root"], str(_ROOT))


def test_compiled_module_imports() -> None:
    """Scenario: compiled module imports."""
    _equal(native.__name__, "pyrmspecial._native_pyo3")
    module_file = native.__file__
    if module_file is None:
        pytest.fail("pyrmspecial._native_pyo3 has no __file__")
    _equal(Path(module_file).suffix, ".so")


@pytest.mark.parametrize("name", _NAMES)
def test_classes_match(name: str) -> None:
    """Scenario: error classes match the ctypes layer (name, bases and docs)."""
    ours = getattr(native, name)
    theirs = getattr(_errors, name)
    _equal(ours.__name__, theirs.__name__)
    _equal(ours.__module__, "pyrmspecial._native_pyo3")
    _equal([base.__name__ for base in ours.__bases__], [b.__name__ for b in theirs.__bases__])
    for base, other in zip(ours.__bases__, theirs.__bases__, strict=True):
        if other.__module__ == "builtins":
            _equal(base, other)
        else:
            _equal(base, getattr(native, other.__name__))
    _equal(ours.__doc__, theirs.__doc__)


@pytest.mark.parametrize("code", _KNOWN)
def test_status_fields_match(code: int) -> None:
    """Scenario: error classes match the ctypes layer (fields and status number)."""
    _same(_pyo3_error(code, "x", "must be finite"), _ctypes_error(code, "x", "must be finite"))


@pytest.mark.parametrize(
    ("kind", "code", "field", "reason"),
    [
        ("invalid_input", 1 + 2 * 256, "x", "must be finite"),
        ("no_value", 2, "", "pole of the function"),
        ("no_convergence", 3, "", "series step limit"),
    ],
)
def test_rust_errors_map(kind: str, code: int, field: str, reason: str) -> None:
    """Scenario: Rust errors map to the ctypes error classes."""
    with pytest.raises(native.SpecialError) as caught:
        _HOOKS["_raise_error"](kind)
    _same(caught.value, _ctypes_error(code, field, reason))


@pytest.mark.parametrize("x", [0.0, -3.0, math.nan, math.inf])
def test_real_call_maps_like_ctypes(x: float) -> None:
    """Scenario: Rust errors map to the ctypes error classes (a real gamma call)."""
    with pytest.raises(_errors.SpecialError) as expected:
        pyrmspecial.gamma(x)
    with pytest.raises(native.SpecialError) as actual:
        _HOOKS["_gamma"](x)
    _same(actual.value, expected.value)


@pytest.mark.parametrize("code", _UNKNOWN)
def test_unknown_status_fallback(code: int) -> None:
    """Scenario: unknown status maps to the same fallback."""
    actual = _pyo3_error(code, "", "")
    _same(actual, _ctypes_error(code, "", ""))
    _equal(type(actual), native.SpecialError)
