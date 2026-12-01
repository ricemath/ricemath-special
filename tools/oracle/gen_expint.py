"""Writes tests/data/expint.tsv and expint_f32.tsv, the oracle rows of E_1(x) and E_n(x).

Run from the repository root:

    nice -n 10 python3 -I tools/oracle/gen_expint.py --date YYYY-MM-DD
"""

import argparse
import importlib
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np
import scipy  # pyright: ignore[reportMissingImports]  # only the oracle run needs it
from scipy import special  # pyright: ignore[reportMissingImports]  # only the oracle run needs it

HERE = pathlib.Path(__file__).resolve().parent
# python3 -I leaves the script folder out of sys.path; mirror.py is next to this file.
sys.path.insert(0, str(HERE))
Mirror = importlib.import_module("mirror").Mirror

VERSION = "1"
DIGITS = 60
ORDERS = (0, 1, 2, 5, 20)
POINTS = (1e-6, 0.5, 1.0, 1.5, 10.0, 100.0)
ERRORS = (
    (1, math.nan, "InvalidInput:x"),
    (1, math.inf, "InvalidInput:x"),
    (1, -1.0, "InvalidInput:x"),
    (1001, 1.0, "InvalidInput:n"),
    (1, 0.0, "NoValue"),
)
OUT = HERE.parents[1] / "tests" / "data"


def mirror(n: int, x: np.floating) -> np.floating:
    """Mirror of expint_en for the valid arguments of the rows."""
    t = type(x)
    if x == 0:
        return t(1) / t(n - 1)
    if n == 0:
        return np.exp(-x) / x
    if x > 1:
        order = t(n)
        f = Mirror(t).lentz(
            x + order,
            lambda j: (-t(j) * (order + t(j) - t(1)), x + order + t(2) * t(j)),
        )
        if f is None:
            msg = "the continued fraction did not stop"
            raise RuntimeError(msg)
        return np.exp(-x) / f
    psi = t(-float(mp.euler))
    lead = t(1)
    for m in range(1, n):
        psi += t(1) / t(m)
        lead *= -x / t(m)
    total = t(0)
    power = t(1)
    for k in range(200):
        if k > 0:
            power *= -x / t(k)
        if k == n - 1:
            continue
        term = power / (t(k) - t(n - 1))
        total += term
        if abs(term) <= np.finfo(t).eps * abs(total):
            return lead * (psi - np.log(x)) - total
    msg = "the series did not stop"
    raise RuntimeError(msg)


def table(t: type[np.floating]) -> list[list[str]]:
    """All rows of one type; a subnormal value makes no row."""
    cases = [("expint_en", n, x) for n in ORDERS for x in POINTS]
    cases.append(("expint_en", 3, 0.0))
    cases += [("expint_e1", 1, x) for x in POINTS]
    rows = []
    worst = {"expint_en": 0.0, "expint_e1": 0.0}
    for function, n, x in cases:
        v = t(x)
        exact = mp.mpf(float(v))
        # At x = 0 (n > 1) the value is 1 / (n - 1) and the second term of the scale is 0.
        o = mp.mpf(1) / (n - 1) if v == 0 else mp.expint(n, exact)
        if abs(o) < float(np.finfo(t).tiny):
            continue
        scale = abs(o) + (0 if v == 0 else abs(exact * mp.expint(n - 1, exact)))
        peer = special.exp1(float(v)) if function == "expint_e1" else special.expn(n, float(v))
        error = abs(mp.mpf(float(mirror(n, v))) - o) / (float(np.finfo(t).eps) * scale)
        worst[function] = max(worst[function], float(error))
        args = [repr(float(v)), "-"] if function == "expint_e1" else [str(n), repr(float(v))]
        rows.append([function, *args, "-", repr(float(o)), repr(float(peer)), repr(float(scale))])
    # k: the least power of 2 that is >= 4 times the largest error, and >= 16.
    factor = {}
    for function, largest in worst.items():
        k = 16
        while k < 4 * largest:
            k *= 2
        factor[function] = str(k)
        print(f"{t.__name__} {function}: largest mirror error {largest:.3g}, k {k}")
    rows = [[*fields, factor[fields[0]]] for fields in rows]
    rows += [
        ["expint_en", str(n), repr(float(t(x))), error, "-", "-", "-", "-"]
        for n, x, error in ERRORS
    ]
    return rows


def main() -> None:
    """Write the two data files."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    header = [
        f"# generator: tools/oracle/gen_expint.py version {VERSION}, date {date}",
        (
            f"# Python {platform.python_version()}, mpmath {mp.__version__}, "
            f"numpy {np.__version__}, scipy {scipy.__version__}"
        ),
        f"# o: mpmath expint(n, x), {DIGITS} digits; x: scipy.special expn or exp1 (float64)",
        "# bound: |y - o| <= k * eps * scale, scale = |o| + |x E_(n-1)(x)|",
        "# k: least power of 2 >= 4 * largest error of the float mirror of the function, >= 16",
        "# no subnormal rows",
        "function\ta1\ta2\terror\to\tx\tscale\tk",
    ]
    OUT.mkdir(exist_ok=True)
    for name, t in (("expint.tsv", np.float64), ("expint_f32.tsv", np.float32)):
        with mp.workdps(DIGITS):
            lines = header + ["\t".join(r) for r in table(t)]
        (OUT / name).write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
