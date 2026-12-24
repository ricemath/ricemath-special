"""Reference values and relation checks for I and K of real order (O: mpmath, 60 digits).

Usage: gen_bessel_real.py --write tests/data/bessel_real/ik.tsv --date YYYY-MM-DD
       gen_bessel_real.py --check
Part 2 adds J and Y: add rows with besselj and bessely to POINTS and the table columns.
mpmath is the oracle only: no code of it is in src/.
"""

import argparse
import importlib
import sys
from pathlib import Path
from typing import Any

Num = Any  # an mpmath number; mpmath has no type stubs

mp = importlib.import_module("mpmath")
DPS = 60

XS = (
    0.25,
    4,
    12,
    70,
    1e-10,
    1e-6,
    1e-3,
    0.01,
    0.1,
    0.5,
    1,
    1.5,
    2,
    2.5,
    3.7,
    5,
    7.5,
    10,
    15,
    20,
    35,
    50,
    100,
    200,
    500,
    1000,
    1e4,
    1e5,
)
W = (0, 1, 2, 5, 10)
NUS = sorted(
    {
        0.0,
        1 / 3,
        0.5,
        2 / 3,
        1.0,
        1.5,
        2.5,
        20.0,
        50.0,
        100.0,
        200.0,
        0.1,
        0.9,
        7.25,
        33.3,
        150.5,
        -1 / 3,
        -0.5,
        -2 / 3,
        -1.5,
        -2.5,
        -7.25,
        -20.0,
        -50.5,
        -100.5,
        -200.0,
        -3.0,
    }
    | {w + d for w in W[1:] for d in (1e-8, -1e-8)}
)
NAMES = ("bessel_i_nu", "bessel_k_nu", "bessel_i_nu_scaled", "bessel_k_nu_scaled", "bessel_ik_nu")
F64_MAX = 1.7976931348623157e308
F64_TINY = 2.2250738585072014e-308


def cell(v: Num, lo: float = F64_TINY) -> str:
    """Return a value as 17 digits, or - when it is outside the normal range of f64."""
    if v == 0 or abs(v) < lo or abs(v) > F64_MAX:
        return "-"
    return mp.nstr(v, 17)


def ik(nu: float, x: float) -> list[str]:
    """Return I, K, e^-x I, e^x K at the float arguments."""
    n, y = mp.mpf(nu), mp.mpf(x)
    if n == int(n):
        n = abs(n)  # I_{-n} = I_n for a whole order; mpmath fails at a negative whole order
    i, k = mp.besseli(n, y), mp.besselk(n, y)
    return [cell(i), cell(k), cell(i * mp.exp(-y)), cell(k * mp.exp(y))]


def points() -> list[tuple[float, float]]:
    """Return the grid of 1000 points or more: the table of x and the transition x ~ nu."""
    out = [(nu, x) for nu in NUS for x in XS]
    for nu in NUS:
        a = abs(nu)
        if a >= 1:
            out += [(nu, a * f) for f in (0.5, 0.9, 1.0, 1.1, 2.0)]
    return out


def write(path: str, date: str) -> None:
    """Write the table."""
    pts = points()
    lines = [
        f"# generator: gen_bessel_real.py version 1; date {date}",
        f"# Python {sys.version.split()[0]}; mpmath {mp.__version__}; precision 60 digits",
        (
            "# O: mpmath besseli, besselk. Columns: function nu x I K e^-x I e^x K;"
            " - = outside normal f64 range"
        ),
        "function\tnu\tx\ti\tk\tis\tks",
    ]
    lines += [
        "\t".join([NAMES[n % 5], repr(nu), repr(x), *ik(nu, x)]) for n, (nu, x) in enumerate(pts)
    ]
    Path(path).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(pts)} rows")


def rel(a: Num, b: Num) -> Num:
    """Relative difference."""
    return abs(a - b) / abs(b)


def check() -> None:
    """Confirm each relation that src/bessel_real.rs uses at 20 points (60 digits)."""
    tol = mp.mpf(10) ** -45
    pts = [
        (mp.mpf(a) / 7, mp.mpf(b) / 3)
        for a, b in (
            (1, 2),
            (3, 5),
            (5, 1),
            (9, 8),
            (12, 7),
            (20, 20),
            (31, 3),
            (44, 40),
            (60, 9),
            (3, 70),
        )
    ]
    pts += [
        (mp.mpf(a) / 4, mp.mpf(b) / 5)
        for a, b in (
            (2, 3),
            (7, 1),
            (13, 11),
            (26, 30),
            (41, 6),
            (50, 100),
            (55, 3),
            (9, 90),
            (1, 7),
            (22, 44),
        )
    ]
    assert len(pts) == 20
    for nu, x in pts:
        i, k = mp.besseli(nu, x), mp.besselk(nu, x)
        i1, k1 = mp.besseli(nu + 1, x), mp.besselk(nu + 1, x)
        # integral used for K: K_v(x) = int_0^inf exp(-x cosh t) cosh(v t) dt
        integral = mp.quad(
            lambda t, nu=nu, x=x: mp.exp(-x * mp.cosh(t)) * mp.cosh(nu * t), [0, 1, 5, 20, 60]
        )
        assert rel(integral, k) < mp.mpf(10) ** -30, ("integral", nu, x)
        # upward recurrence of K: K_{v+1} = K_{v-1} + 2 v / x K_v
        assert rel(mp.besselk(nu + 1, x), mp.besselk(nu - 1, x) + 2 * nu / x * k) < tol
        # ratio recurrence of I: I_{v-1} - I_{v+1} = 2 v / x I_v
        assert rel(mp.besseli(nu - 1, x) - i1, 2 * nu / x * i) < tol
        # Wronskian: I_v K_{v+1} + I_{v+1} K_v = 1 / x
        assert rel(i * k1 + i1 * k, 1 / x) < tol
        # DLMF 10.27.2: I_{-v} = I_v + (2/pi) sin(v pi) K_v
        assert rel(mp.besseli(-nu, x), i + 2 / mp.pi * mp.sin(nu * mp.pi) * k) < tol
        # DLMF 10.27.3: K_{-v} = K_v
        assert rel(mp.besselk(-nu, x), k) < tol
        # DLMF 10.25.2 series, the sum used for x <= 2
        s = (x / 2) ** nu * mp.nsum(
            lambda j, nu=nu, x=x: (x * x / 4) ** j / (mp.factorial(j) * mp.gamma(nu + j + 1)),
            [0, mp.inf],
        )
        assert rel(s, i) < tol
    x = mp.mpf(3) / 7
    assert rel(mp.besselk(mp.mpf(1) / 2, x), mp.sqrt(mp.pi / (2 * x)) * mp.exp(-x)) < tol
    print(
        "CHECK OK: 20 points, K integral, K and I recurrences, Wronskian, "
        "10.27.2, 10.27.3, 10.25.2, K_1/2"
    )


def main() -> None:
    """Run the check or write the table."""
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--write")
    p.add_argument("--date", default="2026-12-24")
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    with mp.workdps(DPS):
        if a.check:
            check()
        if a.write:
            write(a.write, a.date)


if __name__ == "__main__":
    main()
