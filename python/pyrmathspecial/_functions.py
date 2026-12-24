# Copyright (c) 2026 Kevin J. Rice
"""Create Python functions from Rust names and argument names."""

import ctypes
from collections.abc import Callable
from inspect import Parameter, Signature

from . import _uncertain
from ._errors import check
from ._native import LIB, ErrorDetail

_FUNCTIONS = (
    ("gamma", "x"),
    ("ln_gamma", "x"),
    ("gamma_sign", "x"),
    ("digamma", "x"),
    ("trigamma", "x"),
    ("erf", "x"),
    ("erfc", "x"),
    ("erfcx", "x"),
    ("dawson", "x"),
    ("erf_inv", "p"),
    ("erfc_inv", "q"),
    ("beta", "a", "b"),
    ("ln_beta", "a", "b"),
    ("gamma_ratio", "a", "b"),
    ("pochhammer", "x", "n"),
    ("gamma_p", "a", "x"),
    ("gamma_q", "a", "x"),
    ("gamma_p_inv", "a", "p"),
    ("gamma_q_inv", "a", "q"),
    ("beta_inc", "a", "b", "x"),
    ("beta_inc_inv", "a", "b", "p"),
    ("struve_h0", "x"),
    ("struve_h1", "x"),
    ("struve_l0", "x"),
    ("struve_l1", "x"),
)


def _make(name: str, arguments: tuple[str, ...], suffix: str) -> Callable[..., float]:
    scalar = ctypes.c_float if suffix else ctypes.c_double
    native = getattr(LIB, f"rm_special_{name}{suffix}")
    signature = Signature(
        [Parameter(item, Parameter.POSITIONAL_OR_KEYWORD, annotation=float) for item in arguments],
        return_annotation=float,
    )

    def function(*args: float, **kwargs: float) -> float:
        bound = signature.bind(*args, **kwargs)
        output, detail = scalar(), ErrorDetail()
        try:
            code = native(*bound.arguments.values(), ctypes.byref(output), ctypes.byref(detail))
        except ctypes.ArgumentError:
            # Only a non-number gets here: the plain call above did not change.
            return _uncertain.propagate(name, suffix, arguments, tuple(bound.arguments.values()))
        check(code, detail)
        return output.value

    function.__name__ = function.__qualname__ = name + suffix
    function.__doc__ = f"Call the Rust function `{name}` in {'f32' if suffix else 'f64'}."
    function.__signature__ = signature
    return function


for _name, *_arguments in _FUNCTIONS:
    for _suffix in ("", "_f32"):
        globals()[_name + _suffix] = _make(_name, tuple(_arguments), _suffix)

TABLE = _FUNCTIONS
NAMES = tuple(name + suffix for name, *_ in _FUNCTIONS for suffix in ("", "_f32"))
