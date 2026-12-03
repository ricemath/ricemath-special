"""A float64 and float32 mirror (numpy scalars) of the stated methods of the crate.

The generator runs each forward function of the plan through this mirror in the type of the
fixture file and measures its largest error in units of eps * scale. The tolerance factor k of
each fixture row comes from that number. The mirror follows the method that the module doc of
the crate (or of the stub) states; it is not code under test, and the crate does not use it.

Each function returns a value of the type, or None where the method gives no value (a pole, an
overflow, or a limit of the domain). NumPy 2 keeps a Python number "weak", so an operation of a
float32 scalar with a Python number stays in float32.
"""

import math
from collections.abc import Callable, Sequence
from typing import SupportsFloat, cast

import formulas
import numpy as np

Float = np.float32 | np.float64

C = formulas.method_constants()


class Mirror:
    """Evaluate the stated methods using NumPy scalars of one float type."""

    def __init__(self, typ: type[np.float32] | type[np.float64]) -> None:
        """Convert method constants to the requested float type."""
        self.T = T = typ
        self.eps = T(np.finfo("float32" if T is np.float32 else "float64").eps)
        self.XS = T(10)  # Stirling and the asymptotic series from here
        self.limit = T(172) if T is np.float64 else T(36)  # Gamma overflows above this
        self.rlimit = self.limit - T(2)  # Gamma is finite below this (beta, gamma_ratio)
        self.max = T(np.finfo("float32" if T is np.float32 else "float64").max)

        self.LN_SQRT_2PI = T(float(cast("SupportsFloat", C["LN_SQRT_2PI"])))
        self.SQRT_2PI = T(float(cast("SupportsFloat", C["SQRT_2PI"])))
        self.LN_PI = T(float(cast("SupportsFloat", C["LN_PI"])))
        self.PI = T(math.pi)
        self.PI_SQUARED = T(float(cast("SupportsFloat", C["PI_SQUARED"])))
        self.EULER = T(float(cast("SupportsFloat", C["EULER_GAMMA"])))
        self.FRAC_2_SQRT_PI = T(2 / math.sqrt(math.pi))
        self.FRAC_1_SQRT_PI = T(1 / math.sqrt(math.pi))
        self.STIRLING = [T(float(v)) for v in cast("Sequence[SupportsFloat]", C["STIRLING"])]
        self.DIGAMMA = [
            T(float(v)) for v in cast("Sequence[SupportsFloat]", C["DIGAMMA_ASYMPTOTIC"])
        ]
        self.TRIGAMMA = [
            T(float(v)) for v in cast("Sequence[SupportsFloat]", C["TRIGAMMA_ASYMPTOTIC"])
        ]
        self.LG1P = [T(float(v)) for v in cast("Sequence[SupportsFloat]", C["LN_GAMMA_1P"])]

    # Internal calls cast away None only where the method assumes a finite, non-pole
    # intermediate. The casts leave the original arithmetic and failure paths unchanged.

    # ------------------------------------------------------------ helpers of the seed

    def fin(self, v: Float) -> Float | None:
        """Convert to the mirror type and reject nonfinite results."""
        T = self.T
        v = T(v)
        return v if np.isfinite(v) else None

    def sin_pi(self, x: Float) -> Float:
        """Evaluate sin(pi x) after reducing x modulo two."""
        T = self.T
        r = x - T(2) * np.round(x / T(2))
        if r > 0.5:
            r = T(1) - r
        elif r < -0.5:
            r = T(-1) - r
        return np.sin(self.PI * r)

    def poly(self, cs: Sequence[Float], r: Float) -> Float:
        """Evaluate ascending coefficients by Horner steps."""
        acc = self.T(0)
        for c in reversed(cs):
            acc = acc * r + c
        return acc

    def stirling_s(self, x: Float) -> Float:
        """Evaluate the Stirling correction series."""
        r = self.T(1) / (x * x)
        return self.poly(self.STIRLING, r) / x

    def shift(self, x: Float) -> int:
        """Return the number n of steps so that x + n >= XS (x > 0)."""
        return int(np.ceil(self.XS - x)) if x < self.XS else 0

    def ln_gamma_1p(self, a: Float) -> Float | None:
        """Evaluate ln Gamma(1 + a) near one or by the general method."""
        T = self.T
        if abs(a) <= 0.25:
            return a * (-self.EULER + a * self.poly(self.LG1P, a))
        return self.ln_gamma(T(1) + a)

    # ------------------------------------------------------------ gamma family (seed)

    def gamma(self, x: Float) -> Float | None:
        """Evaluate Gamma by Stirling, shifts and reflection."""
        T = self.T
        if x <= 0 and np.floor(x) == x:
            return None
        if x >= self.limit:
            return None
        if x > 0:
            z = p = x
            if x < self.XS:
                n = self.shift(x)
                for i in range(1, n):
                    p = p * (x + T(i))
                z = x + T(n)
            h = np.power(z, (z - T(0.5)) / T(2))
            value = h * np.exp(-z) * h * self.SQRT_2PI * np.exp(self.stirling_s(z))
            return self.fin(value if x >= self.XS else value / p)
        y = T(1) - x
        s = self.sin_pi(x)
        if y < self.limit:
            return self.fin(self.PI / (s * cast("Float", self.gamma(y))))
        lg = self.LN_PI - np.log(abs(s)) - cast("Float", self.ln_gamma(y))
        return self.fin(np.copysign(np.exp(lg), s))

    def ln_gamma(self, x: Float) -> Float | None:
        """Evaluate ln abs(Gamma(x)) by shifts and reflection."""
        T = self.T
        if x <= 0 and np.floor(x) == x:
            return None
        if x >= self.XS:
            lx = np.log(x)
            return self.fin(x * (lx - T(1)) - T(0.5) * lx + self.LN_SQRT_2PI + self.stirling_s(x))
        if x > 0:
            if x < self.eps:
                value = self.fin(-np.log(x) - self.EULER * x)
            elif abs(x - T(1)) <= 0.25:
                value = self.ln_gamma_1p(x - T(1))
            elif abs(x - T(2)) <= 0.25:
                value = np.log1p(x - T(2)) + cast("Float", self.ln_gamma_1p(x - T(2)))
            else:
                value = self.fin(np.log(cast("Float", self.gamma(x))))
            return value
        y = T(1) - x
        lg = self.ln_gamma(y)
        if lg is None:
            return None
        return self.fin(self.LN_PI - np.log(abs(self.sin_pi(x))) - lg)

    # Polygamma methods.

    def digamma(self, x: Float) -> Float | None:
        """Evaluate digamma by shifts, asymptotics and reflection."""
        T = self.T
        if x <= 0 and np.floor(x) == x:
            return None
        if x < 0:
            d = cast("Float", self.digamma(T(1) - x))
            r = abs(x - T(2) * np.round(x / T(2)))
            cosine = np.sin(self.PI * (T(0.5) - r))
            return self.fin(d - self.PI * cosine / self.sin_pi(x))
        s = T(0)
        n = self.shift(x)
        for i in range(n):
            s = s + T(1) / (x + T(i))
        z = x + T(n)
        r = T(1) / (z * z)
        asym = np.log(z) - T(0.5) / z - r * self.poly(self.DIGAMMA, r)
        return self.fin(asym - s)

    def trigamma(self, x: Float) -> Float | None:
        """Evaluate trigamma by shifts, asymptotics and reflection."""
        T = self.T
        if x <= 0 and np.floor(x) == x:
            return None
        if x < 0:
            t = cast("Float", self.trigamma(T(1) - x))
            s = self.sin_pi(x)
            return self.fin(-t + self.PI_SQUARED / (s * s))
        s = T(0)
        n = self.shift(x)
        for i in range(n):
            u = T(1) / (x + T(i))
            s = s + u * u
        z = x + T(n)
        u = T(1) / z
        r = u * u
        asym = u + T(0.5) * r + u * r * self.poly(self.TRIGAMMA, r)
        return self.fin(asym + s)

    # Beta methods.

    def lgamma_diff(self, y: Float, n: Float) -> Float:
        """L(y, n) = ln Gamma(y + n) - ln Gamma(y) for y >= XS, n > -y."""
        T = self.T
        w = y + n
        return (
            (y - T(0.5)) * np.log1p(n / y)
            + n * (np.log(w) - T(1))
            + self.stirling_s(w)
            - self.stirling_s(y)
        )

    def ln_beta(self, a: Float, b: Float) -> Float | None:
        """Evaluate ln Beta using Gamma products or logarithmic differences."""
        T = self.T
        if a > b:
            a, b = b, a
        c = a + b
        if c < self.rlimit:
            return self.fin(
                np.log(
                    cast("Float", self.gamma(a))
                    * (cast("Float", self.gamma(b)) / cast("Float", self.gamma(c)))
                )
            )
        if a >= self.XS:
            return self.fin(
                (a - T(0.5)) * -np.log1p(b / a)
                + (b - T(0.5)) * -np.log1p(a / b)
                - T(0.5) * np.log(c)
                + self.LN_SQRT_2PI
                + self.stirling_s(a)
                + self.stirling_s(b)
                - self.stirling_s(c)
            )
        return self.fin(cast("Float", self.ln_gamma(a)) - self.lgamma_diff(b, a))

    def beta(self, a: Float, b: Float) -> Float | None:
        """Evaluate Beta using Gamma products or its logarithm."""
        if a > b:
            a, b = b, a
        c = a + b
        if c < self.rlimit:
            return self.fin(
                cast("Float", self.gamma(a))
                * (cast("Float", self.gamma(b)) / cast("Float", self.gamma(c)))
            )
        lb = self.ln_beta(a, b)
        return None if lb is None else self.fin(np.exp(lb))

    # ------------------------------------------------------------ gamma ratio (row)

    def gamma_ratio(self, a: Float, b: Float) -> Float | None:
        """Evaluate the ratio of two Gamma values."""
        if a < self.rlimit and b < self.rlimit:
            return self.fin(cast("Float", self.gamma(a)) / cast("Float", self.gamma(b)))
        la, lb = cast("Float", self.ln_gamma(a)), cast("Float", self.ln_gamma(b))
        if la is None or lb is None:
            return None
        return self.fin(np.exp(la - lb))

    def pochhammer(self, x: Float, n: Float) -> Float | None:
        """Evaluate the rising factorial by shifts and a Gamma difference."""
        T = self.T
        if n == 0:
            return T(1)
        k = self.shift(x)
        w = x + n
        p = T(1)
        for i in range(1, k):
            p = p * ((x + T(i)) / (w + T(i)))
        y = x + T(k)
        v = p * np.exp(self.lgamma_diff(y, n))
        return self.fin(v * (x / w) if k > 0 else v)

    # ------------------------------------------------------------ error functions (rows)

    def erf_series(self, x: Float) -> Float:
        """Evaluate the error function power series."""
        T = self.T
        x2 = x * x
        t, s, n = x, x, 0
        while True:
            n += 1
            t = -t * x2 / T(n)
            term = t / T(2 * n + 1)
            s = s + term
            if abs(term) <= abs(s) * self.eps / T(4):
                break
        return s * self.FRAC_2_SQRT_PI

    def erf(self, x: Float) -> Float:
        """Evaluate erf by its series or the complementary tail."""
        T = self.T
        if abs(x) <= 1:
            return self.erf_series(x)
        e = np.exp(-x * x) * cast("Float", self.erfcx(abs(x)))
        return np.copysign(T(1) - e, x)

    def erfc(self, x: Float) -> Float:
        """Evaluate erfc by its series or continued fraction."""
        T = self.T
        if abs(x) <= 1:
            return T(1) - self.erf_series(x)
        e = np.exp(-x * x) * cast("Float", self.erfcx(abs(x)))
        return e if x > 0 else T(2) - e

    def erfcx(self, x: Float) -> Float | None:
        """Evaluate the scaled complementary error function."""
        T = self.T
        if np.isnan(x):
            message = "the scaled error function mirror has no NaN value"
            raise TypeError(message)
        if x > 1:
            f = self.lentz(x, lambda j: (T(j) * T(0.5), x), 5000)
            return None if f is None else self.FRAC_1_SQRT_PI / f
        if x >= -1:
            return np.exp(x * x) * (T(1) - self.erf_series(x))
        return self.fin(T(2) * np.exp(x * x) - cast("Float", self.erfcx(-x)))

    def dawson(self, x: Float) -> Float:
        """Evaluate Dawson by its power or asymptotic series."""
        T = self.T
        ax = abs(x)
        if ax < 6.5:
            x2 = x * x
            t, s, n = ax, ax, 0
            while True:
                n += 1
                t = t * x2 / T(n)
                term = t / T(2 * n + 1)
                s = s + term
                if term <= s * self.eps / T(4):
                    break
            return np.copysign(np.exp(-x2) * s, x)
        u = T(1) / (T(2) * ax * ax)
        t, s, n = T(1), T(1), 0
        while True:
            n += 1
            tn = t * T(2 * n - 1) * u
            if tn >= t:
                break
            t = tn
            s = s + t
            if t <= s * self.eps / T(4):
                break
        return np.copysign(s / (T(2) * ax), x)

    # ------------------------------------------------------------ incomplete gamma (row)

    def lentz(
        self,
        b0: Float,
        terms: Callable[[int], tuple[Float, Float]],
        maxit: int = 200000,
    ) -> Float | None:
        """Evaluate a continued fraction using the modified Lentz rule."""
        T = self.T
        tiny = T(np.finfo("float32" if T is np.float32 else "float64").tiny)
        f = b0 if b0 != 0 else tiny
        c, d = f, T(0)
        for j in range(1, maxit):
            a, b = terms(j)
            d = b + a * d
            d = tiny if d == 0 else d
            c = b + a / c
            c = tiny if c == 0 else c
            d = T(1) / d
            delta = c * d
            f = f * delta
            if abs(delta - T(1)) <= self.eps:
                return f
        return None

    def gamma_pq(self, a: Float, x: Float) -> tuple[Float, Float] | None:
        """(P, Q) by the stated method."""
        T = self.T
        if x == 0:
            return T(0), T(1)
        lx = np.log(x)
        if x >= a + T(1):
            lg = cast("Float", self.ln_gamma(a))
            pre = np.exp(a * lx - x - lg)
            f = self.lentz(x + T(1) - a, lambda j: (-T(j) * (T(j) - a), x + T(2 * j + 1) - a))
            q = pre / f
            return T(1) - q, q
        if a >= 1:
            pre = np.exp(a * lx - x - self.ln_gamma(a + T(1)))
            t, s, n = T(1), T(1), 0
            while True:
                n += 1
                t = t * x / (a + T(n))
                s = s + t
                if t <= s * self.eps / T(4):
                    break
                if n > 200000:
                    return None
            p = pre * s
            return p, T(1) - p
        lg1 = self.ln_gamma_1p(a)
        e = a * lx - lg1
        u = np.exp(e)
        t, r, n = T(1), T(0), 0
        while True:
            n += 1
            t = -t * x / T(n)
            term = t / (a + T(n))
            r = r + term
            if abs(term) <= abs(r) * self.eps / T(4):
                break
        p = u * (T(1) + a * r)
        q = -np.expm1(e) - u * a * r
        return p, q

    # ------------------------------------------------------------ incomplete beta (row)

    def beta_inc(self, a: Float, b: Float, x: Float) -> Float | None:
        """Evaluate regularized incomplete Beta by a continued fraction."""
        T = self.T
        if x == 0:
            return T(0)
        if x == 1:
            return T(1)
        lnb = (
            cast("Float", self.ln_gamma(a))
            + cast("Float", self.ln_gamma(b))
            - cast("Float", self.ln_gamma(a + b))
        )
        swap = not (x < (a + T(1)) / (a + b + T(2)))
        if swap:
            pa, pb, xx = b, a, T(1) - x
            pre = np.exp(b * np.log1p(-x) + a * np.log(x) - lnb - np.log(b))
        else:
            pa, pb, xx = a, b, x
            pre = np.exp(a * np.log(x) + b * np.log1p(-x) - lnb - np.log(a))

        def terms(j: int) -> tuple[Float, Float]:
            if j % 2 == 1:
                k = T((j - 1) // 2)
                d = -(pa + k) * (pa + pb + k) * xx / ((pa + T(2) * k) * (pa + T(2) * k + T(1)))
            else:
                k = T(j // 2)
                d = k * (pb - k) * xx / ((pa + T(2) * k - T(1)) * (pa + T(2) * k))
            return d, T(1)

        f = self.lentz(T(1), terms)
        if f is None:
            return None
        v = pre / f
        return T(1) - v if swap else v


_CACHE = {}


def mirror(
    typ: type[np.float32] | type[np.float64],
    name: str,
    args: Sequence[float],
) -> Float | None:
    """Return the stated method of `name` at `args` in the float type `typ`."""
    mm = _CACHE.setdefault(typ, Mirror(typ))
    with np.errstate(all="ignore"):
        values = [typ(v) for v in args]
        if name == "gamma_sign":
            x = values[0]
            if x <= 0 and np.floor(x) == x:
                return None
            if x > 0:
                return typ(1)
            return typ(1) if mm.sin_pi(x) > 0 else typ(-1)
        if name in {"gamma_p", "gamma_q"}:
            pair = mm.gamma_pq(*values)
            return None if pair is None else pair[0 if name == "gamma_p" else 1]
        return getattr(mm, name)(*values)
