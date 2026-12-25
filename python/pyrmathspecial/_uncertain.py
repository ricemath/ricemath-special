# Copyright (c) 2026 Kevin J. Rice
"""Uncertain scalar inputs for the existing functions, over the C ``_propagate`` exports.

Nothing here runs for plain numbers: the plain call fails first with a non-number, and only then
does the function come here. A measurement is any object with numeric ``nominal`` and ``std_dev``
attributes. The result is built with the caller's own operators from the plain value and the
C gradient: ``value + sum(g[i] * (x[i] - x[i].nominal))``. If a measurement has a callable
``covariance(other)``, the correlations go to C; the same object in two positions has
correlation 1.
"""

import ctypes
import warnings
from itertools import chain
from numbers import Real
from typing import Any, cast

from ._errors import check
from ._native import LIB, ErrorDetail

# C exports with a _propagate form (the other functions take no measured input).
PROPAGATED = frozenset(
    [
        "gamma",
        "ln_gamma",
        "digamma",
        "trigamma",
        "erf",
        "erfc",
        "erfcx",
        "dawson",
        "erf_inv",
        "erfc_inv",
        "beta",
        "ln_beta",
        "gamma_ratio",
        "pochhammer",
        "gamma_p",
        "gamma_q",
        "gamma_p_inv",
        "gamma_q_inv",
        "beta_inc",
        "beta_inc_inv",
        "beta_inc_c",
        "binomial",
        "binomial_cdf",
        "dilog",
        "dirichlet_eta",
        "expint_e1",
        "expint_en",
        "f_cdf",
        "f_sf",
        "hurwitz_zeta",
        "ln_binomial",
        "ln_erfc",
        "ln_normal_cdf",
        "ln_normal_quantile",
        "ln_pochhammer",
        "normal_cdf",
        "normal_quantile",
        "normal_quantile_upper",
        "polygamma",
        "student_t_cdf",
        "zeta",
        "zetac",
    ],
)
# Leading arguments that C takes as plain numbers (not measurements) in the _propagate export.
_PLAIN_LEADING = {"binomial_cdf": 2, "expint_en": 1, "polygamma": 1}
_NOTE_NEAR_LIMIT = 1


class NearLimitWarning(UserWarning):
    """An input is near a limit of its range or a formula seam; the result is still returned."""


class _Measured32(ctypes.Structure):
    _fields_ = (("value", ctypes.c_float), ("std_dev", ctypes.c_float))


class _Measured64(ctypes.Structure):
    _fields_ = (("value", ctypes.c_double), ("std_dev", ctypes.c_double))


class _Out32(ctypes.Structure):
    _fields_ = (
        ("value", ctypes.c_float),
        ("std_dev", ctypes.c_float),
        ("note", ctypes.c_int32),
    )


class _Out64(ctypes.Structure):
    _fields_ = (
        ("value", ctypes.c_double),
        ("std_dev", ctypes.c_double),
        ("note", ctypes.c_int32),
    )


def _split(name: str, item: object, argument: str) -> tuple[float, float, bool]:
    """Return nominal, std_dev and whether the argument is a measurement."""
    if isinstance(item, Real) and not isinstance(item, bool):
        return float(item), 0.0, False
    nominal = getattr(item, "nominal", None)
    std_dev = getattr(item, "std_dev", None)
    if (
        isinstance(nominal, Real)
        and not isinstance(nominal, bool)
        and isinstance(std_dev, Real)
        and not isinstance(std_dev, bool)
    ):
        return float(nominal), float(std_dev), True
    message = (
        f"{name}: argument {argument!r} must be a number or an object with numeric "
        f"nominal and std_dev; got {type(item).__name__} (batch arrays are not supported)"
    )
    raise TypeError(message)


def correlation(
    items: list[Any], flags: list[bool], sds: list[float]
) -> list[float] | None:
    """Return the row-major correlation matrix, or None when every input is independent."""
    count = len(items)
    matrix = [[1.0 if i == j else 0.0 for j in range(count)] for i in range(count)]
    found = False
    for i in range(count):
        for j in range(i + 1, count):
            if not (flags[i] and flags[j]):
                continue
            if items[i] is items[j]:
                value = 1.0
            else:
                cov: Any = getattr(items[i], "covariance", None)
                if not callable(cov) or not (sds[i] > 0.0 and sds[j] > 0.0):
                    continue
                covariance = float(cast("Any", cov(items[j])))
                value = covariance / (sds[i] * sds[j])
            matrix[i][j] = matrix[j][i] = value
            found = found or value != 0.0
    return list(chain.from_iterable(matrix)) if found else None


def propagate(
    name: str,
    suffix: str,
    arguments: tuple[str, ...],
    values: tuple[Any, ...],
) -> float:
    """Call ``rm_special_<name>_propagate`` and build the uncertain result.

    Raises:
        TypeError: An argument is not a number or a measurement, or the function has no
            uncertain form.
        SpecialError: C reported an error (an invalid std_dev, a bad input, an unavailable output).

    """
    if name not in PROPAGATED:
        message = f"{name}: uncertain inputs are not supported by this function"
        raise TypeError(message)
    lead = _PLAIN_LEADING.get(name, 0)
    split = [_split(name, v, a) for v, a in zip(values, arguments, strict=True)]
    if name in {"expint_en", "polygamma"} and split[0][0] != int(split[0][0]):
        message = f"{name}: argument 'n' must be a whole number"
        raise TypeError(message)
    for index in range(lead):
        if split[index][2]:
            message = f"{name}: argument {arguments[index]!r} must be a plain number"
            raise TypeError(message)
    nominals = [s[0] for s in split]
    sds = [s[1] for s in split]
    flags = [s[2] for s in split]
    single = suffix == "_f32"
    scalar = ctypes.c_float if single else ctypes.c_double
    count = len(values) - lead
    native = getattr(LIB, f"rm_special_{name}_propagate{suffix}")
    corr = correlation(list(values[lead:]), flags[lead:], sds[lead:])
    plain = [
        int(n) if name in {"expint_en", "polygamma"} else n for n in nominals[:lead]
    ]
    plain_types = [
        ctypes.c_uint32 if name in {"expint_en", "polygamma"} else scalar
    ] * lead
    inputs = (_Measured32 if single else _Measured64) * count
    packed = inputs(*[(n, s) for n, s in zip(nominals[lead:], sds[lead:], strict=True)])
    matrix = None if corr is None else (scalar * (count * count))(*corr)
    out = (_Out32 if single else _Out64)()
    gradient = (scalar * count)()
    detail = ErrorDetail()
    native.argtypes = [
        *plain_types,
        ctypes.POINTER(inputs),
        ctypes.POINTER(scalar),
        ctypes.POINTER(type(out)),
        ctypes.POINTER(scalar * count),
        ctypes.POINTER(ErrorDetail),
    ]
    native.restype = ctypes.c_int32
    code = native(
        *plain,
        ctypes.byref(packed),
        None if matrix is None else ctypes.cast(matrix, ctypes.POINTER(scalar)),
        ctypes.byref(out),
        ctypes.byref(gradient),
        ctypes.byref(detail),
    )
    check(code, detail)
    if out.note & 255 == _NOTE_NEAR_LIMIT:
        position = (out.note >> 8) - 1
        label = arguments[lead + position] if 0 <= position < count else "input"
        message = f"{name}: input {label!r} is near a limit or a formula seam"
        warnings.warn(NearLimitWarning(message), stacklevel=3)
    result: Any = out.value
    for i in range(count):
        if flags[lead + i]:
            result = result + gradient[i] * (values[lead + i] - nominals[lead + i])
    return result
