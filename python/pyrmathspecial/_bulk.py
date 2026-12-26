# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: ANN401, SLF001, PLR2004, PLC0415, PLR0913, PLR0917, FBT001, RUF100
"""One call for a whole array: ``call_batch`` (buffer protocol) and ``call_array`` (NumPy extra)."""

import ctypes
import importlib
from collections.abc import Callable, Sequence
from typing import Any

from ._bulk_stats import BulkStatistics
from ._native import LIB

_LIB_CALL = LIB.rm_special_call_batch
_LIB_CALL.argtypes = [
    ctypes.c_int32,
    ctypes.c_size_t,
    ctypes.c_size_t,
    ctypes.POINTER(ctypes.c_void_p),
    ctypes.c_size_t,
    ctypes.POINTER(ctypes.c_void_p),
    ctypes.c_void_p,
]
_LIB_CALL.restype = ctypes.c_int32
LIB.rm_special_function_id.argtypes = [ctypes.c_char_p, ctypes.POINTER(ctypes.c_int32)]
LIB.rm_special_function_id.restype = ctypes.c_int32
LIB.rm_special_function_count.argtypes = []
LIB.rm_special_function_count.restype = ctypes.c_int32
LIB.rm_special_function_arity.argtypes = [ctypes.c_int32]
LIB.rm_special_function_arity.restype = ctypes.c_int32
LIB.rm_special_function_name.argtypes = [
    ctypes.c_int32,
    ctypes.c_char_p,
    ctypes.c_size_t,
]
LIB.rm_special_function_name.restype = ctypes.c_int32
_EXTRA = "numpy"
_MESSAGE = "call_array needs NumPy: install the extra with `pip install pyrmathspecial[numpy]`"


def function_id(name: str) -> int:
    """Return the id of a bulk function, or raise ``KeyError`` for an unknown name."""
    found = ctypes.c_int32(-1)
    if LIB.rm_special_function_id(name.encode(), ctypes.byref(found)) != 0:
        message = f"no bulk function named {name!r}"
        raise KeyError(message)
    return found.value


def function_names() -> tuple[str, ...]:
    """Return the names of all bulk functions, in the order of their ids."""
    names = []
    for k in range(LIB.rm_special_function_count()):
        buffer = ctypes.create_string_buffer(64)
        LIB.rm_special_function_name(k, buffer, len(buffer))
        names.append(buffer.value.decode())
    return tuple(names)


def _address(buffer: Any, *, write: bool) -> tuple[int, int, Any]:
    """Return the address and the length of a contiguous buffer of doubles, and a keep-alive."""
    view = memoryview(buffer)
    if view.format not in ("d", "<d", "=d") or not view.c_contiguous or view.ndim != 1:
        message = "a buffer must be a one-dimensional contiguous buffer of float64"
        raise TypeError(message)
    return _view_address(view, write=write)


def _view_address(view: memoryview, *, write: bool) -> tuple[int, int, Any]:
    if view.readonly:
        if write:
            message = "an output buffer is read-only"
            raise ValueError(message)
        # A read-only input is copied once, so the library can read from a stable address.
        copy = (ctypes.c_double * len(view)).from_buffer_copy(view)
        return ctypes.addressof(copy), len(view), copy
    cells = (ctypes.c_double * len(view)).from_buffer(view)
    return ctypes.addressof(cells), len(view), (cells, view)


def _check_code(name: str, code: int) -> None:
    if code != 0:
        message = f"bulk call of {name!r} failed with code {code}"
        raise ValueError(message)


def _ctypes_call(
    name: str,
    inputs: Sequence[Any],
    outputs: Sequence[Any],
    status: Any,
) -> int:
    """One call into the C library; ctypes releases the interpreter lock during it."""
    function = function_id(name)
    keep = []
    rows_view = memoryview(status)
    if rows_view.format not in ("i", "<i", "=i", "l") or rows_view.itemsize != 4:
        message = "the status buffer must hold int32"
        raise TypeError(message)
    cells = (ctypes.c_int32 * len(rows_view)).from_buffer(rows_view)
    rows = len(rows_view)
    in_ptrs = (ctypes.c_void_p * len(inputs))()
    for k, item in enumerate(inputs):
        address, length, hold = _address(item, write=False)
        if length != rows:
            message = "an input has the wrong length"
            raise ValueError(message)
        in_ptrs[k] = address
        keep.append(hold)
    out_ptrs = (ctypes.c_void_p * len(outputs))()
    for k, item in enumerate(outputs):
        address, length, hold = _address(item, write=True)
        if length != rows:
            message = "an output has the wrong length"
            raise ValueError(message)
        out_ptrs[k] = address
        keep.append(hold)
    code = _LIB_CALL(
        function,
        rows,
        len(inputs),
        in_ptrs,
        len(outputs),
        out_ptrs,
        ctypes.addressof(cells),
    )
    del keep, cells
    return int(code)


def _native_pyo3() -> Any:
    return getattr(
        importlib.import_module(__package__ or "pyrmathspecial"),
        "_NATIVE_PYO3",
        None,
    )


def _pyo3_call(
    name: str,
    inputs: Sequence[Any],
    outputs: Sequence[Any],
    status: Any,
) -> int:
    native = _native_pyo3()
    return int(native.bulk_call_batch(function_id(name), inputs, outputs, status))


def _backend() -> Callable[[str, Sequence[Any], Sequence[Any], Any], int]:
    native = _native_pyo3()
    if native is not None and hasattr(native, "bulk_call_batch"):
        return _pyo3_call
    return _ctypes_call


def _wants_stats(
    summary: bool,
    limits: Sequence[float] | None,
    histogram: tuple[float, float, int] | None,
    groups: Sequence[int] | None,
    stats: BulkStatistics | None,
) -> bool:
    return bool(summary or limits or histogram is not None or groups is not None or stats)


def _status_address(status: Any) -> tuple[int, int, Any]:
    view = memoryview(status)
    if view.format not in ("i", "<i", "=i", "l") or view.itemsize != 4:
        message = "the status buffer must hold int32"
        raise TypeError(message)
    cells = (ctypes.c_int32 * len(view)).from_buffer(view)
    return ctypes.addressof(cells), len(view), (cells, view)


def _stats_call(
    name: str,
    inputs: Sequence[Any],
    values: Any,
    status: Any,
    stats: BulkStatistics,
    first_row: int,
) -> int:
    """One call into the statistics function of the C library; ctypes releases the lock."""
    if first_row < 0:
        message = "first_row must not be negative"
        raise ValueError(message)
    function = function_id(name)
    keep = []
    in_ptrs = (ctypes.c_void_p * len(inputs))()
    rows = -1
    for k, item in enumerate(inputs):
        address, length, hold = _address(item, write=False)
        if rows not in (-1, length):
            message = "an input has the wrong length"
            raise ValueError(message)
        rows = length
        in_ptrs[k] = address
        keep.append(hold)
    rows = max(rows, 0)
    out_address = status_address = None
    if values is not None:
        out_address, length, hold = _address(values, write=True)
        if length != rows:
            message = "an output has the wrong length"
            raise ValueError(message)
        keep.append(hold)
    if status is not None:
        status_address, length, hold = _status_address(status)
        if length != rows:
            message = "the status buffer has the wrong length"
            raise ValueError(message)
        keep.append(hold)
    code = stats._run(function, rows, first_row, in_ptrs, len(inputs), out_address, status_address)
    del keep
    return code


def call_batch(
    name: str,
    inputs: Sequence[Any],
    outputs: Sequence[Any],
    status: Any = None,
    *,
    summary: bool = False,
    limits: Sequence[float] | None = None,
    histogram: tuple[float, float, int] | None = None,
    groups: Sequence[int] | None = None,
    values: bool = True,
    first_row: int = 0,
    stats: BulkStatistics | None = None,
) -> BulkStatistics | None:
    """Call a function for every row, with one call into the library.

    ``inputs`` has one float64 buffer per input of the function (``array.array('d')``, a NumPy
    array, a ``memoryview``). ``outputs`` has one writable float64 buffer, and ``status`` is a
    writable int32 buffer. All have the same length. A bad row gets NaN and a status that is not
    0; the other rows are unchanged. The interpreter lock is released during the call.

    With no statistics parameter the call returns ``None``, as before. Statistics are optional:
    ``summary=True``, ``limits=[...]``, ``histogram=(low, high, bins)`` and ``groups=ids`` (a group
    number for each row of the whole file) make the call return a ``BulkStatistics``, calculated
    in the library in the same pass. ``values=False`` gives the statistics only: ``outputs`` may
    be empty and ``status`` may be ``None``. ``first_row`` is the number of the first row of this
    call in the whole file; pass the returned object back as ``stats=`` to continue over chunks.
    The statistics describe the results of the formula, not the uncertainty of the inputs; a failed
    row is counted and left out.

    Raises:
        KeyError: The name is not in the table.
        ValueError: The call itself is wrong (the number of columns), found before any write.
        TypeError: A buffer has the wrong type.

    """
    if not _wants_stats(summary, limits, histogram, groups, stats):
        if first_row != 0 or not values:
            message = "first_row and values=False need a statistics parameter"
            raise ValueError(message)
        _check_code(name, _backend()(name, inputs, outputs, status))
        return None
    if stats is None:
        stats = BulkStatistics(
            summary=summary,
            limits=limits or (),
            histogram=histogram,
            groups=groups,
        )
    elif summary or limits or histogram is not None or groups is not None:
        message = "give either stats or the statistics parameters, not both"
        raise ValueError(message)
    column = outputs[0] if values and outputs else None
    if values and column is None:
        message = "an output buffer is needed unless values=False"
        raise ValueError(message)
    _check_code(name, _stats_call(name, inputs, column, status, stats, first_row))
    return stats


def call_array(
    name: str,
    inputs: Sequence[Any],
    *,
    summary: bool = False,
    limits: Sequence[float] | None = None,
    histogram: tuple[float, float, int] | None = None,
    groups: Sequence[int] | None = None,
    values: bool = True,
    first_row: int = 0,
    stats: BulkStatistics | None = None,
) -> tuple[Any, ...]:
    """Call a function for lists, NumPy arrays or pandas columns; return ``(values, status)``.

    Needs the NumPy extra. Raises ``ImportError`` that names the extra when NumPy is missing.
    With a statistics parameter (see ``call_batch``) the return value is ``(values, status,
    statistics)``; with ``values=False`` no result array is made and ``values`` and ``status``
    are ``None``.
    """
    try:
        import numpy as np
    except ImportError as error:
        raise ImportError(_MESSAGE) from error
    columns = [np.ascontiguousarray(np.asarray(c, dtype=np.float64)) for c in inputs]
    rows = len(columns[0]) if columns else 0
    if not _wants_stats(summary, limits, histogram, groups, stats):
        if first_row != 0 or not values:
            message = "first_row and values=False need a statistics parameter"
            raise ValueError(message)
        out = np.empty(rows, dtype=np.float64)
        code = np.zeros(rows, dtype=np.int32)
        call_batch(name, columns, [out], code)
        return out, code
    out = np.empty(rows, dtype=np.float64) if values else None
    code = np.zeros(rows, dtype=np.int32) if values else None
    result = call_batch(
        name,
        columns,
        [out] if values else [],
        code,
        summary=summary,
        limits=limits,
        histogram=histogram,
        groups=groups,
        values=values,
        first_row=first_row,
        stats=stats,
    )
    return out, code, result


__all__ = ["call_array", "call_batch", "function_id", "function_names"]
