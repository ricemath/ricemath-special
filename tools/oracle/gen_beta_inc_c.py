"""Generate incomplete-beta complement rows without calling the Rust implementation."""

import argparse
import importlib
import importlib.util
import math
import pathlib
import platform
import sys
from types import ModuleType

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
special = importlib.import_module("scipy.special")
VERSION = "1.0"
type Scalar = np.float32 | np.float64
type DType = type[Scalar]


def load(name: str) -> ModuleType:
    """Load a sibling oracle module read-only, including under isolated Python."""
    path = pathlib.Path(__file__).with_name(name + ".py")
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


formulas = load("formulas")
formulas.__dict__["DPS"] = 400
helpers = load("mirror")


def mirror(a: Scalar, b: Scalar, x: Scalar, dtype: DType) -> Scalar:
    """Mirror shared parts and complement selection; reuse gamma and Lentz helpers only."""
    t = dtype
    if x in {0, 1}:
        return t(1) - x
    if a == b and x == t(0.5):
        return t(0.5)
    helper = helpers.Mirror(dtype)
    lnb = helper.ln_gamma(a) + helper.ln_gamma(b) - helper.ln_gamma(a + b)
    swap = x >= (a + t(1)) / (a + b + t(2))
    if swap:
        p, q, y = b, a, t(1) - x
        pre = np.exp(b * np.log1p(-x) + a * np.log(x) - lnb - np.log(b))
    else:
        p, q, y = a, b, x
        pre = np.exp(a * np.log(x) + b * np.log1p(-x) - lnb - np.log(a))

    def terms(j: int) -> tuple[Scalar, Scalar]:
        m = t(j // 2)
        twice_m = t(2) * m
        if j % 2 == 1:
            d = -(p + m) * (p + q + m) * y / ((p + twice_m) * (p + twice_m + t(1)))
        else:
            d = m * (q - m) * y / ((p + twice_m - t(1)) * (p + twice_m))
        return d, t(1)

    fraction = helper.lentz(t(1), terms)
    assert fraction is not None
    v = pre / fraction
    return v if swap else t(1) - v


def generate(root: pathlib.Path, date: str, dtype: DType, suffix: str) -> None:
    """Write exact-input O/X rows with a bound measured from the numpy mirror."""
    limits = np.finfo("float32" if dtype is np.float32 else "float64")
    eps = float(limits.eps)
    rows = []
    max_units = 0.0
    pairs = ((0.5, 0.5), (2, 3), (10, 1e-3), (1e-3, 5), (50, 50), (200, 10))
    for a0, b0 in pairs:
        for x0 in (1e-6, 0.1, 0.5, 0.9, 0.999999, 0, 1):
            a, b, x = (float(dtype(v)) for v in (a0, b0, x0))
            integral = formulas.o_beta_inc(a, b, x)
            oracle = 1 - integral
            if 0 < abs(oracle) < float(limits.tiny):
                continue
            scale = (abs(oracle) + formulas.c_beta_inc(a, b, x, integral)
                     + formulas.t_beta_inc(a, b, x, integral))
            mirrored = float(mirror(dtype(a), dtype(b), dtype(x), dtype))
            assert math.isfinite(mirrored)
            units = float(abs(mp.mpf(mirrored) - oracle) / (eps * scale)) if scale else 0.0
            max_units = max(max_units, units)
            reference = float(special.betaincc(a, b, x))
            assert abs(mp.mpf(reference) - oracle) <= mp.mpf("1e-6") * scale
            rows.append((a, b, x, float(oracle), float(scale), reference))
    k = 2 ** math.ceil(math.log2(max(16, 4 * max_units)))
    lines = [f"beta_inc_c\t{a:.17g}\t{b:.17g}\t{x:.17g}\t{o:.17g}\t{s:.17g}"
             f"\t{k}\t{ref:.17g}\t-" for a, b, x, o, s, ref in rows]
    for a, b, x, error in (("0", "3", "0.5", "a"), ("2", "-1", "0.5", "b"),
                            ("2", "3", "1.5", "x"), ("2", "3", "NaN", "x")):
        lines.append(f"beta_inc_c\t{a}\t{b}\t{x}\t-\t-\t-\t-\tInvalidInput_{error}")
    header = (
        f"# Generator tools/oracle/gen_beta_inc_c.py {VERSION}; date {date}; precision 400 dps\n"
        f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}; {dtype.__name__}\n"
        "# O: 1-formulas.o_beta_inc at extra precision; X: scipy.special.betaincc float64.\n"
        "# Bound: abs(y-o)<=k*eps*scale; scale=abs(o)+c_beta_inc(a,b,x,I)+t_beta_inc(a,b,x,I).\n"
        "# k: power of two >=16 and >=4*maximum mirror error in eps*scale units.\n"
        "# Exact rounded inputs; nonzero subnormal oracle rows omitted; X within 1e-6*scale.\n"
        "# function a b x o scale k scipy error; errors match class and argument name.\n"
    )
    path = root / "tests" / "data" / f"beta_inc_c{suffix}.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(header + "\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Generate f64/f32 rows with enough digits for the smallest normal tail."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    with mp.workdps(400):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            generate(pathlib.Path(__file__).resolve().parents[2], args.date, dtype, suffix)


if __name__ == "__main__":
    main()
