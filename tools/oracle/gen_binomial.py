"""Generate real-binomial and log-Pochhammer data with independent references."""

import argparse
import importlib
import math
import pathlib
import platform
import sys

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
special = importlib.import_module("scipy.special")
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
Mirror = importlib.import_module("mirror").Mirror
BIN = [(n, k) for n in (0.5, 3, 10, 52.5, 1e3, 1e6)
       for k in (0, 0.25, 1, n / 2, n - 1) if k > -1 and n - k > -1]
CASES = [(f, n, k) for f in ("binomial", "ln_binomial") for n, k in BIN]
CASES += [("ln_pochhammer", x, n) for x in (1e-3, 0.5, 7, 1e4)
          for n in (0, 0.5, 10, 1e3, 1e8)]


def mirror(function: str, a: np.floating, b: np.floating) -> np.floating:
    """Evaluate the specified methods with numpy arithmetic in the input type."""
    t, m = type(a), Mirror(type(a))
    if function == "ln_pochhammer":
        if b == 0:
            return t(0)
        k = m.shift(a)
        result = m.lgamma_diff(a + t(k), b)
        for i in range(k):
            base = a + t(i)
            ratio = b / base
            result -= np.log1p(ratio) if np.isfinite(ratio) else np.log(base + b) - np.log(base)
        return result
    if b in (0, a):
        return t(1) if function == "binomial" else t(0)
    if function == "ln_binomial":
        return -np.log(a + t(1)) - m.ln_beta(a - b + t(1), b + t(1))
    beta = m.beta(a - b + t(1), b + t(1))
    result = (np.exp(mirror("ln_binomial", a, b)) if beta == 0
              else t(1) / ((a + t(1)) * beta))
    return np.rint(result) if 0 <= a <= 30 and a == np.floor(a) and b == np.floor(b) else result


def reference(function: str, a: float, b: float) -> tuple:
    """Return mpmath value, scipy value and analytic condition scale."""
    u, v = mp.mpf(a), mp.mpf(b)
    if function == "ln_pochhammer":
        o = mp.log(mp.rf(u, v))
        da = mp.digamma(u + v) - mp.digamma(u)
        db = mp.digamma(u + v)
        peer = special.gammaln(a + b) - special.gammaln(a)
        scale = abs(o) + abs(u * da) + abs(v * db)
    else:
        coefficient = mp.binomial(u, v)
        da = mp.digamma(u + 1) - mp.digamma(u - v + 1)
        db = mp.digamma(u - v + 1) - mp.digamma(v + 1)
        if function == "binomial":
            o, peer = coefficient, special.binom(a, b)
            scale = abs(o) * (1 + abs(u * da) + abs(v * db))
        else:
            o = mp.log(coefficient)
            peer = special.gammaln(a + 1) - special.gammaln(a - b + 1) - special.gammaln(b + 1)
            scale = abs(o) + abs(u * da) + abs(v * db) + abs(mp.log(u + 1))
    return o, peer, scale


def table(t: type, date: str) -> str:
    """Build one typed table, including overflow and invalid-input rows."""
    rows = []
    worst: dict[str, float] = dict.fromkeys(("binomial", "ln_binomial", "ln_pochhammer"), 0.0)
    for function, raw_a, raw_b in CASES:
        a, b = float(t(raw_a)), float(t(raw_b))
        o, peer, scale = reference(function, a, b)
        if abs(o) > float(np.finfo(t).max):
            rows.append([function, repr(a), repr(b), "NoValue", "-", "-", "-"])
            continue
        y = mirror(function, t(a), t(b))
        error = abs(mp.mpf(float(y)) - o) / (float(np.finfo(t).eps) * scale) if scale else 0
        worst[function] = max(worst[function], float(error))
        rows.append([function, repr(a), repr(b), "-",
                     *(repr(float(z)) for z in (o, peer, scale))])
    factors = {f: str(2 ** math.ceil(math.log2(max(16, 4 * e)))) for f, e in worst.items()}
    rows = [[*r, factors[r[0]] if r[3] == "-" else "-"] for r in rows]
    errors = [(math.nan, 0, "n"), (math.inf, 0, "n"), (1, math.nan, "k"),
              (1, math.inf, "k"), (-1, 0, "n"), (3, 4, "k"), (3, -1, "k")]
    for function in ("binomial", "ln_binomial"):
        rows.extend([function, repr(a), repr(b), f"InvalidInput:{e}", "-", "-", "-", "-"]
                    for a, b, e in errors)
    rows.extend(["ln_pochhammer", repr(a), repr(b), f"InvalidInput:{e}", "-", "-", "-", "-"]
                for a, b, e in ((math.nan, 0, "x"), (math.inf, 0, "x"), (0, 0, "x"),
                                (1, math.nan, "n"), (1, math.inf, "n"), (1, -1, "n")))
    header = f"""# generator: tools/oracle/gen_binomial.py version 1, date {date}
# Python {platform.python_version()}, mpmath {mp.__version__}
# numpy {np.__version__}, scipy {scipy.__version__}
# O: mpmath binomial and log rf at 60 digits; X: scipy binom and gammaln, float64
# O bound: |y-o| <= k eps scale; X coarse bound: max(k eps, 1e-6) scale (PLAN route X)
# scale = |o| + sum |u do/du|; ln_binomial adds |ln(n+1)|
# k = least power of two >= max(16, 4 * maximum typed numpy mirror error / (eps scale))
function\ta1\ta2\terror\to\tx\tscale\tk"""
    return header + "\n" + "\n".join("\t".join(r) for r in rows) + "\n"


def main() -> None:
    """Write reproducible f64 and f32 tables."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for suffix, t in (("", np.float64), ("_f32", np.float32)):
        (HERE.parents[1] / "tests" / "data" / f"binomial{suffix}.tsv").write_text(
            table(t, date), encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60), np.errstate(over="ignore", under="ignore"):
        main()
