"""Generate reference rows for the chi-square, gamma, Poisson, Student t, F, binomial and
negative binomial functions of src/distributions.rs.

Oracle: mpmath at 50 digits (regularized incomplete gamma and beta by mpmath, quantiles by a
bracketed root solve in log x). Before any row is written, each identity is confirmed against
a direct sum or an mpmath quadrature of the density. Route X is scipy.special (float64).
Shares no code with the crate. Run: python3 tools/oracle/gen_distributions.py --date YYYY-MM-DD
"""

import argparse
import importlib
import itertools
import pathlib
import platform

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
sp = importlib.import_module("scipy.special")

mp.mp.dps = 50
LO, HI = mp.mpf("1e-300"), mp.mpf("1e300")


def safe(f):
    """None when mpmath's series does not converge in its term limit: the row is then dropped."""
    def wrapper(*args):
        try:
            return f(*args)
        except mp.libmp.libhyper.NoConvergence:
            return None
    return wrapper


@safe
def gp(a, x):
    return mp.gammainc(a, 0, x, regularized=True)


@safe
def gq(a, x):
    return mp.gammainc(a, x, mp.inf, regularized=True)


@safe
def ib(a, b, x):
    return mp.betainc(a, b, 0, x, regularized=True)


@safe
def ibc(a, b, x):
    return mp.betainc(a, b, x, 1, regularized=True)


def t_sf(df, t):
    """P(T > t) from the beta integral, t >= 0 side; symmetric below."""
    h = ib(df / 2, mp.mpf(1) / 2, df / (df + t * t))
    if h is None:
        return None
    return h / 2 if t >= 0 else 1 - h / 2


def f_cdf(d1, d2, x):
    return ib(d1 / 2, d2 / 2, d1 * x / (d1 * x + d2))


def f_sf(d1, d2, x):
    return ibc(d1 / 2, d2 / 2, d1 * x / (d1 * x + d2))


def confirm():
    """Identities against the density (quadrature) or a direct sum, 20 digits."""
    m = mp.mpf
    tol = m("1e-20")

    def same(a, b):
        assert abs(a - b) <= tol * max(abs(a), abs(b), m("1e-200")), (a, b)

    for k, x in ((3, m("2.5")), (m("0.7"), m("1.3")), (10, 14)):
        dens = lambda u: u ** (m(k) / 2 - 1) * mp.exp(-u / 2) / (2 ** (m(k) / 2) * mp.gamma(m(k) / 2))
        same(mp.quad(dens, [0, x]), gp(m(k) / 2, m(x) / 2))
    for sh, sc, x in ((2, 3, 4), (m("0.5"), 2, m("1.5"))):
        dens = lambda u: u ** (sh - 1) * mp.exp(-u / sc) / (mp.gamma(sh) * m(sc) ** sh)
        same(mp.quad(dens, [0, x]), gp(m(sh), m(x) / sc))
    for k, lam in ((3, m("2.5")), (10, 7), (0, m("0.3"))):
        direct = sum(mp.exp(-lam) * lam ** j / mp.factorial(j) for j in range(k + 1))
        same(direct, gq(k + 1, lam))
        same(1 - direct, gp(k + 1, lam))
    for df, t in ((1, m("1.7")), (2, m("0.4")), (5, m("2.2")), (m("3.5"), m("1.1"))):
        dens = lambda u: mp.gamma((df + 1) / m(2)) / (mp.sqrt(df * mp.pi) * mp.gamma(df / m(2))) * (1 + u * u / df) ** (-(df + 1) / m(2))
        same(mp.quad(dens, [t, mp.inf]), t_sf(m(df), t))
    for d1, d2, x in ((2, 12, m("3.1")), (9, 90, m("1.9")), (m("3.5"), 4, 2)):
        dens = lambda u: mp.sqrt((d1 * u) ** d1 * d2 ** d2 / (d1 * u + d2) ** (d1 + d2)) / (u * mp.beta(m(d1) / 2, m(d2) / 2))
        same(mp.quad(dens, [0, x]), f_cdf(m(d1), m(d2), m(x)))
    for k, n, p in ((7, 10, m("0.5")), (3, 12, m("0.2")), (0, 5, m("0.9"))):
        direct = sum(mp.binomial(n, j) * p ** j * (1 - p) ** (n - j) for j in range(k + 1, n + 1))
        same(direct, ib(m(k + 1), m(n - k), p))
    for k, r, p in ((2, 3, m("0.5")), (4, 2, m("0.3")), (0, 5, m("0.7"))):
        direct = sum(mp.binomial(j + r - 1, j) * p ** r * (1 - p) ** j for j in range(k + 1))
        same(direct, ib(m(r), m(k + 1), p))


def solve(sf_like, target, decreasing, u0=0.0):
    """Root of log f(e^u) - log target in u: bracket outward from u0, then an Illinois solve."""
    def g(u):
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
        u = mp.findroot(g, (lo, hi), solver="illinois", tol=mp.mpf("1e-45"),
                        maxsteps=2000, verify=False)
    except (ValueError, ZeroDivisionError, mp.libmp.libhyper.NoConvergence):
        return None
    return mp.exp(u)


def fmt(v):
    return "-" if v is None else mp.nstr(v, 30)


def good(v):
    return v is not None and v == v and LO <= abs(v) <= HI


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    options = parser.parse_args()
    confirm()
    m = mp.mpf
    rows = []

    def add(fn, a, b, c, ref, scipy_value, tol):
        """Round the inputs to double first, so oracle and crate see the same numbers."""
        if ref is None or not (ref == 0 or good(ref)):
            return
        sx = "-" if scipy_value is None or scipy_value != scipy_value or scipy_value in (0.0, float("inf"), float("-inf")) else repr(float(scipy_value))
        rows.append((fn, a, b, c, fmt(ref), sx, tol))

    def d(v):
        return float(v)

    ps = [1e-300, 1e-100, 1e-10, 1e-3, 0.1, 0.5, 0.9, 0.975, 1 - 1e-10]
    # chi-square
    for k in (0.1, 1.0, 2.0, 3.5, 10.0, 100.0, 1e3):
        for mult in (1e-3, 0.1, 0.5, 1.0, 1.5, 3.0, 10.0, 40.0, 1e3):
            x = d(k * mult)
            a = m(k) / 2
            add("chi2_cdf", x, k, "-", gp(a, m(x) / 2), sp.chdtr(k, x), "1e-13")
            add("chi2_sf", x, k, "-", gq(a, m(x) / 2), sp.chdtrc(k, x), "1e-13")
        for p in ps:
            a = m(k) / 2
            r = solve(lambda u: gp(a, u / 2), m(p), False, mp.log(k))
            add("chi_square_quantile", p, k, "-", r, sp.chdtri(k, 1 - p) if p < 0.9 else None, "1e-12")
            r = solve(lambda u: gq(a, u / 2), m(p), True, mp.log(k))
            add("chi_square_quantile_upper", p, k, "-", r, sp.chdtri(k, p), "1e-12")
    print('chi2 done', len(rows), flush=True)
    # gamma distribution
    for shape, scale in itertools.product((0.1, 0.5, 1.0, 2.0, 9.5, 100.0), (0.01, 1.0, 3.0, 250.0)):
        for mult in (0.01, 0.3, 1.0, 2.0, 8.0):
            x = d(shape * scale * mult)
            add("gamma_dist_cdf", x, shape, scale, gp(m(shape), m(x) / scale), sp.gdtr(1 / scale, shape, x), "1e-13")
            add("gamma_dist_sf", x, shape, scale, gq(m(shape), m(x) / scale), sp.gdtrc(1 / scale, shape, x), "1e-13")
        for p in (1e-300, 1e-10, 0.5, 1 - 1e-10):
            r = solve(lambda u: gp(m(shape), u / scale), m(p), False, mp.log(shape * scale))
            add("gamma_dist_quantile", p, shape, scale, r, None, "1e-12")
    print('gamma done', len(rows), flush=True)
    # Poisson
    for k in (0, 1, 3, 10, 100, 1000):
        for mult in (0.001, 0.1, 0.5, 1.0, 1.5, 3.0, 10.0, 50.0):
            lam = d(max(k, 1) * mult)
            add("poisson_cdf", k, lam, "-", gq(m(k + 1), m(lam)), sp.pdtr(k, lam), "1e-13")
            add("poisson_sf", k, lam, "-", gp(m(k + 1), m(lam)), sp.pdtrc(k, lam), "1e-13")
    print('poisson done', len(rows), flush=True)
    # Student t
    dfs = (0.1, 0.5, 1.0, 2.0, 3.0, 10.0, 100.0, 1e3)
    for df in dfs:
        for t in (-30.0, -3.0, -0.5, 0.0, 0.5, 2.0, 12.7, 50.0, 1e3):
            add("student_t_sf", t, df, "-", t_sf(m(df), m(t)), sp.stdtr(df, -t), "1e-13")
        for p in ps + [0.025, 0.999, 1e-30]:
            sf = lambda u: t_sf(m(df), u)
            if p == 0.5:
                r = m(0)
            elif p > 0.5:
                r = solve(sf, 1 - m(p), True)
            else:
                r = solve(sf, m(p), True)
                r = None if r is None else -r
            add("student_t_ppf", p, df, "-", r, sp.stdtrit(df, p) if 1e-12 < p < 1 - 1e-12 else None, "1e-12")
    for df in dfs[:6]:
        for conf in (0.5, 0.9, 0.95, 0.99, 0.999999):
            s = (1 - m(conf)) / 2
            r = solve(lambda u: t_sf(m(df), u), s, True)
            add("student_t_two_sided_quantile", conf, df, "-", r, sp.stdtrit(df, (1 + conf) / 2), "1e-12")
    print('t done', len(rows), flush=True)
    # F
    for d1, d2 in itertools.product((0.5, 1.0, 2.0, 9.0, 50.0), (0.5, 2.0, 12.0, 90.0, 1e3)):
        for p in (1e-10, 0.05, 0.5, 0.95, 1 - 1e-10, 1e-300):
            r = solve(lambda u: f_cdf(m(d1), m(d2), u), m(p), False)
            add("f_quantile", p, d1, d2, r, sp.fdtri(d1, d2, p) if 1e-12 < p < 1 - 1e-12 else None, "1e-12")
            r = solve(lambda u: f_sf(m(d1), m(d2), u), m(p), True)
            add("f_quantile_upper", p, d1, d2, r, sp.fdtri(d1, d2, 1 - p) if 1e-12 < p < 1 - 1e-12 else None, "1e-12")
    # binomial survival, negative binomial cdf
    for n in (1, 10, 100, 1000):
        for frac in (0.0, 0.1, 0.5, 0.9, 0.999):
            k = int(n * frac)
            if k >= n:
                continue
            for p in (1e-6, 0.01, 0.3, 0.5, 0.9, 0.999):
                add("binomial_sf", k, n, p, ibc(m(n - k), m(k + 1), 1 - m(p)) if False else ib(m(k + 1), m(n - k), m(p)), sp.bdtrc(k, n, p), "1e-13")
    for k in (0, 1, 5, 50, 1000):
        for r in (0.5, 1.0, 3.0, 10.5, 100.0):
            for p in (0.01, 0.3, 0.5, 0.9, 0.999):
                add("neg_binomial_cdf", k, r, p, ib(m(r), m(k + 1), m(p)), sp.nbdtr(k, r, p), "1e-13")
    errors = [
        ("chi2_cdf", "1 0 -", "k"), ("chi2_cdf", "-1 2 -", "x"), ("chi2_sf", "1 -3 -", "k"),
        ("chi2_sf", "nan 2 -", "x"), ("chi_square_quantile", "0.5 0 -", "k"),
        ("chi_square_quantile", "1.5 2 -", "p"), ("chi_square_quantile_upper", "0.5 -1 -", "k"),
        ("chi_square_quantile_upper", "-0.1 2 -", "q"), ("gamma_dist_cdf", "1 0 1", "shape"),
        ("gamma_dist_cdf", "1 1 0", "scale"), ("gamma_dist_cdf", "-1 1 1", "x"),
        ("gamma_dist_sf", "1 -1 1", "shape"), ("gamma_dist_quantile", "2 1 1", "p"),
        ("gamma_dist_quantile", "0.5 1 -2", "scale"), ("poisson_cdf", "-1 2 -", "k"),
        ("poisson_cdf", "1.5 2 -", "k"), ("poisson_cdf", "1 -2 -", "mean"),
        ("poisson_sf", "-1 2 -", "k"), ("poisson_sf", "1 inf -", "mean"),
        ("student_t_sf", "1 0 -", "df"), ("student_t_sf", "inf 3 -", "t"),
        ("student_t_ppf", "0.5 0 -", "df"), ("student_t_ppf", "1.5 3 -", "p"),
        ("student_t_two_sided_quantile", "0.9 -1 -", "df"),
        ("student_t_two_sided_quantile", "1.5 3 -", "confidence"),
        ("f_quantile", "0.5 0 3", "d1"), ("f_quantile", "0.5 3 -1", "d2"),
        ("f_quantile", "-0.5 3 3", "p"), ("f_quantile_upper", "0.5 -2 3", "d1"),
        ("f_quantile_upper", "0.5 2 0", "d2"), ("f_quantile_upper", "1.5 2 3", "q"),
        ("binomial_sf", "0.5 10 0.5", "k"), ("binomial_sf", "1 -10 0.5", "n"),
        ("binomial_sf", "1 10 1.5", "p"), ("neg_binomial_cdf", "-1 3 0.5", "k"),
        ("neg_binomial_cdf", "1 0 0.5", "r"), ("neg_binomial_cdf", "1 3 -0.1", "p"),
    ]
    out = [f"{fn}\t{a!r}\t{b!r}\t{c!r}\t{o}\t{s}\t{t}\t-".replace("'", "") for fn, a, b, c, o, s, t in rows]
    out += [f"{fn}\t" + "\t".join(args.split()) + f"\t-\t-\t-\tInvalidInput_{name}" for fn, args, name in errors]
    header = (
        f"# generator: tools/oracle/gen_distributions.py version 1, date {options.date}\n"
        f"# Python {platform.python_version()}, mpmath {mp.__version__}, scipy {scipy.__version__}; 50 digits\n"
        "# O: mpmath regularized incomplete gamma/beta, quantiles by bracketed root solve; "
        "X: scipy.special float64 ('-' where scipy has no usable value)\n"
        "# identities confirmed against quadrature of the density or a direct sum before writing\n"
        "function\ta\tb\tc\toracle\tscipy\ttol_rel\terror\n"
    )
    root = pathlib.Path(__file__).resolve().parents[2]
    (root / "tests" / "data" / "distributions.tsv").write_text(header + "\n".join(out) + "\n")
    counts = {}
    for r in rows:
        counts[r[0]] = counts.get(r[0], 0) + 1
    print(counts)


if __name__ == "__main__":
    main()
