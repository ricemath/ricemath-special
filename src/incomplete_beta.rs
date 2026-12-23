//! The regularized incomplete beta function
//! `I_x(a, b) = (1 / B(a, b)) * integral from 0 to x of t^(a-1) (1 - t)^(b-1) dt`.
//!
//! Status: implemented. Row `INCOMPLETE-BETA` writes this module and its test file
//! `tests/incomplete_beta.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn beta_inc<T: Float>(a: T, b: T, x: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/incomplete_beta.yaml` | `beta_inc` | `values.tsv beta_inc` |
//!
//! Input rules: `crate::error::check_positive("a", a)`, `check_positive("b", b)`, then
//! `crate::error::check_range("x", x, 0, 1)`. `I_0 = 0`, `I_1 = 1`. A result below the
//! smallest normal value is returned rounded (possibly 0).
//!
//! Method (design point C7 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `ln_gamma_core` is the
//! crate-internal helper of `crate::gamma` (the row of `ln_beta` runs at the same time; do not
//! call it):
//!
//! ```text
//! lnb = ln_gamma_core(a) + ln_gamma_core(b) - ln_gamma_core(a + b)
//! x < (a + 1) / (a + b + 2):            (no swap)
//!   pre = exp(a ln x + b ln_1p(-x) - lnb - ln a);  (p, q, y) = (a, b, x)
//! otherwise:                            (swap: I_x(a, b) = 1 - I_(1-x)(b, a))
//!   pre = exp(b ln_1p(-x) + a ln x - lnb - ln b);  (p, q, y) = (b, a, 1 - x)
//! f = crate::cf::continued_fraction(1, |j| (d_j, 1), 200_000) with, for m >= 0,
//!   d_(2m+1) = -(p + m)(p + q + m) y / ((p + 2m)(p + 2m + 1))
//!   d_(2m)   = m (q - m) y / ((p + 2m - 1)(p + 2m))
//! v = pre / f;  I = v (no swap) or 1 - v (swap)
//! ```
//!
//! In the swapped case the prefactor uses `ln x` and `ln_1p(-x)` of the exact `x`, not of
//! the rounded `1 - x`.

use crate::cf::continued_fraction;
use crate::error::{Error, check_finite, check_non_negative, check_positive, check_range, value};
use crate::float::Float;
use crate::gamma::ln_gamma_core;

/// The regularized incomplete beta function
/// `I_x(a, b) = integral_0^x t^(a-1) (1-t)^(b-1) dt / B(a, b)`.
/// It gives the chance that a beta-distributed random value is at most `x`: use it for rates and
/// fractions, and for t, F and binomial tests.
///
/// # Usage
///
/// Use for a beta-distribution cumulative probability, already divided by
/// [`beta`](crate::beta()); use [`beta_inc_inv`](crate::beta_inc_inv()) for a quantile.
/// All inputs are dimensionless: finite shapes `a > 0`, `b > 0`, and finite
/// coordinate `x` in `[0, 1]`. The endpoints return exactly 0 and 1.
/// Do not confuse this regularized value with the unnormalized integral.
/// Use [`beta_inc_c`] for the complement without losing a small upper tail
/// to subtraction. Underflow returns a rounded value.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: invalid `a`, `b`, or `x`, checked in that order.
/// - [`Error::NoConvergence`]: the continued fraction exceeds its term limit.
/// - [`Error::NoValue`]: the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_special::beta_inc;
/// assert_eq!(beta_inc(2.0_f64, 3.0, 0.0).unwrap(), 0.0);
/// assert_eq!(beta_inc(2.0_f64, 3.0, 1.0).unwrap(), 1.0);
/// // I_x(1, 1) = x, within 16 machine epsilons here.
/// assert!((beta_inc(1.0_f64, 1.0, 0.25).unwrap() - 0.25).abs()
///     <= 16.0 * f64::EPSILON * 0.25);
/// ```
///
/// # How it fits
///
/// [`beta_inc_c`] gives the upper tail, and
/// [`beta_inc_inv`](crate::beta_inc_inv::beta_inc_inv) runs it backward.
/// [`student_t_cdf`],
/// [`f_cdf`] and
/// [`binomial_cdf`] build on it. See the [incomplete beta
/// function](https://en.wikipedia.org/wiki/Beta_function#Incomplete_beta_function).
///
/// # See also
///
/// - [`beta_inc_inv`](crate::beta_inc_inv()): inverse in the coordinate x.
/// - [`beta`](crate::beta()): complete normalization integral.
pub fn beta_inc<T: Float>(a: T, b: T, x: T) -> Result<T, Error> {
    let (v, swap) = beta_inc_parts(a, b, x)?;
    value(if swap { T::ONE - v } else { v })
}

/// The complement `1 - I_x(a, b)` of the regularized incomplete beta function.
///
/// # Usage
///
/// Use this function for the upper beta tail, especially when [`beta_inc`] is near 1.
/// All arguments and the returned probability are dimensionless.
///
/// Both shapes must be finite and positive, and `x` finite and in `[0, 1]`.
/// The endpoints return exactly 1 and 0. The upper tail is evaluated directly
/// on the swapped side, avoiding cancellation when `I_x` is near 1.
/// Results below the smallest normal value are rounded, possibly to 0.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: invalid `a`, `b`, or `x`, checked in that order.
/// - [`Error::NoConvergence`]: the continued fraction exceeds its term limit.
/// - [`Error::NoValue`]: the computed result is not finite in the chosen type.
///
/// # Examples
///
/// ```
/// use ricemath_special::incomplete_beta::beta_inc_c;
/// assert_eq!(beta_inc_c(2.0_f64, 3.0, 0.0).unwrap(), 1.0);
/// assert_eq!(beta_inc_c(2.0_f64, 3.0, 1.0).unwrap(), 0.0);
/// assert!((beta_inc_c(1.0_f64, 3.0, 0.9).unwrap() - 0.001).abs()
///     <= 64.0 * f64::EPSILON * 0.001);
/// ```
///
/// # How it fits
///
/// It is the upper tail that goes with [`beta_inc`].
/// [`beta_inc_inv`](crate::beta_inc_inv::beta_inc_inv) inverts the lower tail. See the [incomplete
/// beta function](https://en.wikipedia.org/wiki/Beta_function#Incomplete_beta_function).
///
/// # See also
///
/// [`beta_inc`] gives the lower tail; [`crate::beta_inc_inv::beta_inc_inv`]
/// inverts the lower-tail probability.
pub fn beta_inc_c<T: Float>(a: T, b: T, x: T) -> Result<T, Error> {
    let (v, swap) = beta_inc_parts(a, b, x)?;
    value(if swap { v } else { T::ONE - v })
}

fn beta_inc_parts<T: Float>(a: T, b: T, x: T) -> Result<(T, bool), Error> {
    check_positive("a", a)?;
    check_positive("b", b)?;
    check_range("x", x, T::ZERO, T::ONE)?;
    if x == T::ZERO {
        return Ok((T::ZERO, false));
    }
    if x == T::ONE {
        return Ok((T::ZERO, true));
    }

    // Symmetry fixes this value exactly, avoiding prefactor rounding at the midpoint.
    if a == b && x == T::HALF {
        return Ok((T::HALF, false));
    }

    let lnb = ln_gamma_core(a) + ln_gamma_core(b) - ln_gamma_core(a + b);
    let swap = x >= (a + T::ONE) / (a + b + T::TWO);
    let (pre, p, q, y) = if swap {
        (
            (b * (-x).ln_1p() + a * x.ln() - lnb - b.ln()).exp(),
            b,
            a,
            T::ONE - x,
        )
    } else {
        (
            (a * x.ln() + b * (-x).ln_1p() - lnb - a.ln()).exp(),
            a,
            b,
            x,
        )
    };
    let f = continued_fraction(
        T::ONE,
        |j| {
            let m = T::from_f64(f64::from(j / 2));
            let twice_m = T::TWO * m;
            let d = if j % 2 == 1 {
                -(p + m) * (p + q + m) * y / ((p + twice_m) * (p + twice_m + T::ONE))
            } else {
                m * (q - m) * y / ((p + twice_m - T::ONE) * (p + twice_m))
            };
            (d, T::ONE)
        },
        200_000,
    )?;
    let v = pre / f;
    Ok((v, swap))
}

/// Student t cumulative probability with finite `df > 0` and finite `t`.
/// # Usage
/// Returns `P(T <= t)` using the smaller beta coordinate.
/// # Errors
/// Invalid inputs are checked in signature order; beta evaluation errors propagate.
/// # Examples
/// `ricemath_special::incomplete_beta::student_t_cdf(2.0, 0.0)` returns `Ok(0.5)`.
///
/// # How it fits
///
/// It is built on [`beta_inc`] and
/// [`beta_inc_c`]. See the [Student's
/// t-distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution).
///
/// # See also
/// [`beta_inc`], [`beta_inc_c`].
pub fn student_t_cdf<T: Float>(df: T, t: T) -> Result<T, Error> {
    check_positive("df", df)?;
    check_finite("t", t)?;
    let s = t.abs() / df.sqrt();
    let h = if s < T::ONE {
        let r = s * s;
        beta_inc_c(T::HALF, df / T::TWO, r / (T::ONE + r))? / T::TWO
    } else {
        let r = (T::ONE / s) * (T::ONE / s);
        beta_inc(df / T::TWO, T::HALF, r / (T::ONE + r))? / T::TWO
    };
    Ok(if t <= T::ZERO { h } else { T::ONE - h })
}

/// F distribution cumulative probability for finite positive degrees and finite `x >= 0`.
/// # Usage
/// Returns `P(F <= x)` using the beta coordinate away from one.
/// # Errors
/// Invalid inputs are checked in signature order; beta evaluation errors propagate.
/// # Examples
/// `ricemath_special::incomplete_beta::f_cdf(2.0, 3.0, 0.0)` returns `Ok(0.0)`.
///
/// # How it fits
///
/// It is built on [`beta_inc`] and
/// [`beta_inc_c`]. [`f_sf`] gives the upper tail. See the
/// [F-distribution](https://en.wikipedia.org/wiki/F-distribution).
///
/// # See also
/// [`f_sf`].
pub fn f_cdf<T: Float>(d1: T, d2: T, x: T) -> Result<T, Error> {
    let (a, b, z, swap) = f_coordinate(d1, d2, x)?;
    if swap {
        beta_inc_c(b, a, z)
    } else {
        beta_inc(a, b, z)
    }
}

/// F distribution survival probability for finite positive degrees and finite `x >= 0`.
/// # Usage
/// Returns `P(F > x)` directly, preserving a small upper tail.
/// # Errors
/// Invalid inputs are checked in signature order; beta evaluation errors propagate.
/// # Examples
/// `ricemath_special::incomplete_beta::f_sf(2.0, 3.0, 0.0)` returns `Ok(1.0)`.
///
/// # How it fits
///
/// It is built on [`beta_inc`] and
/// [`beta_inc_c`]. [`f_cdf`] gives the lower tail. See the
/// [F-distribution](https://en.wikipedia.org/wiki/F-distribution).
///
/// # See also
/// [`f_cdf`].
pub fn f_sf<T: Float>(d1: T, d2: T, x: T) -> Result<T, Error> {
    let (a, b, z, swap) = f_coordinate(d1, d2, x)?;
    if swap {
        beta_inc(b, a, z)
    } else {
        beta_inc_c(a, b, z)
    }
}

fn f_coordinate<T: Float>(d1: T, d2: T, x: T) -> Result<(T, T, T, bool), Error> {
    check_positive("d1", d1)?;
    check_positive("d2", d2)?;
    check_non_negative("x", x)?;
    let mut r = if x <= T::ONE {
        (d1 * x) / d2
    } else {
        d1 / (d2 / x)
    };
    if x > T::ZERO && (r == T::ZERO || !r.is_finite()) {
        r = (d1.ln() + x.ln() - d2.ln()).exp();
    }
    let swap = r > T::ONE;
    if swap {
        r = T::ONE / r;
    }
    Ok((d1 / T::TWO, d2 / T::TWO, r / (T::ONE + r), swap))
}

/// Binomial cumulative probability for whole finite `k`, whole finite `n >= 0`, and `p` in `[0,1]`.
/// # Usage
/// Returns `P(X <= k)`, including zero below the support and one at or above `n`.
/// # Errors
/// Invalid inputs are checked in signature order; beta evaluation errors propagate.
/// # Examples
/// `ricemath_special::incomplete_beta::binomial_cdf(10.0, 10.0, 0.5)` returns `Ok(1.0)`.
///
/// # How it fits
///
/// It is built on [`beta_inc_c`]. See the [binomial
/// distribution](https://en.wikipedia.org/wiki/Binomial_distribution).
///
/// # See also
/// [`beta_inc_c`].
pub fn binomial_cdf<T: Float>(k: T, n: T, p: T) -> Result<T, Error> {
    check_finite("k", k)?;
    check_range("k", k, k.floor(), k.floor())?;
    check_non_negative("n", n)?;
    check_range("n", n, n.floor(), n.floor())?;
    check_range("p", p, T::ZERO, T::ONE)?;
    if k < T::ZERO {
        return Ok(T::ZERO);
    }
    if k >= n {
        return Ok(T::ONE);
    }
    beta_inc_c(k + T::ONE, n - k, p)
}

#[cfg(test)]
mod mutation_tests {
    use super::f_coordinate;
    use crate::float::Float;

    // Given exact dyadic ratios, when coordinates are formed, then ordinary paths stay exact.
    #[test]
    fn ordinary_coordinates_and_swap_boundary() {
        for (d1, d2, x, z, swap) in [
            (2.0_f64, 2.0, 0.5, 1.0_f64 / 3.0, false),
            (2.0, 2.0, -0.0, -0.0, false),
            (2.0, 2.0, 0.0, 0.0, false),
            (2.0, 2.0, 1.0, 0.5, false),
            (2.0, 2.0, 2.0, 1.0 / 3.0, true),
            (f64::MAX, f64::MAX, 0.5, 1.0_f64 / 3.0, false),
            (f64::MAX, f64::MAX, 2.0, 1.0 / 3.0, true),
        ] {
            let (a, b, coordinate, reflected) = f_coordinate(d1, d2, x).unwrap();
            assert_eq!(a, d1 / 2.0);
            assert_eq!(b, d2 / 2.0);
            assert_eq!(coordinate.to_bits(), z.to_bits());
            assert_eq!(reflected, swap);
        }
    }

    // Given underflow in an intermediate product, when forming the ratio, then logs recover it.
    #[test]
    fn recover_intermediate_underflow() {
        let tiny = f64::from_bits(1);
        let (_, _, z, swap) = f_coordinate(tiny, tiny, 0.25).unwrap();
        assert!(Float::abs(z - 0.2) < 1e-13);
        assert!(!swap);
        let (_, _, z, swap) = f_coordinate(tiny, tiny, 4.0).unwrap();
        assert!(Float::abs(z - 0.2) < 1e-13);
        assert!(swap);
    }
}
