"""The oracle of ricemath-special: route O, route S, route X and the scale of each row.

Route O: mpmath at 60 significant digits (more where a difference or a complement needs it).
Route S: a second calculation in mpmath that uses a different formula or an identity; the
generator stops when routes O and S differ. Route X: scipy.special in float64 (a coarse check).

No function here calls the code under test. Each oracle function returns an mpf, or None when the
function has no value at a valid input (a pole, a limit such as erf_inv(1), or a result whose
magnitude is above the largest finite value of the type; the generator decides the last one).
"""

from __future__ import annotations

import math
from typing import TYPE_CHECKING, Literal

if TYPE_CHECKING:
    from collections.abc import Callable

import mpmath as mp
import scipy.special as sc

# Accept binary floats and working-precision values without converting at call boundaries.
Real = float | mp.mpf

DPS = 60
mp.mp.dps = DPS

# The method constants of the crate (written to src/generated/consts.rs by the generator).
N_STIRLING = 8
N_LN_GAMMA_1P = 30


def bernoulli(n: int) -> mp.mpf:
    """Return the nth Bernoulli number at the working precision."""
    return mp.bernoulli(n)


def method_constants() -> dict[str, mp.mpf | list[mp.mpf]]:
    """Name -> mpf or list of mpf. The doc of each constant is in gen_fixtures.py."""
    c = {}
    c["LN_SQRT_2PI"] = mp.log(2 * mp.pi) / 2
    c["SQRT_2PI"] = mp.sqrt(2 * mp.pi)
    c["LN_PI"] = mp.log(mp.pi)
    c["SQRT_PI"] = mp.sqrt(mp.pi)
    c["PI_SQUARED"] = mp.pi ** 2
    c["EULER_GAMMA"] = mp.euler
    c["STIRLING"] = [bernoulli(2 * k) / (2 * k * (2 * k - 1)) for k in range(1, N_STIRLING + 1)]
    c["DIGAMMA_ASYMPTOTIC"] = [bernoulli(2 * k) / (2 * k) for k in range(1, N_STIRLING + 1)]
    c["TRIGAMMA_ASYMPTOTIC"] = [bernoulli(2 * k) for k in range(1, N_STIRLING + 1)]
    c["LN_GAMMA_1P"] = [(-1) ** k * mp.zeta(k) / k for k in range(2, N_LN_GAMMA_1P + 1)]
    return c


def m(v: Real) -> mp.mpf:
    """Return the exact value of a binary float as an mpf."""
    return mp.mpf(v)


def is_pole(x: Real) -> bool:
    """Return whether x is a nonpositive integer."""
    return x <= 0 and float(x).is_integer()


def lgamma_abs(x: Real) -> mp.mpf:
    """Evaluate ln |Gamma(x)| at the working precision."""
    if x > 0:
        return mp.loggamma(x)
    return mp.re(mp.loggamma(x))


def extra(*vals: Real) -> int:
    """Choose working digits for terms the size of ln|Gamma| of the values."""
    big = max([abs(v) for v in vals] + [1])
    return DPS + 20 + int(mp.log10(big + 1))


def cfrac_lentz(
    b0: Real, terms: Callable[[int], tuple[mp.mpf, mp.mpf]], tol: Real, maxit: int = 10**6,
) -> mp.mpf:
    """b0 + a1/(b1 + a2/(b2 + ...)) by the modified Lentz rule in mpmath; terms(j) -> (a_j, b_j)."""
    tiny = mp.mpf(10) ** (-3 * mp.mp.dps)
    f = b0 if b0 != 0 else tiny
    c, d = f, mp.mpf(0)
    for j in range(1, maxit):
        a, b = terms(j)
        d = b + a * d
        d = tiny if d == 0 else d
        c = b + a / c
        c = tiny if c == 0 else c
        d = 1 / d
        delta = c * d
        f *= delta
        if abs(delta - 1) < tol:
            return f
    message = "continued fraction did not converge"
    raise ArithmeticError(message)


# ---------------------------------------------------------------- gamma family (one argument)

def o_gamma(x: Real) -> mp.mpf | None:
    """Evaluate Gamma for route O."""
    if is_pole(x):
        return None
    with mp.workdps(extra(x)):
        return +mp.gamma(m(x))


def s_gamma(x: Real) -> mp.mpf:
    """Recurrence Gamma(x) = Gamma(x + 1) / x, or the reflection for x < 1/2."""
    with mp.workdps(extra(x) + 20):
        x = m(x)
        if x < 0.5:
            return mp.pi / (mp.sinpi(x) * mp.gamma(1 - x))
        return mp.gamma(x + 1) / x


def o_ln_gamma(x: Real) -> mp.mpf | None:
    """Evaluate ln |Gamma| for route O."""
    if is_pole(x):
        return None
    with mp.workdps(extra(x)):
        return +lgamma_abs(m(x))


def s_ln_gamma(x: Real) -> mp.mpf:
    """Evaluate ln |Gamma| independently for route S."""
    with mp.workdps(extra(x) + 20):
        x = m(x)
        if x < 0.5:
            return mp.log(mp.pi) - mp.log(abs(mp.sinpi(x))) - mp.loggamma(1 - x)
        return mp.loggamma(x + 1) - mp.log(x)


def o_gamma_sign(x: Real) -> mp.mpf | None:
    """Evaluate the sign of Gamma for route O."""
    if is_pole(x):
        return None
    if x > 0:
        return mp.mpf(1)
    with mp.workdps(extra(x)):
        return mp.sign(mp.gamma(m(x)))


def s_gamma_sign(x: Real) -> mp.mpf:
    """Evaluate the sign of Gamma independently for route S."""
    if x > 0:
        return mp.mpf(1)
    with mp.workdps(extra(x)):
        return mp.sign(mp.sinpi(m(x)))


def o_digamma(x: Real) -> mp.mpf | None:
    """Evaluate digamma for route O."""
    if is_pole(x):
        return None
    with mp.workdps(extra(x)):
        return +mp.digamma(m(x))


def s_digamma(x: Real) -> mp.mpf:
    """Evaluate digamma independently for route S."""
    with mp.workdps(extra(x) + 20):
        x = m(x)
        if x < 0.5:
            return mp.digamma(1 - x) - mp.pi * mp.cospi(x) / mp.sinpi(x)
        return mp.digamma(x + 1) - 1 / x


def o_trigamma(x: Real) -> mp.mpf | None:
    """Evaluate trigamma for route O."""
    if is_pole(x):
        return None
    with mp.workdps(extra(x)):
        return +mp.psi(1, m(x))


def s_trigamma(x: Real) -> mp.mpf:
    """Evaluate trigamma independently for route S."""
    with mp.workdps(extra(x) + 20):
        x = m(x)
        if x < 0.5:
            return -mp.psi(1, 1 - x) + mp.pi ** 2 / mp.sinpi(x) ** 2
        return mp.psi(1, x + 1) + 1 / (x * x)


# Condition terms: the sum over the arguments u of |u * d o / d u|.
def c_gamma(x: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for Gamma."""
    return abs(m(x) * o * mp.digamma(m(x)))


def c_ln_gamma(x: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for ln |Gamma|."""
    del o  # Retain the shared callback signature.
    return abs(m(x) * mp.digamma(m(x)))


def c_digamma(x: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for digamma."""
    del o  # Retain the shared callback signature.
    return abs(m(x) * mp.psi(1, m(x)))


def c_trigamma(x: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for trigamma."""
    del o  # Retain the shared callback signature.
    return abs(m(x) * mp.psi(2, m(x)))


# ---------------------------------------------------------------- beta, gamma ratio, Pochhammer

def o_beta(a: Real, b: Real) -> mp.mpf:
    """Evaluate beta for route O."""
    with mp.workdps(extra(a, b)):
        return +mp.beta(m(a), m(b))


def s_beta(a: Real, b: Real) -> mp.mpf:
    """Evaluate beta independently for route S."""
    with mp.workdps(extra(a, b) + 20):
        a, b = m(a), m(b)
        return mp.exp(mp.loggamma(a) + mp.loggamma(b) - mp.loggamma(a + b))


def o_ln_beta(a: Real, b: Real) -> mp.mpf:
    """Evaluate ln beta for route O."""
    with mp.workdps(extra(a, b) + 20):
        return mp.log(mp.beta(m(a), m(b)))


def s_ln_beta(a: Real, b: Real) -> mp.mpf:
    """Evaluate ln beta independently for route S."""
    with mp.workdps(extra(a, b) + 20):
        a, b = m(a), m(b)
        return mp.loggamma(a) + mp.loggamma(b) - mp.loggamma(a + b)


def c_beta(a: Real, b: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for beta."""
    a, b = m(a), m(b)
    d = mp.digamma(a + b)
    return abs(o) * (abs(a * (mp.digamma(a) - d)) + abs(b * (mp.digamma(b) - d)))


def c_ln_beta(a: Real, b: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for ln beta."""
    del o  # Retain the shared callback signature.
    a, b = m(a), m(b)
    d = mp.digamma(a + b)
    return abs(a * (mp.digamma(a) - d)) + abs(b * (mp.digamma(b) - d))


def o_gamma_ratio(a: Real, b: Real) -> mp.mpf:
    """Evaluate the gamma ratio for route O."""
    with mp.workdps(extra(a, b)):
        return mp.gammaprod([m(a)], [m(b)])


def s_gamma_ratio(a: Real, b: Real) -> mp.mpf:
    """Evaluate the gamma ratio independently for route S."""
    with mp.workdps(extra(a, b) + 20):
        return mp.exp(mp.loggamma(m(a)) - mp.loggamma(m(b)))


def c_gamma_ratio(a: Real, b: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for the gamma ratio."""
    return abs(o) * (abs(m(a) * mp.digamma(m(a))) + abs(m(b) * mp.digamma(m(b))))


def o_pochhammer(x: Real, n: Real) -> mp.mpf:
    """Evaluate the rising factorial for route O."""
    with mp.workdps(extra(x, n) + 20):
        return mp.rf(m(x), m(n))


def s_pochhammer(x: Real, n: Real) -> mp.mpf:
    """Evaluate the rising factorial independently for route S."""
    with mp.workdps(extra(x, n) + 40):
        x, n = m(x), m(n)
        return mp.exp(mp.loggamma(x + n) - mp.loggamma(x))


def c_pochhammer(x: Real, n: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for the rising factorial."""
    with mp.workdps(extra(x, n) + 20):
        x, n = m(x), m(n)
        dn = mp.digamma(x + n)
        return abs(o) * (abs(x * (dn - mp.digamma(x))) + abs(n * dn))


# ---------------------------------------------------------------- error functions

def o_erf(x: Real) -> mp.mpf:
    """Evaluate erf for route O."""
    if abs(x) > 1e5:
        return mp.sign(x) * (1 - mp.mpf(10) ** -1000)  # 1 to far more digits than any type
    return +mp.erf(m(x))


def s_erf(x: Real) -> mp.mpf:
    """Evaluate sign(x) P(1/2, x^2) independently for route S."""
    if abs(x) > 1e5:
        return mp.sign(x) * (1 - mp.mpf(10) ** -1000)
    x = m(x)
    with mp.workdps(DPS + 40):
        return mp.sign(x) * mp.gammainc(mp.mpf(0.5), 0, x * x, regularized=True)


def o_erfc(x: Real) -> mp.mpf:
    """Evaluate erfc for route O."""
    if x > 1e5:
        return mp.mpf(10) ** -1000  # a stand-in: the value is below the range of every type
    return +mp.erfc(m(x))


def s_erfc(x: Real) -> mp.mpf:
    """Q(1/2, x^2) for x >= 0, and 2 - Q(1/2, x^2) for x < 0."""
    if x > 1e5:
        return mp.mpf(10) ** -1000
    x = m(x)
    q = mp.gammainc(mp.mpf(0.5), x * x, mp.inf, regularized=True)
    return q if x >= 0 else 2 - q


def erfcx_asymptotic(x: Real) -> mp.mpf:
    """(1 / (x sqrt(pi))) sum (-1)^n (2n - 1)!! / (2 x^2)^n, x > 1e5 (8 terms are 1e-80)."""
    t, s = mp.mpf(1), mp.mpf(1)
    for n in range(1, 9):
        t = -t * (2 * n - 1) / (2 * x * x)
        s += t
    return s / (x * mp.sqrt(mp.pi))


def erfcx_cf(x: Real) -> mp.mpf:
    """Evaluate scaled erfc with its continued fraction."""
    f = cfrac_lentz(x, lambda j: (mp.mpf(j) / 2, x), mp.mpf(10) ** (-mp.mp.dps + 3))
    return 1 / (mp.sqrt(mp.pi) * f)


def o_erfcx(x: Real) -> mp.mpf | None:
    """Evaluate scaled erfc for route O."""
    x = m(x)
    if x > 1e5:
        return erfcx_asymptotic(x)
    if x < -27:
        return None  # 2 exp(x^2) - erfcx(-x) is above the largest f64
    with mp.workdps(DPS + 20):
        return mp.erfc(x) * mp.exp(x * x)


def s_erfcx(x: Real) -> mp.mpf:
    """Evaluate scaled erfc independently for route S."""
    x = m(x)
    if x > 1e5:
        with mp.workdps(DPS + 20):
            return erfcx_cf(x)
    with mp.workdps(DPS + 20):
        q = mp.gammainc(mp.mpf(0.5), x * x, mp.inf, regularized=True) * mp.exp(x * x)
        return q if x >= 0 else 2 * mp.exp(x * x) - q


def o_dawson(x: Real) -> mp.mpf:
    """Evaluate Dawson's integral for route O."""
    x = m(x)
    with mp.workdps(DPS + 20):
        if abs(x) > 1e8:
            return x * mp.hyp1f1(1, mp.mpf(1.5), -x * x)
        return mp.sqrt(mp.pi) / 2 * mp.exp(-x * x) * mp.erfi(x)


def s_dawson(x: Real) -> mp.mpf:
    """Kummer's transformation: F(x) = x M(1, 3/2, -x^2)."""
    x = m(x)
    with mp.workdps(DPS + 20):
        if abs(x) > 1e8:
            # the asymptotic series (1 / (2x)) sum (2n - 1)!! / (2 x^2)^n; 8 terms are 1e-120
            t, s = mp.mpf(1), mp.mpf(1)
            for n in range(1, 8):
                t = t * (2 * n - 1) / (2 * x * x)
                s += t
            return s / (2 * x)
        return x * mp.hyp1f1(1, mp.mpf(1.5), -x * x)


def c_erf(x: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for erf."""
    del o  # Retain the shared callback signature.
    x = m(x)
    if abs(x) > 1e5:
        return mp.mpf(0)
    return abs(x * 2 / mp.sqrt(mp.pi) * mp.exp(-x * x))


def c_erfc(x: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for erfc."""
    return c_erf(x, o)


def c_erfcx(x: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for scaled erfc."""
    x = m(x)
    return abs(x * (2 * x * o - 2 / mp.sqrt(mp.pi)))


def c_dawson(x: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for Dawson's integral."""
    x = m(x)
    return abs(x * (1 - 2 * x * o))


def o_erf_inv(p: Real) -> mp.mpf | None:
    """Evaluate inverse erf for route O."""
    if abs(p) == 1:
        return None
    with mp.workdps(DPS + 20):
        return +mp.erfinv(m(p))


def s_erf_inv(p: Real, o: Real) -> mp.mpf:
    """Round trip: |erf(o) - p| over |d erf / dx| at o, as a difference in x."""
    with mp.workdps(DPS + 40):
        return o - (mp.erf(o) - m(p)) / (2 / mp.sqrt(mp.pi) * mp.exp(-o * o))


def o_erfc_inv(q: Real) -> mp.mpf | None:
    """Evaluate inverse erfc for route O."""
    if q in (0, 2):
        return None
    q = m(q)
    digits = DPS + 20 + int(-mp.log10(min(q, 2 - q)))
    with mp.workdps(digits):
        x = mp.erfinv(1 - q)
        for _ in range(8):  # Newton steps on erfc(x) = q in relative form
            x = x + (mp.erfc(x) - q) / (2 / mp.sqrt(mp.pi) * mp.exp(-x * x))
        return x


def s_erfc_inv(q: Real, o: Real) -> mp.mpf:
    """Evaluate inverse erfc independently for route S."""
    with mp.workdps(DPS + 40):
        return o + (mp.erfc(o) - m(q)) / (2 / mp.sqrt(mp.pi) * mp.exp(-o * o))


def c_erf_inv(p: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for inverse erf."""
    return abs(m(p) * mp.sqrt(mp.pi) / 2 * mp.exp(o * o))


def c_erfc_inv(q: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for inverse erfc."""
    return abs(m(q) * mp.sqrt(mp.pi) / 2 * mp.exp(o * o))


# ---------------------------------------------------------------- incomplete gamma

def pq_formula(a: Real, x: Real) -> tuple[mp.mpf, mp.mpf]:
    """Evaluate (P, Q) at the working precision.

    Use the power series of P where x < a + 1, the continued fraction of Legendre
    for Q where x >= a + 1, the other value as the complement with more
    digits (a, x mpf, x > 0).
    """
    dps = mp.mp.dps
    with mp.workdps(dps + 40):
        tol = mp.mpf(10) ** (-dps - 30)
        if x < a + 1:
            t, s, n = mp.mpf(1), mp.mpf(1), 0
            while t > s * tol:
                n += 1
                t = t * x / (a + n)
                s += t
            p = mp.exp(a * mp.log(x) - x - mp.loggamma(a + 1)) * s
            q = 1 - p
        else:
            f = cfrac_lentz(x + 1 - a, lambda j: (-j * (j - a), x + 2 * j + 1 - a), tol)
            q = mp.exp(a * mp.log(x) - x - mp.loggamma(a)) / f
            p = 1 - q
    return +p, +q


def p_of(a: Real, x: Real) -> mp.mpf:
    """Return the lower regularized incomplete gamma value, including x = 0."""
    return mp.mpf(0) if x == 0 else pq_formula(a, x)[0]


def q_of(a: Real, x: Real) -> mp.mpf:
    """Return the upper regularized incomplete gamma value, including x = 0."""
    return mp.mpf(1) if x == 0 else pq_formula(a, x)[1]


def o_gamma_p(a: Real, x: Real) -> mp.mpf:
    """Evaluate regularized lower incomplete gamma for route O."""
    return +p_of(m(a), m(x))


def o_gamma_q(a: Real, x: Real) -> mp.mpf:
    """Evaluate regularized upper incomplete gamma for route O."""
    return +q_of(m(a), m(x))


def s_gamma_pq(a: Real, x: Real, which: Literal["p", "q"]) -> mp.mpf | None:
    """Mpmath's gammainc (lower and upper) with more digits; the identity P + Q = 1."""
    a, x = m(a), m(x)
    if x == 0:
        return mp.mpf(0) if which == "p" else mp.mpf(1)
    try:
        with mp.workdps(DPS + 40):
            if x < a + 1:
                p = mp.gammainc(a, 0, x, regularized=True)
                q = 1 - p
            else:
                q = mp.gammainc(a, x, mp.inf, regularized=True)
                p = 1 - q
            return +(p if which == "p" else q)
    except mp.libmp.libhyper.NoConvergence:
        return None  # route S not available for this row (counted in the header)


def dgamma_dx(a: Real, x: Real) -> mp.mpf:
    """Return the derivative of P(a, x) with respect to x."""
    a, x = m(a), m(x)
    if x == 0:
        return mp.mpf(0) if a > 1 else mp.inf
    return mp.exp((a - 1) * mp.log(x) - x - mp.loggamma(a))


def dgamma_p_da(a: Real, x: Real) -> mp.mpf:
    """Estimate the derivative of P(a, x) with respect to a."""
    a, x = m(a), m(x)
    if x == 0:
        return mp.mpf(0)
    h = a * mp.mpf(10) ** -20
    return (p_of(a + h, x) - p_of(a - h, x)) / (2 * h)


def c_gamma_p(a: Real, x: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for regularized lower incomplete gamma."""
    del o  # Retain the shared callback signature.
    if x == 0:
        return mp.mpf(0)  # P(a, 0) = 0 for every a: the value is exact
    return abs(m(a) * dgamma_p_da(a, x)) + abs(m(x) * dgamma_dx(a, x))


def gamma_method_terms(a: Real, x: Real) -> mp.mpf:
    """Sum the magnitudes of the gamma method prefactor exponent terms."""
    a, x = m(a), m(x)
    if x == 0:
        return mp.mpf(0)
    return abs(a * mp.log(x)) + x + abs(mp.loggamma(a + 1))


def gamma_direct(a: Real, x: Real, which: Literal["p", "q"], o: Real) -> mp.mpf:
    """Return the value that the stated method computes first.

    Compute P (series), Q (continued fraction) or both (a < 1 and x < a + 1).
    Return that value for `which`, or the other one when `which`
    is computed as its complement.
    """
    if x == 0:
        return o
    if x >= a + 1:
        return o if which == "q" else 1 - o
    if a >= 1:
        return o if which == "p" else 1 - o
    return o


def t_gamma_pq(which: Literal["p", "q"]) -> Callable[[Real, Real, mp.mpf], mp.mpf]:
    """Build the method error scale function for the selected gamma tail."""
    def t(a: Real, x: Real, o: Real) -> mp.mpf:
        return abs(gamma_direct(a, x, which, o)) * gamma_method_terms(a, x)
    return t


def solve_log(
    f: Callable[[mp.mpf], mp.mpf], deriv: Callable[[mp.mpf], mp.mpf],
    target: Real, rising: Literal[True, False], t0: Real,
) -> mp.mpf:
    """Solve ln f(e^t) = ln target for t, with f rising or falling.

    Use Newton steps in t with a bracket and bisection. deriv(x) is d f / d x.
    """
    lt = mp.log(target)
    sg = 1 if rising else -1

    def r(t: Real) -> mp.mpf:
        v = f(mp.exp(t))
        return sg * (-mp.inf if v == 0 else mp.log(v) - lt)

    h = mp.mpf(1)
    lo = hi = t0
    while r(hi) < 0:
        lo, hi, h = hi, hi + h, h * 2
    while r(lo) > 0:
        hi, lo, h = lo, lo - h, h * 2
    t = (lo + hi) / 2 if not (lo < t0 < hi) else t0
    for _ in range(500):
        x = mp.exp(t)
        fx = f(x)
        rv = sg * (mp.log(fx) - lt) if fx != 0 else -mp.inf
        if rv == 0:
            return t
        if rv < 0:
            lo = t
        else:
            hi = t
        slope = sg * x * deriv(x) / fx if fx != 0 else 0
        nt = t - rv / slope if slope else (lo + hi) / 2
        if not (lo < nt < hi):
            nt = (lo + hi) / 2
        if abs(nt - t) <= mp.mpf(10) ** (-mp.mp.dps + 5) * max(1, abs(t)):
            return nt
        t = nt
    message = "a root solve in t = ln x did not converge"
    raise ArithmeticError(message)


def solve_inc_gamma(a: Real, v: Real, which: Literal["p", "q"], start: Real | None) -> mp.mpf:
    """Find x > 0 with P(a, x) = v or Q(a, x) = v, on the smaller tail."""
    a, v = m(a), m(v)
    use_p = (which == "p") == (v <= 0.5)
    target = v if v <= 0.5 else 1 - v
    f = (lambda x: p_of(a, x)) if use_p else (lambda x: q_of(a, x))
    d = (lambda x: dgamma_dx(a, x)) if use_p else (lambda x: -dgamma_dx(a, x))
    t0 = mp.log(start) if start and 0 < start < 1e300 else mp.log(a)
    return mp.exp(solve_log(f, d, target, use_p, t0))


def o_gamma_p_inv(a: Real, p: Real, start: Real | None) -> mp.mpf | None:
    """Evaluate inverse lower incomplete gamma for route O."""
    if p == 1:
        return None
    if p == 0:
        return mp.mpf(0)
    with mp.workdps(DPS + 20):
        return solve_inc_gamma(a, p, "p", start)


def o_gamma_q_inv(a: Real, q: Real, start: Real | None) -> mp.mpf | None:
    """Evaluate inverse upper incomplete gamma for route O."""
    if q == 0:
        return None
    if q == 1:
        return mp.mpf(0)
    with mp.workdps(DPS + 20):
        return solve_inc_gamma(a, q, "q", start)


def c_gamma_inv(which: Literal["p", "q"]) -> Callable[[Real, Real, mp.mpf], mp.mpf]:
    """Build the inverse gamma condition scale shared by both tails."""
    del which  # Retain the shared callback signature.
    def c(a: Real, v: Real, o: Real) -> mp.mpf:
        if o == 0:
            return mp.mpf(0)
        d = dgamma_dx(a, o)
        da = dgamma_p_da(a, o)
        return (abs(m(v)) + abs(m(a) * da)) / d
    return c


def t_gamma_inv(which: Literal["p", "q"]) -> Callable[[Real, Real, mp.mpf], mp.mpf]:
    """Build the inverse gamma method error scale for the selected tail."""
    def t(a: Real, v: Real, o: Real) -> mp.mpf:
        if o == 0:
            return mp.mpf(0)
        fwd = abs(gamma_direct(a, o, which, m(v))) * gamma_method_terms(a, o)
        return fwd / dgamma_dx(a, o)
    return t


# ---------------------------------------------------------------- incomplete beta

def ibeta_cf(a: Real, b: Real, x: Real) -> mp.mpf:
    """I_x(a, b) by the continued fraction, in mpmath (x < 1)."""
    lnpref = (a * mp.log(x) + b * mp.log1p(-x) - (mp.loggamma(a) + mp.loggamma(b)
              - mp.loggamma(a + b)) - mp.log(a))

    def terms(j: int) -> tuple[mp.mpf, mp.mpf]:
        if j % 2 == 1:
            k = (j - 1) // 2
            d = -(a + k) * (a + b + k) * x / ((a + 2 * k) * (a + 2 * k + 1))
        else:
            k = j // 2
            d = k * (b - k) * x / ((a + 2 * k - 1) * (a + 2 * k))
        return d, mp.mpf(1)

    f = cfrac_lentz(mp.mpf(1), terms, mp.mpf(10) ** (-mp.mp.dps + 3))
    return mp.exp(lnpref) / f


def ibeta(a: Real, b: Real, x: Real) -> mp.mpf:
    """I_x(a, b) at the working precision, a, b, x mpf; the side of the threshold decides."""
    if x == 0:
        return mp.mpf(0)
    if x == 1:
        return mp.mpf(1)
    if x < (a + 1) / (a + b + 2):
        return ibeta_cf(a, b, x)
    return 1 - ibeta_cf(b, a, 1 - x)


def o_beta_inc(a: Real, b: Real, x: Real) -> mp.mpf:
    """Evaluate regularized incomplete beta for route O."""
    a, b, x = m(a), m(b), m(x)
    with mp.workdps(extra(a, b) + 20):
        return +ibeta(a, b, x)


def s_beta_inc(a: Real, b: Real, x: Real) -> mp.mpf:
    """Evaluate mpmath's betainc with more digits for route S.

    If the hypergeometric series does not converge, integrate the density with
    mpmath.quad and break points at the mode.
    """
    a, b, x = m(a), m(b), m(x)
    if x in (0, 1):
        return mp.mpf(0) if x == 0 else mp.mpf(1)
    with mp.workdps(extra(a, b) + 30):
        try:
            return mp.betainc(a, b, 0, x, regularized=True)
        except (mp.libmp.libhyper.NoConvergence, ValueError):
            pass
        lnb = mp.loggamma(a) + mp.loggamma(b) - mp.loggamma(a + b)

        def dens(t: Real) -> mp.mpf:
            return mp.exp((a - 1) * mp.log(t) + (b - 1) * mp.log1p(-t) - lnb)

        mu = (a - 1) / (a + b - 2) if a > 1 and b > 1 else a / (a + b)
        sd = mp.sqrt(a * b / ((a + b) ** 2 * (a + b + 1)))
        pts = sorted({mp.mpf(0), mp.mpf(1)} | {mu + k * sd for k in (-40, -10, -3, 0, 3, 10, 40)
                                                if 0 < mu + k * sd < 1})
        if x <= mu:
            return mp.quad(dens, [p for p in pts if p < x] + [x])
        return 1 - mp.quad(dens, [x] + [p for p in pts if p > x])


def dbeta_dx(a: Real, b: Real, x: Real) -> mp.mpf:
    """Return the derivative of I_x(a, b) with respect to x."""
    a, b, x = m(a), m(b), m(x)
    if x in (0, 1):
        return mp.mpf(0)
    return mp.exp((a - 1) * mp.log(x) + (b - 1) * mp.log1p(-x)
                  - (mp.loggamma(a) + mp.loggamma(b) - mp.loggamma(a + b)))


def dbeta_dab(a: Real, b: Real, x: Real) -> tuple[mp.mpf, mp.mpf]:
    """Estimate the derivatives of I_x(a, b) with respect to a and b."""
    a, b, x = m(a), m(b), m(x)
    if x in (0, 1):
        return mp.mpf(0), mp.mpf(0)
    with mp.workdps(extra(a, b) + 30):
        ha, hb = a * mp.mpf(10) ** -20, b * mp.mpf(10) ** -20
        da = (ibeta(a + ha, b, x) - ibeta(a - ha, b, x)) / (2 * ha)
        db = (ibeta(a, b + hb, x) - ibeta(a, b - hb, x)) / (2 * hb)
    return da, db


def c_beta_inc(a: Real, b: Real, x: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for regularized incomplete beta."""
    del o  # Retain the shared callback signature.
    da, db = dbeta_dab(a, b, x)
    return abs(m(a) * da) + abs(m(b) * db) + abs(m(x) * dbeta_dx(a, b, x))


def beta_method_terms(a: Real, b: Real, x: Real) -> mp.mpf:
    """Sum the magnitudes of the incomplete beta prefactor exponent terms."""
    a, b, x = m(a), m(b), m(x)
    if x in (0, 1):
        return mp.mpf(0)
    return (abs(a * mp.log(x)) + abs(b * mp.log1p(-x)) + abs(mp.loggamma(a)) + abs(mp.loggamma(b))
            + abs(mp.loggamma(a + b)) + abs(mp.log(a)) + abs(mp.log(b)))


def beta_direct(a: Real, b: Real, x: Real, o: Real) -> mp.mpf:
    """Return the tail computed directly by the incomplete beta method."""
    if m(x) < (m(a) + 1) / (m(a) + m(b) + 2):
        return o
    return 1 - o


def t_beta_inc(a: Real, b: Real, x: Real, o: Real) -> mp.mpf:
    """Return the method error scale for regularized incomplete beta."""
    return abs(beta_direct(a, b, x, o)) * beta_method_terms(a, b, x)


def o_beta_inc_inv(a: Real, b: Real, p: Real, start: Real | None) -> mp.mpf:
    """Evaluate inverse incomplete beta for route O."""
    if p == 0:
        return mp.mpf(0)
    if p == 1:
        return mp.mpf(1)
    a, b, p = m(a), m(b), m(p)
    with mp.workdps(extra(a, b) + 20):
        if p <= 0.5:
            t0 = mp.log(start) if start and 0 < start < 1 else mp.log(a / (a + b))
            t = solve_log(lambda x: ibeta(a, b, x) if x < 1 else mp.mpf(1),
                          lambda x: dbeta_dx(a, b, x) if x < 1 else mp.mpf(0), p, rising=True,
                          t0=min(t0, mp.mpf(-1e-3)))
            return mp.exp(t)
        t0 = mp.log(1 - start) if start and 0 < start < 1 else mp.log(b / (a + b))
        t = solve_log(lambda y: ibeta(b, a, y) if y < 1 else mp.mpf(1),
                      lambda y: dbeta_dx(b, a, y) if y < 1 else mp.mpf(0), 1 - p, rising=True,
                      t0=min(t0, mp.mpf(-1e-3)))
        return 1 - mp.exp(t)


def c_beta_inc_inv(a: Real, b: Real, p: Real, o: Real) -> mp.mpf:
    """Return the argument-weighted derivative scale for inverse incomplete beta."""
    if o in (0, 1):
        return mp.mpf(0)
    d = dbeta_dx(a, b, o)
    da, db = dbeta_dab(a, b, o)
    return (abs(m(p)) + abs(m(a) * da) + abs(m(b) * db)) / d


def t_beta_inc_inv(a: Real, b: Real, p: Real, o: Real) -> mp.mpf:
    """Return the method error scale for inverse incomplete beta."""
    if o in (0, 1):
        return mp.mpf(0)
    fwd = abs(beta_direct(a, b, o, m(p))) * beta_method_terms(a, b, o)
    return fwd / dbeta_dx(a, b, o)


def s_root(
    forward: Callable[..., mp.mpf], deriv: Callable[..., mp.mpf],
) -> Callable[[tuple[Real, ...], mp.mpf], mp.mpf]:
    """Route S of an inverse: one Newton step of the forward function at more digits."""
    def s(args: tuple[Real, ...], o: Real) -> mp.mpf:
        with mp.workdps(extra(*[abs(v) for v in args[:-1]] or [1]) + 40):
            r = forward(*[m(v) for v in args[:-1]], o) - m(args[-1])
            d = deriv(*args[:-1], o)
            return o if r == 0 else o - r / d
    return s


# ---------------------------------------------------------------- route X (scipy, float64)

def x_gamma_ratio(a: Real, b: Real) -> float:
    """Evaluate the gamma ratio through scipy log-gamma values."""
    return math.exp(sc.gammaln(a) - sc.gammaln(b))


X = {
    "gamma": sc.gamma,
    "ln_gamma": sc.gammaln,
    "gamma_sign": sc.gammasgn,
    "digamma": sc.psi,
    "trigamma": lambda x: sc.polygamma(1, x),
    "beta": sc.beta,
    "ln_beta": sc.betaln,
    "gamma_ratio": x_gamma_ratio,
    "pochhammer": sc.poch,
    "erf": sc.erf,
    "erfc": sc.erfc,
    "erfcx": sc.erfcx,
    "dawson": sc.dawsn,
    "erf_inv": sc.erfinv,
    "erfc_inv": sc.erfcinv,
    "gamma_p": sc.gammainc,
    "gamma_q": sc.gammaincc,
    "gamma_p_inv": sc.gammaincinv,
    "gamma_q_inv": sc.gammainccinv,
    "beta_inc": sc.betainc,
    "beta_inc_inv": sc.betaincinv,
}
