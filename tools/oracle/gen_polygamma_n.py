"""Generate higher-order polygamma reference rows without calling Rust code."""

import argparse
import importlib
import math
import pathlib
import platform

import numpy as np

# Oracle-only dependencies are loaded at runtime; the gate needs neither package.
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
special = importlib.import_module("scipy.special")

VERSION = "1.0"
type Scalar = np.float32 | np.float64
type DType = type[Scalar]


def mirror(n: int, x: Scalar, dtype: DType) -> Scalar:
    """Recurrence to 10+n, followed by eight Bernoulli asymptotic terms."""
    t = dtype
    def product(u: Scalar, count: int) -> Scalar:
        result = u
        for j in range(1, count + 1):
            result = result * (t(j) * u)
        return result
    steps = max(0, math.ceil(10 + n - float(x)))
    total = t(0)
    for i in range(steps):
        total = total + product(t(1) / (x + t(i)), n)
    u = t(1) / (x + t(steps))
    base = product(u, n - 1)
    term = base * (t(n) * u)
    result = base + t(0.5) * term
    term = base
    for k in range(1, 9):
        term = term * (t(n + 2 * k - 2) * u / t(2 * k - 1))
        term = term * (t(n + 2 * k - 1) * u / t(2 * k))
        result = result + t(float(mp.bernoulli(2 * k))) * term
    return (-t(1) if n % 2 == 0 else t(1)) * (result + total)


def generate(root: pathlib.Path, date: str, dtype: DType, suffix: str) -> None:
    """Write oracle O, condition scale, mirror bound, route X, and error rows."""
    limits = np.finfo(dtype.__name__)
    eps = float(limits.eps)
    rows = []
    for n in (2, 3, 5, 10):
        for argument in (1e-3, 0.5, 1.5, 7.5, 40, 1e3):
            x = dtype(argument)
            exact_x = mp.mpf(float(x))
            oracle = mp.psi(n, exact_x)
            scale = abs(oracle) + abs(exact_x * mp.psi(n + 1, exact_x))
            with np.errstate(over="ignore"):
                mirrored = float(mirror(n, x, dtype))
            error = "NoValue" if abs(oracle) > float(limits.max) else "-"
            if error == "NoValue":
                if math.isfinite(mirrored):
                    message = "mirror must overflow with the oracle"
                    raise ValueError(message)
                k = 16
            else:
                measured = abs(mp.mpf(mirrored) - oracle)
                units = float(measured / (eps * scale))
                k = 2 ** math.ceil(math.log2(max(16, 4 * units)))
            reference = float(special.polygamma(n, float(x)))
            if abs(mp.mpf(reference) - oracle) > mp.mpf("1e-6") * scale:
                message = f"route X mismatch at {n}, {x}"
                raise ValueError(message)
            rows.append(f"polygamma\t{n}\t{float(x):.17g}\t{float(oracle):.17g}"
                        f"\t{float(scale):.17g}\t{k}\t{reference:.17g}\t{error}")
    for n, x, error in ((65, "1", "InvalidInput_n"), (2, "NaN", "InvalidInput_x"),
                        (2, "inf", "InvalidInput_x"), (2, "-2.5", "InvalidInput_x"),
                        (2, "0", "NoValue"), (2, "-3", "NoValue")):
        rows.append(f"polygamma\t{n}\t{x}\t-\t-\t-\t-\t{error}")
    header = (
        f"# Generator tools/oracle/gen_polygamma_n.py {VERSION}; date {date}; precision 60 dps\n"
        f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
        f"numpy {np.__version__}; scipy {scipy.__version__}; {dtype.__name__}\n"
        "# O: mpmath psi(n,x); X: scipy.special.polygamma float64 (within 1e-6 scale).\n"
        "# Bound: abs(y-o) <= k*eps*scale; scale=abs(o)+abs(x*psi(n+1,x)).\n"
        "# k is a power of two >=16 and >=4 times the numpy mirror error in eps*scale units.\n"
        "# function n x o scale k scipy error; errors match class and argument name.\n"
    )
    path = root / "tests" / "data" / f"polygamma_n{suffix}.tsv"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(header + "\n".join(rows) + "\n", encoding="utf-8")


def main() -> None:
    """Generate f64/f32 tables at their exactly represented arguments."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parents[2]
    with mp.workdps(60):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            generate(root, args.date, dtype, suffix)


if __name__ == "__main__":
    main()
