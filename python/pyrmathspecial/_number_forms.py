# Copyright (c) 2026 Kevin J. Rice
"""Dispatch existing scalar names using generated shapes and caller number types."""

import ctypes
import functools
import inspect
import math
import sys
from collections.abc import Callable
from fractions import Fraction
from typing import Any, SupportsFloat, TypeGuard

from ._bessel import check
from ._native import LIB, ErrorDetail
from ._number_forms_data import ENTRIES, UNINDEXED

_SHAPES = ENTRIES | UNINDEXED


class _Ratio(ctypes.Structure):
    """The exact-input C ABI, with signed 64-bit numerator and denominator."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


def _is_float32(value: object) -> TypeGuard[SupportsFloat]:
    """Recognize NumPy only when the caller has already loaded it."""
    numpy = sys.modules.get("numpy")
    return numpy is not None and isinstance(value, numpy.float32)


def _checked_float(value: int | Fraction) -> float:
    """Refuse an exact input that would change on conversion to a double."""
    converted = float(value)
    if not math.isfinite(converted) or Fraction(converted) != value:
        message = "the exact input cannot be represented by a float"
        raise ValueError(message)
    return converted


def _ratio(value: int | Fraction) -> _Ratio:
    """Convert a ratio only after checking the range of both C fields."""
    if isinstance(value, int) or value.denominator == 1:
        _checked_float(value)
    fraction = Fraction(value)
    if not -(2**63) <= fraction.numerator < 2**63 or fraction.denominator >= 2**63:
        message = "the fraction does not fit the signed 64-bit C ratio fields"
        raise OverflowError(message)
    return _Ratio(fraction.numerator, fraction.denominator)


def _call_ratio(name: str, values: list[Any]) -> float | tuple[float, ...]:
    """Use the C ratio form with its existing output shape and active error classes."""
    arguments, real, symbol, _, shape, _ = _SHAPES[name]
    count, pointers = shape if isinstance(shape, tuple) else (shape, shape)
    native = getattr(LIB, symbol)
    native.argtypes = (
        [_Ratio if i in real else ctypes.c_uint32 for i in range(len(arguments))]
        + [ctypes.POINTER(ctypes.c_double)] * pointers
        + [ctypes.POINTER(ErrorDetail)]
    )
    native.restype = ctypes.c_int32
    for i, value in enumerate(values):
        if i not in real and isinstance(value, int) and not 0 <= value < 2**32:
            message = f"{name}: {arguments[i]} must be in 0..={2**32 - 1}"
            raise OverflowError(message)
    converted = [_ratio(value) if i in real else value for i, value in enumerate(values)]
    outputs = (ctypes.c_double * count)()
    targets = [ctypes.byref(outputs, i * ctypes.sizeof(ctypes.c_double)) for i in range(pointers)]
    targets = [ctypes.cast(pointer, ctypes.POINTER(ctypes.c_double)) for pointer in targets]
    detail = ErrorDetail()
    code = native(*converted, *targets, ctypes.byref(detail))
    check(code, detail)
    result = tuple(outputs)
    return result[0] if count == 1 else result


def _check_single(numbers: list[object]) -> None:
    """Reject finite inputs outside the single-precision range before conversion."""
    for value in numbers:
        if not isinstance(value, (int, float, Fraction)) and not _is_float32(value):
            continue  # Measured inputs continue through the existing uncertainty wrapper.
        if isinstance(value, (int, Fraction)):
            _checked_float(value)
        if math.isfinite(float(value)) and not math.isfinite(ctypes.c_float(float(value)).value):
            message = "the input is outside the finite f32 range"
            raise OverflowError(message)


def _wrap(
    name: str,
    plain: Callable[..., Any],
    single: Callable[..., Any],
    *,
    explicit_f32: bool = False,
) -> Callable[..., Any]:
    """Keep the signature and delegate plain calls to the selected existing backend."""
    signature = inspect.signature(plain)
    _, real, symbol, has_single, _, _ = _SHAPES[name]

    @functools.wraps(plain)
    def function(*args: object, **kwargs: object) -> float | tuple[float, ...]:
        bound = signature.bind(*args, **kwargs)
        bound.apply_defaults()
        values = list(bound.arguments.values())
        if any(isinstance(value, bool) for value in values):
            message = "bool is not a numeric argument"
            raise TypeError(message)
        numbers = [values[i] for i in real]
        if explicit_f32 or (has_single and all(_is_float32(x) for x in numbers)):
            _check_single(numbers)
            return single(*values)
        if any(isinstance(x, (int, Fraction)) for x in numbers):
            if symbol and all(isinstance(x, (int, Fraction)) for x in numbers):
                return _call_ratio(name, values)
            for i in real:
                if isinstance(values[i], (int, Fraction)):
                    values[i] = _checked_float(values[i])
        return plain(*values)

    return function


def _install(namespace: dict[str, Any]) -> None:
    """Wrap each supported existing name; add no public form names."""
    for name in _SHAPES:
        plain = namespace[name]
        single = namespace.get(name + "_f32", plain)
        namespace[name] = _wrap(name, plain, single)
        if name + "_f32" in namespace:
            namespace[name + "_f32"] = _wrap(name, single, single, explicit_f32=True)
