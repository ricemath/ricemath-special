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
import math
import pathlib
import random
import struct
import sys
import types
from typing import SupportsAbs

ROOT = pathlib.Path(__file__).resolve().parents[2]
ORACLE = ROOT / "tools" / "oracle"


def f32(v: float) -> float:
    """Round an input to the caller's binary32 representation."""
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
                 [(0.05, 0.5), (5, 10), (1e-3, 1e-1, "log")],
                 [(100, 200), (100, 200), (0.45, 0.55)]],
    "beta_inc_inv": [[(0.5, 5), (0.5, 5), (0.1, 0.9)], [(20, 50), (20, 50), (0.01, 0.99)],
                     [(0.1, 0.5), (5, 10), (1e-3, 1e-1, "log")], [(1, 3), (1, 3), (0.999, 0.9999)]],
}

# Later-function probes cover central, tail and method-transition regions.
R.update({
    "beta_inc_c": [[(0.3, 4), (0.5, 5), (0.1, 0.8)], [(2, 8), (2, 8), (0.9, 0.99)],
                   [(10, 20), (1, 3), (0.7, 0.9)]],
    **{n: [[(-2, -0.2)], [(0.1, 0.49)], [(0.51, 3)], [(4, 6)]]
       for n in ("erfi", "ln_erfc", "normal_cdf", "ln_normal_cdf")},
    **{n: [[(0.01, 0.1)], [(0.2, 0.4)], [(0.7, 0.9)], [(0.99, 0.9999)]]
       for n in ("normal_quantile", "normal_quantile_upper")},
    "ln_normal_quantile": [[(-0.6, -0.1)], [(-10, -2)], [(-100, -30)], [(-1000, -500)]],
    **{n: [[(3, 8), (0.2, 0.8)], [(20, 30), (2, 3)], [(50, 60), (4, 5)]]
       for n in ("binomial", "ln_binomial")},
    "ln_pochhammer": [[(0.3, 2), (0.2, 1)], [(10, 20), (0.2, 3)], [(30, 60), (2, 5)]],
    "student_t_cdf": [[(0.3, 2), (-5, -1)], [(2, 8), (0.1, 1)], [(20, 40), (2, 5)]],
    **{n: [[(0.3, 2), (1, 4), (0.01, 0.1)], [(2, 8), (2, 8), (0.8, 1.2)],
           [(10, 30), (2, 4), (10, 20)]] for n in ("f_cdf", "f_sf")},
    "binomial_cdf": [[(1, 3, "int"), (10, 20, "int"), (0.1, 0.3)],
                     [(4, 6, "int"), (15, 30, "int"), (0.4, 0.6)],
                     [(7, 9, "int"), (20, 40, "int"), (0.7, 0.9)]],
    "expint_en": [[(2, 5, "int"), (0.1, 0.9)], [(10, 20, "int"), (1.1, 3)],
                  [(40, 60, "int"), (4, 8)]],
    "expint_e1": [[(0.1, 0.9)], [(1.01, 2)], [(4, 10)]],
    "polygamma": [[(2, 4, "int"), (0.3, 1)], [(5, 8, "int"), (3, 8)],
                  [(20, 30, "int"), (40, 60)]],
    **{n: [[(-5.8, -5.2)], [(1.05, 1.3)], [(3, 8)], [(15, 25)]] for n in ("zeta", "zetac")},
    "hurwitz_zeta": [[(1.1, 2), (0.2, 0.8)], [(3, 6), (2, 5)], [(10, 15), (5, 10)]],
    "dilog": [[(-20, -2)], [(-0.9, -0.1)], [(0.1, 0.49)], [(0.51, 0.99)]],
    "dirichlet_eta": [[(-5.8, -5.2)], [(0.1, 0.8)], [(1.1, 4)], [(10, 20)]],
})


# Adjacent sweeps (F3): centers at poles, roots, overflow and method-switch values of D3.4-D3.20,
# D4.6 and D4.7. Each center gives the next f32 below and above it, one argument at a time.
# A center is only a place to look; every value still comes from the oracle.
ADJ = {
    "gamma": [(-1,), (-2,), (-5,), (1,), (2,), (35.0,)],
    "ln_gamma": [(1,), (2,), (-3,), (3,)],
    "gamma_sign": [(-1,), (-4,)],
    "digamma": [(-1,), (-3,), (1.4616321449683623,), (1,)],
    "trigamma": [(-1,), (-3,), (1,)],
    "beta": [(16, 16), (18, 18), (1, 1)],
    "ln_beta": [(16, 16), (18, 18), (100, 1000)],
    "gamma_ratio": [(30, 30), (1, 1)],
    "pochhammer": [(30, 3), (1, 1)],
    "erf": [(0.5,), (1,), (6,), (-0.5,)],
    "erfc": [(0.5,), (1,), (9,), (-0.5,), (-4,)],
    "erfcx": [(0.5,), (1,), (-1,), (-4,), (-5,), (-6,), (25,)],
    "dawson": [(0.5,), (1,), (5,), (-1,), (-5,)],
    "erf_inv": [(0.5,), (-0.5,), (0.9,)],
    "erfc_inv": [(0.5,), (1,), (1.5,), (0.1,)],
    "gamma_p": [(20, 20), (100, 100), (1, 1)],
    "gamma_q": [(20, 20), (100, 100), (1, 1)],
    "gamma_p_inv": [(20, 0.5), (100, 0.5), (1, 0.5)],
    "gamma_q_inv": [(20, 0.5), (100, 0.5), (1, 0.5)],
    "beta_inc": [(20, 20, 0.5), (100, 100, 0.5), (1, 1, 0.5)],
    "beta_inc_inv": [(20, 20, 0.5), (1, 1, 0.5), (2, 3, 0.75)],
    "normal_cdf": [(0.5,)],
    "normal_quantile": [(0.5,)],
}


# Wider ring (F3 round 3): more centers, and the 2nd and 3rd f32 neighbour on each side.
ADJ_MORE = {
    "gamma": [(-3,), (3,), (0.5,), (-0.5,), (20,)],
    "ln_gamma": [(0.5,), (10,), (-1.5,)],
    "gamma_sign": [(-2,), (-0.5,)],
    "digamma": [(-2,), (2,), (0.5,)],
    "trigamma": [(-2,), (2,), (0.5,)],
    "beta": [(2, 2), (0.5, 0.5)],
    "ln_beta": [(2, 2), (1, 1)],
    "gamma_ratio": [(2, 2), (100, 100)],
    "pochhammer": [(2, 2), (0.5, 2)],
    "erf": [(2,), (3,), (-1,), (0.1,)],
    "erfc": [(2,), (3,), (5,), (-2,), (-3,)],
    "erfcx": [(-2,), (-3,), (-4.5,), (-5.5,), (2,), (10,)],
    "dawson": [(2,), (10,), (-2,), (0.1,)],
    "erf_inv": [(0.1,), (0.99,), (-0.9,)],
    "erfc_inv": [(0.01,), (1.99,), (0.9,)],
    "gamma_p": [(10, 10), (50, 50), (2, 2)],
    "gamma_q": [(10, 10), (50, 50), (2, 2)],
    "gamma_p_inv": [(10, 0.5), (50, 0.5), (2, 0.5)],
    "gamma_q_inv": [(10, 0.5), (50, 0.5), (2, 0.5)],
    "beta_inc": [(10, 10, 0.5), (2, 2, 0.5), (5, 3, 0.25)],
    "beta_inc_inv": [(10, 10, 0.5), (5, 3, 0.25)],
}


def neighbors(center: tuple, steps: tuple = (1,)) -> list[tuple]:
    """Return the f32 values 1.. n steps below and above each argument, one at a time."""
    out = []
    for i, v in enumerate(center):
        base = f32(v)
        bits = struct.unpack("i", struct.pack("f", base))[0]
        for sign in (-1, 1):
            for s in steps:
                step = s if (base > 0) == (sign > 0) else -s
                n = struct.unpack("f", struct.pack("i", bits + step))[0]
                out.append((*[f32(c) for c in center[:i]], n, *[f32(c) for c in center[i+1:]]))
    return out


def extra_value(mp: types.ModuleType, name: str, a: tuple) -> SupportsAbs:
    """Evaluate the later spec definitions independently at arbitrary precision."""
    x = a[0]
    functions = {
        "beta_inc_c": lambda: mp.betainc(x, a[1], a[2], 1, regularized=True),
        "erfi": lambda: mp.erfi(x),
        "ln_erfc": lambda: mp.log(mp.erfc(x)),
        "normal_cdf": lambda: mp.erfc(-x / mp.sqrt(2)) / 2,
        "ln_normal_cdf": lambda: mp.log(mp.erfc(-x / mp.sqrt(2)) / 2),
        "expint_en": lambda: mp.expint(int(x), a[1]),
        "expint_e1": lambda: mp.expint(1, x),
        "polygamma": lambda: mp.psi(int(x), a[1]),
        "zeta": lambda: mp.zeta(x),
        "zetac": lambda: mp.zeta(x)-1,
        "hurwitz_zeta": lambda: mp.zeta(x, a[1]),
        "dilog": lambda: mp.polylog(2, x),
        "dirichlet_eta": lambda: mp.altzeta(x),
        "binomial": lambda: mp.binomial(x, a[1]),
        "ln_binomial": lambda: mp.log(mp.binomial(x, a[1])),
        "ln_pochhammer": lambda: mp.log(mp.rf(x, a[1])),
    }
    if name in functions:
        return functions[name]()
    if name in {"normal_quantile", "normal_quantile_upper"}:
        root = mp.sqrt(2) * mp.erfinv(2 * x - 1)
        return -root if name == "normal_quantile_upper" else root
    if name == "ln_normal_quantile":
        return mp.findroot(lambda z: mp.log(mp.erfc(-z / mp.sqrt(2)) / 2) - x,
                           (-mp.sqrt(-2*x), -mp.sqrt(-2*x) + 1))
    if name == "student_t_cdf":
        tail = mp.betainc(x/2, mp.mpf("0.5"), 0, x/(x+a[1]**2), regularized=True)/2
        return tail if a[1] < 0 else 1-tail
    if name in {"f_cdf", "f_sf"}:
        y = x*a[2]/(x*a[2]+a[1])
        return mp.betainc(x/2, a[1]/2, y if name == "f_sf" else 0,
                          1 if name == "f_sf" else y, regularized=True)
    if name == "binomial_cdf":
        return mp.betainc(a[1]-x, x+1, 0, 1-a[2], regularized=True)
    raise KeyError(name)


def extra_reference(gen: types.ModuleType, name: str, a: tuple, k: int) -> str:
    """Use spec condition scales, keeping integer arguments fixed during differentiation."""
    mp = gen.mp
    with mp.workdps(400 if name == "beta_inc_c" else 80):
        exact = tuple(map(mp.mpf, a))
        o = extra_value(mp, name, exact)
        scale = abs(o)
        for i, v in enumerate(exact):
            if (name in {"expint_en", "polygamma"} and i == 0) or (
                    name == "binomial_cdf" and i in (0, 1)):
                continue
            scale += abs(v * mp.diff(
                lambda u, i=i: extra_value(mp, name, (*exact[:i], u, *exact[i+1:])), v))
        if name in {"normal_quantile", "normal_quantile_upper", "ln_normal_quantile"}:
            scale = max(1, abs(o))
        if name in {"dilog", "dirichlet_eta"}:
            scale = max(1, scale)
        if name == "ln_binomial":
            scale += abs(mp.log(exact[0]+1))
        if name == "beta_inc_c":
            lower = mp.fsub(1, o)
            scale = abs(o) + gen.F.c_beta_inc(*a, lower) + gen.F.t_beta_inc(*a, lower)
        cols = [repr(v) for v in a] + ["-"] * (3-len(a))
        return "\t".join([name, *cols, mp.nstr(o, 17), str(float(scale)),
                          str(float(scale)), str(k), "-"])


class Stub(types.ModuleType):
    """Stand in for optional float-mirror imports during route O generation."""

    def __getattr__(self, _attr: str) -> "Stub":
        """Accept attributes needed while importing the oracle modules."""
        return Stub(_attr)

    def __call__(self, *_args: object, **_kwargs: object) -> "Stub":
        """Accept unused float-mirror constructors."""
        return Stub("unused_constructor")

    def __or__(self, _other: object) -> "Stub":
        """Accept oracle type aliases during import."""
        return Stub("unused_alias")

    __ror__ = __or__


def load() -> types.ModuleType:
    """Load the independent oracle without requiring its float mirror packages."""
    sys.path.insert(0, str(ORACLE))
    for n in ("numpy", "scipy", "scipy.special"):
        if n not in sys.modules:
            sys.modules[n] = Stub(n)
    vars(sys.modules["scipy"])["special"] = sys.modules["scipy.special"]
    gen = importlib.import_module("gen_fixtures")
    info = {"f64": types.SimpleNamespace(
                eps=2.0**-52, max=1.7976931348623157e308, tiny=2.2250738585072014e-308),
            "f32": types.SimpleNamespace(
                eps=2.0**-23, max=3.4028234663852886e38, tiny=1.1754943508222875e-38)}
    vars(gen)["TYPES"] = {"f64": "f64", "f32": "f32"}
    vars(gen)["np"] = types.SimpleNamespace(finfo=lambda t: info[t])
    for n in ("gen_binomial",):
        importlib.import_module(n)  # the oracle modules of the other specs must import
    return gen


def fixture_keys() -> set[tuple]:
    """Index existing inputs in both float representations."""
    keys = set()
    for f in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / f).read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            c = line.split("\t")
            keys.add((c[0], *tuple(f32(float(v)) for v in c[1:4] if v != "-")))
            keys.add((c[0], *tuple(float(v) for v in c[1:4] if v != "-")))
    return keys


def fixture_k(name: str) -> int:
    """Read the established tolerance factor without changing fixtures."""
    ks = []
    for f in ("values.tsv", "values_f32.tsv"):
        for line in (ROOT / "tests" / "fixtures" / f).read_text().splitlines():
            c = line.split("\t")
            if c[0] == name and not line.startswith("#") and c[8] != "-":
                ks.append(int(c[8]))
    for path in (ROOT / "tests" / "data").glob("*.tsv"):
        if path.name == "uncertain_reference.tsv":
            continue  # tests/uncertain_u4.rs and its siblings replay this file
        lines = [line.split("\t") for line in path.read_text().splitlines()
                 if not line.startswith("#")]
        header = lines[0]
        if "k" not in header:
            header = ["function", "a1", "a2", "o", "scale", "k", "x", "error"]
            if path.stem in {"beta_inc_c", "beta_inc_c_f32",
                             "beta_distributions", "beta_distributions_f32"}:
                header = ["function", "a1", "a2", "a3", "o", "scale", "k", "x", "error"]
            lines = [header, *lines]
        ks.extend(int(cols[header.index("k")]) for cols in lines[1:]
                  if cols[0] == name and len(cols) == len(header)
                  and cols[header.index("k")].isdecimal())
    return max(ks)


def draw(rng: types.ModuleType, regions: list[tuple]) -> tuple[float, ...]:
    """Draw reproducible numerical probes, with binary32 input rounding."""
    out = []
    for spec in regions:
        if spec[0] == "rel":
            out.append(out[spec[1]] * rng.uniform(spec[2], spec[3]))
        elif len(spec) == 3 and spec[2] == "int":
            out.append(rng.randint(spec[0], spec[1]))
        elif len(spec) == 3:
            out.append(math.exp(rng.uniform(math.log(spec[0]), math.log(spec[1]))))
        else:
            out.append(rng.uniform(spec[0], spec[1]))
    return tuple(f32(v) for v in out)


def upstream_route(path: str | None) -> str:
    """Import optional route X before route O installs fallback modules."""
    if not path:
        return "none"
    sys.path.insert(0, path)
    try:
        scipy = importlib.import_module("scipy")
        importlib.import_module("scipy.special")
        importlib.import_module("numpy")
    except ImportError:
        print("SKIPPED: upstream code not importable", file=sys.stderr)
        return "none"
    return "scipy " + scipy.__version__


def reference(gen: types.ModuleType, name: str, a: tuple[float, ...],
              k: int, upstream: str) -> str | None:
    """Compute an independent value and condition bound, rejecting unusable probes."""
    if name not in gen.BY_NAME:
        return extra_reference(gen, name, a, k)
    fn, mp = gen.BY_NAME[name], gen.mp
    try:
        o = gen.inv_o(name, a, None) if fn.kind == "inv" and fn.o is None else fn.o(a)
        if o is None:
            return None
        sc64, _ = gen.scale_and_s(fn, a, o, "f64")
        sc32, _ = gen.scale_and_s(fn, a, o, "f32")
    except gen.ORACLE_ERRORS:
        return None
    if not (mp.isfinite(o) and mp.isfinite(sc64)):
        return None
    if abs(o) > 3e38 or (o != 0 and abs(o) < 1e-37):
        return None
    x = "-"
    if upstream != "none":
        try:
            x = repr(float(gen.F.X[name](*a)))
        except (KeyError, TypeError, ValueError, ArithmeticError):
            x = "-"
    cols = [repr(v) for v in a] + ["-"] * (3 - len(a))
    return "\t".join([name, *cols, mp.nstr(o, 17), f"{float(sc64):.17g}",
                      f"{float(sc32):.17g}", str(k), x])


def adjacent_rows(gen: types.ModuleType, seen: set, upstream: str, rows: list[str]) -> None:
    """Append the adjacent-representable sweep rows that are not yet known."""
    plan = [(ADJ, (1,)), (ADJ_MORE, (1, 2, 3)), (ADJ, (2, 3))]
    for table, steps in plan:
      for name, centers in table.items():
        if steps != (1,) and name not in gen.BY_NAME:
            continue  # later functions keep their 3 to 6 row cap
        k = fixture_k(name)
        for center in centers:
            for a in neighbors(center, steps):
                if (name, *a) in seen:
                    continue
                row = reference(gen, name, a, k, upstream)
                if row is not None:
                    rows.append(row)
                    seen.add((name, *a))


def hurwitz_probe_k(cols: list[str]) -> int:
    """Calibrate this probe in both numpy mirrors, with the existing fourfold margin."""
    sys.path.insert(0, str(ORACLE))
    mirror = importlib.import_module("gen_zeta")
    np, mp = mirror.np, mirror.mp
    worst = 0.0
    with mp.workdps(80):
        for t in (np.float64, np.float32):
            s, q = t(float(cols[1])), t(float(cols[2]))
            o = mp.zeta(mp.mpf(float(s)), mp.mpf(float(q)))
            y = mirror.mirror("hurwitz_zeta", s, q)
            units = abs(mp.mpf(float(y))-o) / (float(np.finfo(t).eps)*float(cols[5]))
            worst = max(worst, float(units))
    return 2 ** math.ceil(math.log2(max(16, 4*worst)))


def refresh_bounds() -> None:
    """Refresh only tolerance multipliers, preserving every independent oracle value."""
    out = ROOT / "tests/sverif/generated/fresh_points.tsv"
    lines = []
    for line in out.read_text().splitlines():
        updated = line
        if not line.startswith(("#", "function")):
            cols = line.split("\t")
            cols[7] = str(hurwitz_probe_k(cols) if cols[0] == "hurwitz_zeta"
                          else fixture_k(cols[0]))
            updated = "\t".join(cols)
        lines.append(updated)
    note = ("# Refreshed k: existing calibration; Hurwitz per-probe numpy mirror, "
            "fourfold margin, minimum 16")
    if note not in lines:
        lines.insert(2, note)
    out.write_text("\n".join(lines) + "\n")
    print("fresh-point bounds refreshed from independent calibration")


def main() -> None:
    """Write fresh probes using only the independent repository oracle."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--seed", type=int, default=20261206)
    ap.add_argument("--upstream-src")
    ap.add_argument("--refresh-bounds", action="store_true",
                    help="refresh only k from the independent fixture calibration")
    ap.add_argument("--append", action="store_true",
                    help="keep the rows of the file; add only new adjacent rows")
    args = ap.parse_args()
    if args.refresh_bounds:
        refresh_bounds()
    else:
        generate(args)


def generate(args: argparse.Namespace) -> None:
    """Generate or append numerical probes after parsing options."""
    upstream = upstream_route(args.upstream_src)
    gen = load()
    seen = fixture_keys()
    # A seeded stream reproduces numerical probes; no security decisions use it.
    rng = random
    rng.seed(args.seed)
    rows = []
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    if args.append:
        old = out.read_text()
        for line in old.splitlines():
            c = line.split("\t")
            if not line.startswith(("#", "function")):
                seen.add((c[0], *(float(v) for v in c[1:4] if v != "-")))
        adjacent_rows(gen, seen, upstream, rows)
        out.write_text(old + "\n".join(rows) + "\n")
        print(len(rows), "rows added")
        return
    for name, regions in R.items():
        k = fixture_k(name)
        for reg in regions:
            for _try in range(50):
                a = draw(rng, reg)
                if (name, *a) in seen:
                    continue
                row = reference(gen, name, a, k, upstream)
                if row is not None:
                    rows.append(row)
                    seen.add((name, *a))
                    break
            else:
                if name not in gen.BY_NAME:
                    msg = f"no usable probe for {name}: {reg}"
                    raise RuntimeError(msg)
    adjacent_rows(gen, seen, upstream, rows)
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    head = [
        (f"# generator: tools/sverif/fresh_points.py {args.date} "
        f"mpmath {gen.mp.__version__} upstream {upstream}; "
         "O precision >=60 digits, later >=80, beta_inc_c 400"),
        (f"# seed {args.seed}; inputs rounded to f32 (exact in f64); "
        "o: route O, 17 significant digits; scale64, scale32: |o| + condition + method term; "
        "k: largest existing k in tests/fixtures/ or tests/data/; "
        "later scales: spec condition, orders/counts fixed; X later unavailable"),
        "function\ta1\ta2\ta3\to\tscale64\tscale32\tk\tx",
    ]
    out.write_text("\n".join(head + rows) + "\n")
    print(len(rows), "rows")


if __name__ == "__main__":
    main()
