"""Writes tests/data/expint.tsv and expint_f32.tsv, the oracle rows of E_1(x) and E_n(x).

Run from the repository root:

    nice -n 10 python3 -I tools/oracle/gen_expint.py --date YYYY-MM-DD
"""

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy
from scipy import special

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
OUT = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"


def series(n: int, x: np.floating) -> np.floating:
    """Mirror of the series of the crate for 0 < x <= 1 and n >= 1."""
    t = type(x)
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


def fraction(n: int, x: np.floating) -> np.floating:
    """Mirror of the continued fraction (modified Lentz rule) for x > 1 and n >= 1."""
    t = type(x)
    tiny = np.finfo(t).tiny
    f = x + t(n)
    c, d = f, t(0)
    for j in range(1, 200_001):
        a = -t(j) * (t(n) + t(j) - t(1))
        b = x + t(n) + t(2) * t(j)
        d = b + a * d
        d = tiny if d == 0 else d
        c = b + a / c
        c = tiny if c == 0 else c
        d = t(1) / d
        delta = c * d
        f *= delta
        if abs(delta - t(1)) <= np.finfo(t).eps:
            return np.exp(-x) / f
    msg = "the continued fraction did not stop"
    raise RuntimeError(msg)


def mirror(n: int, x: np.floating) -> np.floating:
    """Mirror of expint_en for the valid arguments of the rows."""
    t = type(x)
    if x == 0:
        return t(1) / t(n - 1)
    if n == 0:
        return np.exp(-x) / x
    return series(n, x) if x <= 1 else fraction(n, x)


def row(function: str, n: int, x: float, t: type) -> tuple[list[str], float] | None:
    """One value row without k, and the mirror error; None for a subnormal value."""
    v = t(x)
    exact = mp.mpf(float(v))
    # At x = 0 (n > 1) the value is 1 / (n - 1) and the second term of the scale is 0.
    o = mp.mpf(1) / (n - 1) if v == 0 else mp.expint(n, exact)
    if abs(o) < float(np.finfo(t).tiny):
        return None
    scale = abs(o) + (0 if v == 0 else abs(exact * mp.expint(n - 1, exact)))
    peer = special.exp1(float(v)) if function == "expint_e1" else special.expn(n, float(v))
    error = abs(mp.mpf(float(mirror(n, v))) - o) / (float(np.finfo(t).eps) * scale)
    args = [repr(float(v)), "-"] if function == "expint_e1" else [str(n), repr(float(v))]
    fields = [function, *args, "-", repr(float(o)), repr(float(peer)), repr(float(scale))]
    return fields, float(error)


def bound(errors: list[float]) -> int:
    """The least power of 2 that is at least 4 times the largest error, and at least 16."""
    k = 16
    while k < 4 * max(errors):
        k *= 2
    return k


def table(t: type) -> list[list[str]]:
    """All rows of one type."""
    cases = [("expint_en", n, x) for n in ORDERS for x in POINTS]
    cases.append(("expint_en", 3, 0.0))
    cases += [("expint_e1", 1, x) for x in POINTS]
    made = [r for r in (row(f, n, x, t) for f, n, x in cases) if r is not None]
    factor = {
        name: bound([e for fields, e in made if fields[0] == name])
        for name in ("expint_en", "expint_e1")
    }
    for name, k in factor.items():
        worst = max(e for fields, e in made if fields[0] == name)
        print(f"{t.__name__} {name}: largest mirror error {worst:.3g}, k {k}")
    rows = [[*fields, str(factor[fields[0]])] for fields, _ in made]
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
    mp.mp.dps = DIGITS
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
        "\t".join(["function", "a1", "a2", "error", "o", "x", "scale", "k"]),
    ]
    OUT.mkdir(exist_ok=True)
    for name, t in (("expint.tsv", np.float64), ("expint_f32.tsv", np.float32)):
        lines = header + ["\t".join(r) for r in table(t)]
        (OUT / name).write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
