# Copyright (c) 2026 Kevin J. Rice
"""Load the C library and declare its ABI."""

import ctypes
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured or repository C library could not be found."""


class ErrorDetail(ctypes.Structure):
    """Caller-owned mirror of rm_special_error_detail."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


_COUNTS = (
    (1, ("gamma", "ln_gamma", "gamma_sign", "digamma", "trigamma")),
    (1, ("struve_h0", "struve_h1", "struve_l0", "struve_l1")),
    (1, ("erf", "erfc", "erfcx", "dawson", "erf_inv", "erfc_inv")),
    (2, ("beta", "ln_beta", "gamma_ratio", "pochhammer")),
    (2, ("gamma_p", "gamma_q", "gamma_p_inv", "gamma_q_inv")),
    (
        2,
        (
            *("chi2_cdf", "chi2_sf", "chi_square_quantile", "chi_square_quantile_upper"),
            *("poisson_cdf", "poisson_sf", "student_t_sf", "student_t_ppf"),
            "student_t_two_sided_quantile",
        ),
    ),
    (
        3,
        (
            *("gamma_dist_cdf", "gamma_dist_sf", "gamma_dist_quantile"),
            *("f_quantile", "f_quantile_upper", "binomial_sf", "neg_binomial_cdf"),
        ),
    ),
    (3, ("beta_inc", "beta_inc_inv", "beta_inc_c", "binomial_cdf", "f_cdf", "f_sf")),
    (
        1,
        (
            "dilog",
            "dirichlet_eta",
            "expint_e1",
            "ln_erfc",
            "ln_normal_cdf",
            "ln_normal_quantile",
            "normal_cdf",
            "normal_quantile",
            "normal_quantile_upper",
            "zeta",
            "zetac",
        ),
    ),
    (
        1,
        (
            *("fresnel_c", "fresnel_s", "fresnel_f", "fresnel_g"),
            *("sin_integral", "sin_integral_si", "cos_integral", "cos_integral_cin"),
            *("sinh_integral", "cosh_integral", "trig_integral_f", "trig_integral_g"),
            *("expint_ein", "expint_ei", "expint_ei_scaled"),
            *("log_integral", "log_integral_offset"),
        ),
    ),
    (2, ("binomial", "ln_binomial", "ln_pochhammer", "hurwitz_zeta", "student_t_cdf")),
    (3, ("hyp1f1", "hyp1f1_regularized", "hyperu")),
    (4, ("hyp2f1", "hyp2f1_regularized")),
    (2, ("polylog", "fermi_dirac", "bose_einstein")),
    (1, ("fermi_dirac_minus_half", "fermi_dirac_half", "fermi_dirac_three_halves")),
)
# Functions with a leading unsigned 32-bit integer argument and one real argument.
_INTEGER_FIRST = ("expint_en", "polygamma")


def _module_file() -> Path | None:
    """Return the file of the pyo3 module without importing it, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    if spec is None or spec.origin is None:
        return None
    return Path(spec.origin)


def _register(library: ctypes.CDLL) -> None:
    """Register the prototypes of all special functions."""
    for name, count in ((name, count) for count, names in _COUNTS for name in names):
        for suffix, scalar in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
            function = getattr(library, f"rm_special_{name}{suffix}")
            function.argtypes = [scalar] * count + [
                ctypes.POINTER(scalar),
                ctypes.POINTER(ErrorDetail),
            ]
            function.restype = ctypes.c_int32
    for name in ("fresnel", "sin_cos_integral"):
        for suffix, scalar in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
            function = getattr(library, f"rm_special_{name}{suffix}")
            function.argtypes = [
                scalar,
                ctypes.POINTER(scalar),
                ctypes.POINTER(scalar),
                ctypes.POINTER(ErrorDetail),
            ]
            function.restype = ctypes.c_int32
    for name in _INTEGER_FIRST:
        for suffix, scalar in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
            function = getattr(library, f"rm_special_{name}{suffix}")
            function.argtypes = [
                ctypes.c_uint32,
                scalar,
                ctypes.POINTER(scalar),
                ctypes.POINTER(ErrorDetail),
            ]
            function.restype = ctypes.c_int32


def load() -> ctypes.CDLL:
    """Find the shared library and register all function prototypes.

    The search order is RICEMATH_SPECIAL_LIB, then ``_lib/`` next to this file
    (an installed wheel), then the repository's ``target/release/``, then the file of the
    compiled pyo3 module, which exports the C functions (a source package has no ``_lib/``).

    Raises:
        LibraryNotFoundError: The selected path does not exist.

    """
    filename = {
        "darwin": "libricemath_special_capi.dylib",
        "win32": "ricemath_special_capi.dll",
    }.get(sys.platform, "libricemath_special_capi.so")
    bundled = Path(__file__).resolve().parent / "_lib" / filename
    fallback = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    module = _module_file()
    configured = os.environ.get("RICEMATH_SPECIAL_LIB")
    if configured is not None:
        selected = Path(configured)
    elif bundled.is_file():
        selected = bundled
    elif fallback.is_file() or module is None:
        selected = fallback
    else:
        selected = module
    if not selected.is_file():
        message = (
            f"C library missing: RICEMATH_SPECIAL_LIB={configured!r}; "
            f"installed={bundled}; default={fallback}; pyo3 module={module}"
        )
        raise LibraryNotFoundError(message)
    library = ctypes.CDLL(str(selected))
    _register(library)
    library.rm_special_error_kind.argtypes = [ctypes.c_int32]
    library.rm_special_error_kind.restype = ctypes.c_int32
    library.rm_special_error_kind_name.argtypes = [ctypes.c_int32]
    library.rm_special_error_kind_name.restype = ctypes.c_char_p
    library.rm_special_version.argtypes = []
    library.rm_special_version.restype = ctypes.c_char_p
    return library


LIB = load()
