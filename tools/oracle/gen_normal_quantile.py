"""Generate independent normal quantile reference tables (no crate calls)."""
import argparse
import importlib
import math
import pathlib
import platform

import numpy as np

mp, scipy, sp = map(importlib.import_module, ("mpmath", "scipy", "scipy.special"))


def inverse_log(y: float) -> object:
    """Solve the logarithmic CDF definition with 80-digit arithmetic."""
    target = mp.mpf(y)
    start = float(sp.ndtri_exp(y))
    return mp.findroot(lambda z: mp.log(mp.erfc(-z / mp.sqrt(2)) / 2) - target,
                       (mp.mpf(start) - mp.mpf("0.01"), mp.mpf(start) + mp.mpf("0.01")))


def reference(function: str, a: float) -> tuple:
    """Return mpmath and scipy inverses from independent definitions."""
    if function == "ln_normal_quantile":
        return inverse_log(a), sp.ndtri_exp(a)
    p = mp.mpf(a)
    lower = p if p <= mp.mpf("0.5") else 1 - p
    root = mp.findroot(lambda z: mp.log(mp.erfc(-z / mp.sqrt(2)) / 2) - mp.log(lower),
                       (mp.mpf(float(sp.ndtri(float(lower)))) - 1,
                        mp.mpf(float(sp.ndtri(float(lower))))))
    root = root if p <= mp.mpf("0.5") else -root
    return (root, sp.ndtri(a)) if function == "normal_quantile" else (-root, -sp.ndtri(a))


def main() -> None:
    """Write both precisions; inputs are rounded before either oracle runs."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for suffix, dtype in (("", np.float64), ("_f32", np.float32)):
        tiny = float(np.nextafter(dtype(0), dtype(1)))
        probabilities = (tiny, 1e-300 if not suffix else 1e-30,
                         0.1, 0.5, 0.75, 1 - 2**-20)
        logs = (-1e5, -1000, float(np.log(np.finfo(dtype).tiny)), -1, -0.1, -1e-12)
        lines = [(f"# generator: gen_normal_quantile.py version 1; date {date}; "
                 f"Python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; scipy {scipy.__version__}; precision 80 digits"),
                 ("# O: mpmath log(erfc(-x/sqrt(2))/2) root; X: scipy ndtri, ndtri_exp; "
                 "bound O: 256 eps scale, scale=max(1,abs(O)); X: kx eps scale; "
                  "kx=pow2 >= max(256,4|X-O|/(eps scale)); inputs rounded first"),
                 "function\ta1\terror\to\tx\tscale\tk\tkx"]
        for function, points, name in (
                ("normal_quantile", probabilities, "p"),
                ("normal_quantile_upper", probabilities, "q"),
                ("ln_normal_quantile", logs, "ln_p")):
            errors = (0, 0.1, math.nan, math.inf, -math.inf) if name == "ln_p" else (
                0, 1, -0.1, 1.1, math.nan, math.inf, -math.inf)
            for point in (*points, *errors):
                a = float(dtype(point))
                error = "-" if point in points else (
                    "NoValue" if a in (0, 1) and (name != "ln_p" or a == 0)
                    else f"InvalidInput:{name}")
                values = ("-", "-", "-")
                kx = 256
                if error == "-":
                    o, x = reference(function, a)
                    scale = max(1, abs(o))
                    units = float(abs(mp.mpf(float(x)) - o) / (float(np.finfo(dtype).eps) * scale))
                    kx = 2 ** math.ceil(math.log2(max(256, 4 * units)))
                    values = tuple(repr(float(v)) for v in (o, x, scale))
                lines.append("\t".join((function, repr(a), error, *values, "256", str(kx))))
        root = pathlib.Path(__file__).resolve().parents[2]
        path = root / "tests/data" / f"normal_quantile{suffix}.tsv"
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(80):
        main()
