# Copyright (c) 2026 Kevin J. Rice
"""Bessel functions of real order and Bessel zeros over the C library (the ctypes layer)."""

import ctypes
import sys
from collections.abc import Callable

from . import _errors
from ._errors import check as _check_ctypes
from ._native import LIB, ErrorDetail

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
    """Raise the public backend's error while preserving the C status and detail.

    Raises:
        SpecialError: The C function reported a failure.

    """
    try:
        _check_ctypes(code, detail)
    except _errors.SpecialError as error:
        error_type = getattr(sys.modules[__package__], type(error).__name__)
        if error_type is type(error):
            raise
        translated = error_type(str(error))
        vars(translated).update(vars(error))
        raise translated from None


def _declare() -> None:
    pointer, detail = ctypes.POINTER, ctypes.POINTER(ErrorDetail)
    for suffix, scalar in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
        for name in SCALAR:
            function = getattr(LIB, f"rm_special_{name}{suffix}")
            function.argtypes = [scalar, scalar, pointer(scalar), detail]
            function.restype = ctypes.c_int32
        for name in PAIRS:
            function = getattr(LIB, f"rm_special_{name}{suffix}")
            function.argtypes = [scalar, scalar, pointer(scalar), pointer(scalar), detail]
            function.restype = ctypes.c_int32
        for name in ZEROS:
            function = getattr(LIB, f"rm_special_{name}{suffix}")
            function.argtypes = [ctypes.c_uint32, ctypes.c_uint32, pointer(scalar), detail]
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


def _scalar(name: str, suffix: str) -> Callable[[float, float], float]:
    scalar = ctypes.c_float if suffix else ctypes.c_double
    native = getattr(LIB, f"rm_special_{name}{suffix}")

    def function(nu: float, x: float) -> float:
        output, detail = scalar(), ErrorDetail()
        check(native(nu, x, ctypes.byref(output), ctypes.byref(detail)), detail)
        return output.value

    return function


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
        globals()[_name + _suffix] = _scalar(_name, _suffix)
    for _name in PAIRS:
        globals()[_name + _suffix] = _pair(_name, _suffix)
    for _name in ZEROS:
        globals()[_name + _suffix] = _zero(_name, _suffix)
    globals()[FILL + _suffix] = _fill(_suffix)
for _name in NAMES:
    _function = globals()[_name]
    _function.__name__ = _function.__qualname__ = _name
    _precision = "f32" if _name.endswith("_f32") else "f64"
    _function.__doc__ = f"Call the Rust function `{_name.removesuffix('_f32')}` in {_precision}."
