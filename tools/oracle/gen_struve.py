"""Generate Struve H0, H1, L0, L1 tables (O: mpmath, X: scipy.special)."""
import argparse
import importlib
import math
import pathlib
import platform

import numpy as np

mp, scipy, sp = map(importlib.import_module, ("mpmath", "scipy", "scipy.special"))
HERE = pathlib.Path(__file__).resolve().parent
POINTS = (0, 1e-6, 0.1, 0.5, 1, 2.5, 5, 8, 12, 20, 25, 35.9, 36, 36.1, 40, 100, 300, 700)
ORDER = {
    "struve_h0": (0, mp.struveh),
    "struve_h1": (1, mp.struveh),
    "struve_l0": (0, mp.struvel),
    "struve_l1": (1, mp.struvel),
}
PEER = {
    "struve_h0": lambda x: sp.struve(0, x),
    "struve_h1": lambda x: sp.struve(1, x),
    "struve_l0": lambda x: sp.modstruve(0, x),
    "struve_l1": lambda x: sp.modstruve(1, x),
}


def main() -> None:
    """Write the f64 and f32 tables; bound |y-o| <= k eps scale, scale = |o| + |x do/dx|, k = 32."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    versions = (platform.python_version(), mp.__version__, np.__version__, scipy.__version__)
    header = [
        f"# generator: gen_struve.py version 1; date {date}",
        "# Python {}; mpmath {}; numpy {}; scipy {}; precision 60 digits".format(*versions),
        "# O: mpmath struveh, struvel; X: scipy.special struve, modstruve",
        "# bound: |y-o| <= k eps scale; scale = |o| + |x do/dx|; k = 32",
        "function\ta1\terror\to\tx\tscale\tk",
    ]
    for suffix, t in (("", np.float64), ("_f32", np.float32)):
        rows = []
        for name, (order, fn) in ORDER.items():
            for point in (*POINTS, *(-p for p in POINTS if p), math.nan, math.inf, -math.inf):
                x = float(t(point))
                if not math.isfinite(x):
                    rows.append([name, repr(x), "InvalidInput:x", "-", "-", "-", "32"])
                    continue
                v = mp.mpf(x)
                o = fn(order, v)
                if abs(o) > float(np.finfo(t).max):
                    rows.append([name, repr(x), "NoValue", "-", "-", "-", "32"])
                    continue
                scale = abs(o) + abs(v * mp.diff(lambda z, f=fn, n=order: f(n, z), v))
                peer = float(PEER[name](x))
                rows.append(
                    [name, repr(x), "-", repr(float(o)), repr(peer), repr(float(scale)), "32"],
                )
        lines = header + ["\t".join(r) for r in rows]
        # A subfolder: the cross-language replays read tests/data/*.tsv, and these rows are Rust only.
        path = HERE.parents[1] / "tests/data/struve" / f"struve{suffix}.tsv"
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60), np.errstate(over="ignore", under="ignore", divide="ignore"):
        main()
