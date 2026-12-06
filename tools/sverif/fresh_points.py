#!/usr/bin/env python3
"""Fresh oracle points for SVERIF: inputs that are not in tests/fixtures/, with route O values.

Usage: python3 tools/sverif/fresh_points.py --date YYYY-MM-DD [--seed N] [--upstream-src PATH]

Needs mpmath. It imports the oracle modules of tools/oracle/ (read only). Those modules import
numpy and scipy at the top; the oracle routes (O, S) do not use them, so empty stand-ins are
put in their place. Route X (the upstream code) is used only with --upstream-src PATH, where
scipy.special can be imported; else the column x is `-`. Every value comes from the oracle,
none is typed. The inputs are rounded to f32, so one row serves both types.
"""
import argparse
import importlib
import pathlib
import random
import struct
import sys
import types

ROOT = pathlib.Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"


def f32(v):
    try:
        return struct.unpack("f", struct.pack("f", v))[0]
    except OverflowError:
        return float("inf") if v > 0 else float("-inf")


# Regions: one point is drawn in each region. (lo, hi) per argument; a 3-tuple (lo, hi, "log")
# draws on a log scale; ("rel", i, lo, hi) is the factor lo..hi times argument i.
R = {
    "gamma": [[(0.3, 8)], [(171.0, 171.5)], [(-9.9, -8.1)], [(1e-3, 1e-2, "log")]],
    "ln_gamma": [[(0.3, 8)], [(1e3, 1e5, "log")], [(-9.9, -8.1)], [(1.01, 1.05)]],
    "gamma_sign": [[(-8.9, -0.1)], [(0.2, 5)], [(-30.5, -20.1)]],
    "digamma": [[(0.2, 9)], [(1.4, 1.5)], [(-6.9, -0.1)], [(50, 500)]],
    "trigamma": [[(0.2, 9)], [(-6.9, -0.1)], [(50, 500)]],
    "beta": [[(0.2, 5), (0.2, 5)], [(1e-3, 1e-2, "log"), (0.5, 3)], [(16, 17.5), (16, 17.5)],
             [(18, 30), (18, 30)]],
    "ln_beta": [[(0.2, 5), (0.2, 5)], [(1e-3, 1e-2, "log"), (0.5, 3)], [(16, 17.5), (16, 17.5)],
                [(18, 30), (18, 30)], [(100, 1000), (100, 1000)]],
    "gamma_ratio": [[(0.3, 6), (0.3, 6)], [(30, 100), (30, 100)], [(0.01, 0.1), (10, 20)]],
    "pochhammer": [[(0.2, 5), (0, 6)], [(30, 60), (0, 10)], [(0.01, 0.1), (0.1, 2)]],
    "erf": [[(-3, 3)], [(0.01, 0.1)], [(5.5, 6.5)], [(-6.5, -5.5)]],
    "erfc": [[(-3, 3)], [(5, 9)], [(20, 26)], [(-6, -4)]],
    "erfcx": [[(-3, 3)], [(5, 30)], [(1e3, 1e5, "log")], [(-6, -4)]],
    "dawson": [[(-4, 4)], [(5, 20)], [(1e3, 1e5, "log")], [(0.01, 0.2)]],
    "erf_inv": [[(-0.9, 0.9)], [(0.9, 0.999)], [(1e-8, 1e-6, "log")], [(-0.999, -0.9)]],
    "erfc_inv": [[(0.1, 1.9)], [(1e-6, 1e-3, "log")], [(1.9, 1.999)], [(1e-30, 1e-20, "log")]],
    "gamma_p": [[(0.5, 5), (0.5, 5)], [(20, 50), (15, 60)], [(0.01, 0.2), (0.01, 3)],
                [(100, 200), ("rel", 0, 0.9, 1.1)]],
    "gamma_q": [[(0.5, 5), (0.5, 5)], [(20, 50), (15, 60)], [(0.01, 0.2), (0.01, 3)],
                [(100, 200), ("rel", 0, 0.9, 1.1)]],
    "gamma_p_inv": [[(0.5, 5), (0.05, 0.95)], [(20, 50), (1e-4, 1e-2, "log")],
                    [(0.05, 0.3), (0.9, 0.99)], [(200, 400), (0.4, 0.6)]],
    "gamma_q_inv": [[(0.5, 5), (0.05, 0.95)], [(20, 50), (1e-4, 1e-2, "log")],
                    [(0.05, 0.3), (0.9, 0.99)], [(200, 400), (0.4, 0.6)]],
    "beta_inc": [[(0.5, 5), (0.5, 5), (0.1, 0.9)], [(20, 50), (20, 50), (0.4, 0.6)],
                 [(0.05, 0.5), (5, 10), (1e-3, 1e-1, "log")], [(100, 200), (100, 200), (0.45, 0.55)]],
    "beta_inc_inv": [[(0.5, 5), (0.5, 5), (0.1, 0.9)], [(20, 50), (20, 50), (0.01, 0.99)],
                     [(0.1, 0.5), (5, 10), (1e-3, 1e-1, "log")], [(1, 3), (1, 3), (0.999, 0.9999)]],
}


class Any:
    def __getattr__(self, attr):
        return Any()

    def __call__(self, *a, **k):
        return Any()

    def __or__(self, other):
        return Any()

    __ror__ = __or__


def load(upstream):
    sys.path.insert(0, str(ORACLE))
    for n in ("numpy", "scipy", "scipy.special"):
        if n not in sys.modules:
            sys.modules[n] = Any()
    sys.modules["scipy"].special = sys.modules["scipy.special"]
    gen = importlib.import_module("gen_fixtures")
    info = {"f64": types.SimpleNamespace(eps=2.0**-52, max=1.7976931348623157e308, tiny=2.2250738585072014e-308),
            "f32": types.SimpleNamespace(eps=2.0**-23, max=3.4028234663852886e38, tiny=1.1754943508222875e-38)}
    gen.TYPES = {"f64": "f64", "f32": "f32"}
    gen.np = types.SimpleNamespace(finfo=lambda t: info[t])
    for n in ("gen_beta_distributions", "gen_beta_inc_c", "gen_binomial"):
        importlib.import_module(n)  # the oracle modules of the other specs must import
    return gen


def fixture_keys():
    keys = set()
    for f in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / f).read_text().splitlines():
            if line.startswith("#") or line.startswith("function"):
                continue
            c = line.split("\t")
            keys.add((c[0],) + tuple(f32(float(v)) for v in c[1:4] if v != "-"))
            keys.add((c[0],) + tuple(float(v) for v in c[1:4] if v != "-"))
    return keys


def fixture_k(name):
    ks = []
    for f in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / f).read_text().splitlines():
            c = line.split("\t")
            if c[0] == name and not line.startswith("#") and c[8] != "-":
                ks.append(int(c[8]))
    return max(ks)


def draw(rng, regions):
    out = []
    for spec in regions:
        if spec[0] == "rel":
            out.append(out[spec[1]] * rng.uniform(spec[2], spec[3]))
        elif len(spec) == 3:
            import math
            out.append(math.exp(rng.uniform(math.log(spec[0]), math.log(spec[1]))))
        else:
            out.append(rng.uniform(spec[0], spec[1]))
    return tuple(f32(v) for v in out)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--seed", type=int, default=20261206)
    ap.add_argument("--upstream-src")
    args = ap.parse_args()
    gen = load(args.upstream_src)
    mp, F = gen.mp, gen.F
    upstream, x_of = "none", None
    if args.upstream_src:
        sys.path.insert(0, args.upstream_src)
        try:
            import scipy.special as sc  # route X
            import numpy
            upstream, x_of = sc.__name__ + " " + numpy.__version__, sc
        except ImportError:
            print("SKIPPED: upstream code not importable from " + args.upstream_src, file=sys.stderr)
    seen = fixture_keys()
    rng = random.Random(args.seed)
    rows = []
    for name, regions in R.items():
        fn = gen.BY_NAME[name]
        k = fixture_k(name)
        for reg in regions:
            for _try in range(50):
                a = draw(rng, reg)
                if (name,) + a in seen:
                    continue
                try:
                    o = gen.inv_o(name, a, None) if fn.kind == "inv" and fn.o is None else fn.o(a)
                    if o is None:
                        continue
                    sc64, _ = gen.scale_and_s(fn, a, o, "f64")
                    sc32, _ = gen.scale_and_s(fn, a, o, "f32")
                except gen.ORACLE_ERRORS:
                    continue
                if not (mp.isfinite(o) and mp.isfinite(sc64)) or abs(o) > 3e38 or (o != 0 and abs(o) < 1e-37):
                    continue
                x = "-"
                if x_of is not None:
                    try:
                        x = repr(float(gen.F.X[name](*a)))
                    except Exception:
                        x = "-"
                cols = [repr(v) for v in a] + ["-"] * (3 - len(a))
                rows.append("\t".join([name] + cols + [mp.nstr(o, 17), "%.17g" % float(sc64),
                                                       "%.17g" % float(sc32), str(k), x]))
                break
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    head = ["# generator: tools/sverif/fresh_points.py %s mpmath %s upstream %s" % (args.date, mp.__version__, upstream),
            "# seed %d; inputs rounded to f32 (exact in f64); o: route O, 17 significant digits; "
            "scale64, scale32: |o| + condition + method term; k: the largest k of the function in tests/fixtures/" % args.seed,
            "function\ta1\ta2\ta3\to\tscale64\tscale32\tk\tx"]
    out.write_text("\n".join(head + rows) + "\n")
    print(len(rows), "rows")


if __name__ == "__main__":
    main()
