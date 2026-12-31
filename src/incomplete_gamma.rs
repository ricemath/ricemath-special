//! The regularized incomplete gamma functions `P(a, x)` and `Q(a, x) = 1 - P(a, x)`.
//!
//! Exponential integrals: `expint_en`, `expint_e1` (`spec/expint.yaml`).
//!
//! The module and its test file
//! `tests/incomplete_gamma.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/incomplete_gamma.yaml`.
pub fn gamma_p<T: Float>(a: T, x: T) -> Result<T, Error>
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/incomplete_gamma.yaml`.
pub fn gamma_q<T: Float>(a: T, x: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/incomplete_gamma.yaml` | `gamma_p`, `gamma_q` | `values.tsv gamma_p`, `values.tsv gamma_q` |
//!
//! `P(a, x) = (1 / Gamma(a)) * integral from 0 to x of t^(a-1) e^(-t) dt`. Input rules:
//! `crate::error::check_positive("a", a)`, then `crate::error::check_non_negative("x", x)`.
//! `P(a, 0) = 0`, `Q(a, 0) = 1`. A result below the smallest normal value is returned
//! rounded (possibly 0).
//!
//! Method (design point C7 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). One private function
//! computes both values `(P, Q)`; `ln_gamma_core` and `ln_gamma_1p` are the crate-internal
//! helpers of `crate::gamma`:
//!
//! ```text
//! x >= a + 1 (continued fraction for Q):
//!   pre = exp(a ln x - x - ln_gamma_core(a))
//!   f = crate::cf::continued_fraction(x + 1 - a, |j| (-j (j - a), x + 2j + 1 - a), 200_000)
//!   Q = pre / f;  P = 1 - Q
//! x < a + 1 and a >= 1 (power series for P):
//!   pre = exp(a ln x - x - ln_gamma_core(a + 1))
//!   s = 1 + x/(a+1) + x^2/((a+1)(a+2)) + ...   (t_n = t_(n-1) * x / (a + n); stop after the
//!   first added term <= s * EPSILON / 4; NoConvergence after 200_000 terms)
//!   P = pre * s;  Q = 1 - P
//! x < a + 1 and a < 1 (both values without cancellation, also for a tiny a):
//!   e = a ln x - ln_gamma_1p(a);  u = exp(e)                 (u = x^a / Gamma(1 + a))
//!   r = sum for n >= 1 of (-x)^n / (n! (a + n))  (t_n = -t_(n-1) * x / n, t_0 = 1; add
//!       t_n / (a + n); stop after the first added term with |term| <= |r| * EPSILON / 4)
//!   P = u * (1 + a r);  Q = -exp_m1(e) - u * a * r
//! ```
//!
//! `1 - P` for `Q` (or `1 - Q` for `P`) is used only where the other value is at most about
//! 1/2; the fixtures have rows where the naive complement loses all bits (`a = 1e-10`,
//! the far tails).

use crate::cf::continued_fraction;
use crate::error::{Error, POLE, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::gamma::{ln_gamma_1p, ln_gamma_core};
use crate::generated::consts::EULER_GAMMA;
use crate::uncertain::{Measured, NRule, Propagated, Uncertain, UncertainError, nary, nary_u};

/// Series for `0 < x <= 1`, `n >= 1`; see `spec/expint.yaml`.
fn expint_series<T: Float>(n: u32, x: T) -> Result<T, Error> {
    let order = T::from_f64(f64::from(n - 1));
    let (mut psi, mut lead) = (T::from_f64(-EULER_GAMMA), T::ONE);
    for m in 1..n {
        let m = T::from_f64(f64::from(m));
        psi = psi + T::ONE / m;
        lead = lead * (-x / m);
    }
    let (mut sum, mut power) = (T::ZERO, T::ONE);
    for k in 0..200_u32 {
        let index = T::from_f64(f64::from(k));
        if k > 0 {
            power = power * (-x / index);
        }
        if k == n - 1 {
            continue;
        }
        let term = power / (index - order);
        sum = sum + term;
        if term.abs() <= T::EPSILON * sum.abs() {
            return Ok(lead * (psi - x.ln()) - sum);
        }
    }
    Err(Error::NoConvergence {
        reason: "the exponential integral series reached its term limit",
    })
}

/// The exponential integral `E_n(x) = integral from 1 to infinity of exp(-x t) / t^n dt`.
///
/// # Usage
///
/// Use this function for the exponential integral of integer order `n`.
/// The argument `x` and returned value are dimensionless. Choose `f32` or `f64`
/// through the type of `x`.
///
/// Requires `n <= 1000`, finite `x >= 0`.
/// `E_n(0) = 1/(n-1)` for `n >= 2`; `E_0(x) = exp(-x)/x` for `x > 0`.
/// Uses a series for `x <= 1`, a continued fraction otherwise. Underflow may give zero.
/// # Errors
/// Returns [`Error::InvalidInput`] for `n > 1000`, then invalid `x`,
/// [`Error::NoValue`] at `x = 0` with `n <= 1` (a pole) or if the result is not finite,
/// or [`Error::NoConvergence`] if the series or continued fraction reaches its term limit.
/// # Examples
/// ```
/// use ricemath_special::incomplete_gamma::expint_en;
/// assert_eq!(expint_en(3, 0.0_f64).unwrap(), 0.5);
/// ```
///
/// # How it fits
///
/// [`expint_e1`] is the case of order 1. See the [exponential
/// integral](https://en.wikipedia.org/wiki/Exponential_integral).
///
/// # See also
///
/// [`expint_e1`] is the order-one case.
///
/// # References
///
/// Method: `docs/methods/incomplete_gamma.md#expint_en`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/expint.yaml`.
pub fn expint_en<T: Float>(n: u32, x: T) -> Result<T, Error> {
    if n > 1000 {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "must be at most 1000",
        });
    }
    check_non_negative("x", x)?;
    if x == T::ZERO {
        if n <= 1 {
            return Err(POLE);
        }
        return Ok(T::ONE / T::from_f64(f64::from(n - 1)));
    }
    value(if n == 0 {
        (-x).exp() / x
    } else if x <= T::ONE {
        expint_series(n, x)?
    } else {
        let order = T::from_f64(f64::from(n));
        let term = |j| {
            let j = T::from_f64(f64::from(j));
            (-j * (order + j - T::ONE), x + order + T::TWO * j)
        };
        (-x).exp() / continued_fraction(x + order, term, 200_000)?
    })
}

/// The exponential integral `E_1(x) = integral from x to infinity of exp(-t) / t dt`.
///
/// # Usage
///
/// Use this function for the order-one exponential integral. The argument and
/// returned value are dimensionless; the type of `x` selects `f32` or `f64`.
///
/// Equivalent to [`expint_en`] with `n = 1`; requires finite `x >= 0`.
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `x`, [`Error::NoValue`] at zero,
/// or [`Error::NoConvergence`] at the iteration limit.
/// # Examples
/// ```
/// use ricemath_special::incomplete_gamma::{expint_e1, expint_en};
/// assert_eq!(expint_e1(2.0_f32).unwrap(), expint_en(1, 2.0_f32).unwrap());
/// ```
///
/// # How it fits
///
/// [`expint_en`] covers the other integer orders. See the
/// [exponential integral](https://en.wikipedia.org/wiki/Exponential_integral).
///
/// # See also
///
/// [`expint_en`] computes the integral for other integer orders.
///
/// # References
///
/// Method: `docs/methods/incomplete_gamma.md#expint_e1`. Sources (a locator is written only if it was read):
///
/// - no author named (0), Handbooks of special functions, no title named in the spec (nothing was read) (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/expint.yaml`.
pub fn expint_e1<T: Float>(x: T) -> Result<T, Error> {
    expint_en(1, x)
}

/// Both regularized incomplete gamma tails, with argument checks in signature order.
pub(crate) fn gamma_pq<T: Float>(a: T, x: T) -> Result<(T, T), Error> {
    check_positive("a", a)?;
    check_non_negative("x", x)?;
    // `x >= 0` treats -0 as 0. A tiny negative input rounds to -0 in f32 and keeps
    // the sign bit; that input is outside the domain (InvalidInput "x").
    if T::ONE.copysign(x) < T::ZERO {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite and at least 0",
        });
    }
    if x == T::ZERO {
        return Ok((T::ZERO, T::ONE));
    }
    let (p, q) = if x >= a + T::ONE {
        let pre = (a * x.ln() - x - ln_gamma_core(a)).exp();
        let f = continued_fraction(
            x + T::ONE - a,
            |j| {
                let j = T::from_f64(f64::from(j));
                (-j * (j - a), x + T::TWO * j + T::ONE - a)
            },
            200_000,
        )?;
        let q = pre / f;
        (T::ONE - q, q)
    } else if a >= T::ONE {
        let pre = (a * x.ln() - x - ln_gamma_core(a + T::ONE)).exp();
        let mut s = T::ONE;
        let mut t = T::ONE;
        let mut converged = false;
        for n in 1..=200_000 {
            t = t * x / (a + T::from_f64(f64::from(n)));
            s = s + t;
            if t <= s * T::EPSILON / T::from_f64(4.0) {
                converged = true;
                break;
            }
        }
        if !converged {
            return Err(Error::NoConvergence {
                reason: "the incomplete gamma power series reached its term limit",
            });
        }
        let p = pre * s;
        (p, T::ONE - p)
    } else {
        let e = a * x.ln() - ln_gamma_1p(a);
        let u = e.exp();
        let mut r = T::ZERO;
        let mut t = T::ONE;
        let mut converged = false;
        for n in 1..=200_000 {
            let n = T::from_f64(f64::from(n));
            t = -t * x / n;
            let term = t / (a + n);
            r = r + term;
            if term.abs() <= r.abs() * T::EPSILON / T::from_f64(4.0) {
                converged = true;
                break;
            }
        }
        if !converged {
            return Err(Error::NoConvergence {
                reason: "the incomplete gamma small-a series reached its term limit",
            });
        }
        (u * (T::ONE + a * r), -e.exp_m1() - u * a * r)
    };
    Ok((value(p)?, value(q)?))
}

/// The regularized lower incomplete gamma function `P(a, x)`.
/// It gives the chance that a gamma-distributed random value is at most `x`: use it for waiting
/// times and the chi-squared test.
///
/// `P(a, x) = integral from 0 to x of t^(a-1) exp(-t) dt / Gamma(a)`.
///
/// # Usage
///
/// Use this for a gamma distribution's lower-tail probability, with dimensionless
/// shape `a` and dimensionless `x` (divide a measured value by its scale first).
/// Both inputs must be finite, with `a > 0` and `x >= 0`; negative zero `x` is invalid.
/// At `x = +0` the result is exactly 0. This is a regularized probability, not an
/// unnormalized integral. Use [`gamma_q`] for the upper tail rather
/// than subtracting a value near 1 from 1, which can lose precision.
/// Results below the smallest normal value are rounded, possibly to 0.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `a` is nonfinite or `a <= 0`; then `x` is nonfinite,
///   negative, or negative zero. Arguments are checked in signature order.
/// - [`Error::NoConvergence`]: the supplied inputs cause a series or continued
///   fraction to reach its term limit before convergence.
/// - [`Error::NoValue`]: the supplied inputs produce a nonfinite computed tail.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma_p;
/// assert_eq!(gamma_p(2.0_f64, 0.0).unwrap(), 0.0);
/// assert!((gamma_p(1.0_f64, 1.0).unwrap() - (1.0 - libm::exp(-1.0))).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// [`gamma_q`] is the other tail, and the two add up to 1.
/// [`gamma_p_inv`](crate::gamma_inv::gamma_p_inv) runs it backward. See the [incomplete gamma
/// function](https://en.wikipedia.org/wiki/Incomplete_gamma_function).
///
/// # See also
///
/// - [`gamma_q`]: the upper-tail probability.
/// - [`crate::gamma_p_inv`]: recover `x` from a lower-tail probability.
/// - [`crate::gamma()`]: the complete gamma function used for normalization.
///
/// # References
///
/// Method: `docs/methods/incomplete_gamma.md#gamma_p`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 8.2.4; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/incomplete_gamma.yaml`.
pub fn gamma_p<T: Float>(a: T, x: T) -> Result<T, Error> {
    gamma_pq(a, x).map(|(p, _)| p)
}

/// The regularized upper incomplete gamma function `Q(a, x) = 1 - P(a, x)`.
/// It gives the chance that a gamma-distributed random value is above `x`: use it for a small upper
/// tail such as a p-value.
///
/// `Q(a, x) = integral from x to infinity of t^(a-1) exp(-t) dt / Gamma(a)`.
///
/// # Usage
///
/// Use this for a gamma distribution's upper-tail probability, with dimensionless
/// shape `a` and dimensionless `x` (divide a measured value by its scale first).
/// Both inputs must be finite, with `a > 0` and `x >= 0`; negative zero `x` is invalid.
/// At `x = +0` the result is exactly 1. This is a regularized probability, not an
/// unnormalized integral. Use [`gamma_p`] for the lower tail rather
/// than subtracting a value near 1 from 1, which can lose precision.
/// Results below the smallest normal value are rounded, possibly to 0.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: `a` is nonfinite or `a <= 0`; then `x` is nonfinite,
///   negative, or negative zero. Arguments are checked in signature order.
/// - [`Error::NoConvergence`]: the supplied inputs cause a series or continued
///   fraction to reach its term limit before convergence.
/// - [`Error::NoValue`]: the supplied inputs produce a nonfinite computed tail.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma_q;
/// assert_eq!(gamma_q(2.0_f32, 0.0).unwrap(), 1.0);
/// assert!((gamma_q(1.0_f64, 1.0).unwrap() - libm::exp(-1.0)).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// [`gamma_p`] is the lower tail.
/// [`gamma_q_inv`](crate::gamma_inv::gamma_q_inv) runs it backward. See the [chi-squared
/// distribution](https://en.wikipedia.org/wiki/Chi-squared_distribution) for the link to the chi-
/// squared test.
///
/// # See also
///
/// - [`gamma_p`]: the lower-tail probability.
/// - [`crate::gamma_q_inv`]: recover `x` from an upper-tail probability.
/// - [`crate::gamma()`]: the complete gamma function used for normalization.
///
/// # References
///
/// Method: `docs/methods/incomplete_gamma.md#gamma_q`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 8.2.4, 8.2.5; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/incomplete_gamma.yaml`.
pub fn gamma_q<T: Float>(a: T, x: T) -> Result<T, Error> {
    gamma_pq(a, x).map(|(_, q)| q)
}
// Uncertain forms. The order `n` is a whole number and stays exact; the slope in `x` is
// `-E_(n-1)(x)` for `n >= 1` and `-e^(-x) (1/x + 1/x^2)` for `n = 0`.

/// The order of a whole `f64` value from 0 to 1000; 1001 when it is none (the plain call refuses it).
fn order(v: f64) -> u32 {
    (0..=1000_u32)
        .find(|&i| f64::from(i).to_bits() == v.to_bits())
        .unwrap_or(1001)
}

const EXPINT_RULE: NRule<2> = NRule {
    names: ["n", "x"],
    lo: [f64::NEG_INFINITY, 0.0],
    hi: [f64::INFINITY, f64::INFINITY],
    plain64: |v| expint_en::<f64>(order(v[0]), v[1]),
    grad: |v, _y| {
        let [n, x] = *v;
        let k = order(n);
        let slope = if k == 0 {
            -(-x).exp() * (1.0 / x + 1.0 / (x * x))
        } else {
            -expint_en::<f64>(k - 1, x).unwrap_or(f64::INFINITY)
        };
        [0.0, slope]
    },
};

const E1_RULE: NRule<1> = NRule {
    names: ["x"],
    lo: [0.0],
    hi: [f64::INFINITY],
    plain64: |v| expint_e1::<f64>(v[0]),
    grad: |v, _y| {
        let [x] = *v;
        [-(-x).exp() / x]
    },
};

/// [`expint_en`] for a measured `x`; the order `n` is a whole number and stays exact.
///
/// # Usage
///
/// `n` is plain. One [`Measured`] number for `x`. The value has the bits of the plain result.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::incomplete_gamma::{expint_en, expint_en_u};
/// let x = Measured::new(2.0_f64, 0.01).unwrap();
/// let r = expint_en_u(3, x).unwrap();
/// assert_eq!(r.value.to_bits(), expint_en(3, 2.0_f64).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`expint_en`]: the plain call.
/// - [`expint_en_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`expint_en`]; method: `docs/methods/incomplete_gamma.md#expint_en`.
pub fn expint_en_u<T: Float>(n: u32, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    nary_u(
        [Measured::exact(T::from_f64(f64::from(n))), x],
        |v| expint_en(order(v[0].to_f64()), v[1]),
        &EXPINT_RULE,
    )
}

/// [`expint_en`] with one-element arrays for `x`, an optional correlation matrix and the gradient.
///
/// # Usage
///
/// `n` is plain. The gradient holds the full derivative in `x`, also when `x` is exact.
///
/// # Errors
///
/// As [`expint_en_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::incomplete_gamma::expint_en_propagate;
/// let r = expint_en_propagate(1, [1.0_f64], [0.0], None).unwrap();
/// assert!(r.gradient[0] < 0.0);
/// ```
///
/// # See also
///
/// - [`expint_en_u`]: the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`expint_en`]; method: `docs/methods/incomplete_gamma.md#expint_en`.
pub fn expint_en_propagate<T: Float>(
    n: u32,
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [x] = value;
    let [s] = std_dev;
    let mut c = [[T::ZERO, T::ZERO], [T::ZERO, T::ONE]];
    if let Some(row) = c.first_mut() {
        if let Some(e) = row.first_mut() {
            *e = T::ONE;
        }
    }
    if let Some([[r]]) = correlation {
        if let Some(e) = c.get_mut(1).and_then(|row| row.get_mut(1)) {
            *e = r;
        }
    }
    let r = nary(
        [T::from_f64(f64::from(n)), x],
        [T::ZERO, s],
        Some(c),
        |v| expint_en(order(v[0].to_f64()), v[1]),
        &EXPINT_RULE,
    )?;
    let [_, g] = r.gradient;
    Ok(Propagated {
        output: r.output,
        gradient: [g],
    })
}

/// [`expint_e1`] for a measured `x`: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for `x`. The value has the bits of the plain result.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::incomplete_gamma::{expint_e1, expint_e1_u};
/// let x = Measured::new(2.0_f64, 0.01).unwrap();
/// let r = expint_e1_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), expint_e1(2.0_f64).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`expint_e1`]: the plain call.
/// - [`expint_e1_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`expint_e1`]; method: `docs/methods/incomplete_gamma.md#expint_e1`.
pub fn expint_e1_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    nary_u([x], |v| expint_e1(v[0]), &E1_RULE)
}

/// [`expint_e1`] with arrays of value and standard deviation, an optional correlation matrix
/// and the gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input.
///
/// # Errors
///
/// As [`expint_e1_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::incomplete_gamma::expint_e1_propagate;
/// let r = expint_e1_propagate([1.0_f64], [0.0], None).unwrap();
/// assert!(r.gradient[0] < 0.0);
/// ```
///
/// # See also
///
/// - [`expint_e1_u`]: the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`expint_e1`]; method: `docs/methods/incomplete_gamma.md#expint_e1`.
pub fn expint_e1_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    nary(value, std_dev, correlation, |v| expint_e1(v[0]), &E1_RULE)
}

// Uncertain forms of `gamma_p` and `gamma_q`. The slope in `x` is the density
// `x^(a-1) e^(-x) / Gamma(a)`. The slope in `a` comes from the exact derivative of the same
// series (for `x < a + 1`) or continued fraction (otherwise), carried with a dual number.

/// A number with its derivative with respect to `a`.
#[derive(Clone, Copy)]
struct Dual {
    v: f64,
    d: f64,
}

impl Dual {
    fn new(v: f64, d: f64) -> Self {
        Self { v, d }
    }
    fn add(self, o: Self) -> Self {
        Self::new(self.v + o.v, self.d + o.d)
    }
    fn mul(self, o: Self) -> Self {
        Self::new(self.v * o.v, self.d * o.v + self.v * o.d)
    }
    fn scale(self, k: f64) -> Self {
        Self::new(self.v * k, self.d * k)
    }
}

/// The density `x^(a-1) e^(-x) / Gamma(a)` of the gamma distribution, in `f64`.
pub(crate) fn gamma_density(a: f64, x: f64) -> f64 {
    if x == 0.0 {
        return if a < 1.0 {
            f64::INFINITY
        } else if a - 1.0 == 0.0 {
            1.0
        } else {
            0.0
        };
    }
    ((a - 1.0) * x.ln() - x - ln_gamma_core::<f64>(a)).exp()
}

/// The exact derivative of `P(a, x)` with respect to `a`, in `f64`.
pub(crate) fn gamma_p_da(a: f64, x: f64) -> f64 {
    if x == 0.0 {
        return 0.0;
    }
    let lx = x.ln();
    if x >= a + 1.0 {
        let pre = (a * lx - x - ln_gamma_core::<f64>(a)).exp();
        let dpre = pre * (lx - crate::polygamma::digamma::<f64>(a).unwrap_or(f64::NAN));
        // Forward recurrence of the continued fraction with its derivative.
        let b0 = Dual::new(x + 1.0 - a, -1.0);
        let (mut a_prev, mut a_cur) = (Dual::new(1.0, 0.0), b0);
        let (mut b_prev, mut b_cur) = (Dual::new(0.0, 0.0), Dual::new(1.0, 0.0));
        let mut f = a_cur.v / b_cur.v;
        let mut df = a_cur.d / b_cur.v;
        for j in 1..200_000_u32 {
            let jf = f64::from(j);
            let num = Dual::new(-jf * (jf - a), jf);
            let den = Dual::new(x + 2.0 * jf + 1.0 - a, -1.0);
            let a_next = den.mul(a_cur).add(num.mul(a_prev));
            let b_next = den.mul(b_cur).add(num.mul(b_prev));
            a_prev = a_cur;
            b_prev = b_cur;
            a_cur = a_next;
            b_cur = b_next;
            let scale = 1.0 / b_cur.v.abs().max(f64::MIN_POSITIVE);
            if !scale.is_finite() {
                return f64::NAN;
            }
            if b_cur.v.abs() > 1e150 || b_cur.v.abs() < 1e-150 {
                a_prev = a_prev.scale(scale);
                b_prev = b_prev.scale(scale);
                a_cur = a_cur.scale(scale);
                b_cur = b_cur.scale(scale);
            }
            let f_new = a_cur.v / b_cur.v;
            let df_new = (a_cur.d - f_new * b_cur.d) / b_cur.v;
            let done = (f_new - f).abs() <= 1e-17 * f_new.abs()
                && (df_new - df).abs() <= 1e-15 * df_new.abs().max(f_new.abs());
            f = f_new;
            df = df_new;
            if done {
                break;
            }
        }
        let dq = dpre / f - pre * df / (f * f);
        -dq
    } else {
        let pre = (a * lx - x - ln_gamma_core::<f64>(a + 1.0)).exp();
        let dpre = pre * (lx - crate::polygamma::digamma::<f64>(a + 1.0).unwrap_or(f64::NAN));
        let mut t = Dual::new(1.0, 0.0);
        let mut s = t;
        for n in 1..=200_000_u32 {
            let den = a + f64::from(n);
            t = Dual::new(t.v * x / den, t.d * x / den - t.v * x / (den * den));
            s = s.add(t);
            if t.v <= s.v * 1e-17 && t.d.abs() <= s.v * 1e-16 {
                break;
            }
        }
        dpre * s.v + pre * s.d
    }
}

const GAMMA_P_RULE: NRule<2> = NRule {
    names: ["a", "x"],
    lo: [0.0, 0.0],
    hi: [f64::INFINITY, f64::INFINITY],
    plain64: |v| gamma_p::<f64>(v[0], v[1]),
    grad: |v, _y| [gamma_p_da(v[0], v[1]), gamma_density(v[0], v[1])],
};

const GAMMA_Q_RULE: NRule<2> = NRule {
    names: ["a", "x"],
    lo: [0.0, 0.0],
    hi: [f64::INFINITY, f64::INFINITY],
    plain64: |v| gamma_q::<f64>(v[0], v[1]),
    grad: |v, _y| [-gamma_p_da(v[0], v[1]), -gamma_density(v[0], v[1])],
};

/// [`gamma_p`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`gamma_p`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// # Errors
///
/// The plain error of [`gamma_p`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::incomplete_gamma::{gamma_p, gamma_p_u};
/// let a = Measured::new(2.0_f64, 0.01).unwrap();
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = gamma_p_u(a, x).unwrap();
/// assert_eq!(r.value.to_bits(), gamma_p(2.0_f64, 1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gamma_p`]: the plain call.
/// - [`gamma_p_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`gamma_p`]; method: `docs/methods/incomplete_gamma.md#gamma_p`.
pub fn gamma_p_u<T: Float>(a: Measured<T>, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    nary_u([a, x], |v| gamma_p(v[0], v[1]), &GAMMA_P_RULE)
}

/// [`gamma_p`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`gamma_p_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::incomplete_gamma::gamma_p_propagate;
/// let p = gamma_p_propagate([2.0_f64, 1.5], [0.0; 2], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`gamma_p_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`gamma_p`]; method: `docs/methods/incomplete_gamma.md#gamma_p`.
pub fn gamma_p_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| gamma_p(v[0], v[1]),
        &GAMMA_P_RULE,
    )
}

/// [`gamma_q`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`gamma_q`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// # Errors
///
/// The plain error of [`gamma_q`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::incomplete_gamma::{gamma_q, gamma_q_u};
/// let a = Measured::new(2.0_f64, 0.01).unwrap();
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = gamma_q_u(a, x).unwrap();
/// assert_eq!(r.value.to_bits(), gamma_q(2.0_f64, 1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gamma_q`]: the plain call.
/// - [`gamma_q_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`gamma_q`]; method: `docs/methods/incomplete_gamma.md#gamma_q`.
pub fn gamma_q_u<T: Float>(a: Measured<T>, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    nary_u([a, x], |v| gamma_q(v[0], v[1]), &GAMMA_Q_RULE)
}

/// [`gamma_q`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`gamma_q_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::incomplete_gamma::gamma_q_propagate;
/// let p = gamma_q_propagate([2.0_f64, 1.5], [0.0; 2], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`gamma_q_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`gamma_q`]; method: `docs/methods/incomplete_gamma.md#gamma_q`.
pub fn gamma_q_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| gamma_q(v[0], v[1]),
        &GAMMA_Q_RULE,
    )
}

#[rustfmt::skip]
#[path = "generated/incomplete_gamma.rs"]
mod forms;
pub use forms::*;
