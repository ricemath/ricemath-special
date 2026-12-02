"""Generate real dilogarithm and Dirichlet eta reference tables."""

import argparse
import importlib
import math
import pathlib
import platform

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
special = importlib.import_module("scipy.special")
CASES = [("dilog", x) for x in
         (-1e6, -2, -1, -0.6, -0.5, -1e-8, 0, 0.4, 0.5, 0.51, 0.9, 1 - 2**-20, 1)]
CASES += [("dirichlet_eta", s) for s in (-20.5, -2, 0, 0.5, 1 - 1e-9, 1, 1 + 1e-9, 2, 60)]
ERRORS = [("dilog", 1.01, "InvalidInput:x"), ("dirichlet_eta", -1001, "NoValue")]
ERRORS += [(f, x, "InvalidInput:" + arg) for f, arg in
           (("dilog", "x"), ("dirichlet_eta", "s")) for x in (math.nan, math.inf, -math.inf)]


def rows(t: type) -> list[str]:
    """Use rounded inputs, independent oracles, and condition-scaled bounds."""
    result = []
    for f, x0 in CASES:
        x = float(t(x0))
        a = mp.mpf(x)
        oracle = (lambda u: mp.polylog(2, u)) if f == "dilog" else mp.altzeta
        o = oracle(a)
        # The derivative at Li_2(1) is infinite; the endpoint value is exact input.
        scale = abs(o) if x == 1 and f == "dilog" else abs(o) + abs(a * mp.diff(oracle, a))
        scale = max(scale, mp.mpf(1))
        if f == "dilog":
            peer = special.spence(1 - x)
        else:
            peer = math.log(2) if x == 1 else -np.expm1((1 - x) * math.log(2)) * special.zeta(x)
        result.append("\t".join([f, repr(x), "-", repr(float(o)), repr(float(peer)),
                                 repr(float(scale)), "64"]))
    result += ["\t".join([f, repr(x), e, "-", "-", "-", "-"]) for f, x, e in ERRORS]
    return result


def main() -> None:
    """Write provenance and both tables without calling the Rust implementation."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    assert special.spence(1) == 0
    assert abs(special.spence(0) - math.pi**2 / 6) <= 2 * np.finfo(float).eps
    header = [f"# generator: tools/oracle/gen_dilog.py version 1, date {date}",
              (f"# Python {platform.python_version()}, mpmath {mp.__version__}, "
               f"numpy {np.__version__}, scipy {scipy.__version__}; precision 60 digits"),
              "# O: mpmath polylog/altzeta; X: scipy spence/zeta (NaN means unavailable)",
              "# |y-o| <= 64 eps scale; scale = max(1, |o| + |a do/da|); Li_2(1): scale = |o|",
              "function\ta1\terror\to\tx\tscale\tk"]
    for name, t in (("dilog.tsv", np.float64), ("dilog_f32.tsv", np.float32)):
        path = pathlib.Path(__file__).resolve().parents[2] / "tests/data" / name
        path.write_text("\n".join(header + rows(t)) + "\n", encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(60), np.errstate(all="ignore"):
        main()
