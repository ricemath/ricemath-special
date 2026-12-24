"""Generate Airy tables, zero tables and method constants (O: mpmath, X: scipy.special)."""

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
XS = (
    0,
    1e-8,
    1e-3,
    0.1,
    0.5,
    1,
    2,
    2.5,
    4,
    6,
    8,
    8.999,
    9,
    9.001,
    12,
    20,
    50,
    100,
    103,
    1000,
    1e5,
    1e7,
)
NAMES = (
    "airy_ai",
    "airy_aip",
    "airy_bi",
    "airy_bip",
    "airy_aie",
    "airy_aipe",
    "airy_bie",
    "airy_bipe",
)


def zeta(x: float) -> float:
    """Return 2/3 |x|^(3/2)."""
    return 2 * abs(mp.mpf(x)) ** mp.mpf(1.5) / 3


def reference(name: str, x: float) -> float:
    """Return the mpmath value of one function."""
    xm = mp.mpf(x)
    ai, aip, bi, bip = (
        mp.airyai(xm),
        mp.airyai(xm, derivative=1),
        mp.airybi(xm),
        mp.airybi(xm, derivative=1),
    )
    z = zeta(x)
    return {
        "airy_ai": ai,
        "airy_aip": aip,
        "airy_bi": bi,
        "airy_bip": bip,
        "airy_aie": ai * mp.exp(z),
        "airy_aipe": aip * mp.exp(z),
        "airy_bie": bi * mp.exp(-z),
        "airy_bipe": bip * mp.exp(-z),
    }[name]


def peer(name: str, x: float) -> float:
    """Return the scipy value (route X)."""
    plain = sp.airy(x)
    scaled = sp.airye(x)
    index = {"ai": 0, "aip": 1, "bi": 2, "bip": 3}[name.split("_")[1].rstrip("e")]
    return float((scaled if name.endswith("e") else plain)[index])


def envelope(name: str, x: float) -> float:
    """Amplitude of the oscillation for x < 0 (absolute error scale near the zeros)."""
    if x >= 0:
        return 0.0
    base = abs(x) ** 0.25 / math.sqrt(math.pi)
    return 1 / (math.sqrt(math.pi) * abs(x) ** 0.25) if "p" not in name[5:] else base


ALIAS = {"airy": "airy_ai", "airy_scaled": "airy_aie"}


def zero_function_rows() -> list[list[str]]:
    """Rows of the zero functions: x holds the index, o the zero, peer is not available."""
    rows = []
    for kind, k, zero in zero_rows(20):
        size = repr(abs(float(zero)))
        rows.append([f"airy_{kind}_zeros", repr(float(k)), "-", zero, "nan", size, "8"])
    return rows


def rows_for(name: str, t: type, tmax: float) -> list[list[str]]:
    """Make the rows of one function (the all-four calls are checked through their first value)."""
    label, name = name, ALIAS.get(name, name)
    tiny = float(np.finfo(t).tiny)
    scaled = name.endswith("e")
    xs = [x for x in XS if not scaled or x >= 0] if scaled else [*XS, *(-x for x in XS if x)]
    out = []
    for x0 in xs:
        x = float(t(x0))
        o = mp.mpf(reference(name, x))
        if abs(o) > tmax:
            out.append([label, repr(x), "NoValue", "-", "-", "-", "32"])
            continue
        if o != 0 and abs(o) < tiny:
            continue  # below the normal range of the type
        scale = max(abs(o), mp.mpf(envelope(name, x)), mp.mpf("1e-300"))
        k = 64
        fields = [label, repr(x), "-", repr(float(o)), repr(peer(name, x))]
        out.append([*fields, repr(float(scale)), str(k)])
    out.extend(
        [label, repr(bad), "InvalidInput:x", "-", "-", "-", "32"] for bad in (math.nan, math.inf)
    )
    if scaled:
        out.append([label, "-1.0", "InvalidInput:x", "-", "-", "-", "32"])
    return out


def zero_rows(count: int) -> list[list[str]]:
    """Return the first zeros of Ai, Ai', Bi and Bi' (mpmath)."""
    out = []
    for kind, fn in (("ai", (0, 0)), ("aip", (1, 0)), ("bi", (0, 1)), ("bip", (1, 1))):
        for k in range(1, count + 1):
            z = mp.airyaizero(k, fn[0]) if fn[1] == 0 else mp.airybizero(k, fn[0])
            out.append([kind, str(k), repr(float(z))])
    return out


def lit(value: float) -> str:
    """Write a float literal with a separator after every three digits of the fraction."""
    text = repr(value)
    mant, _, exp = text.partition("e")
    whole, _, frac = mant.partition(".")
    groups = "_".join(frac[i : i + 3] for i in range(0, len(frac), 3))
    return f"{whole}.{groups}" + (f"e{exp}" if exp else "")


def split(value: float) -> tuple[float, float]:
    """Return the double-double pair of a high-precision value."""
    exact = mp.mpf(value)
    hi = float(exact)
    return hi, float(exact - hi)


def write_consts(date: str) -> None:
    """Write the method constants of the Airy module."""
    ai0 = split(mp.airyai(0))
    aip0 = split(-mp.airyai(0, derivative=1))
    pi_lo = split(mp.pi)[1]
    lines = [
        (
            "//! Method constants of `airy`, written by `tools/oracle/gen_airy.py` "
            f"(mpmath {mp.__version__}, 60 digits, {date})."
        ),
        "//! Do not edit. Each pair is the high and the low part of a double-double value.",
        "",
        "/// `Ai(0)`, high and low part.",
        f"pub(crate) const AI0: (f64, f64) = ({lit(ai0[0])}, {lit(ai0[1])});",
        "",
        "/// `-Ai'(0)`, high and low part.",
        f"pub(crate) const AIP0_NEG: (f64, f64) = ({lit(aip0[0])}, {lit(aip0[1])});",
        "",
        "/// `pi` minus its nearest `f64`.",
        f"pub(crate) const PI_LOW: f64 = {lit(pi_lo)};",
        "",
    ]
    (ROOT / "src/airy_consts.rs").write_text("\n".join(lines), encoding="utf-8")


def main() -> None:
    """Write the f64 and f32 tables, the zero table and the constants."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    versions = (platform.python_version(), mp.__version__, np.__version__, scipy.__version__)
    header = [
        f"# generator: gen_airy.py version 1; date {date}",
        "# Python {}; mpmath {}; numpy {}; scipy {}; precision 60 digits".format(*versions),
        "# O: mpmath airyai, airybi (value and derivative); X: scipy.special airy, airye",
        "# bound: |y-o| <= k eps scale; scale = max(|o|, oscillation amplitude) for x < 0;",
        "# k = 64",
        "function\tx\terror\to\tpeer\tscale\tk",
    ]
    folder = ROOT / "tests/data/airy"
    folder.mkdir(parents=True, exist_ok=True)
    for suffix, t in (("", np.float64), ("_f32", np.float32)):
        tmax = float(np.finfo(t).max)
        rows = [r for name in (*NAMES, *ALIAS) for r in rows_for(name, t, tmax)]
        rows += zero_function_rows() if not suffix else []
        text = "\n".join([*header, *("\t".join(r) for r in rows)]) + "\n"
        (folder / f"airy{suffix}.tsv").write_text(text, encoding="utf-8")
    zero_header = [
        f"# generator: gen_airy.py version 1; date {date}",
        "# O: mpmath airyaizero, airybizero at 60 digits (zeros on the negative axis)",
        "kind\tindex\tzero",
    ]
    zeros = ["\t".join(r) for r in zero_rows(60)]
    (folder / "zeros.tsv").write_text("\n".join([*zero_header, *zeros]) + "\n", encoding="utf-8")
    write_consts(date)


if __name__ == "__main__":
    main()
