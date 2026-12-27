"""Reference derivatives for the part 2 uncertain forms (incomplete beta, expint).

Imported by tools/oracle/uncertain_reference.py. Every function here is written from its
defining formula with mpmath; none uses the Rust code. A row holds `a|b|...` for the inputs and
`d1|d2|...` for the partial derivatives, with `-` for an input that is a whole number and stays
exact (the order n of expint_en; k and n of binomial_cdf).
"""

from collections.abc import Callable

from mpmath import mp, mpf


def beta_inc(a: mpf, b: mpf, x: mpf) -> mpf:
    """Regularized incomplete beta."""
    return mp.betainc(a, b, 0, x, regularized=True)


def beta_inc_c(a: mpf, b: mpf, x: mpf) -> mpf:
    """Complement of the regularized incomplete beta."""
    return 1 - beta_inc(a, b, x)


def student_t_cdf(df: mpf, t: mpf) -> mpf:
    """Student t distribution function from its hypergeometric series."""
    ratio = mp.gamma((df + 1) / 2) / (mp.sqrt(mp.pi * df) * mp.gamma(df / 2))
    return mpf(1) / 2 + t * ratio * mp.hyp2f1(mpf(1) / 2, (df + 1) / 2, mpf(3) / 2, -t * t / df)


def f_cdf(d1: mpf, d2: mpf, x: mpf) -> mpf:
    """F distribution function."""
    return beta_inc(d1 / 2, d2 / 2, d1 * x / (d1 * x + d2))


def f_sf(d1: mpf, d2: mpf, x: mpf) -> mpf:
    """F survival function."""
    return 1 - f_cdf(d1, d2, x)


def beta_inc_inv(a: mpf, b: mpf, p: mpf) -> mpf:
    """Solve I_x(a, b) = p for x."""
    return mp.findroot(
        lambda x: beta_inc(a, b, x) - p,
        (mpf("0.001"), mpf("0.999")),
        solver="anderson",
        tol=mpf(10) ** (-55),
    )


def binomial_cdf(k: mpf, n: mpf, p: mpf) -> mpf:
    """Binomial distribution function as an explicit sum."""
    return mp.fsum(mp.binomial(n, i) * p**i * (1 - p) ** (n - i) for i in range(int(k) + 1))


def expint_en(n: mpf, x: mpf) -> mpf:
    """Generalized exponential integral E_n(x)."""
    return mp.expint(n, x)


# name: (function, points, indexes of the inputs that carry a derivative)
Spec = tuple[Callable[..., mpf], list[tuple[float, ...]], tuple[int, ...]]

SHAPES = [
    (2.5, 3.5, 0.3),
    (2.5, 3.5, 0.8),
    (0.5, 0.5, 0.2),
    (10.0, 3.0, 0.7),
    (1.5, 20.0, 0.1),
    (30.0, 40.0, 0.4),
]
FPTS = [(4.0, 6.0, 2.0), (3.0, 7.0, 0.5), (10.0, 3.0, 1.7), (2.5, 20.0, 4.0), (8.0, 8.0, 0.6)]

SPECS: dict[str, Spec] = {
    "beta_inc": (beta_inc, SHAPES, (0, 1, 2)),
    "beta_inc_c": (beta_inc_c, SHAPES, (0, 1, 2)),
    "student_t_cdf": (
        student_t_cdf,
        [(5.0, 1.3), (2.5, -0.7), (10.0, 3.0), (1.5, -4.0), (30.0, 0.2)],
        (0, 1),
    ),
    "f_cdf": (f_cdf, FPTS, (0, 1, 2)),
    "f_sf": (f_sf, FPTS, (0, 1, 2)),
    "binomial_cdf": (
        binomial_cdf,
        [(3.0, 10.0, 0.3), (0.0, 5.0, 0.5), (7.0, 20.0, 0.45), (2.0, 4.0, 0.8)],
        (2,),
    ),
    "beta_inc_inv": (
        beta_inc_inv,
        [(2.5, 3.5, 0.3), (0.5, 0.5, 0.7), (10.0, 3.0, 0.2), (1.5, 20.0, 0.9), (30.0, 40.0, 0.5)],
        (0, 1, 2),
    ),
    "expint_en": (expint_en, [(0.0, 1.5), (1.0, 0.5), (2.0, 3.0), (5.0, 0.8), (10.0, 12.0)], (1,)),
}


def rows_for(specs: dict[str, Spec], no_propagate: frozenset[str] = frozenset()) -> list[str]:
    """Return the tsv rows of the given specs; no_propagate names lack a _propagate call."""
    out = []
    for name, (f, points, live) in specs.items():
        for pt in points:
            args = [mpf(repr(v)) for v in pt]
            value = mp.nstr(f(*args), 40)
            derivs = []
            for i in range(len(pt)):
                if i not in live:
                    derivs.append("-")
                    continue
                order = tuple(1 if j == i else 0 for j in range(len(pt)))
                derivs.append(mp.nstr(mp.diff(f, tuple(args), order), 40))
            x = "|".join(repr(v) for v in pt)
            d = "|".join(derivs)
            forms = (name, name + "_u", name + "_propagate")
            if name in no_propagate:
                forms = forms[:2]
            out.extend(f"{form}\t{x}\t{value}\t{d}" for form in forms)
    return out


def rows() -> list[str]:
    """Return the tsv rows of part 2."""
    return rows_for(SPECS)
