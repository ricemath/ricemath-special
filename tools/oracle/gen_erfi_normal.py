"""Generate erfi and normal-tail tables with independent numpy precision mirrors."""
import argparse
import importlib
import math
import pathlib
import platform

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
sp = importlib.import_module("scipy.special")
FUNCTIONS = ("erfi", "ln_erfc", "normal_cdf", "ln_normal_cdf")
POINTS = (-40, -8, -1.5, -0.3, -1e-6, 0, 1e-6, 0.3, 0.49, 0.5, 1.5, 6, 26, 1e3)


def series(x: np.floating, sign: int) -> np.floating:
    """Sum the signed erf integral series in the input precision."""
    t = type(x)
    term, total = x, x
    for n in range(1, 512):
        term = t(sign) * term * (x * x) / t(n)
        add = term / t(2 * n + 1)
        total += add
        if abs(add) <= abs(total) * np.finfo(t).eps / t(4):
            break
    return total


def scaled_tail(x: np.floating) -> np.floating:
    """Mirror the scaled complementary tail using a Lentz fraction."""
    t = type(x)
    coefficient = t(2 / mp.sqrt(mp.pi))
    if x <= 1:
        return np.exp(x * x) * (t(1) - series(x, -1) * coefficient)
    f, c, d = x, x, t(0)
    for j in range(1, 5001):
        a = t(j) * t(0.5)
        d, c = x + a * d, x + a / c
        d = t(1) / d
        delta = c * d
        f *= delta
        if abs(delta - t(1)) <= np.finfo(t).eps:
            return coefficient * t(0.5) / f
    msg = "scaled tail mirror did not converge"
    raise RuntimeError(msg)


def mirror(function: str, x: np.floating) -> np.floating:
    """Evaluate the specified method without the Rust code or oracle functions."""
    t = type(x)
    coefficient = t(2 / mp.sqrt(mp.pi))
    if function == "erfi":
        if abs(x) < 6.5:
            dawson = np.exp(-x * x) * series(abs(x), 1)
        else:
            u, term, total = t(1) / (t(2) * abs(x) * abs(x)), t(1), t(1)
            for n in range(1, 512):
                add = term * t(2 * n - 1) * u
                if add >= term:
                    break
                term, total = add, total + add
                if term <= total * np.finfo(t).eps / t(4):
                    break
            dawson = total / (t(2) * abs(x))
        half_exp = np.exp(x * x * t(0.5))
        return coefficient * np.copysign(dawson, x) * half_exp * half_exp
    if function == "ln_erfc":
        erf = series(x, -1) * coefficient if abs(x) <= 1 else np.copysign(
            t(1) - np.exp(-x * x) * scaled_tail(abs(x)), x)
        return np.log1p(-erf) if x < 0.5 else np.log(scaled_tail(x)) - x * x
    z = -x / np.sqrt(t(2))
    if function == "ln_normal_cdf":
        return mirror("ln_erfc", z) - np.log(t(2))
    tail = t(1) - series(z, -1) * coefficient if abs(z) <= 1 else (
        np.exp(-z * z) * scaled_tail(abs(z)))
    return (t(2) - tail if z < -1 else tail) * t(0.5)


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
    date = parser.parse_args().date
    header = [f"# generator: tools/oracle/gen_erfi_normal.py version 1; date {date}",
              (f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; scipy {scipy.__version__}; precision 80 digits"),
              "# O: mpmath; X: scipy erfi, log(erfcx)-x^2 (x<0.5: log1p(-erf)), ndtr, log_ndtr",
              ("# bound: |y-o| <= k eps scale; scale = |o| + |x do/dx|; "
               "k = pow2 >= 4 max mirror error in eps scale units, >= 16"),
              "function\ta1\terror\to\tx\tscale\tk"]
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
                        measured = abs(mp.mpf(float(mirror(function, t(x)))) - o)
                        units = measured / (float(np.finfo(t).eps) * scale) if scale else 0
                        worst[function] = max(worst[function], float(units))
                values = [repr(float(v)) for v in (o, peer, scale)] if error == "-" else ["-"]*3
                rows.append([function, repr(x), error, *values])
        factors = {f: str(2 ** math.ceil(math.log2(max(16, 4*e)))) for f, e in worst.items()}
        lines = header + ["\t".join([*r, factors[r[0]]]) for r in rows]
        path = (pathlib.Path(__file__).resolve().parents[2]
                / "tests/data" / f"erfi_normal{suffix}.tsv")
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(80), np.errstate(over="ignore", under="ignore", divide="ignore"):
        main()
