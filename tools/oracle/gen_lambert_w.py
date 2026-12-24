"""Generate Lambert W tables and method constants (O: mpmath, S: root finder, X: scipy)."""

import argparse
import importlib
import math
import pathlib
import platform
from typing import Any

import numpy as np

mp: Any
scipy: Any
sp: Any
mp, scipy, sp = map(importlib.import_module, ("mpmath", "scipy", "scipy.special"))
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
mp.mp.dps = 60

W0_XS = (
    -0.36787944117144233,
    -0.3678794411714,
    -0.367879,
    -0.35,
    -0.3,
    -0.25,
    -0.2,
    -0.1,
)
W0_XS += (
    -0.0679,
    -0.05,
    -1e-5,
    -1e-300,
    0.0,
    1e-300,
    1e-10,
    1e-5,
    0.1,
    0.25,
    0.3,
    0.5,
    1.0,
    2.0,
)
W0_XS += (2.718281828459045, 3.0, 3.1, 10.0, 100.0, 1e5, 1e10, 1e30, 1e100, 1e300)
WM1_XS = (
    -0.36787944117144233,
    -0.3678794411714,
    -0.367879,
    -0.35,
    -0.3,
    -0.25,
    -0.2,
    -0.1,
)
WM1_XS += (-0.01, -1e-5, -1e-100, -1e-300, -5e-324)
OMEGA_XS = (
    -1000.0,
    -745.0,
    -700.0,
    -100.0,
    -37.0,
    -10.0,
    -1.0,
    -0.5,
    0.0,
    0.5,
    0.999,
    1.0,
)
OMEGA_XS += (1.001, 2.0, 5.0, 10.0, 100.0, 709.0, 710.0, 1000.0, 1e5, 1e10, 1e300)
P_XS = (
    1e-300,
    1e-20,
    1e-12,
    1e-8,
    1e-4,
    0.01,
    0.1,
    0.3,
    0.36,
    1.0,
    2.0,
    10.0,
    100.0,
    1e10,
)
NAMES = (
    "lambert_w0",
    "lambert_wm1",
    "wright_omega",
    "lambert_w0_prime",
    "lambert_wm1_prime",
    "wright_omega_prime",
    "lambert_w0_branch",
    "lambert_wm1_branch",
    "lambert_w0_prime_branch",
    "lambert_wm1_prime_branch",
    "lambert_w0_u",
    "lambert_wm1_u",
    "wright_omega_u",
)
SD = 0.01  # the standard deviation of the _u rows; o is |derivative| * SD


def inv_e() -> float:
    """Return 1/e at working precision."""
    return mp.exp(-1)


def omega(x: float) -> float:
    """Return the Wright omega function; route S (root of w + ln w = x) beyond x = 1."""
    x = mp.mpf(x)
    if x > 1:
        w = mp.findroot(lambda w: w + mp.log(w) - x, x - mp.log(x), tol=mp.mpf(10) ** -50)
        if x < 1e4:
            assert abs(w - mp.lambertw(mp.exp(x)).real) < mp.mpf(10) ** -40 * w
        return w
    return mp.lambertw(mp.exp(x)).real


def at_branch_point(name: str) -> tuple[str, float | None]:
    """Return the row of a function at x = -1/e: W is -1, the slope has no value."""
    return ("NoValue", None) if "prime" in name else ("-", mp.mpf(-1))


def reference_w(name: str, xm: float, branch: int) -> tuple[str, float | None]:
    """Return the reference of a lambert function (not omega) at the real x."""
    if branch and xm == 0:
        return "NoValue", None
    if xm == -inv_e():
        return at_branch_point(name)
    w = mp.lambertw(xm, branch).real
    if "prime" in name:
        return "-", (mp.mpf(1) if xm == 0 else w / (xm * (1 + w)))
    return "-", w


def reference(name: str, x: float) -> tuple[str, float | None]:
    """Return the error tag and the reference value (route O) of one row."""
    xm = mp.mpf(x)
    branch = -1 if "wm1" in name else 0
    if name.startswith("wright"):
        if not math.isfinite(x):
            return "InvalidInput:x", None
        w = omega(xm)
        return "-", (w / (1 + w) if name.endswith("prime") else w)
    if "branch" in name:
        if not math.isfinite(x) or x < 0 or (branch and xm > inv_e()):
            return "InvalidInput:p", None
        xm -= inv_e()
        if xm == 0:
            return at_branch_point(name)
    elif not math.isfinite(x) or xm < -inv_e() or (branch and xm > 0):
        return "InvalidInput:x", None
    return reference_w(name, xm, branch)


def peer(name: str, x: float) -> float:
    """Return the scipy value (route X); nan when scipy has no matching function."""
    if name == "wright_omega":
        return float(sp.wrightomega(x).real)
    if "prime" in name or "branch" in name or name.startswith("wright"):
        return math.nan
    return float(sp.lambertw(x, -1 if "wm1" in name else 0).real)


def grid(name: str) -> tuple[float, ...]:
    """Return the input grid of one function."""
    if name.endswith("_u"):
        return grid(name[:-2])
    if "branch" in name:
        return P_XS
    if name.startswith("wright"):
        return OMEGA_XS
    return WM1_XS if "wm1" in name else W0_XS


def usable(x0: float, t: type) -> float | None:
    """Return the grid point as a number of the type, or None when the type has no such number."""
    x = float(t(x0))
    return x if math.isfinite(x) and (x == 0) == (x0 == 0) else None


def deviation_rows(name: str, t: type, tmax: float) -> list[list[str]]:
    """Rows of a _u function: o is the standard deviation of the result for the input SD."""
    out = []
    for x0 in grid(name):
        x = usable(x0, t)
        if x is None:
            continue
        with mp.workdps(400):
            _, d = reference(name[:-2] + "_prime", x)
            o = None if d is None else abs(d) * mp.mpf(float(t(SD)))
        if o is not None and float(np.finfo(t).tiny) < o < tmax:
            out.append([name, repr(x), "-", repr(float(o)), "nan", repr(float(o)), "64"])
    return out


def error_rows(name: str) -> list[list[str]]:
    """Rows of the invalid inputs of one function."""
    bad = [math.nan, math.inf]
    wm1 = "wm1" in name
    if "branch" in name:
        bad += [-1.0] + ([1.0] if wm1 else [])
    elif not name.startswith("wright"):
        bad += [-0.4, -1.0] + ([0.5, 1.0] if wm1 else [])
    arg = "p" if "branch" in name else "x"
    out = [[name, repr(b), f"InvalidInput:{arg}", "-", "-", "-", "32"] for b in bad]
    if wm1 and "branch" not in name:
        out.append([name, "0.0", "NoValue", "-", "-", "-", "32"])
    return out


def rows_for(name: str, t: type, tmax: float) -> list[list[str]]:
    """Make the rows of one function for the float type t."""
    if name.endswith("_u"):
        return deviation_rows(name, t, tmax)
    out = []
    for x0 in grid(name):
        x = usable(x0, t)
        if x is None:
            continue  # not a number of the type
        with mp.workdps(400):  # p near 1e-300 needs more digits than 60 for p - 1/e
            tag, o = reference(name, x)
            o = None if o is None else mp.mpf(+o)
        if o is None:
            out.append([name, repr(x), tag, "-", "-", "-", "32"])
        elif abs(o) <= tmax and (o == 0 or abs(o) >= float(np.finfo(t).tiny)):
            other = peer(name, x)  # scipy is wrong near the branch point and for tiny W-1 x
            if abs(other - float(o)) > 1e-8 * abs(float(o)) or not math.isfinite(other):
                other = math.nan
            fields = [name, repr(x), "-", repr(float(o)), repr(other)]
            out.append([*fields, repr(abs(float(o))), "64"])
    return out + error_rows(name)


def lit(value: float) -> str:
    """Write a float literal with a separator after every three digits of the fraction."""
    text = repr(value)
    mant, _, exp = text.partition("e")
    whole, _, frac = mant.partition(".")
    groups = "_".join(frac[i : i + 3] for i in range(0, len(frac), 3))
    return f"{whole}.{groups}" + (f"e{exp}" if exp else "")


def write_consts(date: str) -> None:
    """Write the method constants of the Lambert W module."""
    exact = inv_e()
    hi = float(exact)
    lo = float(exact - hi)
    lines = [
        (
            "//! Method constants of `lambert_w`, written by `tools/oracle/gen_lambert_w.py` "
            f"(mpmath {mp.__version__}, 60 digits, {date})."
        ),
        "//! Do not edit. The pair is the high and the low part of a double-double value.",
        "",
        "/// `1/e`, high and low part.",
        f"pub(crate) const INV_E: (f64, f64) = ({lit(hi)}, {lit(lo)});",
        "",
    ]
    (ROOT / "src/lambert_w_consts.rs").write_text("\n".join(lines), encoding="utf-8")


def main() -> None:
    """Write the f64 and f32 tables and the constants."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    versions = (
        platform.python_version(),
        mp.__version__,
        np.__version__,
        scipy.__version__,
    )
    header = [
        f"# generator: gen_lambert_w.py version 1; date {date}",
        "# Python {}; mpmath {}; numpy {}; scipy {}; precision 60 digits".format(*versions),
        "# O: mpmath lambertw (omega: lambertw(exp(x)) or a root finder of w + ln w = x); X: scipy",
        "# branch rows: x is the distance p from the branch point -1/e (W taken at p - 1/e)",
        "# peer is nan where scipy differs from O by more than 1e-8 relative (its own error)",
        "# bound: |y-o| <= k eps scale; scale = |o|; k = 64",
        "function\tx\terror\to\tpeer\tscale\tk",
    ]
    folder = ROOT / "tests/data/lambert_w"
    folder.mkdir(parents=True, exist_ok=True)
    for suffix, t in (("", np.float64), ("_f32", np.float32)):
        tmax = float(np.finfo(t).max)
        rows = [r for name in NAMES for r in rows_for(name, t, tmax)]
        text = "\n".join([*header, *("\t".join(r) for r in rows)]) + "\n"
        (folder / f"lambert_w{suffix}.tsv").write_text(text, encoding="utf-8")
    write_consts(date)


if __name__ == "__main__":
    main()
