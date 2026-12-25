"""Generate the U oracle file tests/data/hyperu/hyperu.tsv with mpmath hyperu (60 digits).

Run: python3 -I tools/oracle/gen_hyperu.py --date YYYY-MM-DD. The generator shares no code with the
crate. Row kind: hyperu. Many points are on one row, separated by ';' with fields a,b,x,value,flag
separated by ','. flag 1 = x within 1e-3 relative of a zero of U.
"""

import argparse
import importlib
import itertools
import pathlib

from numpy.random import Generator

np = importlib.import_module("numpy")
mp = importlib.import_module("mpmath")
PER_ROW = 40
Point = tuple[float, float, float]


def points(rng: Generator) -> list[Point]:
    """Grid, random and hard points inside the region 0 < x <= 700, |a| <= 30, |b| <= 30."""
    pts: list[Point] = list(
        itertools.product(
            [-30, -20.5, -7, -3, -2, -1, -0.5, 0, 0.25, 0.5, 1, 2.5, 10, 30],
            [-30, -17.3, -5, -2.5, -1, 0, 0.3, 0.5, 1, 2, 2.5, 7, 30],
            [0.01, 0.1, 0.5, 1, 2, 5, 10, 50, 300, 700],
        )
    )
    pts.extend(
        (
            round(float(rng.uniform(-30, 30)), 5),
            round(float(rng.uniform(-30, 30)), 5),
            round(float(10 ** rng.uniform(-2, 2.84)), 5),
        )
        for _ in range(600)
    )
    # b at a whole number and at 1e-12, 1e-8, 1e-4 from it
    for n in (-3, -1, 0, 1, 2, 5, 12):
        for d in (0.0, 1e-12, -1e-12, 1e-8, -1e-8, 1e-4, -1e-4):
            for _ in range(6):
                pts.append(
                    (
                        round(float(rng.uniform(-30, 30)), 4),
                        n + d,
                        round(float(10 ** rng.uniform(-2, 2)), 4),
                    )
                )
    # a is a whole number at or below zero
    pts.extend(
        (
            -float(rng.integers(0, 31)),
            round(float(rng.uniform(-30, 30)), 4),
            round(float(10 ** rng.uniform(-2, 2.84)), 4),
        )
        for _ in range(150)
    )
    # a - b + 1 is a whole number at or below zero
    for _ in range(100):
        b = round(float(rng.uniform(-10, 10)), 3)
        a = b - 1 - float(rng.integers(0, 15))
        pts.append((a, b, round(float(10 ** rng.uniform(-2, 2.5)), 4)))
    inside = [p for p in pts if abs(p[0]) <= 30 and abs(p[1]) <= 30 and 0 < p[2] <= 700]
    return list(dict.fromkeys(inside))


def main() -> None:
    """Write the oracle file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--out", default="tests/data/hyperu/hyperu.tsv")
    args = ap.parse_args()
    rng = np.random.default_rng(222)
    pts = points(rng)
    eps = mp.mpf("1e-3")
    items = []
    for p in pts:
        a, b, x = (mp.mpf(v) for v in p)
        try:
            v = mp.hyperu(a, b, x, maxprec=20000)
            lo, hi = (
                mp.hyperu(a, b, x * (1 - eps), maxprec=20000),
                mp.hyperu(a, b, x * (1 + eps), maxprec=20000),
            )
        except ValueError:
            continue  # mpmath does not converge here: no reference value, no point
        near_zero = lo * hi <= 0 or v * lo <= 0 or v * hi <= 0
        items.append(",".join([repr(q) for q in p] + [mp.nstr(v, 22), "1" if near_zero else "0"]))
    head = (
        f"# generator tools/oracle/gen_hyperu.py v1; mpmath {mp.__version__}; date {args.date};"
        f" dps 60; {len(items)} U points"
    )
    out = [
        head,
        (
            "# kind<TAB>points separated by ';', fields a,b,x,value,flag;"
            " flag 1 = x within 1e-3 relative of a zero of U"
        ),
        *["hyperu\t" + ";".join(items[i : i + PER_ROW]) for i in range(0, len(items), PER_ROW)],
    ]
    path = pathlib.Path(args.out)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(out) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
