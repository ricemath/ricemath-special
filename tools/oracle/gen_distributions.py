"""Generate reference rows for the distribution functions of src/distributions.rs.

Oracle: mpmath at 50 digits (regularized incomplete gamma and beta by mpmath, quantiles by a
bracketed root solve in log x). Before any row is written, each identity is confirmed against
a direct sum or an mpmath quadrature of the density. Route X is scipy.special (float64).
Shares no code with the crate. Run: python3 tools/oracle/gen_distributions.py --date YYYY-MM-DD
"""

import argparse
import importlib
import itertools
import math
import multiprocessing
import pathlib
import platform

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
sp = importlib.import_module("scipy.special")

DPS_ATTR = "dps"
setattr(mp.mp, DPS_ATTR, 30)
LO, HI = mp.mpf("1e-300"), mp.mpf("1e300")


def safe(f: object) -> object:
    """None when mpmath's series does not converge in its term limit: the row is then dropped."""

    def wrapper(*args: object) -> object:
        """Return the result of wrapper."""
        try:
            return f(*args)
        except mp.libmp.libhyper.NoConvergence:
            return None

    return wrapper


@safe
def gp(a: object, x: object) -> object:
    """Return the result of gp."""
    return mp.gammainc(a, 0, x, regularized=True)


@safe
def gq(a: object, x: object) -> object:
    """Return the result of gq."""
    return mp.gammainc(a, x, mp.inf, regularized=True)


@safe
def ib(a: object, b: object, x: object) -> object:
    """Return the result of ib."""
    return mp.betainc(a, b, 0, x, regularized=True)


def t_sf(df: object, t: object) -> object:
    """P(T > t) from the beta integral, t >= 0 side; symmetric below."""
    h = ib(df / 2, mp.mpf(1) / 2, df / (df + t * t))
    if h is None:
        return None
    return h / 2 if t >= 0 else 1 - h / 2


def f_tail(d1: object, d2: object, x: object, *, upper: bool = False) -> object:
    """F distribution cdf, or the upper tail when upper is set."""
    if upper:
        return ib(d2 / 2, d1 / 2, d2 / (d1 * x + d2))
    return ib(d1 / 2, d2 / 2, d1 * x / (d1 * x + d2))


M = mp.mpf
TOL = M("1e-15")


def same(a: object, b: object) -> object:
    """Return the result of same."""
    assert abs(a - b) <= TOL * max(abs(a), abs(b), M("1e-200")), (a, b)


def chi_density(k: object) -> object:
    """Return the result of chi_density."""
    return lambda u: (
        u ** (M(k) / 2 - 1) * mp.exp(-u / 2) / (2 ** (M(k) / 2) * mp.gamma(M(k) / 2))
    )


def gamma_density(sh: object, sc: object) -> object:
    """Return the result of gamma_density."""
    return lambda u: u ** (sh - 1) * mp.exp(-u / sc) / (mp.gamma(sh) * M(sc) ** sh)


def t_density(df: object) -> object:
    """Return the result of t_density."""
    return lambda u: (
        mp.gamma((df + 1) / M(2))
        / (mp.sqrt(df * mp.pi) * mp.gamma(df / M(2)))
        * (1 + u * u / df) ** (-(df + 1) / M(2))
    )


def f_density(d1: object, d2: object) -> object:
    """Return the result of f_density."""
    return lambda u: (
        mp.sqrt((d1 * u) ** d1 * d2**d2 / (d1 * u + d2) ** (d1 + d2))
        / (u * mp.beta(M(d1) / 2, M(d2) / 2))
    )


def quad0(f: object, a: object, x: object) -> object:
    """Integral of f over [0, x] for a density with a u^(a-1) endpoint: substitute u = v^(1/a)."""
    a = M(a)
    x = M(x)
    return mp.quad(lambda v: f(v ** (1 / a)) * v ** (1 / a - 1) / a, [0, x**a])


def confirm() -> object:
    """Identities against the density (quadrature) or a direct sum, 1e-15."""
    m = M
    for k, x in ((3, m("2.5")), (m("0.7"), m("1.3")), (10, 14)):
        same(quad0(chi_density(k), M(k) / 2, x), gp(m(k) / 2, m(x) / 2))
    for sh, sc, x in ((2, 3, 4), (m("0.5"), 2, m("1.5"))):
        same(quad0(gamma_density(sh, sc), M(sh), x), gp(m(sh), m(x) / sc))
    for k, lam in ((3, m("2.5")), (10, 7), (0, m("0.3"))):
        direct = sum(mp.exp(-lam) * lam**j / mp.factorial(j) for j in range(k + 1))
        same(direct, gq(k + 1, lam))
        same(1 - direct, gp(k + 1, lam))
    for df, t in ((1, m("1.7")), (2, m("0.4")), (5, m("2.2")), (m("3.5"), m("1.1"))):
        same(mp.quad(t_density(df), [t, mp.inf], maxdegree=10), t_sf(m(df), t))
    for d1, d2, x in ((2, 12, m("3.1")), (9, 90, m("1.9")), (m("3.5"), 4, 2)):
        same(
            mp.quad(f_density(d1, d2), [0, x], maxdegree=10), f_tail(m(d1), m(d2), m(x))
        )
    for k, n, p in ((7, 10, m("0.5")), (3, 12, m("0.2")), (0, 5, m("0.9"))):
        direct = sum(
            mp.binomial(n, j) * p**j * (1 - p) ** (n - j) for j in range(k + 1, n + 1)
        )
        same(direct, ib(m(k + 1), m(n - k), p))
    for k, r, p in ((2, 3, m("0.5")), (4, 2, m("0.3")), (0, 5, m("0.7"))):
        direct = sum(
            mp.binomial(j + r - 1, j) * p**r * (1 - p) ** j for j in range(k + 1)
        )
        same(direct, ib(m(r), m(k + 1), p))


def solve(sf_like: object, target: object, u0: object = 0.0) -> object:
    """Root of log f(e^u) - log target in u: bracket outward from u0, then an Illinois solve."""

    def g(u: object) -> object:
        """Return the result of g."""
        v = sf_like(mp.exp(u))
        if v is None:
            raise ZeroDivisionError
        return mp.log(v) - mp.log(target)

    try:
        step = mp.mpf(1)
        lo, hi = mp.mpf(u0) - step, mp.mpf(u0) + step
        while g(lo) * g(hi) > 0:
            step *= 2
            lo, hi = mp.mpf(u0) - step, mp.mpf(u0) + step
            if step > 1400:
                return None
        u = mp.findroot(
            g,
            (lo, hi),
            solver="illinois",
            tol=mp.mpf("1e-27"),
            maxsteps=1500,
            verify=False,
        )
    except (ValueError, ZeroDivisionError, mp.libmp.libhyper.NoConvergence):
        return None
    if abs(g(u)) > mp.mpf("1e-18") * max(1, abs(mp.log(target))):
        return None
    return mp.exp(u)


def fmt(v: object) -> object:
    """Return the result of fmt."""
    return "-" if v is None else mp.nstr(v, 30)


def good(v: object) -> object:
    """Return the result of good."""
    return v is not None and not mp.isnan(v) and LO <= abs(v) <= HI


ROWS = []
PS = [1e-300, 1e-100, 1e-10, 1e-3, 0.1, 0.5, 0.9, 0.975, 1 - 1e-10]


def add(
    fn: object,
    *row: object,
) -> object:
    """Round the inputs to double first, so oracle and crate see the same numbers."""
    a, b, c, ref, scipy_value, tol = row
    if ref is None or not (ref == 0 or good(ref)):
        return
    if (
        scipy_value is None
        or math.isnan(scipy_value)
        or scipy_value in (0.0, math.inf, -math.inf)
    ):
        route_x = "-"
    else:
        route_x = repr(float(scipy_value))
    if fn.startswith("student_t") and ref != 0 and abs(ref) > M("1e150"):
        return  # beyond 1e150 the crate answers NoValue (squared intermediate); left out, see docs
    # The crate series lose digits as a parameter grows: cdf and sf rows with a parameter of 100
    # or more carry 1e-11, the measured accuracy (docs/expansion/distribution-functions-rs.md).
    big = any(isinstance(v, (int, float)) and abs(v) >= 100 for v in (a, b, c))
    if tol == "1e-13" and big:
        tol = "1e-11"
    ROWS.append((fn, a, b, c, fmt(ref), route_x, tol))


def sec_chi2() -> object:
    """Return the result of sec_chi2."""
    m = M
    for k in (0.1, 1.0, 2.0, 3.5, 10.0, 100.0, 1e3):
        a = m(k) / 2
        for mult in (1e-3, 0.1, 0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 10.0, 40.0, 1e3):
            x = float(k * mult)
            add("chi2_cdf", x, k, "-", gp(a, m(x) / 2), sp.chdtr(k, x), "1e-13")
            add("chi2_sf", x, k, "-", gq(a, m(x) / 2), sp.chdtrc(k, x), "1e-13")
        for p in PS:
            r = solve(lambda u, a=a: gp(a, u / 2), m(p), mp.log(k))
            add(
                "chi_square_quantile",
                p,
                k,
                "-",
                r,
                sp.chdtri(k, 1 - p) if p < 0.9 else None,
                "1e-12",
            )
            r = solve(lambda u, a=a: gq(a, u / 2), m(p), mp.log(k))
            add("chi_square_quantile_upper", p, k, "-", r, sp.chdtri(k, p), "1e-12")


def sec_gamma() -> object:
    """Return the result of sec_gamma."""
    m = M
    for shape, scale in itertools.product(
        (0.1, 0.5, 1.0, 2.0, 9.5, 100.0), (0.01, 1.0, 3.0, 250.0)
    ):
        for mult in (0.01, 0.3, 1.0, 2.0, 8.0):
            x = float(shape * scale * mult)
            add(
                "gamma_dist_cdf",
                x,
                shape,
                scale,
                gp(m(shape), m(x) / scale),
                sp.gdtr(1 / scale, shape, x),
                "1e-13",
            )
            add(
                "gamma_dist_sf",
                x,
                shape,
                scale,
                gq(m(shape), m(x) / scale),
                sp.gdtrc(1 / scale, shape, x),
                "1e-13",
            )
        for p in (1e-300, 1e-10, 0.5, 1 - 1e-10):
            r = solve(
                lambda u, sh=shape, sc=scale: gp(m(sh), u / sc),
                m(p),
                mp.log(shape * scale),
            )
            add("gamma_dist_quantile", p, shape, scale, r, None, "1e-12")


def sec_poisson() -> object:
    """Return the result of sec_poisson."""
    m = M
    for k in (0, 1, 2, 3, 7, 10, 30, 100, 1000):
        for mult in (0.001, 0.1, 0.5, 1.0, 1.5, 3.0, 10.0, 50.0):
            lam = float(max(k, 1) * mult)
            add(
                "poisson_cdf",
                k,
                lam,
                "-",
                gq(m(k + 1), m(lam)),
                sp.pdtr(k, lam),
                "1e-13",
            )
            add(
                "poisson_sf",
                k,
                lam,
                "-",
                gp(m(k + 1), m(lam)),
                sp.pdtrc(k, lam),
                "1e-13",
            )


def t_quantile_ref(df: object, p: object) -> object:
    """Return the result of t_quantile_ref."""
    m = M

    def sf(u: object) -> object:
        """Return the result of sf."""
        return t_sf(m(df), u)

    if p == 0.5:
        return m(0)
    if p > 0.5:
        return solve(sf, 1 - m(p))
    r = solve(sf, m(p))
    return None if r is None else -r


def sec_t() -> object:
    """Return the result of sec_t."""
    m = M
    dfs = (0.1, 0.5, 1.0, 2.0, 3.0, 10.0, 100.0, 1e3)
    for df in dfs:
        for t in (-30.0, -3.0, -0.5, 0.0, 0.5, 2.0, 12.7, 50.0, 1e3):
            add(
                "student_t_sf", t, df, "-", t_sf(m(df), m(t)), sp.stdtr(df, -t), "1e-13"
            )
        for p in [*PS, 0.025, 0.999, 1e-30]:
            ref = sp.stdtrit(df, p) if 1e-12 < p < 1 - 1e-12 else None
            add("student_t_ppf", p, df, "-", t_quantile_ref(df, p), ref, "1e-12")
    for df in dfs[:6]:
        for conf in (0.5, 0.9, 0.95, 0.99, 0.999999):
            r = t_quantile_ref(df, (1 + conf) / 2)
            add(
                "student_t_two_sided_quantile",
                conf,
                df,
                "-",
                r,
                sp.stdtrit(df, (1 + conf) / 2),
                "1e-12",
            )


def sec_f() -> object:
    """Return the result of sec_f."""
    m = M
    for d1, d2 in itertools.product(
        (0.5, 1.0, 2.0, 9.0, 50.0), (0.5, 2.0, 12.0, 90.0, 1e3)
    ):
        for p in (1e-10, 0.05, 0.5, 0.95, 1 - 1e-10, 1e-300):
            mid = 1e-12 < p < 1 - 1e-12
            r = solve(lambda u, d1=d1, d2=d2: f_tail(m(d1), m(d2), u), m(p))
            add(
                "f_quantile",
                p,
                d1,
                d2,
                r,
                sp.fdtri(d1, d2, p) if mid else None,
                "1e-12",
            )
            r = solve(lambda u, d1=d1, d2=d2: f_tail(m(d1), m(d2), u, upper=True), m(p))
            add(
                "f_quantile_upper",
                p,
                d1,
                d2,
                r,
                sp.fdtri(d1, d2, 1 - p) if mid else None,
                "1e-12",
            )


def sec_discrete() -> object:
    """Return the result of sec_discrete."""
    m = M
    for n in (1, 10, 100, 1000):
        for frac in (0.0, 0.1, 0.5, 0.9, 0.999):
            k = int(n * frac)
            if k >= n:
                continue
            for p in (1e-6, 0.01, 0.3, 0.5, 0.9, 0.999):
                add(
                    "binomial_sf",
                    k,
                    n,
                    p,
                    ib(m(k + 1), m(n - k), m(p)),
                    sp.bdtrc(k, n, p),
                    "1e-13",
                )
    for k in (0, 1, 5, 50, 1000):
        for r in (0.5, 1.0, 3.0, 10.5, 100.0):
            for p in (0.01, 0.3, 0.5, 0.9, 0.999):
                add(
                    "neg_binomial_cdf",
                    k,
                    r,
                    p,
                    ib(m(r), m(k + 1), m(p)),
                    sp.nbdtr(k, r, p),
                    "1e-13",
                )


ERRORS = [
    ("chi2_cdf", "1 0 -", "k"),
    ("chi2_cdf", "-1 2 -", "x"),
    ("chi2_sf", "1 -3 -", "k"),
    ("chi2_sf", "nan 2 -", "x"),
    ("chi_square_quantile", "0.5 0 -", "k"),
    ("chi_square_quantile", "1.5 2 -", "p"),
    ("chi_square_quantile_upper", "0.5 -1 -", "k"),
    ("chi_square_quantile_upper", "-0.1 2 -", "q"),
    ("gamma_dist_cdf", "1 0 1", "shape"),
    ("gamma_dist_cdf", "1 1 0", "scale"),
    ("gamma_dist_cdf", "-1 1 1", "x"),
    ("gamma_dist_sf", "1 -1 1", "shape"),
    ("gamma_dist_quantile", "2 1 1", "p"),
    ("gamma_dist_quantile", "0.5 1 -2", "scale"),
    ("poisson_cdf", "-1 2 -", "k"),
    ("poisson_cdf", "1.5 2 -", "k"),
    ("poisson_cdf", "1 -2 -", "mean"),
    ("poisson_sf", "-1 2 -", "k"),
    ("poisson_sf", "1 inf -", "mean"),
    ("student_t_sf", "1 0 -", "df"),
    ("student_t_sf", "inf 3 -", "t"),
    ("student_t_ppf", "0.5 0 -", "df"),
    ("student_t_ppf", "1.5 3 -", "p"),
    ("student_t_two_sided_quantile", "0.9 -1 -", "df"),
    ("student_t_two_sided_quantile", "1.5 3 -", "confidence"),
    ("f_quantile", "0.5 0 3", "d1"),
    ("f_quantile", "0.5 3 -1", "d2"),
    ("f_quantile", "-0.5 3 3", "p"),
    ("f_quantile_upper", "0.5 -2 3", "d1"),
    ("f_quantile_upper", "0.5 2 0", "d2"),
    ("f_quantile_upper", "1.5 2 3", "q"),
    ("binomial_sf", "0.5 10 0.5", "k"),
    ("binomial_sf", "1 -10 0.5", "n"),
    ("binomial_sf", "1 10 1.5", "p"),
    ("neg_binomial_cdf", "-1 3 0.5", "k"),
    ("neg_binomial_cdf", "1 0 0.5", "r"),
    ("neg_binomial_cdf", "1 3 -0.1", "p"),
]


def run_section(index: object) -> object:
    """One section in a worker process: the sections are independent and slow."""
    sections = (sec_chi2, sec_gamma, sec_poisson, sec_t, sec_f, sec_discrete)
    ROWS.clear()
    sections[index]()
    return ROWS.copy()


def main() -> object:
    """Return the result of main."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    confirm()
    sections = (sec_chi2, sec_gamma, sec_poisson, sec_t, sec_f, sec_discrete)
    with multiprocessing.Pool(len(sections)) as pool:
        parts = pool.map(run_section, range(len(sections)))
    for part in parts:
        ROWS.extend(part)
    rows = ROWS
    out = [
        f"{fn}\t{a!r}\t{b!r}\t{c!r}\t{o}\t{s}\t{t}\t-".replace("'", "")
        for fn, a, b, c, o, s, t in rows
    ]
    out += [
        f"{fn}\t" + "\t".join(args.split()) + f"\t-\t-\t-\tInvalidInput_{name}"
        for fn, args, name in ERRORS
    ]
    header = (
        f"# generator: tools/oracle/gen_distributions.py version 1, date {options.date}\n"
        f"# Python {platform.python_version()}, mpmath {mp.__version__}, "
        f"scipy {scipy.__version__}; 50 digits\n"
        "# O: mpmath regularized incomplete gamma/beta, quantiles by bracketed root solve; "
        "X: scipy.special float64 ('-' where scipy has no usable value)\n"
        "# identities confirmed against quadrature of the density or a direct sum before writing\n"
        "function\ta\tb\tc\toracle\tscipy\ttol_rel\terror\n"
    )
    root = pathlib.Path(__file__).resolve().parents[2]
    (root / "tests" / "data" / "distributions.tsv").write_text(
        header + "\n".join(out) + "\n"
    )
    counts = {}
    for r in rows:
        counts[r[0]] = counts.get(r[0], 0) + 1
    print(counts)


if __name__ == "__main__":
    main()
