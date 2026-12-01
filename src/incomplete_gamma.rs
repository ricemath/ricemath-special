//! The regularized incomplete gamma functions `P(a, x)` and `Q(a, x) = 1 - P(a, x)`.
//!
//! Status: implemented. Row `INCOMPLETE-GAMMA-P-Q` writes this module and its test file
//! `tests/incomplete_gamma.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn gamma_p<T: Float>(a: T, x: T) -> Result<T, Error>
//! pub fn gamma_q<T: Float>(a: T, x: T) -> Result<T, Error>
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
use crate::error::{Error, check_non_negative, check_positive, value};
use crate::float::Float;
use crate::gamma::{ln_gamma_1p, ln_gamma_core};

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
///
/// `P(a, x) = integral from 0 to x of t^(a-1) exp(-t) dt / Gamma(a)`.
///
/// # Usage
///
/// Use this for a gamma distribution's lower-tail probability, with dimensionless
/// shape `a` and dimensionless `x` (divide a measured value by its scale first).
/// Both inputs must be finite, with `a > 0` and `x >= 0`; negative zero `x` is invalid.
/// At `x = +0` the result is exactly 0. This is a regularized probability, not an
/// unnormalized integral. Use [`gamma_q`](crate::gamma_q) for the upper tail rather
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
/// # See also
///
/// - [`gamma_q`](crate::gamma_q): the upper-tail probability.
/// - [`gamma_p_inv`](crate::gamma_p_inv): recover `x` from a lower-tail probability.
/// - [`gamma`](crate::gamma): the complete gamma function used for normalization.
pub fn gamma_p<T: Float>(a: T, x: T) -> Result<T, Error> {
    gamma_pq(a, x).map(|(p, _)| p)
}

/// The regularized upper incomplete gamma function `Q(a, x) = 1 - P(a, x)`.
///
/// `Q(a, x) = integral from x to infinity of t^(a-1) exp(-t) dt / Gamma(a)`.
///
/// # Usage
///
/// Use this for a gamma distribution's upper-tail probability, with dimensionless
/// shape `a` and dimensionless `x` (divide a measured value by its scale first).
/// Both inputs must be finite, with `a > 0` and `x >= 0`; negative zero `x` is invalid.
/// At `x = +0` the result is exactly 1. This is a regularized probability, not an
/// unnormalized integral. Use [`gamma_p`](crate::gamma_p) for the lower tail rather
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
/// # See also
///
/// - [`gamma_p`](crate::gamma_p): the lower-tail probability.
/// - [`gamma_q_inv`](crate::gamma_q_inv): recover `x` from an upper-tail probability.
/// - [`gamma`](crate::gamma): the complete gamma function used for normalization.
pub fn gamma_q<T: Float>(a: T, x: T) -> Result<T, Error> {
    gamma_pq(a, x).map(|(_, q)| q)
}
