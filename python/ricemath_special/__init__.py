# Copyright (c) 2026 Kevin J. Rice
"""Real special functions over the Rust C library, in f64 and f32."""

from . import _functions
from ._errors import InvalidInputError as InvalidInputError
from ._errors import NoConvergenceError as NoConvergenceError
from ._errors import NoValueError as NoValueError
from ._errors import SpecialError as SpecialError
from ._native import LIB as _LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError

globals().update({name: getattr(_functions, name) for name in _functions.__all__})

__version__: str = _LIB.rm_special_version().decode()

__all__ = [name for name in globals() if not name.startswith("_")] + ["__version__"]
