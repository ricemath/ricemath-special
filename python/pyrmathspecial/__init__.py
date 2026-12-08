# Copyright (c) 2026 Kevin J. Rice
"""Real special functions over the Rust library, in f64 and f32.

The compiled pyo3 module ``pyrmathspecial._native_pyo3`` is used when it is present (the wheel holds
it); otherwise the ctypes layer over the C library of capi/ is used. Both give the same names,
signatures and error classes.
"""

import importlib
from types import ModuleType

from . import _errors, _functions
from ._native import LIB as _LIB
from ._native import LibraryNotFoundError as LibraryNotFoundError


def _load_pyo3() -> ModuleType | None:
    """Return the compiled module, or None when it cannot be imported."""
    try:
        return importlib.import_module(__name__ + "._native_pyo3")
    except ImportError:
        return None


_NATIVE_PYO3 = _load_pyo3()
# The module that gives the functions and error classes: the pyo3 module, else the ctypes layer.
_BACKEND_NAME: str = "ctypes" if _NATIVE_PYO3 is None else "pyo3"
_ERRORS: ModuleType = _errors if _NATIVE_PYO3 is None else _NATIVE_PYO3
_FUNCTIONS: ModuleType = _functions if _NATIVE_PYO3 is None else _NATIVE_PYO3
_ERROR_NAMES = ("InvalidInputError", "NoConvergenceError", "NoValueError", "SpecialError")

__version__: str = _LIB.rm_special_version().decode()

# The function names come from the table in _functions; __init__.pyi declares every name statically.
globals().update(
    {name: getattr(_ERRORS, name) for name in _ERROR_NAMES},
    **{name: getattr(_FUNCTIONS, name) for name in _functions.NAMES},
    __all__=[*_ERROR_NAMES, "LibraryNotFoundError", *_functions.NAMES, "__version__"],
)
