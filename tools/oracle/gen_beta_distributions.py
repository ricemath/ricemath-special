"""Generate Student t, F and binomial rows from independent beta integrals."""

import argparse
import importlib
import pathlib
import platform

import numpy as np

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
special = importlib.import_module("scipy.special")

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    with mp.workdps(60):
        for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
            cases = [("student_t_cdf", (df, t, 0)) for df, t in
                     ((0.5, -1e8), (1, -2), (2, 1e-10), (10, 0), (1e6, -1),
                      (1e6, 1), (3, 1e8), (0.5, 2))]
            cases += [(name, (a, b, x)) for name in ("f_cdf", "f_sf")
                      for a, b, x in ((1, 2, 1e-12), (10, 3, 1), (2, 5, 1e6))]
            cases += [("binomial_cdf", (k, n, p)) for k, n, p in
                      ((0, 10, 1e-12), (5, 10, 0.5), (999, 1000, 0.99), (0, 1000, 0.01),
                       (-1, 10, 0.5), (10, 10, 1))]
            lines = []
            reference = {"student_t_cdf": lambda a, b, _c: special.stdtr(a, b),
                         "f_cdf": special.fdtr, "f_sf": special.fdtrc,
                         "binomial_cdf": lambda a, b, c: special.bdtr(int(a), int(b), c)}
            for name, args in cases:
                rounded = [float(dtype(v)) for v in args]
                a, b, _c = rounded
                if name == "binomial_cdf" and (a < 0 or a >= b):
                    result, scale = mp.mpf(a >= b), mp.mpf(1)
                else:
                    a, b, c = map(mp.mpf, rounded)
                    factor = mp.mpf(1)
                    if name == "student_t_cdf":
                        a, b, x = a / 2, mp.mpf("0.5"), a / (a + b * b)
                        factor = mp.mpf("0.5")
                    elif name in {"f_cdf", "f_sf"}:
                        x = a * c / (a * c + b)
                        a, b = a / 2, b / 2
                    else:
                        a, b, x = a + 1, b - a, c
                    lower = mp.betainc(a, b, 0, x, regularized=True)
                    upper = mp.betainc(a, b, x, 1, regularized=True)
                    result = upper if name in {"binomial_cdf", "f_sf"} else lower
                    if name == "student_t_cdf":
                        result = lower / 2 if rounded[1] <= 0 else 1 - lower / 2
                    scale = abs(result)
                    if 0 < x < 1:
                        terms = abs(a * mp.log(x)) + abs(b * mp.log1p(-x))
                        terms += sum(abs(mp.loggamma(v)) for v in (a, b, a + b))
                        density = mp.exp((a - 1) * mp.log(x) + (b - 1) * mp.log1p(-x)
                                         - mp.log(mp.beta(a, b)))
                        scale += factor * (min(lower, upper) * terms + density * min(x, 1 - x))
                a, b, _c = rounded
                ref = (float(a >= b) if name == "binomial_cdf" and (a < 0 or a >= b)
                       else float(reference[name](*rounded)))
                assert abs(mp.mpf(ref) - result) <= mp.mpf("1e-6") * scale
                values = "\t".join(f"{v:.17g}" for v in
                                   (*rounded, float(result), float(scale), 64, ref))
                lines.append(f"{name}\t{values}\t-")
            errors = (("student_t_cdf", "0 NaN 0", "df"), ("student_t_cdf", "1 inf 0", "t"),
                      ("f_cdf", "0 -1 NaN", "d1"), ("f_cdf", "1 0 0", "d2"),
                      ("f_sf", "1 2 -1", "x"), ("f_sf", "1 2 NaN", "x"),
                      ("binomial_cdf", "0.5 10 0.5", "k"), ("binomial_cdf", "0 1.5 0.5", "n"),
                      ("binomial_cdf", "0 -1 0.5", "n"), ("binomial_cdf", "-1 10 2", "p"),
                      ("binomial_cdf", "inf 10 0.5", "k"), ("binomial_cdf", "10 inf 0", "n"))
            lines += [f"{name}\t{args}\t-\t-\t-\t-\tInvalidInput_{error}"
                      for name, args, error in errors]
            header = (f"# Generator tools/oracle/gen_beta_distributions.py 1.0; {options.date}; "
                      f"60 dps; {dtype.__name__}\n"
                      f"# Python {platform.python_version()}; mpmath {mp.__version__}; "
                      f"numpy {np.__version__}; scipy {scipy.__version__}\n"
                      "# O: regularized mpmath.betainc; X: scipy.special "
                      "stdtr/fdtr/fdtrc/bdtr, float64.\n"
                      "# abs(y-o)<=k*eps*scale; k=64; scale=abs(o)+beta tail*log terms"
                      "+coordinate rounding sensitivity.\n"
                      "# function a b c o scale k scipy error; "
                      "InvalidInput errors name the argument.\n")
            root = pathlib.Path(__file__).resolve().parents[2]
            path = root / "tests" / "data" / f"beta_distributions{suffix}.tsv"
            path.write_text(header + "\n".join(lines) + "\n")
