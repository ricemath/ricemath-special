"""Generate the 1F1 oracle file tests/data/hyp1f1.tsv with mpmath hyp1f1 (50 digits or more).

Run: python3 -I tools/oracle/gen_hyp1f1.py --date YYYY-MM-DD. The generator shares no code with the crate.
Row kinds: hyp1f1, hyp1f1_regularized, ln_hyp1f1. Many points are on one row,
separated by ';' with fields separated by ','.
"""

import argparse
import importlib
import itertools
import pathlib
import random

mp = importlib.import_module("mpmath")
mp.mp.dps = 60
PER_ROW = 40


def fmt(v) -> str:
    """Write a value with 22 significant digits."""
    return mp.nstr(v, 22)


def brute(a, b, x, regularized: bool):
    """Direct sum at 300 digits: the check of mpmath and the value at the poles of Gamma."""
    with mp.workdps(200 + int(0.5 * abs(x)) + int(2 * abs(a))):
        a, b, x = mp.mpf(a), mp.mpf(b), mp.mpf(x)
        s, t, k = mp.mpf(0), mp.mpf(1), 0
        if regularized:
            t = mp.rgamma(b)
        while True:
            s += t
            t = t * (a + k) * x / (k + 1) / ((b + k) if not regularized else 1)
            if regularized:
                t = t * mp.rgamma(b + k + 1) / mp.rgamma(b + k) if mp.rgamma(b + k) != 0 else None
                if t is None:
                    # rgamma(b + k) = 0: rebuild the term from its definition.
                    t = mp.rf(a, k + 1) * x ** (k + 1) / mp.factorial(k + 1) * mp.rgamma(b + k + 1)
            k += 1
            if k > 3 * abs(x) + 200 and abs(t) < mp.mpf(10) ** -300 * max(abs(s), mp.mpf(10) ** -400):
                return +s
            if k > 20000:
                raise RuntimeError("no stop")


def points(rng: random.Random):
    """Grid, random and hard points: a list of (a, b, x)."""
    pts = []
    grid_a = [-50, -20.5, -7, -3, -0.5, 0.25, 1, 2.5, 10, 33.5, 50]
    grid_b = [0.001, 0.3, 1, 2.5, 7, 30, 100, -0.5, -2.5, -17.3, -99.5]
    grid_x = [-700, -300, -50, -10, -1, -0.01, 0.01, 1, 10, 50, 300, 700]
    pts += list(itertools.product(grid_a, grid_b, grid_x))
    for _ in range(900):
        pts.append((round(rng.uniform(-50, 50), 6), rng.choice([1, -1]) * round(10 ** rng.uniform(-3, 2), 6),
                    round(rng.uniform(-700, 700), 5)))
    # a < 0 and x > 0 large
    for _ in range(150):
        pts.append((-round(rng.uniform(0.1, 50), 5), round(10 ** rng.uniform(-3, 2), 5), round(rng.uniform(50, 700), 4)))
    # b - a a whole number <= 0: e^x times a polynomial
    for _ in range(150):
        b = round(rng.uniform(0.01, 60), 4)
        pts.append((b + rng.randint(0, 40) if b + 40 <= 50 else b, b, round(rng.uniform(-100, 100), 4)))
    for _ in range(100):
        b = float(rng.randint(1, 60))
        pts.append((b + rng.randint(0, 40), b, round(rng.uniform(-300, 300), 4)))
    # a a whole number <= 0: a polynomial
    for _ in range(200):
        pts.append((-float(rng.randint(0, 50)), round(rng.choice([1, -1]) * 10 ** rng.uniform(-3, 2), 5),
                    round(rng.uniform(-200, 200), 4)))
    return [p for p in pts if abs(p[1] - round(p[1])) > 1e-6 or p[1] > 0]


def rows(kind, items):
    for i in range(0, len(items), PER_ROW):
        yield kind + "\t" + ";".join(items[i : i + PER_ROW])


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out", default="tests/data/hyp1f1.tsv")
    args = ap.parse_args()
    rng = random.Random(1_1_1)
    pts = points(rng)
    m_items, checked, near_zero = [], 0, []
    for i, (a, b, x) in enumerate(pts):
        v = mp.hyp1f1(a, b, x)
        if i % 25 == 0:
            ref = brute(a, b, x, False)
            assert abs(v - ref) <= mp.mpf(10) ** -40 * abs(ref), (a, b, x)
            checked += 1
        lo, hi = mp.hyp1f1(a, b, x * (1 - mp.mpf("1e-3"))), mp.hyp1f1(a, b, x * (1 + mp.mpf("1e-3")))
        near = "1" if (lo * hi <= 0 or v * lo <= 0 or v * hi <= 0) else "0"
        near_zero.append(near == "1")
        m_items.append(",".join([repr(float(a)), repr(float(b)), repr(float(x)), fmt(v), near]))
    r_pts = [(a, b, x) for a, b in itertools.product([-3, -0.5, 0.5, 1, 4.25, 20], [0, -1, -2, -3, -10, -0.5, -2.25, 0.001, 0.5, 3, 40.5])
             for x in (-60, -5, -0.5, 0.5, 5, 60, 300)]
    for _ in range(100):
        r_pts.append((round(rng.uniform(-30, 30), 4), round(rng.uniform(-60, 60), 4), round(rng.uniform(-200, 200), 3)))
    r_items = []
    for a, b, x in r_pts:
        v = brute(a, b, x, True)
        r_items.append(",".join([repr(float(a)), repr(float(b)), repr(float(x)), fmt(v)]))
    l_items = []
    flagged = dict(zip(pts, near_zero))
    for a, b, x in rng.sample(pts, 400):
        v = mp.hyp1f1(a, b, x)
        if v == 0 or flagged[(a, b, x)]:
            continue
        l_items.append(",".join([repr(float(a)), repr(float(b)), repr(float(x)), fmt(mp.log(abs(v))), "1" if v > 0 else "-1"]))
    out = [
        f"# generator tools/oracle/gen_hyp1f1.py v1; python mpmath {mp.__version__}; date {args.date}; dps 60;"
        f" {len(m_items)} M points, {len(r_items)} R points, {len(l_items)} L points; {checked} M points rechecked"
        " by a high-precision direct sum",
        "# kind<TAB>points separated by ';', fields a,b,x,value[,flag|sign]; M flag 1 = x within 1e-3 relative of a zero of M",
        *rows("hyp1f1", m_items),
        *rows("hyp1f1_regularized", r_items),
        *rows("ln_hyp1f1", l_items),
    ]
    pathlib.Path(args.out).write_text("\n".join(out) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
