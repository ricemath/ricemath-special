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
    ("beta_inc_c", "a", "b", "x"),
    ("binomial", "n", "k"),
    ("binomial_cdf", "k", "n", "p"),
    ("dilog", "x"),
    ("dirichlet_eta", "s"),
    ("expint_e1", "x"),
    ("expint_en", "n", "x"),
    ("f_cdf", "d1", "d2", "x"),
    ("f_sf", "d1", "d2", "x"),
    ("hurwitz_zeta", "s", "q"),
    ("ln_binomial", "n", "k"),
    ("ln_erfc", "x"),
    ("ln_normal_cdf", "x"),
    ("ln_normal_quantile", "ln_p"),
    ("ln_pochhammer", "x", "n"),
    ("normal_cdf", "x"),
    ("normal_quantile", "p"),
    ("normal_quantile_upper", "q"),
    ("polygamma", "n", "x"),
    ("student_t_cdf", "df", "t"),
    ("zeta", "s"),
    ("zetac", "s"),
    ("hyp1f1", "a", "b", "x"),
    ("hyp1f1_regularized", "a", "b", "x"),
    ("hyperu", "a", "b", "x"),
    ("hyp2f1", "a", "b", "c", "x"),
    ("hyp2f1_regularized", "a", "b", "c", "x"),
    ("polylog", "s", "x"),
    ("fermi_dirac", "s", "x"),
    ("fermi_dirac_minus_half", "x"),
    ("fermi_dirac_half", "x"),
    ("fermi_dirac_three_halves", "x"),
    ("bose_einstein", "s", "x"),
    ("fresnel_c", "x"),
    ("fresnel_s", "x"),
    ("fresnel_f", "x"),
    ("fresnel_g", "x"),
    ("sin_integral", "x"),
    ("sin_integral_si", "x"),
    ("cos_integral", "x"),
    ("cos_integral_cin", "x"),
    ("sinh_integral", "x"),
    ("cosh_integral", "x"),
    ("trig_integral_f", "x"),
    ("trig_integral_g", "x"),
    ("fresnel", "x"),
    ("sin_cos_integral", "x"),
    ("expint_ein", "x"),
    ("expint_ei", "x"),
    ("expint_ei_scaled", "x"),
    ("log_integral", "x"),
    ("log_integral_offset", "x"),
    ("chi2_cdf", "x", "k"),
    ("chi2_sf", "x", "k"),
    ("chi_square_quantile", "p", "k"),
    ("chi_square_quantile_upper", "q", "k"),
    ("poisson_cdf", "k", "mean"),
    ("poisson_sf", "k", "mean"),
    ("student_t_sf", "t", "df"),
    ("student_t_ppf", "p", "df"),
    ("student_t_two_sided_quantile", "confidence", "df"),
    ("gamma_dist_cdf", "x", "shape", "scale"),
    ("gamma_dist_sf", "x", "shape", "scale"),
    ("gamma_dist_quantile", "p", "shape", "scale"),
    ("f_quantile", "p", "d1", "d2"),
    ("f_quantile_upper", "q", "d1", "d2"),
    ("binomial_sf", "k", "n", "p"),
    ("neg_binomial_cdf", "k", "r", "p"),
)
# Functions with one real argument and two C outputs; the Python result is a pair.
_PAIRS = ("fresnel", "sin_cos_integral")


# Functions whose first argument `n` is an unsigned 32-bit integer in C.
INTEGER_FIRST = frozenset(["expint_en", "polygamma"])
_MAX_U32 = 2**32 - 1


_Result = float | tuple[float, float]


def _make(name: str, arguments: tuple[str, ...], suffix: str) -> Callable[..., _Result]:
    scalar = ctypes.c_float if suffix else ctypes.c_double
    native = getattr(LIB, f"rm_special_{name}{suffix}")
    integer = name in INTEGER_FIRST
    pair = name in _PAIRS
    signature = Signature(
        [
            Parameter(
                item,
                Parameter.POSITIONAL_OR_KEYWORD,
                annotation=int if integer and item == "n" else float,
            )
            for item in arguments
        ],
        return_annotation=tuple[float, float] if pair else float,
    )

    def function(*args: float, **kwargs: float) -> _Result:
        bound = signature.bind(*args, **kwargs)
        if integer:
            order = bound.arguments["n"]
            if isinstance(order, int) and not 0 <= order <= _MAX_U32:
                message = f"{name}: n must be in 0..={_MAX_U32}"
                raise OverflowError(message)
        output, detail = scalar(), ErrorDetail()
        if pair:
            second = scalar()
            code = native(
                *bound.arguments.values(),
                ctypes.byref(output),
                ctypes.byref(second),
                ctypes.byref(detail),
            )
            check(code, detail)
            return output.value, second.value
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


def _make_pair(suffix: str) -> Callable[..., tuple[float, float]]:
    """Make ln_hyp1f1: the C function writes ln|M| and the sign of M into two values."""
    scalar = ctypes.c_float if suffix else ctypes.c_double
    native = getattr(LIB, f"rm_special_ln_hyp1f1{suffix}")
    native.argtypes = [scalar] * 3 + [ctypes.POINTER(scalar), ctypes.POINTER(ErrorDetail)]
    native.restype = ctypes.c_int32

    def function(a: float, b: float, x: float) -> tuple[float, float]:
        output, detail = (scalar * 2)(), ErrorDetail()
        code = native(a, b, x, output, ctypes.byref(detail))
        check(code, detail)
        return output[0], output[1]

    for attribute in ("__name__", "__qualname__"):
        setattr(function, attribute, "ln_hyp1f1" + suffix)
    function.__doc__ = (
        f"Call the Rust function `ln_hyp1f1` in {'f32' if suffix else 'f64'}: (ln|M|, sign)."
    )
    return function


for _suffix in ("", "_f32"):
    globals()["ln_hyp1f1" + _suffix] = _make_pair(_suffix)

TABLE = _FUNCTIONS
# These functions have no measured (uncertain) form; they are called with plain numbers only.
PLAIN_ONLY = frozenset(
    {
        "hyp1f1",
        "hyp1f1_regularized",
        "hyperu",
        "hyp2f1",
        "hyp2f1_regularized",
        "polylog",
        "fermi_dirac",
        "fermi_dirac_minus_half",
        "fermi_dirac_half",
        "fermi_dirac_three_halves",
        "bose_einstein",
    },
)
NAMES = (
    *(name + suffix for name, *_ in _FUNCTIONS for suffix in ("", "_f32")),
    "ln_hyp1f1",
    "ln_hyp1f1_f32",
)
