# Copyright (c) 2026 Kevin J. Rice
"""Time a Python loop and one bulk call (standard library only, after building the C library).

Run: ``cargo build --release -p ricemath-special-capi`` and then
``PYTHONPATH=python python3 benches/bulk_calls.py``. It prints one JSON line per case.
"""

import array
import json
import statistics
import time

import pyrmathspecial  # pyright: ignore[reportMissingImports]

NAME = "erf"


def main() -> None:
    """Print the loop and the bulk time for each number of rows."""
    for rows in (1000, 100_000):
        x = array.array("d", (0.5 + (i % 32) / 16 for i in range(rows)))
        out = array.array("d", bytes(8 * rows))
        status = array.array("i", bytes(4 * rows))
        repeats = max(1, 200_000 // rows)
        loop_ns, bulk_ns = [], []
        for _ in range(7):
            start = time.perf_counter()
            for _ in range(repeats):
                for k in range(rows):
                    pyrmathspecial.erf(x[k])
            loop_ns.append((time.perf_counter() - start) * 1e9 / (repeats * rows))
            start = time.perf_counter()
            for _ in range(repeats * 20):
                pyrmathspecial.call_batch(NAME, [x], [out], status)
            bulk_ns.append((time.perf_counter() - start) * 1e9 / (repeats * 20 * rows))
        print(
            json.dumps(
                {
                    "function": NAME,
                    "rows": rows,
                    "python_loop_ns_per_row": round(statistics.median(loop_ns), 2),
                    "python_bulk_ns_per_row": round(statistics.median(bulk_ns), 2),
                }
            )
        )


if __name__ == "__main__":
    main()
