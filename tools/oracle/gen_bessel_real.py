"""Reference values and relation checks for I and K of real order (O: mpmath, 60 digits).

Usage: gen_bessel_real.py --write tests/data/bessel_real/ik.tsv --date YYYY-MM-DD
       gen_bessel_real.py --write-jy tests/data/bessel_real/jy.tsv --date YYYY-MM-DD
       gen_bessel_real.py --write-du tests/data/bessel_real/du.tsv --date YYYY-MM-DD
       gen_bessel_real.py --check
Part 2 adds J and Y (besselj, bessely) in the table jy.tsv and the checks of DLMF 10.2.2, 10.2.3.
Part 3 adds the x-derivatives (mp.diff) of the six functions and the check of their recurrence forms.
mpmath is the oracle only: no code of it is in src/.
"""

import argparse
import importlib
import sys
from collections.abc import Sequence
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


def points(nus: Sequence[float] = NUS, xs: Sequence[float] = XS) -> list[tuple[float, float]]:
    """Return the grid of 1000 points or more: the table of x and the transition x ~ nu."""
    out = [(nu, x) for nu in nus for x in xs]
    for nu in nus:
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


JY_NUS = sorted(
    {
        0.0, 1 / 3, 0.5, 2 / 3, 1.0, 1.5, 2.5, 20.0, 50.0, 100.0, 200.0, 0.1, 0.9, 0.05, 0.25,
        7.25, 33.3, 150.5, -1 / 3, -0.5, -2 / 3, -1.5, -2.5, -7.25, -20.0, -50.5, -100.5, -200.0,
        -3.0, -0.1, 3.0, 4.0, 10.0,
    }
    | {w + d for w in (1, 2, 5, 10, 50) for d in (1e-8, -1e-8)}
)
JY_XS = (
    1e-10, 1e-6, 1e-3, 0.01, 0.1, 0.25, 0.5, 1, 1.5, 2, 2.5, 3.7, 5, 7.5, 10, 15, 20, 35, 50,
    100, 1000, 1e4, 1e5,
)


def jy(nu: float, x: float) -> list[str]:
    """Return J and Y at the float arguments (mpmath besselj, bessely)."""
    n, y = mp.mpf(nu), mp.mpf(x)
    return [cell(mp.besselj(n, y)), cell(mp.bessely(n, y))]


def write_jy(path: str, date: str) -> None:
    """Write the J and Y table: function nu x j y, 17 digits."""
    pts = points(JY_NUS, JY_XS)
    lines = [
        f"# generator: gen_bessel_real.py version 2; date {date}",
        f"# Python {sys.version.split()[0]}; mpmath {mp.__version__}; precision {DPS} digits",
        "# O: mpmath besselj, bessely. Columns: function nu x j y; - = outside normal f64 range",
        "function\tnu\tx\tj\ty",
    ]
    names = ("bessel_j_nu", "bessel_y_nu", "bessel_jy_nu")
    lines += [
        "\t".join([names[n % 3], repr(nu), repr(x), *jy(nu, x)]) for n, (nu, x) in enumerate(pts)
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
    for nu, x in pts:
        j, jm = mp.besselj(nu, x), mp.besselj(-nu, x)
        # DLMF 10.2.2 series, the sum used for J_nu and J_-nu
        for o, v in ((nu, j), (-nu, jm)):
            s = (x / 2) ** o * mp.nsum(
                lambda k, o=o, x=x: (-1) ** k
                * (x * x / 4) ** k
                / (mp.factorial(k) * mp.gamma(o + k + 1)),
                [0, mp.inf],
            )
            assert abs(s - v) < tol * (1 + abs(v)), ("10.2.2", o, x)
        # DLMF 10.2.3: Y_v = (J_v cos(v pi) - J_-v) / sin(v pi), at v = nu and v = -nu
        for o in (nu, -nu):
            y = (mp.besselj(o, x) * mp.cos(o * mp.pi) - mp.besselj(-o, x)) / mp.sin(o * mp.pi)
            assert abs(y - mp.bessely(o, x)) < tol * (1 + abs(y)), ("10.2.3", o, x)
    x = mp.mpf(3) / 7
    assert rel(mp.besselj(mp.mpf(1) / 2, x), mp.sqrt(2 / (mp.pi * x)) * mp.sin(x)) < tol
    assert rel(mp.bessely(mp.mpf(1) / 2, x), -mp.sqrt(2 / (mp.pi * x)) * mp.cos(x)) < tol
    print("CHECK OK J/Y: 20 points, 10.2.2, 10.2.3 (both signs of nu), J_1/2, Y_1/2")
    print(
        "CHECK OK: 20 points, K integral, K and I recurrences, Wronskian, "
        "10.27.2, 10.27.3, 10.25.2, K_1/2"
    )

DU_NUS = (0.0, 1 / 3, 0.5, 2.5, 7.25, 20.0, 33.3, -1 / 3, -2.5, 3.0, 1.0, -1.5)
DU_XS = (0.5, 1.0, 3.7, 10.0, 50.0)
DU_NAMES = ("j", "y", "i", "k", "is", "ks")


def fns(nu: Num) -> dict[str, Any]:
    """Return the six functions of x for the order nu (mpmath names)."""
    n = nu
    if n == int(n):
        ni = abs(n)  # I_{-n} = I_n, K_{-n} = K_n for a whole order
    else:
        ni = n
    return {
        "j": lambda t: mp.besselj(n, t),
        "y": lambda t: mp.bessely(n, t),
        "i": lambda t: mp.besseli(ni, t),
        "k": lambda t: mp.besselk(ni, t),
        "is": lambda t: mp.besseli(ni, t) * mp.exp(-t),
        "ks": lambda t: mp.besselk(ni, t) * mp.exp(t),
    }


def du(nu: float, x: float) -> list[str]:
    """Return the x-derivatives of J, Y, I, K, e^-x I, e^x K (mp.diff, not the recurrence)."""
    n, y = mp.mpf(nu), mp.mpf(x)
    f = fns(n)
    return [cell(mp.diff(f[k], y)) for k in DU_NAMES]


def write_du(path: str, date: str) -> None:
    """Write the derivative table: nu x dj dy di dk dis dks, 17 digits."""
    lines = [
        f"# generator: gen_bessel_real.py version 3; date {date}",
        f"# Python {sys.version.split()[0]}; mpmath {mp.__version__}; precision {DPS} digits",
        "# O: mp.diff of besselj, bessely, besseli, besselk (and scaled). - = outside normal f64 range",
        "function\tnu\tx\tdj\tdy\tdi\tdk\tdis\tdks",
    ]
    names = ("bessel_j_nu_u", "bessel_y_nu_u", "bessel_i_nu_u", "bessel_k_nu_u",
             "bessel_i_nu_scaled_u", "bessel_k_nu_scaled_u")
    n = 0
    for nu in DU_NUS:
        for x in DU_XS:
            lines.append("\t".join([names[n % 6], repr(nu), repr(x), *du(nu, x)]))
            n += 1
    Path(path).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(lines) - 4} rows")


def check_du() -> None:
    """Confirm the recurrence forms of the x-derivatives at 20 points (derived, not read)."""
    tol = mp.mpf(10) ** -30
    pts = [(mp.mpf(a) / 7, mp.mpf(b) / 3) for a, b in
           ((1, 2), (3, 5), (5, 1), (9, 8), (12, 7), (20, 20), (31, 3), (44, 40), (60, 9), (3, 70))]
    pts += [(mp.mpf(a) / 4, mp.mpf(b) / 5) for a, b in
            ((2, 3), (7, 1), (13, 11), (26, 30), (41, 6), (50, 100), (55, 3), (9, 90), (1, 7), (22, 44))]
    assert len(pts) == 20
    for nu, x in pts:
        for sgn in (1, -1):
            n = sgn * nu
            f, g = fns(n), fns(n - 1)
            d = {k: mp.diff(f[k], x) for k in DU_NAMES}
            r = n / x
            fv = {k: f[k](x) for k in DU_NAMES}
            gv = {k: g[k](x) for k in DU_NAMES}
            exp = {
                "j": gv["j"] - r * fv["j"],
                "y": gv["y"] - r * fv["y"],
                "i": gv["i"] - r * fv["i"],
                "k": -gv["k"] - r * fv["k"],
                "is": gv["is"] - r * fv["is"] - fv["is"],
                "ks": fv["ks"] - gv["ks"] - r * fv["ks"],
            }
            for k in DU_NAMES:
                assert abs(d[k] - exp[k]) < tol * (1 + abs(d[k])), ("du", k, n, x)
    print("CHECK OK du: 20 points, both signs of nu, J Y I K and scaled I K derivative recurrences")


def main() -> None:
    """Run the check or write the table."""
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--write")
    p.add_argument("--write-jy")
    p.add_argument("--write-du")
    p.add_argument("--date", default="2026-12-24")
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    with mp.workdps(DPS):
        if a.check:
            check()
            check_du()
        if a.write:
            write(a.write, a.date)
        if a.write_jy:
            write_jy(a.write_jy, a.date)
        if a.write_du:
            write_du(a.write_du, a.date)


if __name__ == "__main__":
    main()
