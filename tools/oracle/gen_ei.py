"""Generate Ei, Ein and li oracle rows and method constants.

Run with python -I and --date YYYY-MM-DD.
Route O: mpmath (hyp2f2 for Ein, ei, li) at 60 digits or more.
Route X: scipy.special expi and exp1 in float64.
The method constants of src/ei_consts.rs come from the same mpmath definitions.
"""

import argparse
import importlib
import math
import pathlib
import platform
from typing import Any

import numpy as np

mp: Any = importlib.import_module("mpmath")
MpFloat = Any
scipy: Any = importlib.import_module("scipy")
sp: Any = importlib.import_module("scipy.special")
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
BAD = (math.nan, math.inf, -math.inf)
NAMES = (
    "expint_ein",
    "expint_ei",
    "expint_ei_scaled",
    "log_integral",
    "log_integral_offset",
)


def lit(v: float) -> str:
    """Return a Rust float literal with digit groups of three after the point."""
    text = repr(v)
    mant, _, exp = text.partition("e")
    sign = "-" if mant.startswith("-") else ""
    whole, _, frac = mant.lstrip("-").partition(".")
    frac = "_".join(frac[i : i + 3] for i in range(0, len(frac), 3))
    out = f"{sign}{whole}.{frac}"
    return f"{out}e{int(exp)}" if exp else out


def x0_value() -> MpFloat:
    """Return the positive zero of Ei at 70 digits."""
    with mp.workdps(70):
        return mp.findroot(mp.ei, mp.mpf("0.3725074107813666"))


def oracle(name: str, x: float) -> MpFloat:
    """Return the mpmath value of the function at the double x."""
    digits = 60 + int(0.45 * min(abs(x), 800.0)) + (300 if abs(x) < 1e-100 else 0)
    if name.startswith("log_integral"):
        digits = 90
    with mp.workdps(digits):
        v = mp.mpf(x)
        values = {
            "expint_ein": lambda: v * mp.hyp2f2(1, 1, 2, 2, -v),
            "expint_ei": lambda: mp.ei(v),
            "expint_ei_scaled": lambda: mp.ei(v) * mp.exp(-v),
            "log_integral": lambda: mp.li(v),
            "log_integral_offset": lambda: mp.li(v) - mp.li(2),
        }
        return values[name]()


def ein_peer(x: float) -> float:
    """Return Ein from scipy, or nan where the formula loses digits."""
    if x == 0:
        return 0.0
    if abs(x) < 1e-2:
        return math.nan
    gamma = float(mp.euler)
    if x > 0:
        return float(sp.exp1(x) + math.log(x) + gamma)
    return float(-(sp.expi(-x) - math.log(-x) - gamma))


def peer(name: str, x: float) -> float:
    """Return the scipy value in float64, or nan where scipy has none."""
    with np.errstate(all="ignore"):
        values = {
            "expint_ein": lambda: ein_peer(x),
            "expint_ei": lambda: float(sp.expi(x)),
            "expint_ei_scaled": lambda: (
                float(sp.expi(x) * math.exp(-x)) if x < 700 else math.nan
            ),
            "log_integral": lambda: float(sp.expi(math.log(x))) if x > 0 else math.nan,
            "log_integral_offset": lambda: math.nan,
        }
        return values[name]()


def points() -> dict[str, list[float]]:
    """Return the argument lists of each function."""
    x0 = float(x0_value())
    pos = [10.0 ** (e / 4) for e in range(-1200, 12, 6)] + [
        0.5,
        1.0,
        2.0,
        3.0,
        39.9,
        40.0,
        40.1,
        709.0,
        700.0,
    ]
    pos = [p for p in pos if p <= 700.0]
    neg = [-(10.0 ** (e / 2)) for e in range(-600, 7, 6)] + [-1.0, -2.0, -700.0]
    neg = [p for p in neg if p >= -700.0]
    near = []
    for i in range(25):
        d = 1e-6 * 10.0 ** (-i / 3)
        near += [x0 + d, x0 - d]
    li_pos = [10.0 ** (e / 4) for e in range(-40, 1201, 12)]
    li_pos = [v for v in li_pos if v != 1.0] + [
        0.5,
        0.9,
        0.999999,
        1.000001,
        1.1,
        1.4,
        2.0,
        1e6,
    ]
    e_x0 = float(mp.exp(x0_value()))
    near_li = [e_x0 * (1 + s * 10.0 ** (-j / 2)) for j in range(6, 16) for s in (1, -1)]
    off = [
        2.0000000001,
        2.001,
        2.1,
        2.5,
        2.6,
        2.7,
        3.0,
        10.0,
        1e3,
        1e6,
        1e10,
        1e100,
        1e300,
    ]
    return {
        "expint_ein": [*pos, *neg, *near, 1e-6, -1e-6],
        "expint_ei": [*pos, *neg, *near],
        "expint_ei_scaled": [*pos, *neg, *near, 1e5, 1e50, 1e300],
        "log_integral": [*li_pos, *near_li],
        "log_integral_offset": off + [2.0 + 2.0**-k for k in range(1, 40, 3)],
    }


def row_f64(name: str, x: float) -> list[str] | None:
    """One data row, or None when the value does not fit in float64."""
    o = oracle(name, x)
    if o is None:
        return None
    with mp.workdps(60):
        f = float(o)
    if not math.isfinite(f) or (f != 0 and abs(f) < 1e-300):
        return None
    k = "4" if name == "expint_ein" else "8"
    return [name, repr(x), "-", repr(f), repr(peer(name, x)), repr(abs(f)), k]


def error_rows() -> list[list[str]]:
    """Return rows with a named error."""
    dash = ["-"] * 4
    out = [[n, repr(x), "InvalidInput:x", *dash[1:], "-"] for n in NAMES for x in BAD]
    bad = {
        "log_integral": (-1.0, -1e-300),
        "log_integral_offset": (1.0, 1.9999999999999998, 0.0, -1.0),
    }
    out += [
        [n, repr(x), "InvalidInput:x", *dash[1:], "-"]
        for n, xs in bad.items()
        for x in xs
    ]
    named = [
        ("expint_ei", "0.0", "-inf"),
        ("log_integral", "1.0", "-inf"),
        ("expint_ei", "720.0", "NoValue"),
        ("expint_ein", "-720.0", "NoValue"),
    ]
    return out + [[n, x, e, *dash[1:], "-"] for n, x, e in named]


def write_consts(date: str) -> None:
    """Write the method constants of the Ei module."""
    x0 = x0_value()
    with mp.workdps(70):
        hi = float(x0)
        lo = x0 - hi
        ex = float(mp.exp(x0))
        li2 = float(mp.li(2))
        rel = float((mp.exp(x0) - ex) / ex)
    lines = [
        "//! Method constants of `expint_ei`, written by `tools/oracle/gen_ei.py`",
        f"//! (mpmath {mp.__version__}, 70 digits, {date}).",
        "//! Do not edit. The pair is the high and the low part of a double-double value.",
        "",
        "/// The positive zero of `Ei`, high and low part.",
        f"pub(crate) const EI_ZERO: (f64, f64) = ({lit(hi)}, {lit(float(lo))});",
        "",
        "/// `exp` of the zero of `Ei` (the zero of `li`).",
        f"pub(crate) const EXP_EI_ZERO: f64 = {lit(ex)};",
        "",
        "/// Relative error of `EXP_EI_ZERO`: `(exp(x0) - EXP_EI_ZERO) / EXP_EI_ZERO`.",
        f"pub(crate) const EXP_EI_ZERO_REL: f64 = {lit(rel)};",
        "",
        "/// `li(2)`.",
        f"pub(crate) const LI_2: f64 = {lit(li2)};",
        "",
    ]
    (ROOT / "src/ei_consts.rs").write_text("\n".join(lines), encoding="utf-8")


def main() -> None:
    """Write the table and the constants."""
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
        f"# generator: gen_ei.py version 1; date {date}",
        "# Python {}; mpmath {}; numpy {}; scipy {}; precision 60 digits or more".format(
            *versions
        ),
        "# O: mpmath (Ein by x 2F2(1,1;2,2;-x), ei, li); X: scipy expi and exp1 (nan where none)",
        "# bound: |y-o| <= k eps scale; scale = |o|",
        "function\tx\terror\to\tpeer\tscale\tk",
    ]
    rows = []
    for name, xs in points().items():
        for x in xs:
            r = row_f64(name, x)
            if r is not None:
                rows.append(r)
    rows += error_rows()
    folder = ROOT / "tests/data/ei"
    folder.mkdir(parents=True, exist_ok=True)
    text = "\n".join([*header, *("\t".join(r) for r in rows)]) + "\n"
    (folder / "ei.tsv").write_text(text, encoding="utf-8")
    write_consts(date)
    print(len(rows), "rows")


if __name__ == "__main__":
    main()
