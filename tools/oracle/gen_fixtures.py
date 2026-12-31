"""Writes the fixtures of ricemath-special, the method constants and the MANIFEST.

Run from the repository root (about 1 to 3 minutes; it uses up to 6 processes):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv, src/generated/consts.rs and
tests/fixtures/MANIFEST. Stops (exit 1) when routes O and S differ, when the float mirror of a
stated method differs from the oracle on whether a value exists, or when a row cannot be
computed.

`--density K --out DIR` (K > 1) writes only the two fixture files, with denser grids, to DIR.
"""

import argparse
import hashlib
import importlib
import itertools
import math
import multiprocessing
import pathlib
import platform
import re
import sys
from collections.abc import Callable
from dataclasses import dataclass, field
from multiprocessing.pool import Pool
from typing import Any

Row = dict[str, Any]  # one fixture row
Task = tuple[str, tuple[float, ...], str]  # function name, arguments, type name
Result = tuple[str, Any]  # (kind, value) of one computed row


def separate(match: re.Match[str]) -> str:
    """Group the digits of a long fraction by three; exponent and sign stay intact."""
    whole, fraction = match.group(0).split(".")
    return whole + "." + "_".join(fraction[i : i + 3] for i in range(0, len(fraction), 3))


def lint_format_constants(text: str) -> str:
    """Format existing Rust literals without changing their values."""
    text = text.replace("B_2k are", "`B_2k` are")
    # Only literal spellings change; exponent and sign remain intact.
    return re.sub(r"\b[0-9]+\.[0-9]{5,}", separate, text)


def sync_go_fixtures(root: pathlib.Path) -> None:
    """Refresh the Go package's byte-for-byte copies of the oracle fixtures."""
    source = root / "tests/fixtures"
    destination = root / "go/testdata/fixtures"
    destination.mkdir(parents=True, exist_ok=True)
    for name in ("MANIFEST", "values.tsv", "values_f32.tsv"):
        (destination / name).write_bytes((source / name).read_bytes())


def lint_format_only() -> None:
    """Regenerate formatting and provenance hashes using existing oracle values."""
    root = pathlib.Path(__file__).resolve().parents[2]
    manifest = root / "tests/fixtures/MANIFEST"
    lines = manifest.read_text(encoding="utf-8").splitlines()
    # A formatting run must never bless a changed fixture.
    for line in lines:
        if line and not line.startswith("#"):
            digest, _rows, rel = line.split(None, 2)
            if rel.startswith("tests/fixtures/"):
                actual = hashlib.sha256((root / rel).read_bytes()).hexdigest()
                if actual != digest:
                    msg = f"{rel}: fixture changed before formatting"
                    raise ValueError(msg)
    constants = root / "src/generated/consts.rs"
    formatted = lint_format_constants(constants.read_text(encoding="utf-8"))
    constants.write_text(formatted, encoding="utf-8")
    for i, line in enumerate(lines):
        if line and not line.startswith("#"):
            _digest, rows, rel = line.split(None, 2)
            if not rel.startswith("tests/fixtures/"):
                digest = hashlib.sha256((root / rel).read_bytes()).hexdigest()
                lines[i] = f"{digest}  {rows}  {rel}"
    manifest.write_text("\n".join(lines) + "\n", encoding="utf-8")
    sync_go_fixtures(root)


if __name__ == "__main__" and sys.argv[1:] == ["--lint-format"]:
    lint_format_only()
    sys.exit(0)


HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

# Only the oracle run needs these modules; the lint-format run above needs none of them.
mp: Any = importlib.import_module("mpmath")
np: Any = importlib.import_module("numpy")
scipy: Any = importlib.import_module("scipy")
mirror: Any = importlib.import_module("mirror").mirror

Route = Any  # the routes have differing signatures; inverses have no o or s
F: Route = importlib.import_module("formulas")
F_EXTRA: Route = F.extra  # the working precision (digits) that a row needs
ORACLE_ERRORS = (
    ArithmeticError,
    ValueError,
    TypeError,
    RuntimeError,
    LookupError,
    AttributeError,
    mp.libmp.NoConvergence,
)

VERSION = "1.0"
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
GEN = ROOT / "src" / "generated"
S_TOL = mp.mpf(10) ** -45  # largest difference of routes O and S, in units of the scale
K_INVERSE = 256
K_FLOOR = 16
DROP = 2.0 ** -12  # a value row with eps * scale above DROP * |o| is not written
X_DROP = 1e-6  # a route X value farther than X_DROP * scale from o is not written

# ---------------------------------------------------------------------------- grids

G_ONE = [1e-300, 1e-100, 1e-20, 1e-10, 1e-5, 1e-3, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0, 1 + 2.0 ** -20,
         1.25, 1.4616321449683623, 1.5, 1.75, 2.0, 2 + 2.0 ** -20, 2.5, 3.0, 3.5, 4.25, 5.0, 7.5,
         9.75, 9.999999, 10.0, 10.000001, 12.5, 20.0, 33.3, 35.0, 35.25, 36.0, 50.5, 100.0, 150.25,
         170.5, 171.5, 171.625, 172.0, 200.0, 1e3, 1e5, 1e10, 1e15, 1e100, 1e300, 1e306,
         -1e-300, -1e-100, -1e-10, -1e-3, -0.25, -0.5, -0.5040830082644554, -0.75, -1 + 2.0 ** -30,
         -1.0, -1 - 2.0 ** -30, -1.5, -2.0, -2.5, -3 + 2.0 ** -40, -3.75, -9.5, -10.25, -20.5,
         -33.5, -35.5, -50.5, -100.5, -150.5, -170.5, -171.5, -175.5, -180.25, -1e5 - 0.5,
         -1e10 - 0.5, -4503599627370495.5, -1e20, 0.0, -0.0]
G_PAIR = [1e-300, 1e-10, 1e-3, 0.1, 0.5, 1.0, 1.5, 2.0, 3.25, 10.0, 25.5, 100.0, 170.0, 1e3, 1e5,
          1e10, 1e100]
PAIR_EXTRA = [(100.5, 100.0), (1e5 + 0.5, 1e5), (1e5, 1e5 + 0.5), (1e10 + 0.5, 1e10), (30.5, 30.0)]
POCH_X = [1e-300, 1e-10, 1e-3, 0.5, 1.0, 2.5, 9.9, 10.0, 33.0, 100.0, 1e5, 1e10, 1e100]
POCH_N = [0.0, 1e-10, 1e-3, 0.5, 1.0, 2.0, 3.5, 10.0, 50.0, 100.5, 1e3, 1e5]
G_ERF = [1e-300, 1e-20, 1e-8, 0.01, 0.1, 0.25, 0.5, 0.75, 0.999, 1.0, 1.001, 1.5, 2.0, 2.5, 3.0,
         4.0, 5.0, 5.9, 6.0, 6.5, 6.6, 7.0, 9.0, 10.0, 15.0, 20.0, 26.0, 26.5, 27.0, 30.0, 100.0,
         1e5, 1e10, 1e100, 1e300]
G_ERF = sorted([-v for v in G_ERF] + [0.0] + G_ERF)
G_ERF_INV = [1e-300, 1e-20, 1e-8, 0.01, 0.1, 0.25, 0.5, 0.75, 0.9, 0.99, 0.999999, 1 - 2.0 ** -30,
             1 - 2.0 ** -52, 1 - 2.0 ** -53, 1.0]
G_ERF_INV = sorted([-v for v in G_ERF_INV] + [0.0] + G_ERF_INV)
G_ERFC_INV = [0.0, 1e-300, 1e-100, 1e-37, 1e-20, 1e-8, 0.01, 0.1, 0.5, 0.75, 1.0, 1.25, 1.5, 1.9,
              1.99, 2 - 2.0 ** -30, 2 - 2.0 ** -51, 2.0]
INC_A = [1e-10, 1e-3, 0.1, 0.5, 1.0, 1.5, 2.0, 5.0, 10.5, 30.0, 100.0, 1e3, 1e4, 1e5, 1e6]
INC_X = [0.0, 1e-300, 1e-10, 1e-3, 0.1, 0.5, 1.0, 2.0, 5.0, 10.0, 30.0, 100.0, 1e3, 1e5, 1e6, 1e10]
INV_P = [0.0, 1e-300, 1e-100, 1e-10, 1e-3, 0.1, 0.5, 0.9, 0.999, 1 - 1e-10, 1.0]
BETA_AB = [1e-10, 1e-3, 0.5, 1.0, 2.5, 10.0, 100.0, 1e3, 1e4]
BETA_X = [0.0, 1e-300, 1e-10, 1e-3, 0.1, 0.3, 0.5, 0.7, 0.9, 0.999, 1 - 1e-10, 1.0]
BETA_INV_AB = [1e-3, 0.5, 1.0, 2.5, 10.0, 100.0, 1e3]
BETA_INV_P = [0.0, 1e-100, 1e-10, 0.01, 0.3, 0.5, 0.9, 0.999999, 1.0]


def near_mean_gamma(a: float) -> list[float]:
    """Return the positive points near the mean of the gamma distribution of shape a."""
    s = math.sqrt(a)
    return [v for v in (a - 3 * s, a - s, a, a + 1, a + s, a + 3 * s) if v > 0]


def near_mean_beta(a: float, b: float) -> list[float]:
    """Return the points of (0, 1) near the mean of the beta distribution of a and b."""
    mu = a / (a + b)
    sd = math.sqrt(a * b / ((a + b) ** 2 * (a + b + 1)))
    return [v for v in (mu - 3 * sd, mu - sd, mu, mu + sd, mu + 3 * sd) if 0 < v < 1]


def grid(name: str) -> list[tuple[float, ...]]:
    """Return the argument points of one function."""
    # mpmath's psi at a large negative non-integer x takes minutes: those x are left out
    psi = [(v,) for v in G_ONE if v > -1e3 or v == math.floor(v)]
    gam = [(v,) for v in G_ONE]
    pair = [*[(a, b) for a in G_PAIR for b in G_PAIR], *PAIR_EXTRA]
    erf = [(v,) for v in G_ERF]
    inc = [(a, x) for a in INC_A for x in sorted(set(INC_X + near_mean_gamma(a)))]
    # a >= 1e5: one oracle root takes more than 10 s; those a are left out
    inc_inv = [(a, p) for a in INC_A if a < 1e5 for p in INV_P]
    grids: dict[str, list[tuple[float, ...]]] = {
        "gamma": gam, "ln_gamma": gam, "gamma_sign": gam,
        "digamma": psi, "trigamma": psi,
        "beta": pair, "ln_beta": pair, "gamma_ratio": pair,
        "pochhammer": [(x, n) for x in POCH_X for n in POCH_N],
        "erf": erf, "erfc": erf, "erfcx": erf, "dawson": erf,
        "erf_inv": [(v,) for v in G_ERF_INV],
        "erfc_inv": [(v,) for v in G_ERFC_INV],
        "gamma_p": inc, "gamma_q": inc,
        "gamma_p_inv": inc_inv, "gamma_q_inv": inc_inv,
        "beta_inc": [(a, b, x) for a in BETA_AB for b in BETA_AB
                     for x in sorted(set(BETA_X + near_mean_beta(a, b)))],
        "beta_inc_inv": [(a, b, p) for a in BETA_INV_AB for b in BETA_INV_AB for p in BETA_INV_P],
    }
    return grids[name]


def between(lo: float, hi: float, t: float) -> float:
    """Return the point a fraction t of the way from lo to hi.

    The point is in ln|v| over a wide range of one sign.
    """
    same_sign = (lo > 0 and hi > 0) or (lo < 0 and hi < 0)
    if same_sign and max(abs(lo), abs(hi)) > 4 * min(abs(lo), abs(hi)):
        v = math.exp((1 - t) * math.log(abs(lo)) + t * math.log(abs(hi)))
        return math.copysign(v, lo)
    return lo + (hi - lo) * t


def dense_grid(name: str, density: int) -> list[tuple[float, ...]]:
    """Return the grid of one function with about `density` times the points; today's points stay.

    Each point of today gets density - 1 new points, shared over its arguments: each moves one
    argument towards the next larger value of today (the next smaller one at the top) among the
    points with the same other arguments (among all points when there is no other value). So
    the new points stay inside the range of today.
    """
    base = grid(name)
    if density == 1:
        return base
    slices, axes = {}, {}
    for r in base:
        for i, v in enumerate(r):
            slices.setdefault((i, r[:i] + r[i + 1:]), set()).add(v)
            axes.setdefault(i, set()).add(v)
    out: list[tuple[float, ...]] = list(base)
    for r in base:
        n = len(r)
        for i, v in enumerate(r):
            count = len(range(i, density - 1, n))  # the share of argument i
            values = slices[(i, r[:i] + r[i + 1:])]
            if len(values) < 2:
                values = axes[i]
            above = [u for u in values if u > v]
            other = min(above) if above else max(u for u in values if u < v)
            new = [between(v, other, j / (count + 1)) for j in range(1, count + 1)]
            out.extend((*r[:i], u, *r[i + 1:]) for u in new)
    if name in ("digamma", "trigamma"):  # the same cut as in grid()
        out = [r for r in out if r[0] > -1e3 or r[0] == math.floor(r[0])]
    return sorted(out)  # ascending, for the mono column (route P)


# ---------------------------------------------------------------------------- the functions

TYPES = {"f64": np.float64, "f32": np.float32}
RATIO_LIMIT = {"f64": 170.0, "f32": 34.0}  # gamma_limit - 2: the case limit of beta, gamma_ratio


def t_ln_gamma(args: tuple[float, ...], _o: Route, typ: str) -> Route:
    """Return the method term of ln_gamma: the absolute error of a logarithm of a computed value."""
    x = args[0]
    if x >= 10:
        return mp.mpf(0)
    if x > 0:
        eps = float(np.finfo(TYPES[typ]).eps)
        return mp.mpf(0) if (x < eps or abs(x - 1) <= 0.25 or abs(x - 2) <= 0.25) else mp.mpf(1)
    xm = F.m(x)
    with mp.workdps(F_EXTRA(x) + 20):
        return abs(mp.log(mp.pi)) + abs(mp.log(abs(mp.sinpi(xm)))) + abs(mp.loggamma(1 - xm))


def sum_round(args: tuple[float, ...], o: Route, typ: str, *, scaled: bool) -> Route:
    """Return the method terms of beta and ln_beta.

    Where the method computes Gamma(a + b) (a + b below the case limit of the method, 170 or
    34): the rounding of a + b, |(a + b) digamma(a + b)|, times |o| for beta. Above it, beta is
    exp(ln_beta): the term |o ln|o|| of the exponential.
    """
    a, b = F.m(args[0]), F.m(args[1])
    if float(a + b) >= RATIO_LIMIT[typ]:
        return abs(o * mp.log(abs(o))) if scaled else mp.mpf(0)
    v = abs((a + b) * mp.digamma(a + b))
    return v * abs(o) if scaled else v


@dataclass
class Fn:
    """One function of the plan with its routes O, S, the condition c and the method term t."""

    name: str
    module: str
    args: list[str]
    o: Route
    s: Route
    c: Route
    t: Route = None
    kind: str = "fwd"
    bad: dict[str, list[float]] = field(default_factory=dict)


def routes(o: Route, s: Route, c: Route) -> dict[str, Route]:
    """Return the routes of a function whose oracle functions take the arguments one by one."""
    return {
        "o": lambda a: o(*a),
        "s": lambda a, _ov: s(*a),
        "c": lambda a, ov: c(*a, ov),
    }


POS = [0.0, -1.0, -0.5]
FNS = [
    Fn("gamma", "gamma", ["x"], **routes(F.o_gamma, F.s_gamma, F.c_gamma)),
    Fn("ln_gamma", "gamma", ["x"], **routes(F.o_ln_gamma, F.s_ln_gamma, F.c_ln_gamma),
       t=t_ln_gamma),
    Fn("gamma_sign", "gamma", ["x"], o=lambda a: F.o_gamma_sign(*a),
       s=lambda a, _ov: F.s_gamma_sign(*a), c=lambda _a, _ov: mp.mpf(0)),
    Fn("digamma", "polygamma", ["x"], **routes(F.o_digamma, F.s_digamma, F.c_digamma)),
    Fn("trigamma", "polygamma", ["x"], **routes(F.o_trigamma, F.s_trigamma, F.c_trigamma)),
    Fn("beta", "beta", ["a", "b"], **routes(F.o_beta, F.s_beta, F.c_beta),
       t=lambda a, ov, typ: sum_round(a, ov, typ, scaled=True), bad={"a": POS, "b": POS}),
    Fn("ln_beta", "beta", ["a", "b"], **routes(F.o_ln_beta, F.s_ln_beta, F.c_ln_beta),
       t=lambda a, ov, typ: sum_round(a, ov, typ, scaled=False), bad={"a": POS, "b": POS}),
    Fn("gamma_ratio", "gamma_ratio", ["a", "b"],
       **routes(F.o_gamma_ratio, F.s_gamma_ratio, F.c_gamma_ratio), bad={"a": POS, "b": POS}),
    Fn("pochhammer", "gamma_ratio", ["x", "n"],
       **routes(F.o_pochhammer, F.s_pochhammer, F.c_pochhammer),
       bad={"x": [0.0, -1.5], "n": [-1.0, -1e-10]}),
    Fn("erf", "erf", ["x"], **routes(F.o_erf, F.s_erf, F.c_erf)),
    Fn("erfc", "erf", ["x"], **routes(F.o_erfc, F.s_erfc, F.c_erfc)),
    Fn("erfcx", "erfcx", ["x"], **routes(F.o_erfcx, F.s_erfcx, F.c_erfcx)),
    Fn("dawson", "erfcx", ["x"], **routes(F.o_dawson, F.s_dawson, F.c_dawson)),
    Fn("erf_inv", "erf_inv", ["p"], o=lambda a: F.o_erf_inv(*a),
       s=lambda a, ov: F.s_erf_inv(*a, ov), c=lambda a, ov: F.c_erf_inv(*a, ov), kind="inv",
       bad={"p": [1.5, -1.0000001]}),
    Fn("erfc_inv", "erf_inv", ["q"], o=lambda a: F.o_erfc_inv(*a),
       s=lambda a, ov: F.s_erfc_inv(*a, ov), c=lambda a, ov: F.c_erfc_inv(*a, ov), kind="inv",
       bad={"q": [-0.1, 2.5]}),
    Fn("gamma_p", "incomplete_gamma", ["a", "x"], o=lambda a: F.o_gamma_p(*a),
       s=lambda a, _ov: F.s_gamma_pq(*a, "p"), c=lambda a, ov: F.c_gamma_p(*a, ov),
       t=lambda a, ov, _typ: F.t_gamma_pq("p")(*a, ov),
       bad={"a": [0.0, -1.0], "x": [-1.0, -1e-300]}),
    Fn("gamma_q", "incomplete_gamma", ["a", "x"], o=lambda a: F.o_gamma_q(*a),
       s=lambda a, _ov: F.s_gamma_pq(*a, "q"), c=lambda a, ov: F.c_gamma_p(*a, ov),
       t=lambda a, ov, _typ: F.t_gamma_pq("q")(*a, ov),
       bad={"a": [0.0, -1.0], "x": [-1.0, -1e-300]}),
    Fn("gamma_p_inv", "gamma_inv", ["a", "p"], o=None, s=None,
       c=lambda a, ov: F.c_gamma_inv("p")(*a, ov),
       t=lambda a, ov, _typ: F.t_gamma_inv("p")(*a, ov),
       kind="inv", bad={"a": [0.0, -1.0], "p": [-0.1, 1.5]}),
    Fn("gamma_q_inv", "gamma_inv", ["a", "q"], o=None, s=None,
       c=lambda a, ov: F.c_gamma_inv("q")(*a, ov),
       t=lambda a, ov, _typ: F.t_gamma_inv("q")(*a, ov),
       kind="inv", bad={"a": [0.0, -1.0], "q": [-0.1, 1.5]}),
    Fn("beta_inc", "incomplete_beta", ["a", "b", "x"], o=lambda a: F.o_beta_inc(*a),
       s=lambda a, _ov: F.s_beta_inc(*a), c=lambda a, ov: F.c_beta_inc(*a, ov),
       t=lambda a, ov, _typ: F.t_beta_inc(*a, ov),
       bad={"a": [0.0, -1.0], "b": [0.0, -1.0], "x": [-0.1, 1.5]}),
    Fn("beta_inc_inv", "beta_inc_inv", ["a", "b", "p"], o=None, s=None,
       c=lambda a, ov: F.c_beta_inc_inv(*a, ov),
       t=lambda a, ov, _typ: F.t_beta_inc_inv(*a, ov),
       kind="inv", bad={"a": [0.0, -1.0], "b": [0.0, -1.0], "p": [-0.1, 1.5]}),
]
BY_NAME = {f.name: f for f in FNS}
DEFAULTS = {"x": 1.5, "a": 2.5, "b": 3.5, "p": 0.25, "q": 0.25, "n": 2.0}


# ---------------------------------------------------------------------------- one row


def inv_o(name: str, args: tuple[float, ...], start: float | None) -> Route:
    """Return route O of an inverse function, started at the route X value."""
    if name == "gamma_p_inv":
        return F.o_gamma_p_inv(*args, start)
    if name == "gamma_q_inv":
        return F.o_gamma_q_inv(*args, start)
    return F.o_beta_inc_inv(*args, start)


def inv_s(name: str, args: tuple[float, ...], o: Route) -> Route:
    """Return route S of an inverse function: one Newton step from o."""
    if o == 0 or (name == "beta_inc_inv" and o == 1):
        return o
    with mp.workdps(F_EXTRA(*args) + 40):
        if name in ("gamma_p_inv", "gamma_q_inv"):
            a, v = F.m(args[0]), F.m(args[1])
            f = F.p_of(a, o) if name == "gamma_p_inv" else F.q_of(a, o)
            d = F.dgamma_dx(a, o) * (1 if name == "gamma_p_inv" else -1)
            return o - (f - v) / d
        a, b, p = (F.m(v) for v in args)
        return o - (F.ibeta(a, b, o) - p) / F.dbeta_dx(a, b, o)


def x_value(name: str, args: tuple[float, ...]) -> float | None:
    """Return route X (scipy.special) of a row, or None where it gives no finite value."""
    try:
        with np.errstate(all="ignore"):
            v = float(F.X[name](*args))
        return v if math.isfinite(v) else None
    except (ValueError, OverflowError, ZeroDivisionError):
        return None


def skipped_row(name: str, args: tuple[float, ...], o: Route, t: Route) -> Result | None:
    """Return the result of a row without a value (no value, or too small), else None."""
    big, tiny = float(np.finfo(t).max), float(np.finfo(t).tiny)
    if o is None or abs(o) > big:
        return ("error", "NoValue")
    if o != 0 and abs(o) < tiny:
        return ("small", None)
    if name == "beta_inc_inv" and args[2] != 1 and 1 - o < 1e-50:
        return ("small", None)  # the root is 1 to more than 50 digits (1 in every type)
    return None


def scale_and_s(fn: Fn, args: tuple[float, ...], o: Route, typ: str) -> tuple[Route, Route]:
    """Return the scale and route S of a row."""
    cond = fn.c(args, o)
    term = fn.t(args, o, typ) if fn.t else mp.mpf(0)
    scale = abs(o) + abs(cond) + abs(term) if fn.name != "gamma_sign" else mp.mpf(1)
    inverse_s = fn.kind == "inv" and fn.s is None
    s = inv_s(fn.name, args, o) if inverse_s else fn.s(args, o)
    return scale, s


def checked_row(fn: Fn, args: tuple[float, ...], typ: str, o: Route, x: float | None) -> Result:
    """Return the scale, the route S check and the route X check of a row that has a value."""
    name = fn.name
    try:
        scale, s = scale_and_s(fn, args, o, typ)
    except ORACLE_ERRORS as e:
        return ("fail", f"{name} {typ} {args}: route S or scale: {type(e).__name__} {e}")
    if not mp.isfinite(scale):
        return ("fail", f"{name} {typ} {args}: the scale is not finite")
    sdiff = mp.mpf(-1)  # route S not available for this row
    if s is not None:
        sdiff = abs(s - o) / scale if scale else abs(s - o)
    if sdiff > S_TOL:
        return ("fail", f"{name} {typ} {args}: routes O and S differ by {mp.nstr(sdiff, 3)} scale")
    eps = float(np.finfo(TYPES[typ]).eps)
    if o != 0 and eps * float(scale) > DROP * float(abs(o)):
        return ("wide", None)
    x_out: float | str | None = x
    if x is not None and abs(mp.mpf(x) - o) > X_DROP * scale:
        x_out = "dropped"
    return (
        "value",
        (float(o), mp.nstr(o, 30, strip_zeros=False), float(scale), x_out, float(sdiff)),
    )


def compute(task: Task) -> Result:
    """Compute routes O, S and X and the scale of one row; runs in a worker process."""
    name, args, typ = task
    fn = BY_NAME[name]
    x = x_value(name, args)
    try:
        o = inv_o(name, args, x) if fn.kind == "inv" and fn.o is None else fn.o(args)
    except ORACLE_ERRORS as e:
        return ("fail", f"{name} {typ} {args}: route O: {type(e).__name__} {e}")
    skipped = skipped_row(name, args, o, TYPES[typ])
    if skipped is not None:
        return skipped
    return checked_row(fn, args, typ, o, x)


def worker_init() -> None:
    """Set the working precision of a worker process."""
    mp.mp.dps = F.DPS


# ---------------------------------------------------------------------------- files


def text(v: float | str) -> str:
    """Return the file text of a value."""
    if isinstance(v, str):
        return v
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(float(v))


def in_type(v: float, typ: str) -> float | None:
    """Return v rounded to the type, or None where it underflows or overflows."""
    t = float(TYPES[typ](v))
    if v != 0 and (t == 0 or math.isinf(t)):
        return None
    return t if not (v == 0 and math.copysign(1, v) < 0) else -0.0


def row_args(name: str, typ: str, density: int) -> list[tuple[float, ...]]:
    """Return the distinct argument tuples of a function in the type."""
    out, seen = [], set()
    for args in dense_grid(name, density):
        r = tuple(in_type(v, typ) for v in args)
        if None in r or tuple(text(v) for v in r) in seen:
            continue
        seen.add(tuple(text(v) for v in r))
        out.append(r)
    return out


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two, at least K_FLOOR, that is not below v."""
    k = K_FLOOR
    while k < v:
        k *= 2
    return k


@dataclass
class Table:
    """The rows of one fixture file and the numbers that its header reports."""

    typ: str
    rows: list[Row] = field(default_factory=list)
    worst: dict[str, tuple[float, Any]] = field(default_factory=dict)
    s_max: float = 0.0
    counts: dict[str, int] = field(
        default_factory=lambda: {"small": 0, "wide": 0, "x_dropped": 0, "no_s": 0},
    )
    mismatch: list[str] = field(default_factory=list)


def mono_and_groups(rows: list[Row]) -> None:
    """Set the mono and group columns of the value rows."""
    groups: dict[Any, list[Row]] = {}
    for r in rows:
        if r["error"] != "-":
            continue
        last = r["args"][-1]
        key = (r["function"], tuple(text(v) for v in r["args"][:-1]), last >= 0)
        groups.setdefault(key, []).append(r)
    for i, (_key, rs) in enumerate(sorted(groups.items(), key=lambda kv: str(kv[0]))):
        vals = [x["o"] for x in rs]
        up = all(b > a for a, b in itertools.pairwise(vals))
        down = all(b < a for a, b in itertools.pairwise(vals))
        mono = "up" if up and len(vals) > 1 else "down" if down and len(vals) > 1 else "-"
        for x in rs:
            x["mono"] = mono
            x["group"] = str(i)


def new_row(function: str, args: tuple[float, ...], error: str = "-") -> Row:
    """Return a row with no value columns."""
    return {"function": function, "args": args, "error": error, "o": "-", "o_dec": "-",
            "scale": "-", "k": "-", "x": "-", "mono": "-", "group": "-"}


def mirror_error(tab: Table, fn: Fn, args: tuple[float, ...]) -> None:
    """Record a mismatch where the mirror has a value and the oracle has none."""
    y = mirror(TYPES[tab.typ], fn.name, args)
    if y is not None and math.isfinite(float(y)):
        tab.mismatch.append(f"{fn.name} {tab.typ} {args}: mirror {y}, oracle no value")


def mirror_value(tab: Table, fn: Fn, args: tuple[float, ...], o: float, scale: float) -> None:
    """Record a mismatch or the error of the mirror at a row that has a value."""
    t = TYPES[tab.typ]
    eps = float(np.finfo(t).eps)
    y = mirror(t, fn.name, args)
    if y is None or not math.isfinite(float(y)):
        tab.mismatch.append(f"{fn.name} {tab.typ} {args}: mirror no value, oracle {o}")
        return
    d = abs(float(y) - o)
    err = d / (eps * scale) if scale else (0.0 if d == 0 else math.inf)
    w = tab.worst.get(fn.name, (0.0, None))
    if err > w[0]:
        tab.worst[fn.name] = (err, args)


def add_result(tab: Table, fn: Fn, args: tuple[float, ...], result: Result) -> None:
    """Add the row of one computed result to the table."""
    kind, val = result
    if kind in ("small", "wide"):
        tab.counts[kind] += 1
        return
    row = new_row(fn.name, args)
    if kind == "error":
        row["error"] = val
        if fn.kind == "fwd":
            mirror_error(tab, fn, args)
    else:
        o, o_dec, scale, x, sdiff = val
        if sdiff < 0:
            tab.counts["no_s"] += 1
        tab.s_max = max(tab.s_max, sdiff)
        row.update(o=o, o_dec=o_dec, scale=scale)
        if x == "dropped":
            tab.counts["x_dropped"] += 1
        elif x is not None:
            row["x"] = x
        if fn.kind == "fwd":
            mirror_value(tab, fn, args, o, scale)
    tab.rows.append(row)


def fn_k(tab: Table, fn: Fn) -> int:
    """Return the tolerance factor k of a function."""
    if fn.kind == "inv":
        return K_INVERSE
    return pow2_at_least(4 * tab.worst.get(fn.name, (0,))[0])


def stop_on(lines: list[str], log: Callable[[str], None], what: str) -> None:
    """Log up to 40 lines and stop the run, when there are lines."""
    if not lines:
        return
    for line in lines[:40]:
        log(line)
    msg = f"{len(lines)} rows{what}"
    raise SystemExit(msg)


def add_input_checks(tab: Table) -> None:
    """Add the input checks: NaN and infinities of each argument, and values outside the domain."""
    for fn in FNS:
        for i, an in enumerate(fn.args):
            for bad in [math.nan, math.inf, -math.inf, *fn.bad.get(an, [])]:
                args = tuple(DEFAULTS[n] if j != i else bad for j, n in enumerate(fn.args))
                tab.rows.append(new_row(fn.name, args, f"InvalidInput:{an}"))


def build(typ: str, pool: Pool, log: Callable[[str], None], density: int) -> Table:
    """Compute all the rows of the file of one type."""
    tab = Table(typ)
    tasks, metas = [], []
    for fn in FNS:
        for args in row_args(fn.name, typ, density):
            tasks.append((fn.name, args, typ))
            metas.append((fn, args))
    results = pool.map(compute, tasks, chunksize=4)
    stop_on([r[1] for r in results if r[0] == "fail"], log, " failed")
    for (fn, args), result in zip(metas, results, strict=True):
        add_result(tab, fn, args, result)
    stop_on(tab.mismatch, log, ": mirror and oracle differ on whether a value exists")
    for r in tab.rows:
        if r["error"] == "-":
            r["k"] = fn_k(tab, BY_NAME[r["function"]])
    add_input_checks(tab)
    order = {f.name: i for i, f in enumerate(FNS)}
    tab.rows.sort(key=lambda r: (order[r["function"]], r["error"].startswith("Invalid")))
    mono_and_groups(tab.rows)
    return tab


def header(tab: Table, args: argparse.Namespace) -> list[str]:
    """Return the comment lines at the top of a fixture file."""
    typ = tab.typ
    n = len(tab.rows)
    eps = "2^-52" if typ == "f64" else "2^-23"
    worst = ", ".join(
        f"{k} {v[0]:.1f} ({', '.join(text(a) for a in v[1])})" for k, v in sorted(tab.worst.items())
    )
    ks = ", ".join(f"{f.name} {fn_k(tab, f)}" for f in FNS)
    lines = [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; "
            f"python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
            f"date {args.date}"
        ),
        f"# file: {typ} values of every function of the plan; {n} rows",
        (
            f"# eps = {eps}; the inputs of the f32 file are rounded to f32 and the oracle is "
            "computed at the "
            "rounded inputs; an oracle value o is the nearest binary64 value; "
            "route O: mpmath at 60 "
            "digits "
            "(more where a complement or a difference needs it)"
        ),
        (
            "# columns: function a1 a2 a3: the arguments in the order of the signature "
            "('-': none); "
            "error: '-' (a value), NoValue (Error::NoValue: a pole, a limit of the domain, or |o| "
            "above "
            "the largest finite value of the type) or InvalidInput:<name>; o_dec: 30 digits"
        ),
        (
        "# route O check: |y - o| <= k * eps * scale. scale = |o| + sum over the arguments u of "
        "|u * d o / d u| (the condition of the problem) + a method term: ln_gamma: 1 where the "
        "method takes the logarithm of Gamma (0 < x < 10, not within 1/4 of 1 or 2, x >= eps), "
        "|ln pi| + |ln|sin(pi x)|| + |ln Gamma(1 - x)| for x < 0 (the reflection); beta and "
        "ln_beta: |(a + b) digamma(a + b)| (times |o| for beta) where a + b is below the case "
        "limit 170 (f64) or 34 (f32) of the method (the rounding of a + b), and |o ln|o|| for beta "
        "above it (beta is exp(ln_beta) there); gamma_p and gamma_q: |s| * (|a ln x| + x + "
        "|ln Gamma(a + 1)|), s the value that the method computes first (Q when x >= a + 1, P when "
        "x < a + 1 and a >= 1, the function itself when a < 1); beta_inc: |s| * (|a ln x| + "
        "|b ln(1 - x)| + |ln Gamma(a)| + |ln Gamma(b)| + |ln Gamma(a + b)| + |ln a| + "
        "|ln b|), s = I "
        "when x < (a + 1) / (a + b + 2), else 1 - I; an inverse function: the method term of its "
        "forward function at o over |d f / d x|; gamma_sign: scale 1"
        ),
        (
            "# k: forward functions: the smallest power of two >= 4 * (largest error of the float "
            "mirror "
            "of the stated method in this type, tools/oracle/mirror.py, in units of eps * scale), "
            "at least "
            f"{K_FLOOR}; inverse functions: {K_INVERSE} (not measured): {ks}"
        ),
        (
            "# x (route X): scipy.special in float64 ('-': none, or dropped: farther than "
            f"{X_DROP} * scale from o); check |y - x| <= k * eps * scale + |x - o|"
        ),
        (
            "# mono (route P): up or down when the oracle rises or falls strictly over the value "
            "rows of "
            "the group (same function, same arguments before the last one, same sign of the last "
            "one) in "
            "the order of the file; check: no step against it larger than 2 * k * eps * scale"
        ),
        (
            f"# largest difference of routes O and S, in units of the scale: {tab.s_max:.2e}; "
            "value rows "
            f"without a route S value (mpmath's series did not converge): {tab.counts['no_s']}"
        ),
        (
            "# largest error of the float mirror per function (units of eps * scale; arguments): "
            f"{worst}"
        ),
        (
            "# rows not written: |o| below the smallest normal value of the type, or a root of "
            f"beta_inc_inv within 1e-50 of 1: {tab.counts['small']}; "
            f"eps * scale above {DROP} * |o| (the check would be empty): {tab.counts['wide']}; "
            f"x values dropped: {tab.counts['x_dropped']}"
        ),
    ]
    if args.density > 1:
        lines.insert(
            2,
            f"# density: {args.density} (about {args.density} times the grid points of "
            "tests/fixtures/, today's points included; the rules below are unchanged)",
        )
    return lines


def write(tab: Table, args: argparse.Namespace, folder: pathlib.Path) -> tuple[str, int]:
    """Write the fixture file of one type to the folder; return its name and its row count."""
    lines = header(tab, args)
    lines.append("function\ta1\ta2\ta3\terror\to\to_dec\tscale\tk\tx\tmono\tgroup")
    for r in tab.rows:
        a = [*r["args"], *(["-"] * (3 - len(r["args"])))]
        lines.append("\t".join([
            r["function"], *[text(v) for v in a],
            r["error"], text(r["o"]), r["o_dec"], text(r["scale"]),
            str(r["k"]), text(r["x"]), r["mono"], r["group"]]))
    name = "values.tsv" if tab.typ == "f64" else "values_f32.tsv"
    (folder / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    return name, len(tab.rows)


CONST_DOCS = {
    "LN_SQRT_2PI": "ln(sqrt(2 pi)).",
    "SQRT_2PI": "sqrt(2 pi).",
    "LN_PI": "ln(pi).",
    "SQRT_PI": "sqrt(pi).",
    "PI_SQUARED": "pi^2.",
    "EULER_GAMMA": "The Euler-Mascheroni constant gamma.",
    "STIRLING": "B_2k / (2k (2k - 1)), k = 1 to 8: the Stirling series of ln Gamma(x), "
                "sum of STIRLING[k-1] / x^(2k-1).",
    "DIGAMMA_ASYMPTOTIC": "B_2k / (2k), k = 1 to 8: digamma(x) ~ ln x - 1 / (2x) - sum of "
                          "DIGAMMA_ASYMPTOTIC[k-1] / x^(2k).",
    "TRIGAMMA_ASYMPTOTIC": "B_2k, k = 1 to 8: trigamma(x) ~ 1 / x + 1 / (2 x^2) + sum of "
                           "TRIGAMMA_ASYMPTOTIC[k-1] / x^(2k+1).",
    "LN_GAMMA_1P": "(-1)^k zeta(k) / k, k = 2 to 30: ln Gamma(1 + a) = -EULER_GAMMA a + sum of "
                   "LN_GAMMA_1P[k-2] a^k for |a| < 1.",
}


# Constants that no code of the crate uses; the generator leaves them out.
UNUSED_CONSTS = frozenset({"SQRT_PI"})


def write_consts(args: argparse.Namespace) -> None:
    """Write the method constants of the crate to src/generated/consts.rs."""
    c = F.method_constants()
    out = ["//! The method constants of the crate, written by `tools/oracle/gen_fixtures.py` from",
           f"//! mpmath {mp.__version__} at 60 digits ({args.date}). Do not edit:",
           "//! `tests/fixtures/MANIFEST` holds the sha256 of this file. B_2k are the Bernoulli",
           "//! numbers. Each value is the nearest `f64`; `Float::from_f64` gives the `f32` value.",
           ""]
    for name, doc in CONST_DOCS.items():
        if name in UNUSED_CONSTS:
            continue
        v = c[name]
        out.append(f"/// {doc}")
        if isinstance(v, list):
            out.append(f"pub(crate) const {name}: [f64; {len(v)}] = [")
            out += [f"    {float(x)!r}," for x in v]
            out.append("];")
        else:
            out.append(f"pub(crate) const {name}: f64 = {float(v)!r};")
        out.append("")
    (GEN / "consts.rs").write_text(lint_format_constants("\n".join(out)), encoding="utf-8")


def write_manifest(files: list[tuple[str, int]]) -> None:
    """Write tests/fixtures/MANIFEST: the sha256 and the row count of each file."""
    lines = [
        (
            "# sha256 of each fixture file, of the generated constants and of the generator "
            "sources; rows = data rows (0 for a source file). Written by "
            "tools/oracle/gen_fixtures.py; checked by tools/check_fixtures.py."
        ),
    ]
    for rel, rows in files:
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        lines.append(f"{digest}  {rows}  {rel}")
    (FIX / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")
    sync_go_fixtures(ROOT)


def log(s: str) -> None:
    """Print a progress line to standard error."""
    print(s, file=sys.stderr)


def main() -> None:
    """Run the generator."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--procs", type=int, default=6)
    ap.add_argument(
        "--density",
        type=int,
        default=1,
        help="K times the grid points; K > 1 writes only the two fixture files, to --out",
    )
    ap.add_argument("--out", type=pathlib.Path, help="folder of the dense files (K > 1 only)")
    args = ap.parse_args()
    if args.density < 1:
        ap.error("--density must be 1 or more")
    if (args.density > 1) != (args.out is not None):
        ap.error("--out is required with --density above 1 and is not allowed without it")
    folder = FIX
    if args.density > 1:
        folder = args.out.resolve()
        if folder.is_relative_to(FIX.resolve()) or folder.is_relative_to(GEN.resolve()):
            ap.error("--out must not be in tests/fixtures/ or src/generated/")
    folder.mkdir(parents=True, exist_ok=True)
    files = []
    with multiprocessing.Pool(args.procs, initializer=worker_init) as pool:
        for typ in ("f64", "f32"):
            tab = build(typ, pool, log, args.density)
            name, n = write(tab, args, folder)
            files.append((f"tests/fixtures/{name}", n))
            log(f"{name}: {n} rows; worst mirror errors: "
                + ", ".join(f"{k} {v[0]:.1f}" for k, v in sorted(tab.worst.items())))
            log(f"  not written: {tab.counts}; O-S largest {tab.s_max:.2e}")
    if args.density > 1:  # no constants and no MANIFEST: the checked-in files stay
        log("done")
        return
    GEN.mkdir(parents=True, exist_ok=True)
    write_consts(args)
    files += [("src/generated/consts.rs", 0), ("tools/oracle/formulas.py", 0),
              ("tools/oracle/mirror.py", 0), ("tools/oracle/gen_fixtures.py", 0)]
    write_manifest(files)
    log("done")


if __name__ == "__main__":
    main()
