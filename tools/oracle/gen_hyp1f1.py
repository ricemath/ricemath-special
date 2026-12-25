"""Generate the 1F1 oracle file tests/data/hyp1f1/hyp1f1.tsv with mpmath hyp1f1 (50 digits or more).

Run: python3 -I tools/oracle/gen_hyp1f1.py --date YYYY-MM-DD. The generator shares no code with
the crate. Row kinds: hyp1f1, hyp1f1_regularized, ln_hyp1f1. Many points are on one row, separated
by ';' with fields separated by ','.
"""

import argparse
import importlib
import itertools
import pathlib
from typing import Protocol

np = importlib.import_module("numpy")
mp = importlib.import_module("mpmath")
PER_ROW = 40
Point = tuple[float, float, float]


class Rng(Protocol):
    """The part of a numpy generator that this file uses."""

    def uniform(self, lo: float, hi: float) -> float:
        """Draw a uniform float."""

    def integers(self, lo: int, hi: int | None = None) -> int:
        """Draw an integer."""

    def choice(self, n: int, size: int, *, replace: bool) -> list[int]:
        """Draw indices."""


def uni(rng: Rng, lo: float, hi: float) -> float:
    """Draw a uniform float."""
    return float(rng.uniform(lo, hi))


def fmt(v: object) -> str:
    """Write a value with 22 significant digits."""
    return mp.nstr(v, 22)


def brute(point: Point, *, regularized: bool) -> object:
    """Direct sum at high precision: the check of mpmath and the value at the poles of Gamma."""
    with mp.workdps(200 + int(0.5 * abs(point[2])) + int(2 * abs(point[0]))):
        a, b, x = (mp.mpf(v) for v in point)
        total, p, k, top = mp.mpf(0), mp.mpf(1), 0, mp.mpf(0)
        stop = mp.mpf(10) ** -70 if regularized else mp.eps * 100
        while k <= 20000:
            t = p * (mp.rgamma(b + k) if regularized else 1 / mp.rf(b, k))
            total += t
            top = max(top, abs(t))
            p = p * (a + k) * x / (k + 1)
            k += 1
            if k > 3 * abs(x) + 2 * abs(a) + 2 * abs(b) + 50 and abs(t) < stop * top:
                return +total
        message = "the direct sum did not stop"
        raise RuntimeError(message)


def points(rng: Rng) -> list[Point]:
    """Grid, random and hard points inside the region of the crate."""
    pts = list(
        itertools.product(
            [-50, -20.5, -7, -3, -0.5, 0.25, 1, 2.5, 10, 33.5, 50],
            [0.001, 0.3, 1, 2.5, 7, 30, 100, -0.5, -2.5, -17.3, -99.5],
            [-700, -300, -50, -10, -1, -0.01, 0.01, 1, 10, 50, 300, 700],
        )
    )
    for _ in range(900):
        sign = 1 if rng.integers(2) else -1
        pts.append(
            (
                round(uni(rng, -50, 50), 6),
                sign * round(10 ** uni(rng, -3, 2), 6),
                round(uni(rng, -700, 700), 5),
            )
        )
    # a < 0 and x > 0 large
    pts.extend(
        (
            -round(uni(rng, 0.1, 50), 5),
            round(10 ** uni(rng, -3, 2), 5),
            round(uni(rng, 50, 700), 4),
        )
        for _ in range(150)
    )
    # b - a a whole number <= 0: e^x times a polynomial
    for _ in range(150):
        b = round(uni(rng, 0.01, 9), 4)
        pts.append((b + int(rng.integers(0, 41)), b, round(uni(rng, -100, 100), 4)))
    for _ in range(100):
        b = float(int(rng.integers(1, 61)))
        pts.append((b + int(rng.integers(0, 41)), b, round(uni(rng, -300, 300), 4)))
    # a a whole number <= 0: a polynomial
    for _ in range(200):
        sign = 1 if rng.integers(2) else -1
        pts.append(
            (
                -float(int(rng.integers(0, 51))),
                sign * round(10 ** uni(rng, -3, 2), 5),
                round(uni(rng, -200, 200), 4),
            )
        )
    pts = [p for p in pts if abs(p[1] - round(p[1])) > 1e-6 or p[1] > 0]
    inside = [p for p in pts if abs(p[0]) <= 50 and 1e-3 <= abs(p[1]) <= 100 and abs(p[2]) <= 700]
    return list(dict.fromkeys(inside))


def rows(kind: str, items: list[str]) -> list[str]:
    """Group the points on rows of PER_ROW points."""
    return [kind + "\t" + ";".join(items[i : i + PER_ROW]) for i in range(0, len(items), PER_ROW)]


def text(point: Point, *rest: str) -> str:
    """One point: the three arguments, then the other fields."""
    return ",".join([repr(v) for v in point] + list(rest))


def main() -> None:
    """Write the oracle file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out", default="tests/data/hyp1f1/hyp1f1.tsv")
    args = ap.parse_args()
    rng = np.random.default_rng(111)
    pts = points(rng)
    m_items, checked, near_zero = [], 0, {}
    eps = mp.mpf("1e-3")
    for i, p in enumerate(pts):
        a, b, x = p
        v = mp.hyp1f1(a, b, x)
        if i % 25 == 0:
            ref = brute(p, regularized=False)
            if abs(v - ref) > mp.mpf(10) ** -40 * abs(ref):
                message = f"mpmath and the direct sum differ at {p}"
                raise RuntimeError(message)
            checked += 1
        lo, hi = mp.hyp1f1(a, b, x * (1 - eps)), mp.hyp1f1(a, b, x * (1 + eps))
        near_zero[p] = lo * hi <= 0 or v * lo <= 0 or v * hi <= 0
        m_items.append(text(p, fmt(v), "1" if near_zero[p] else "0"))
    r_pts = [
        (a, b, x)
        for a, b in itertools.product(
            [-3, -0.5, 0.5, 1, 4.25, 20], [0, -1, -2, -3, -10, -0.5, -2.25, 0.001, 0.5, 3, 40.5]
        )
        for x in (-60, -5, -0.5, 0.5, 5, 60, 300)
    ]
    r_pts.extend(
        (
            round(uni(rng, -30, 30), 4),
            round(uni(rng, -60, 60), 4),
            round(uni(rng, -200, 200), 3),
        )
        for _ in range(100)
    )
    r_items = [text(p, fmt(brute(p, regularized=True))) for p in r_pts]
    l_items = []
    for p in (pts[int(i)] for i in rng.choice(len(pts), 400, replace=False)):
        v = mp.hyp1f1(*p)
        if v != 0 and not near_zero[p]:
            l_items.append(text(p, fmt(mp.log(abs(v))), "1" if v > 0 else "-1"))
    head = (
        f"# generator tools/oracle/gen_hyp1f1.py v1; mpmath {mp.__version__}; date {args.date};"
        f" dps 60; {len(m_items)} M points, {len(r_items)} R points, {len(l_items)} L points;"
        f" {checked} M points rechecked by a high-precision direct sum"
    )
    out = [
        head,
        (
            "# kind<TAB>points separated by ';', fields a,b,x,value[,flag|sign];"
            " hyp1f1 flag 1 = x within 1e-3 relative of a zero of M"
        ),
        *rows("hyp1f1", m_items),
        *rows("hyp1f1_regularized", r_items),
        *rows("ln_hyp1f1", l_items),
    ]
    pathlib.Path(args.out).write_text("\n".join(out) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
