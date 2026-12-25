# Copyright (c) 2026 Kevin J. Rice
"""Given pyrmathspecial._native_pyo3, verify its functions against the ctypes layer."""

import array
import importlib
import inspect
import math
import re
import struct
from collections.abc import Callable
from pathlib import Path

import pyrmathspecial
import pytest
from pyrmathspecial import _errors, _functions

# The compiled module has no type stub: import it by name, so its attributes are dynamic.
native = importlib.import_module("pyrmathspecial._native_pyo3")

_CRATE = Path(__file__).resolve().parents[1]
_NAMES = _functions.NAMES
# Inputs are made by a seeded generator: they are call arguments, not expected values.
_SEED = 20261207
_COUNT = 40


def _equal(actual: object, expected: object) -> None:
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def _parameters(function: Callable[..., float]) -> list[tuple[str, object, object]]:
    return [(p.name, p.kind, p.default) for p in inspect.signature(function).parameters.values()]


def _inputs(arity: int) -> list[tuple[float, ...]]:
    # A Weyl sequence: the fractional parts of k * (golden ratio), one stream per argument.
    step = (math.sqrt(5.0) - 1.0) / 2.0
    special = (0.0, -0.0, 1.0, -1.0, 0.5, math.nan, math.inf, -math.inf, 1e-300, 1e300)
    rows = [
        tuple(special[(k * (j + 3) + j) % len(special)] for j in range(arity))
        for k in range(_COUNT // 4)
    ]
    for low, high in ((0.0, 1.0), (-5.0, 5.0), (0.0, 40.0)):
        rows += [
            tuple(low + (high - low) * ((k * (j + 1) + _SEED) * step % 1.0) for j in range(arity))
            for k in range(1, _COUNT + 1)
        ]
    return rows


def _adapt(name: str, args: tuple[float, ...]) -> tuple[float, ...]:
    """Make the first argument `n` of the integer-order functions an int, from 0 to 10."""
    if name.removesuffix("_f32") not in _functions.INTEGER_FIRST:
        return args
    head = args[0]
    order = int(head) % 11 if math.isfinite(head) else 3
    return (order, *args[1:])


def _outcome(function: Callable[..., float], args: tuple[float, ...]) -> tuple[object, ...]:
    """Bits of the result, or the class name, message and fields of the error."""
    try:
        value = function(*args)
    except _errors.SpecialError as error:
        return (type(error).__name__, str(error), vars(error))
    except native.SpecialError as error:
        return (type(error).__name__, str(error), vars(error))
    # A pair function (ln_hyp1f1) gives two numbers; the others give one.
    values = value if isinstance(value, tuple) else (value,)
    return ("value", *(struct.pack("<d", item).hex() for item in values))
    if isinstance(value, tuple):
        return ("pair", *(struct.pack("<d", part).hex() for part in value))
    return ("value", struct.pack("<d", value).hex())


def test_every_ctypes_function_exists() -> None:
    """Scenario: every ctypes function exists in the pyo3 module."""
    _equal(len(_NAMES), 118)
    _equal(len(_NAMES), 132)
    _equal([name for name in _NAMES if not callable(getattr(native, name, None))], [])
    exported = vars(pyrmathspecial)["__all__"]
    _equal(sorted(name for name in exported if name in _NAMES), sorted(_NAMES))


@pytest.mark.parametrize("name", _NAMES)
def test_signatures_match(name: str) -> None:
    """Scenario: signatures match (names, order, kinds and defaults)."""
    _equal(_parameters(getattr(native, name)), _parameters(getattr(_functions, name)))


@pytest.mark.parametrize("name", _NAMES)
def test_scalar_results_match_in_bits(name: str) -> None:
    """Scenario: scalar results match in bits (f64 and f32 forms, errors included)."""
    ours, theirs = getattr(native, name), getattr(_functions, name)
    arity = len(inspect.signature(theirs).parameters)
    for raw in _inputs(arity):
        args = _adapt(name, raw)
        _equal((args, _outcome(ours, args)), (args, _outcome(theirs, args)))


@pytest.mark.parametrize("name", _NAMES)
def test_keyword_calls_match(name: str) -> None:
    """Scenario: signatures match (a keyword call gives the same result)."""
    ours, theirs = getattr(native, name), getattr(_functions, name)
    names = list(inspect.signature(theirs).parameters)
    values = (3.0, 2.5, 0.25) if len(names) <= 3 else (3.0, 2.5, 4.0, 0.25)
    keywords = dict(zip(names, _adapt(name, values), strict=False))
    _equal(_outcome(lambda: ours(**keywords), ()), _outcome(lambda: theirs(**keywords), ()))


@pytest.mark.parametrize(
    "value",
    [b"", bytearray(8), array.array("d"), array.array("d", [0.5]), memoryview(bytes(16))[::2]],
)
def test_slice_inputs_and_edge_cases(value: object) -> None:
    """Scenarios: slice inputs through the buffer protocol, and slice edge cases.

    The ctypes layer has no slice function: every parameter is a float (or the int order
    `n`). So a buffer (empty, wrong item type or
    non-contiguous) is rejected by both layers with TypeError.
    """
    annotations = {
        p.annotation
        for name in _NAMES
        for p in inspect.signature(getattr(_functions, name)).parameters.values()
    }
    _equal(annotations, {int, float})
    for name in ("gamma", "gamma_f32"):
        # A non-number reaches the uncertain dispatch, which names the type in a TypeError.
        with pytest.raises(TypeError):
            getattr(_functions, name)(value)
        with pytest.raises(TypeError):
            getattr(native, name)(value)


@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("gamma", (0.0,)),
        ("gamma_f32", (-2.0,)),
        ("erf_inv", (2.0,)),
        ("beta", (math.nan, 1.0)),
        ("gamma_p", (1.0, -1.0)),
        ("beta_inc", (1.0, 1.0, math.inf)),
        ("beta_inc_inv_f32", (1.0, 1.0, 2.0)),
    ],
)
def test_function_errors_match(name: str, args: tuple[float, ...]) -> None:
    """Scenario: function errors match (class, message and fields)."""
    expected = _outcome(getattr(_functions, name), args)
    if expected[0] == "value":
        pytest.fail(f"{name}{args} did not fail in the ctypes layer")
    _equal(_outcome(getattr(native, name), args), expected)


def test_no_unsafe_and_no_numpy_crate() -> None:
    """Scenario: no unsafe and no numpy crate."""
    rust = sorted(_CRATE.glob("src/**/*.rs"))
    if not rust:
        pytest.fail("no Rust source found")
    sources = [*rust, _CRATE / "Cargo.toml"]
    _equal([str(p) for p in sources if re.search(r"\bunsafe\b", p.read_text())], [])
    manifests = (_CRATE / "Cargo.toml", _CRATE / "Cargo.lock")
    _equal([str(p) for p in manifests if re.search(r"\bnumpy\b", p.read_text())], [])
