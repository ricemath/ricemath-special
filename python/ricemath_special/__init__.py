# Copyright (c) 2026 Kevin J. Rice
"""Real special functions over the Rust C library, in f64 and f32."""

from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoConvergenceError as NoConvergenceError
from ._errors import NoValueError as NoValueError
from ._errors import SpecialError as SpecialError
from ._functions import dawson as dawson
from ._functions import dawson_f32 as dawson_f32
from ._functions import digamma as digamma
from ._functions import digamma_f32 as digamma_f32
from ._functions import erf as erf
from ._functions import erf_f32 as erf_f32
from ._functions import erf_inv as erf_inv
from ._functions import erf_inv_f32 as erf_inv_f32
from ._functions import erfc as erfc
from ._functions import erfc_f32 as erfc_f32
from ._functions import erfc_inv as erfc_inv
from ._functions import erfc_inv_f32 as erfc_inv_f32
from ._functions import erfcx as erfcx
from ._functions import erfcx_f32 as erfcx_f32
from ._functions import gamma as gamma
from ._functions import gamma_f32 as gamma_f32
from ._functions import gamma_sign as gamma_sign
from ._functions import gamma_sign_f32 as gamma_sign_f32
from ._functions import ln_gamma as ln_gamma
from ._functions import ln_gamma_f32 as ln_gamma_f32
from ._functions import trigamma as trigamma
from ._functions import trigamma_f32 as trigamma_f32
from ._native import LIB as _LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

__version__: str = _LIB.rm_special_version().decode()

__all__ = [
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "SpecialError",
    "__version__",
    "dawson",
    "dawson_f32",
    "digamma",
    "digamma_f32",
    "erf",
    "erf_f32",
    "erf_inv",
    "erf_inv_f32",
    "erfc",
    "erfc_f32",
    "erfc_inv",
    "erfc_inv_f32",
    "erfcx",
    "erfcx_f32",
    "gamma",
    "gamma_f32",
    "gamma_sign",
    "gamma_sign_f32",
    "ln_gamma",
    "ln_gamma_f32",
    "trigamma",
    "trigamma_f32",
]
