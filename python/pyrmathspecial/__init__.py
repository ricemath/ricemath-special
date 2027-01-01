# Copyright (c) 2026 Kevin J. Rice
"""Real special functions over the Rust library, in f64 and f32.

The compiled pyo3 module ``pyrmathspecial._native_pyo3`` is used when it is present (the wheel holds
it); otherwise the ctypes layer over the C library of capi/ is used. Both give the same names,
signatures and error classes.
"""

import functools
import importlib
import inspect
from collections.abc import Callable
from types import ModuleType

from . import _bessel, _errors, _functions, _stable, _uncertain
from ._bulk import call_array as call_array
from ._bulk import call_batch as call_batch
from ._bulk_stats import BulkStatistics as BulkStatistics
from ._native import LIB as _LIB
from ._number_forms import _install
from ._native import LibraryNotFoundError as LibraryNotFoundError
from ._uncertain import NearLimitWarning as NearLimitWarning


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
_FUNCTIONS_TABLE = _functions.TABLE
_ERROR_NAMES = (
    "InvalidInputError",
    "NoConvergenceError",
    "NoValueError",
    "SpecialError",
)

__version__: str = _LIB.rm_special_version().decode()

# The function names come from the table in _functions; __init__.pyi declares every name statically.
globals().update(
    {name: getattr(_ERRORS, name) for name in _ERROR_NAMES},
    **{name: getattr(_FUNCTIONS, name) for name in _functions.NAMES},
    **{name: getattr(_stable, name) for name in _stable.NAMES},
    **{name: getattr(_bessel, name) for name in _bessel.NAMES},
    __all__=[
        *_ERROR_NAMES,
        "LibraryNotFoundError",
        "NearLimitWarning",
        *_functions.NAMES,
        *_stable.NAMES,
        *_bessel.NAMES,
        "call_array",
        "call_batch",
        "BulkStatistics",
        "__version__",
    ],
)


def _with_measured(plain: Callable[..., float], name: str, suffix: str) -> Callable[..., float]:
    """Wrap a pyo3 function: only a TypeError from a non-number leads to the uncertain path."""
    arguments = tuple(inspect.signature(plain).parameters)

    @functools.wraps(plain)
    def function(*args: float, **kwargs: float) -> float:
        try:
            return plain(*args, **kwargs)
        except TypeError:
            bound = inspect.signature(plain).bind(*args, **kwargs)
            return _uncertain.propagate(name, suffix, arguments, tuple(bound.arguments.values()))

    return function


if _NATIVE_PYO3 is not None:
    for _name, *_ in _FUNCTIONS_TABLE:
        if _name in _functions.PLAIN_ONLY:
            continue
        for _suffix in ("", "_f32"):
            globals()[_name + _suffix] = _with_measured(
                getattr(_NATIVE_PYO3, _name + _suffix),
                _name,
                _suffix,
            )

# Number-type dispatch keeps the selected backend as the plain-call target.

_install(globals())
