"""Generate Lambert W oracle rows; run with python -I and --date YYYY-MM-DD."""

import argparse
import importlib
import math
import pathlib
import platform
import sys

import numpy as np

# Oracle-only packages are loaded at runtime in the dedicated oracle environment.
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
special = importlib.import_module("scipy.special")
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

BRANCH_EDGE = 0.25
ZERO_BRANCH_FIXED = 0.3
LOG_EDGE = 3.0
W0_X = [-0.25, -0.2, -0.1, -1e-3, -1e-10, 1e-300, 1e-10, 1e-3, 0.1, 0.25, 0.3, 0.5, 1.0, 2.0]
W0_X += [2.718281828459045, 3.0, 10.0, 100.0, 1e4, 1e10, 1e30, 1e100, 1e300]
W0_X += [-0.3, -0.35, -0.36, -0.367, -0.3678, -0.36787, -0.367879, -0.3678794411714423]
WM1_X = [-0.25, -0.2, -0.1, -1e-2, -1e-3, -1e-10, -1e-100, -1e-300, -0.3, -0.35, -0.36]
WM1_X += [-0.367, -0.3678, -0.36787, -0.367879, -0.3678794411714423]
E = math.e


def branch_series(v: np.floating) -> np.floating:
    """Return S(v) = e^v (v - 1) + 1 = sum over k >= 2 of (k - 1) v^k / k!."""
    t = type(v)
    total, power, k = t(0), v * v / t(2), 2
    while True:
        total += t(k - 1) * power
        k += 1
        power = power * v / t(k)
        if abs(power) * t(k) <= np.finfo(t).eps * abs(total) * t(0.25) or k > 80:
            return total


def halley_zero(x: np.floating) -> np.floating:
    """Mirror the Halley steps on w exp(w) = x for -1/4 < x < 3."""
    t = type(x)
    eps, one, two = np.finfo(t).eps, t(1), t(2)
    if x <= t(ZERO_BRANCH_FIXED):
        w = x * (one - x + t(1.5) * x * x)
    else:
        ln1 = np.log1p(x)
        w = ln1 * (one - np.log1p(ln1) / (two + ln1))
    for _ in range(60):
        ew = np.exp(w)
        f = w * ew - x
        dw = f / (ew * (w + one) - (w + two) * f / (two * w + two))
        w -= dw
        if abs(dw) <= t(4) * eps * abs(w):
            break
    return w


def halley_log(branch: int, x: np.floating) -> np.floating:
    """Mirror the Halley steps on w + ln(s w) = ln(s x), s the sign of w."""
    t = type(x)
    eps, one, two = np.finfo(t).eps, t(1), t(2)
    sgn = one if branch == 0 else -one
    big = np.log(sgn * x)
    w = big - np.log(big) + np.log(big) / big if branch == 0 else big - np.log(-big)
    for _ in range(60):
        g = w + np.log(sgn * w) - big
        g1, g2 = one + one / w, -one / (w * w)
        dw = -g / (g1 - g * g2 / (two * g1))
        w += dw
        if abs(dw) <= t(4) * eps * abs(w):
            break
    return w


def mirror(branch: int, x: np.floating) -> np.floating:
    """Mirror the method of the Rust module in the argument's float type."""
    t = type(x)
    eps, one, two = np.finfo(t).eps, t(1), t(2)
    if x == 0:
        return t(0)
    if x > -t(BRANCH_EDGE):
        if branch == 0 and x < t(LOG_EDGE):
            return halley_zero(x)
        return halley_log(branch, x)
    # Newton-Halley on S(v) = q, v = w + 1, q = e x + 1
    q = max(t(E) * x + one, t(0))
    if q == 0:
        return -one
    v = np.sqrt(two * q) * (one if branch == 0 else -one)
    for _ in range(60):
        ev = np.exp(v)
        f, f1, f2 = branch_series(v) - q, v * ev, (one + v) * ev
        dv = two * f * f1 / (two * f1 * f1 - f * f2)
        v -= dv
        if abs(dv) <= t(4) * eps * abs(v):
            break
    return v - one


def main() -> None:
    """Write both oracle tables."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    versions = f"mpmath {mp.__version__}, numpy {np.__version__}, scipy {scipy.__version__}"
    header = f"""# generator: tools/oracle/gen_lambert.py version 1, date {date}
# Python {platform.python_version()}, {versions}
# o: mpmath lambertw(x, k), 60 digits; x: scipy.special lambertw (float64)
# bound: |y - o| <= k * eps * scale, scale = |o| + |x W'(x)| = |o| + |o / (1 + o)|
# k: least power of 2 >= 4 * largest error of the float mirror of the function, >= 16
# no subnormal rows
function\ta1\ta2\terror\to\tx\tscale\tk""".splitlines()
    out = HERE.parents[1] / "tests" / "data" / "lambert"
    out.mkdir(parents=True, exist_ok=True)
    cases = [("lambert_w0", 0, x) for x in W0_X] + [("lambert_w_m1", -1, x) for x in WM1_X]
    for name, t in (("lambert.tsv", np.float64), ("lambert_f32.tsv", np.float32)):
        rows, worst = [], {"lambert_w0": 0.0, "lambert_w_m1": 0.0}
        for function, branch, x in cases:
            with np.errstate(over="ignore"):
                v = t(x)
            if abs(v) < np.finfo(t).tiny or not np.isfinite(v):
                continue
            exact = mp.mpf(float(v))
            if exact < -1 / mp.e:
                continue
            o = mp.lambertw(exact, branch).real
            scale = abs(o) + abs(o / (1 + o))
            peer = special.lambertw(float(v), branch).real
            error = abs(mp.mpf(float(mirror(branch, v))) - o) / (float(np.finfo(t).eps) * scale)
            worst[function] = max(worst[function], float(error))
            rows.append(
                [function, repr(float(v)), "-", "-", *(repr(float(y)) for y in (o, peer, scale))]
            )
        factor = {f: str(2 ** math.ceil(math.log2(max(16.0, 4 * e)))) for f, e in worst.items()}
        rows = [[*fields, factor[fields[0]]] for fields in rows]
        errors = [
            ("lambert_w0", nan, "InvalidInput:x")
            for nan in (math.nan, math.inf, -math.inf, -0.4, -1.0)
        ]
        errors += [("lambert_w_m1", x, "InvalidInput:x") for x in (math.nan, math.inf, -0.4, 0.5)]
        errors += [("lambert_w_m1", 0.0, "NoValue")]
        rows += [[f, repr(float(t(x))), "-", e, "-", "-", "-", "-"] for f, x, e in errors]
        print(name, {f: float(e) for f, e in worst.items()})
        lines = header + ["\t".join(r) for r in rows]
        (out / name).write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60):
        main()
