"""Generate erfi and normal-tail tables with independent numpy precision mirrors."""
import argparse
import importlib
import math
import pathlib
import platform
import sys

import numpy as np

mp, scipy, sp = map(importlib.import_module, ("mpmath", "scipy", "scipy.special"))
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
Mirror = importlib.import_module("mirror").Mirror
FUNCTIONS = ("erfi", "ln_erfc", "normal_cdf", "ln_normal_cdf")
POINTS = (-40, -8, -1.5, -0.3, -1e-6, 0, 1e-6, 0.3, 0.49, 0.5, 1.5, 6, 26, 1e3)


def mirror(function: str, x: np.floating) -> np.floating:
    """Mirror new compositions in numpy; reuse the read-only erf/Dawson mirror cores."""
    t, core = type(x), Mirror(type(x))
    if function == "erfi":
        half_exp = np.exp(x * x * t(0.5))
        return core.FRAC_2_SQRT_PI * core.dawson(x) * half_exp * half_exp
    if function == "ln_erfc":
        return np.log1p(-core.erf(x)) if x < 0.5 else np.log(core.erfcx(x)) - x*x
    if function == "ln_normal_cdf" and x > 0:
        return np.log1p(-mirror("normal_cdf", -x))
    z = -x / np.sqrt(t(2))
    return (core.erfc(z) * t(0.5) if function == "normal_cdf"
            else mirror("ln_erfc", z) - np.log(t(2)))


def reference(function: str, x: float) -> tuple:
    """Return independent high precision value, scipy value and derivative."""
    v = mp.mpf(x)
    if function == "erfi":
        return mp.erfi(v), sp.erfi(x), 2 * mp.exp(v * v) / mp.sqrt(mp.pi)
    if function == "ln_erfc":
        # Avoid erfcx overflow and cancellation near zero in the float64 peer.
        peer = np.log1p(-sp.erf(x)) if x < 0.5 else np.log(sp.erfcx(x)) - x*x
        return mp.log(mp.erfc(v)), peer, (
            -2 * mp.exp(-v*v) / (mp.sqrt(mp.pi) * mp.erfc(v)))
    cdf, density = mp.erfc(-v / mp.sqrt(2)) / 2, mp.exp(-v*v/2) / mp.sqrt(2*mp.pi)
    log_cdf = mp.log1p(-mp.erfc(v / mp.sqrt(2)) / 2) if v > 0 else mp.log(cdf)
    return (cdf, sp.ndtr(x), density) if function == "normal_cdf" else (
        log_cdf, sp.log_ndtr(x), density / cdf)


def main() -> None:
    """Write both tables with condition scales and mirror-derived bounds."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    header = [f"# generator: gen_erfi_normal.py version 1; date {parser.parse_args().date}",
              (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; scipy {scipy.__version__}; precision 80 digits"),
              "# O: mpmath; X: scipy erfi, log(erfcx)-x^2 (x<0.5: log1p(-erf)), ndtr, log_ndtr",
              ("# bound: |y-o| <= k eps scale + one smallest subnormal; scale = |o| + |x do/dx|; "
               "k = pow2 >= 4 max mirror error after half a subnormal ulp, >= 16; "
               "positive log CDF mirror uses log1p of the negative tail"),
              "function\ta1\terror\to\tx\tscale\tk"]
    header = [" ".join(header[:-1]), header[-1]]
    for suffix, t in (("", np.float64), ("_f32", np.float32)):
        rows, worst = [], dict.fromkeys(FUNCTIONS, 0.0)
        for function in FUNCTIONS:
            points = (*POINTS, 27 if t == np.float64 else 10) if function == "erfi" else POINTS
            for point in (*points, math.nan, math.inf, -math.inf):
                x, error = float(t(point)), "-"
                o, peer, scale = 0, 0, 0
                if not math.isfinite(x):
                    error = ("NoValue" if function == "ln_erfc" and x == math.inf
                             else "InvalidInput:x")
                else:
                    o, peer, derivative = reference(function, x)
                    scale = abs(o) + abs(x * derivative)
                    if abs(o) > float(np.finfo(t).max):
                        error = "NoValue"
                    else:
                        # Subnormal rounding has an absolute half-ulp budget. Counting it
                        # as relative error would loosen every normal-range row.
                        half_ulp = mp.mpf(float(np.nextafter(t(0), t(1)))) / 2
                        measured = max(0, abs(mp.mpf(float(mirror(function, t(x)))) - o)
                                       - half_ulp)
                        units = measured / (float(np.finfo(t).eps) * scale) if scale else 0
                        worst[function] = max(worst[function], float(units))
                values = [repr(float(v)) for v in (o, peer, scale)] if error == "-" else ["-"]*3
                rows.append([function, repr(x), error, *values])
        factors = {f: str(2 ** math.ceil(math.log2(max(16, 4*e)))) for f, e in worst.items()}
        lines = header + ["\t".join([*r, factors[r[0]]]) for r in rows]
        path = HERE.parents[1] / "tests/data" / f"erfi_normal{suffix}.tsv"
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(80), np.errstate(over="ignore", under="ignore", divide="ignore"):
        main()
