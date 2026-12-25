# Copyright (c) 2026 Kevin J. Rice
"""The stable helper functions over the C library, in f64 and f32 (always the ctypes layer)."""

import ctypes
from collections.abc import Callable, Sequence
from inspect import Parameter, Signature
from typing import Any

from ._errors import check
from ._native import LIB, ErrorDetail

# One entry for each name: the argument names of the scalar form.
SCALAR = (
    ("log1pexp", "x"),
    ("log1mexp", "x"),
    ("logaddexp", "a", "b"),
    ("logsubexp", "a", "b"),
    ("logit", "p"),
    ("expit", "x"),
    ("log_expit", "x"),
    ("xlogy", "x", "y"),
    ("xlog1py", "x", "y"),
    ("entr", "x"),
    ("rel_entr", "x", "y"),
    ("sinc", "x"),
    ("sinc_pi", "x"),
    ("cosm1", "x"),
    ("exprel", "x"),
    ("powm1", "x", "y"),
    ("sqrt1pm1", "x"),
    ("log1pmx", "x"),
    ("hypot3", "x", "y", "z"),
)
SLICE = ("logsumexp", "logsumexp_weighted")
NAMES = tuple(
    name + suffix
    for name in [item[0] for item in SCALAR] + list(SLICE)
    for suffix in ("", "_f32")
)


def _declare() -> None:
    for name, *arguments in SCALAR:
        for suffix, scalar in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
            function = getattr(LIB, f"rm_special_{name}{suffix}")
            function.argtypes = [scalar] * len(arguments) + [
                ctypes.POINTER(scalar),
                ctypes.POINTER(ErrorDetail),
            ]
            function.restype = ctypes.c_int32
    for suffix, scalar in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
        pointer = ctypes.c_void_p
        function = getattr(LIB, f"rm_special_logsumexp{suffix}")
        function.argtypes = [
            pointer,
            ctypes.c_uint64,
            ctypes.POINTER(scalar),
            ctypes.POINTER(ErrorDetail),
        ]
        function.restype = ctypes.c_int32
        function = getattr(LIB, f"rm_special_logsumexp_weighted{suffix}")
        function.argtypes = [
            pointer,
            pointer,
            ctypes.c_uint64,
            ctypes.POINTER(scalar),
            ctypes.POINTER(scalar),
            ctypes.POINTER(ErrorDetail),
        ]
        function.restype = ctypes.c_int32


_declare()


def _make_scalar(
    name: str, arguments: tuple[str, ...], suffix: str
) -> Callable[..., float]:
    scalar = ctypes.c_float if suffix else ctypes.c_double
    native = getattr(LIB, f"rm_special_{name}{suffix}")
    signature = Signature(
        [
            Parameter(item, Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
            for item in arguments
        ],
        return_annotation=float,
    )

    def function(*args: float, **kwargs: float) -> float:
        bound = signature.bind(*args, **kwargs)
        output, detail = scalar(), ErrorDetail()
        code = native(
            *bound.arguments.values(), ctypes.byref(output), ctypes.byref(detail)
        )
        check(code, detail)
        return output.value

    _describe(
        function,
        name + suffix,
        f"Call the Rust function `{name}` in {'f32' if suffix else 'f64'}.",
    )
    setattr(function, "__signature__", signature)  # noqa: B010
    return function


def _describe(function: Callable[..., Any], name: str, doc: str) -> None:
    """Set name, qualified name and docstring of a generated function."""
    for attribute, value in (
        ("__name__", name),
        ("__qualname__", name),
        ("__doc__", doc),
    ):
        setattr(function, attribute, value)


def _buffer(values: Any, scalar: Any) -> tuple[Any, int]:
    """Return (keep-alive object, address) of a contiguous array; NumPy input is not copied."""
    try:
        import numpy
    except ImportError:
        numpy = None
    if numpy is not None and isinstance(values, numpy.ndarray):
        dtype = numpy.float32 if scalar is ctypes.c_float else numpy.float64
        array = numpy.ascontiguousarray(values, dtype=dtype).reshape(-1)
        return array, int(array.ctypes.data)
    items = list(values)
    array = (scalar * len(items))(*items)
    return array, ctypes.addressof(array)


def _make_logsumexp(suffix: str) -> Callable[..., float]:
    scalar = ctypes.c_float if suffix else ctypes.c_double
    native = getattr(LIB, f"rm_special_logsumexp{suffix}")

    def function(x: Sequence[float]) -> float:
        keep, address = _buffer(x, scalar)
        length = len(keep)
        output, detail = scalar(), ErrorDetail()
        code = native(
            address or None, length, ctypes.byref(output), ctypes.byref(detail)
        )
        del keep
        check(code, detail)
        return output.value

    _describe(
        function,
        "logsumexp" + suffix,
        f"ln(sum(exp(x))) of a sequence or NumPy array, in {'f32' if suffix else 'f64'}.",
    )
    return function


def _make_weighted(suffix: str) -> Callable[..., tuple[float, float]]:
    scalar = ctypes.c_float if suffix else ctypes.c_double
    native = getattr(LIB, f"rm_special_logsumexp_weighted{suffix}")

    def function(x: Sequence[float], w: Sequence[float]) -> tuple[float, float]:
        keep_x, address_x = _buffer(x, scalar)
        keep_w, address_w = _buffer(w, scalar)
        if len(keep_x) != len(keep_w):
            message = (
                f"logsumexp_weighted: x has {len(keep_x)} values, w has {len(keep_w)}"
            )
            raise ValueError(message)
        output, sign, detail = scalar(), scalar(), ErrorDetail()
        code = native(
            address_x or None,
            address_w or None,
            len(keep_x),
            ctypes.byref(output),
            ctypes.byref(sign),
            ctypes.byref(detail),
        )
        del keep_x, keep_w
        check(code, detail)
        return output.value, sign.value

    _describe(
        function,
        "logsumexp_weighted" + suffix,
        "(ln|sum(w exp(x))|, sign) of two sequences or NumPy arrays.",
    )
    return function


for _name, *_arguments in SCALAR:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _make_scalar(_name, tuple(_arguments), _suffix)
for _suffix in ("", "_f32"):
    globals()["logsumexp" + _suffix] = _make_logsumexp(_suffix)
    globals()["logsumexp_weighted" + _suffix] = _make_weighted(_suffix)
