# Copyright (c) 2026 Kevin J. Rice
# ruff: noqa: ANN401, PLR2004, PLR0913, RUF100
"""Statistics of the results of a bulk call: summary, limits, histogram and groups.

The calculation is in the library (``rm_special_call_batch_stats``); this module only moves the
options to a C structure and the numbers back. The statistics describe the results of the formula,
not the uncertainty of the inputs. A failed row is counted and left out of the other parts.
"""

import ctypes
import math
from collections.abc import Sequence
from dataclasses import dataclass
from typing import Any

from ._native import LIB

MAX_LIMITS = 16
MAX_BINS = 256


class _Summary(ctypes.Structure):
    _fields_ = (("state", ctypes.c_uint64 * 10),)


class _Values(ctypes.Structure):
    _fields_ = (
        ("count", ctypes.c_uint64),
        ("failed", ctypes.c_uint64),
        ("mean", ctypes.c_double),
        ("std_dev", ctypes.c_double),
        ("min_row", ctypes.c_uint64),
        ("min", ctypes.c_double),
        ("max_row", ctypes.c_uint64),
        ("max", ctypes.c_double),
    )


class _Limit(ctypes.Structure):
    _fields_ = (
        ("limit", ctypes.c_double),
        ("below", ctypes.c_uint64),
        ("at_or_above", ctypes.c_uint64),
    )


class _Stats(ctypes.Structure):
    _fields_ = (
        ("size", ctypes.c_size_t),
        ("summary", ctypes.POINTER(_Summary)),
        ("n_limits", ctypes.c_size_t),
        ("limits", ctypes.POINTER(_Limit)),
        ("n_bins", ctypes.c_size_t),
        ("hist_low", ctypes.c_double),
        ("hist_high", ctypes.c_double),
        ("bin_counts", ctypes.POINTER(ctypes.c_uint64)),
        ("hist_below", ctypes.c_uint64),
        ("hist_above", ctypes.c_uint64),
        ("n_groups", ctypes.c_size_t),
        ("groups", ctypes.POINTER(_Summary)),
        ("n_group_ids", ctypes.c_size_t),
        ("group_ids", ctypes.POINTER(ctypes.c_uint32)),
    )


LIB.rm_special_call_batch_stats.argtypes = [
    ctypes.c_int32,
    ctypes.c_size_t,
    ctypes.c_uint64,
    ctypes.c_size_t,
    ctypes.POINTER(ctypes.c_void_p),
    ctypes.c_void_p,
    ctypes.c_void_p,
    ctypes.POINTER(_Stats),
]
LIB.rm_special_call_batch_stats.restype = ctypes.c_int32
LIB.rm_special_summary_init.argtypes = [ctypes.POINTER(_Summary), ctypes.c_size_t]
LIB.rm_special_summary_init.restype = ctypes.c_int32
LIB.rm_special_summary_values_get.argtypes = [
    ctypes.POINTER(_Summary),
    ctypes.POINTER(_Values),
]
LIB.rm_special_summary_values_get.restype = ctypes.c_int32
LIB.rm_special_bulk_stats_merge.argtypes = [
    ctypes.POINTER(_Stats),
    ctypes.POINTER(_Stats),
]
LIB.rm_special_bulk_stats_merge.restype = ctypes.c_int32


@dataclass(frozen=True)
class Summary:
    """The summary of some results. With ``count`` 0 the mean, deviation, smallest and largest are NaN."""

    count: int
    failed: int
    mean: float
    std_dev: float
    min_row: int
    min: float
    max_row: int
    max: float


@dataclass(frozen=True)
class Limit:
    """The rows below ``limit`` and the rows at or above it."""

    limit: float
    below: int
    at_or_above: int


@dataclass(frozen=True)
class Histogram:
    """Bin counts between ``low`` and ``high``; ``below`` and ``above`` count the rows outside."""

    low: float
    high: float
    counts: tuple[int, ...]
    below: int
    above: int

    def quantile_bounds(self, q: float) -> tuple[float, float] | None:
        """Return the two bin edges that hold the quantile ``q`` (0 to 1), or ``None``.

        A percentile from a histogram is a range between two bin edges, not one number.
        ``None`` when no row is inside the bins or when the quantile lies outside them.
        """
        total = self.below + sum(self.counts) + self.above
        if not 0.0 <= q <= 1.0 or total == 0:
            return None
        target = q * total
        running = float(self.below)
        width = (self.high - self.low) / len(self.counts)
        for k, count in enumerate(self.counts):
            running += count
            if running >= target and count > 0:
                return self.low + k * width, self.low + (k + 1) * width
        return None


def _summary_of(raw: _Summary) -> Summary:
    values = _Values()
    LIB.rm_special_summary_values_get(ctypes.byref(raw), ctypes.byref(values))
    return Summary(
        int(values.count),
        int(values.failed),
        float(values.mean),
        float(values.std_dev),
        int(values.min_row),
        float(values.min),
        int(values.max_row),
        float(values.max),
    )


class BulkStatistics:
    """The statistics of a bulk call, with named fields and ``merge``.

    Fields: ``summary`` (a ``Summary`` or ``None``), ``limits`` (a tuple of ``Limit``),
    ``histogram`` (a ``Histogram`` or ``None``) and ``groups`` (a tuple of ``Summary``, one for
    each group number). Pass the object back as ``stats=`` to a later call to continue over chunks
    of a file; join the objects of several threads with ``merge``.
    """

    def __init__(
        self,
        *,
        summary: bool = True,
        limits: Sequence[float] = (),
        histogram: tuple[float, float, int] | None = None,
        groups: Sequence[int] | None = None,
    ) -> None:
        """Make empty statistics with the parts that are asked for."""
        limit_list = [float(v) for v in limits]
        if len(limit_list) > MAX_LIMITS:
            message = f"at most {MAX_LIMITS} limits"
            raise ValueError(message)
        self._summary = _Summary() if summary else None
        if self._summary is not None:
            LIB.rm_special_summary_init(ctypes.byref(self._summary), 1)
        self._limits = (_Limit * max(len(limit_list), 1))()
        for k, v in enumerate(limit_list):
            self._limits[k].limit = v
        self._n_limits = len(limit_list)
        low = high = 0.0
        bins = 0
        if histogram is not None:
            low, high, bins = (
                float(histogram[0]),
                float(histogram[1]),
                int(histogram[2]),
            )
            if (
                not 0 < bins <= MAX_BINS
                or not low < high
                or not math.isfinite(high - low)
            ):
                message = f"histogram needs low < high and 1 to {MAX_BINS} bins"
                raise ValueError(message)
        self._low, self._high, self._bins = low, high, bins
        self._counts = (ctypes.c_uint64 * max(bins, 1))()
        self._ids: Any = None
        self._n_ids = 0
        self._n_groups = 0
        self._group_cells: Any = None
        if groups is not None:
            self._set_groups(groups)
        self._struct = self._build()

    def _set_groups(self, groups: Sequence[int]) -> None:
        ids = [int(g) for g in groups]
        if any(g < 0 or g > 0xFFFFFFFF for g in ids):
            message = "a group number must be between 0 and 2**32 - 1"
            raise ValueError(message)
        self._ids = (ctypes.c_uint32 * max(len(ids), 1))(*ids)
        self._n_ids = len(ids)
        self._n_groups = max(ids, default=-1) + 1
        self._group_cells = (_Summary * max(self._n_groups, 1))()
        LIB.rm_special_summary_init(self._group_cells, self._n_groups)

    def _build(self) -> _Stats:
        s = _Stats()
        s.size = ctypes.sizeof(_Stats)
        if self._summary is not None:
            s.summary = ctypes.pointer(self._summary)
        s.n_limits = self._n_limits
        if self._n_limits:
            s.limits = ctypes.cast(self._limits, ctypes.POINTER(_Limit))
        s.n_bins = self._bins
        s.hist_low, s.hist_high = self._low, self._high
        if self._bins:
            s.bin_counts = ctypes.cast(self._counts, ctypes.POINTER(ctypes.c_uint64))
        s.n_groups = self._n_groups
        if self._n_groups:
            s.groups = ctypes.cast(self._group_cells, ctypes.POINTER(_Summary))
        s.n_group_ids = self._n_ids
        if self._n_ids:
            s.group_ids = ctypes.cast(self._ids, ctypes.POINTER(ctypes.c_uint32))
        return s

    @property
    def summary(self) -> Summary | None:
        """The summary of all rows, or ``None`` when it was not asked for."""
        return None if self._summary is None else _summary_of(self._summary)

    @property
    def limits(self) -> tuple[Limit, ...]:
        """The counts on each side of each limit."""
        return tuple(
            Limit(
                self._limits[k].limit,
                int(self._limits[k].below),
                int(self._limits[k].at_or_above),
            )
            for k in range(self._n_limits)
        )

    @property
    def histogram(self) -> Histogram | None:
        """The histogram, or ``None`` when it was not asked for."""
        if not self._bins:
            return None
        counts = tuple(int(self._counts[k]) for k in range(self._bins))
        return Histogram(
            self._low,
            self._high,
            counts,
            int(self._struct.hist_below),
            int(self._struct.hist_above),
        )

    @property
    def groups(self) -> tuple[Summary, ...]:
        """The summary of each group, in the order of the group numbers."""
        return tuple(_summary_of(self._group_cells[k]) for k in range(self._n_groups))

    def merge(self, other: "BulkStatistics") -> None:
        """Add the counts of ``other`` to this object; both need the same parts and edges.

        Raises:
            ValueError: The two objects have different parts, limits, bins or group counts.

        """
        if other is self:
            message = "cannot merge statistics into themselves"
            raise ValueError(message)
        code = LIB.rm_special_bulk_stats_merge(
            ctypes.byref(self._struct), ctypes.byref(other._struct)
        )
        if code != 0:
            message = "the statistics have different parts and cannot be merged"
            raise ValueError(message)

    def _run(
        self,
        function: int,
        rows: int,
        first_row: int,
        in_ptrs: Any,
        n_inputs: int,
        out_address: int | None,
        status_address: int | None,
    ) -> int:
        return int(
            LIB.rm_special_call_batch_stats(
                function,
                rows,
                first_row,
                n_inputs,
                in_ptrs,
                out_address,
                status_address,
                ctypes.byref(self._struct),
            )
        )

    def __repr__(self) -> str:
        """Show the summary."""
        return f"BulkStatistics(summary={self.summary!r})"


__all__ = ["BulkStatistics", "Histogram", "Limit", "Summary"]
