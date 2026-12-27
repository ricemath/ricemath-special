# Copyright (c) 2026 Kevin J. Rice
"""Bessel functions of real order and Bessel zeros over the C library (the ctypes layer)."""

import ctypes
import importlib
from collections.abc import Callable

from ._errors import check as _ctypes_check
from ._native import LIB, ErrorDetail
from ._stable import _describe, _make_scalar

_MAX_U32 = 2**32 - 1
SCALAR = (
    "bessel_j_nu",
    "bessel_y_nu",
    "bessel_i_nu",
    "bessel_k_nu",
    "bessel_i_nu_scaled",
    "bessel_k_nu_scaled",
)
PAIRS = ("bessel_jy_nu", "bessel_ik_nu")
ZEROS = ("bessel_j_zero", "bessel_y_zero", "bessel_j_prime_zero")
FILL = "bessel_j_zeros"
NAMES = tuple(name + suffix for name in (*SCALAR, *PAIRS, *ZEROS, FILL) for suffix in ("", "_f32"))


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the active backend's exception for a C status.

    Raises:
        SpecialError: The C function reported a failure.

    """
    if not code:
        return
    package = importlib.import_module(__package__ or "pyrmathspecial")
    native = getattr(package, "_NATIVE_PYO3", None)
    if native is not None:
        vars(native)["_raise_status"](code, detail.field.decode(), detail.reason.decode())
    _ctypes_check(code, detail)


def _declare() -> None:
    pointer, detail = ctypes.POINTER, ctypes.POINTER(ErrorDetail)
    for suffix, scalar in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
        for name in SCALAR:
            function = getattr(LIB, f"rm_special_{name}{suffix}")
            function.argtypes = [scalar, scalar, pointer(scalar), detail]
            function.restype = ctypes.c_int32
        for name in PAIRS:
            function = getattr(LIB, f"rm_special_{name}{suffix}")
            function.argtypes = [
                scalar,
                scalar,
                pointer(scalar),
                pointer(scalar),
                detail,
            ]
            function.restype = ctypes.c_int32
        for name in ZEROS:
            function = getattr(LIB, f"rm_special_{name}{suffix}")
            function.argtypes = [
                ctypes.c_uint32,
                ctypes.c_uint32,
                pointer(scalar),
                detail,
            ]
            function.restype = ctypes.c_int32
        function = getattr(LIB, f"rm_special_{FILL}{suffix}")
        function.argtypes = [ctypes.c_uint32, pointer(scalar), ctypes.c_uint64, detail]
        function.restype = ctypes.c_int32


def _order(name: str, value: int, label: str) -> int:
    """Check that an integer argument fits the unsigned 32-bit integer of C."""
    if not 0 <= value <= _MAX_U32:
        message = f"{name}: {label} must be in 0..={_MAX_U32}"
        raise OverflowError(message)
    return value


def _pair(name: str, suffix: str) -> Callable[[float, float], tuple[float, float]]:
    scalar = ctypes.c_float if suffix else ctypes.c_double
    native = getattr(LIB, f"rm_special_{name}{suffix}")

    def function(nu: float, x: float) -> tuple[float, float]:
        first, second, detail = scalar(), scalar(), ErrorDetail()
        code = native(nu, x, ctypes.byref(first), ctypes.byref(second), ctypes.byref(detail))
        check(code, detail)
        return first.value, second.value

    return function


def _zero(name: str, suffix: str) -> Callable[[int, int], float]:
    scalar = ctypes.c_float if suffix else ctypes.c_double
    native = getattr(LIB, f"rm_special_{name}{suffix}")

    def function(n: int, k: int) -> float:
        output, detail = scalar(), ErrorDetail()
        code = native(
            _order(name, n, "n"),
            _order(name, k, "k"),
            ctypes.byref(output),
            ctypes.byref(detail),
        )
        check(code, detail)
        return output.value

    return function


def _fill(suffix: str) -> Callable[[int, int], list[float]]:
    scalar = ctypes.c_float if suffix else ctypes.c_double
    native = getattr(LIB, f"rm_special_{FILL}{suffix}")

    def function(n: int, count: int) -> list[float]:
        buffer, detail = (scalar * max(count, 0))(), ErrorDetail()
        code = native(_order(FILL, n, "n"), buffer, len(buffer), ctypes.byref(detail))
        check(code, detail)
        return list(buffer)

    return function


_declare()
for _suffix in ("", "_f32"):
    for _name in SCALAR:
        globals()[_name + _suffix] = _make_scalar(_name, ("nu", "x"), _suffix, status_check=check)
    for _name in PAIRS:
        globals()[_name + _suffix] = _pair(_name, _suffix)
    for _name in ZEROS:
        globals()[_name + _suffix] = _zero(_name, _suffix)
    globals()[FILL + _suffix] = _fill(_suffix)
for _name in NAMES:
    _function = globals()[_name]
    _precision = "f32" if _name.endswith("_f32") else "f64"
<<<<<<< HEAD
    _text = f"Call the Rust function `{_name.removesuffix('_f32')}` in {_precision}."
    for _attribute, _value in (
        ("__name__", _name),
        ("__qualname__", _name),
        ("__doc__", _text),
    ):
        setattr(_function, _attribute, _value)
=======
    _describe(
        _function,
        _name,
        f"Call the Rust function `{_name.removesuffix('_f32')}` in {_precision}.",
    )
>>>>>>> 0356db24b13373358c17de4c48119e77ad5cd615
