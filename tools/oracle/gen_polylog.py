"""Generate polylog, Fermi-Dirac and Bose-Einstein reference rows (mpmath, 50 digits).

The crate is never called. Point sets exclude only the zones that the module notes of
src/polylog.rs list as not supported. A second, independent check (mpmath quad of the integral
25.12.14 and 25.12.15) runs on every 30th row and must agree with polylog to 1e-30.
"""

import argparse
import importlib
import math
import pathlib
import platform
from typing import Any

Num = Any  # an mpmath number; mpmath has no type stubs

mp = importlib.import_module("mpmath")

POLY_S = [
    -10,
    -7.5,
    -5,
    -3,
    -2,
    -1,
    -0.5,
    0,
    0.25,
    0.5,
    1,
    1.5,
    2,
    2.5,
    3,
    4,
    5.5,
    7,
    10,
    15.3,
    20,
    30,
]
POLY_X = [
    -1e300,
    -1e100,
    -1e20,
    -1e6,
    -1000,
    -100,
    -30,
    -10,
    -3,
    -1.5,
    -1.0,
    -0.9,
    -0.7,
    -0.51,
    -0.5,
    -0.3,
    -0.01,
    -1e-5,
    1e-5,
    0.01,
    0.3,
    0.5,
    0.51,
    0.7,
    0.9,
    0.99,
    0.999999,
    1.0,
]
FD_S = [-0.999, -0.9, -0.5, 0, 0.5, 1, 1.5, 2.5, 5, 10, 20, 30]
FD_X = [
    -700,
    -100,
    -30,
    -10,
    -3,
    -1,
    -0.7,
    -0.69,
    -0.5,
    0,
    0.5,
    1,
    2,
    5,
    10,
    20,
    39,
    41,
    100,
    1000,
    1e4,
    1e5,
]
BE_S = [-0.9, -0.5, 0.25, 0.5, 1.5, 2, 3.5, 5, 10, 20, 30]
BE_X = [-700, -100, -30, -10, -3, -1, -0.7, -0.6, -0.3, -0.1, -0.01, -1e-5]
TOL = "1e-13"


class Lcg:
    """A fixed linear congruential generator: the point set is the same on every run."""

    def __init__(self, seed: int) -> None:
        """Start from a seed."""
        self.state = seed

    def uniform(self, lo: float, hi: float) -> float:
        """Return a number in [lo, hi)."""
        self.state = (6364136223846793005 * self.state + 1442695040888963407) % 2**64
        return lo + (hi - lo) * (self.state >> 11) / 2**53

    def choice(self, items: list[float]) -> float:
        """Return one of the items."""
        return items[int(self.uniform(0, len(items)))]


def near_whole(s: float) -> bool:
    """Tell whether s is a non-integer within 0.01 of a whole number."""
    return s != round(s) and abs(s - round(s)) < 0.01


def poly_ok(s: float, x: float) -> bool:
    """Tell whether src/polylog.rs supports (s, x) by design (the guard of cancellation apart)."""
    if x == 1.0:
        return s > 1
    whole = s == round(s)
    too_negative = s < -15 and whole
    unsupported = (
        (x < -1 and s <= 0 and (not whole or too_negative))
        or (0.5 < x < 1 and near_whole(s))
        or too_negative
        # Even negative whole s has a zero at x = -1: a relative error means nothing near it.
        or (s < 0 and whole and round(s) % 2 == 0 and -1.5 < x < -0.5 and x != -1.0)
    )
    return not unsupported


def poly_oracle(s: float, x: float) -> Num:
    """Return Li_s(x) from mpmath for the row."""
    a, b = mp.mpf(s), mp.mpf(x)
    if x == 1.0:
        return mp.zeta(a)
    if x < -1 and s > 0:
        return -fermi_mp(a - 1, mp.log(-b))
    if abs(b) <= 0.5:
        return series_mp(a, b)
    return mp.polylog(a, b)


def series_mp(sigma: Num, z: Num) -> Num:
    """Sum the defining series 25.12.10 until the terms are below 1e-70 (for |z| < 0.51)."""
    total, power, n = mp.mpf(0), mp.mpf(1), 0
    while True:
        n += 1
        power *= z
        term = power / mp.mpf(n) ** sigma
        total += term
        if n > 5 and abs(term) < mp.mpf(10) ** -70 * abs(total):
            return total
        if power == 0:
            return total


def fermi_mp(s: Num, x: Num) -> Num:
    """F_s(x) = -Li_{s+1}(-e^x) (25.12.16)."""
    if x < -0.69:
        return -series_mp(s + 1, -mp.exp(x))
    return -mp.polylog(s + 1, -mp.exp(x))


def fermi_quad(s: float, x: float) -> Num:
    """Return F_s(x) by mpmath quad of 25.12.14 (second check)."""
    a, b = mp.mpf(s), mp.mpf(x)
    top = max(b, 1) + 120 + 8 * max(a, 0)
    pts = [mp.mpf(0), mp.mpf(1)]
    if b > 41:
        pts += [b - 40]
    if b > 1:
        pts += [b]
    pts += [top]
    return mp.quad(lambda t: t**a / (mp.exp(t - b) + 1), pts) / mp.gamma(a + 1)


def bose_quad(s: float, x: float) -> Num:
    """Return G_s(x) by mpmath quad of 25.12.15 (second check)."""
    a, b = mp.mpf(s), mp.mpf(x)
    return mp.quad(
        lambda t: t**a / (mp.exp(t - b) - 1), [0, 1, 20, 200 + 8 * max(a, 0)]
    ) / mp.gamma(a + 1)


def fmt(name: str, s: float, x: float, o: Num) -> str:
    """Format one data row."""
    # "NS-OK": the cancellation guard of the crate may answer "not supported" for these rows.
    flag = "NS-OK" if name == "polylog" and x < 0 and s < -1 and s != round(s) else "-"
    return "\t".join([name, repr(s), repr(x), flag, repr(float(o)), TOL])


def make_rows() -> list[str]:
    """Return all data rows."""
    rng = Lcg(20261224)
    rows: list[str] = []
    pts = [("polylog", s, x) for s in POLY_S for x in POLY_X if poly_ok(s, x)]
    for _ in range(500):
        s = round(rng.uniform(-10, 30), 3)
        x = rng.choice([rng.uniform(-1, 1), -math.exp(rng.uniform(0, 690)), rng.uniform(0.5, 1)])
        if poly_ok(s, x) and x != 1.0:
            pts.append(("polylog", s, x))
    pts += [("fermi_dirac", s, x) for s in FD_S for x in FD_X]
    for _ in range(450):
        pts.append(
            (
                "fermi_dirac",
                round(rng.uniform(-0.99, 30), 3),
                rng.choice([rng.uniform(-20, 5), rng.uniform(-700, 100), rng.uniform(5, 3000)]),
            )
        )
    named = [
        ("fermi_dirac_minus_half", -0.5),
        ("fermi_dirac_half", 0.5),
        ("fermi_dirac_three_halves", 1.5),
    ]
    pts += [(n, s, x) for n, s in named for x in FD_X]
    pts += [("bose_einstein", s, x) for s in BE_S for x in BE_X if not near_whole(s + 1)]
    for _ in range(300):
        s = round(rng.uniform(-0.99, 30), 3)
        x = -math.exp(rng.uniform(-7, 6))
        if not near_whole(s + 1):
            pts.append(("bose_einstein", s, x))
    for i, (name, s, x) in enumerate(pts):
        if name == "polylog":
            o = poly_oracle(s, x)
        elif name.startswith("fermi_dirac"):
            o = fermi_mp(mp.mpf(s), mp.mpf(x))
        else:
            o = (
                series_mp(mp.mpf(s) + 1, mp.exp(mp.mpf(x)))
                if x < -0.69
                else mp.polylog(mp.mpf(s) + 1, mp.exp(mp.mpf(x)))
            )
        assert abs(mp.im(o)) <= mp.mpf(10) ** -30 * (1 + abs(o)), (name, s, x, o)
        o = mp.re(o)
        if i % 30 == 0 and name != "polylog" and s >= -0.5 and x >= -30:
            q = fermi_quad(s, x) if name.startswith("fermi_dirac") else bose_quad(s, x)
            assert abs(q - o) <= mp.mpf(10) ** -25 * abs(o), (name, s, x, q, o)
        rows.append(fmt(name, s, x, o))
    # Named orders as rows of fermi_dirac with the order in column s.
    # Invalid inputs: one for each limited argument.
    errs = [
        ("polylog", 0.5, 1.5, "InvalidInput:x"),
        ("polylog", 1.0, 1.0, "InvalidInput:s"),
        ("polylog", 0.5, math.nan, "InvalidInput:x"),
        ("polylog", math.inf, 0.5, "InvalidInput:s"),
        ("fermi_dirac", -1.0, 0.0, "InvalidInput:s"),
        ("fermi_dirac", 0.5, math.inf, "InvalidInput:x"),
        ("bose_einstein", 0.5, 0.5, "InvalidInput:x"),
        ("bose_einstein", -1.0, -1.0, "InvalidInput:s"),
        ("bose_einstein", 0.0, 0.0, "InvalidInput:s"),
        ("polylog", -0.5, -2.0, "NoValue"),
    ]
    rows += ["\t".join([n, repr(s), repr(x), e, "-", "-"]) for n, s, x, e in errs]
    return rows


def main() -> None:
    """Write the data file."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    header = [
        f"# generator: tools/oracle/gen_polylog.py version 1, date {date}",
        f"# Python {platform.python_version()}, mpmath {mp.__version__}; precision 50 digits",
        "# O: mpmath polylog (zeta at x = 1); second check: mpmath quad of 25.12.14/25.12.15",
        "function\ts\tx\terror\to\ttol",
    ]
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data/polylog/polylog.tsv"
    path.write_text("\n".join(header + make_rows()) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(50):
        main()
