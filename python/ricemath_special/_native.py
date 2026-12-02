# Copyright (c) 2026 Kevin J. Rice
"""Load the C library and declare its ABI."""

import ctypes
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


_COUNTS = {
    "gamma": 1,
    "ln_gamma": 1,
    "gamma_sign": 1,
    "digamma": 1,
    "trigamma": 1,
    "erf": 1,
    "erfc": 1,
    "erfcx": 1,
    "dawson": 1,
    "erf_inv": 1,
    "erfc_inv": 1,
    "beta": 2,
    "ln_beta": 2,
    "gamma_ratio": 2,
    "pochhammer": 2,
    "gamma_p": 2,
    "gamma_q": 2,
    "gamma_p_inv": 2,
    "gamma_q_inv": 2,
    "beta_inc": 3,
    "beta_inc_inv": 3,
}


def load() -> ctypes.CDLL:
    """Find the shared library and register all function prototypes.

    Raises:
        LibraryNotFoundError: The selected path does not exist.

    """
    filename = {
        "darwin": "libricemath_special_capi.dylib",
        "win32": "ricemath_special_capi.dll",
    }.get(sys.platform, "libricemath_special_capi.so")
    fallback = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    configured = os.environ.get("RICEMATH_SPECIAL_LIB")
    selected = Path(configured) if configured is not None else fallback
    if not selected.is_file():
        message = f"C library missing: RICEMATH_SPECIAL_LIB={configured!r}; default={fallback}"
        raise LibraryNotFoundError(message)
    library = ctypes.CDLL(str(selected))
    for name, count in _COUNTS.items():
        for suffix, scalar in (("", ctypes.c_double), ("_f32", ctypes.c_float)):
            function = getattr(library, f"rm_special_{name}{suffix}")
            function.argtypes = [scalar] * count + [
                ctypes.POINTER(scalar),
                ctypes.POINTER(ErrorDetail),
            ]
            function.restype = ctypes.c_int32
    library.rm_special_error_kind.argtypes = [ctypes.c_int32]
    library.rm_special_error_kind.restype = ctypes.c_int32
    library.rm_special_error_kind_name.argtypes = [ctypes.c_int32]
    library.rm_special_error_kind_name.restype = ctypes.c_char_p
    library.rm_special_version.argtypes = []
    library.rm_special_version.restype = ctypes.c_char_p
    return library


LIB = load()
