//! The beta function `B(a, b) = Gamma(a) Gamma(b) / Gamma(a + b)` and `ln B(a, b)` for
//! `a > 0`, `b > 0`.
//!
//! Status: implemented. Row `BETA-AND-LN-BETA` writes this module and its test file
//! `tests/beta.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn beta<T: Float>(a: T, b: T) -> Result<T, Error>
//! pub fn ln_beta<T: Float>(a: T, b: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/beta.yaml` | `beta`, `ln_beta` | `values.tsv beta`, `values.tsv ln_beta` |
//!
//! Input rules: `crate::error::check_positive("a", a)`, then `check_positive("b", b)`
//! (release 0.1 takes positive arguments only); the result through `crate::error::value`
//! (an overflow, for example `beta(1e-300, 1e-300)` in `f32`, is `NoValue`; an underflow
//! is returned rounded).
//!
//! Method (design point C5 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). Swap so that
//! `a <= b`; `c = a + b`; `limit = crate::gamma::gamma_limit::<T>() - 2`
//! (170 or 34: Gamma is finite below it); `XS = 10`;
//! `gamma_core`, `ln_gamma_core`, `stirling_series` (`S`) and `ln_gamma_difference` (`L`) are
//! the crate-internal helpers of `crate::gamma`:
//!
//! ```text
//! ln_beta:
//!   c < limit:   ln(gamma_core(a) * (gamma_core(b) / gamma_core(c)))
//!   a >= XS:     (a - 0.5) * -ln_1p(b / a) + (b - 0.5) * -ln_1p(a / b) - 0.5 * ln(c)
//!                + LN_SQRT_2PI + S(a) + S(b) - S(c)
//!   otherwise:   ln_gamma_core(a) - L(b, a)          (here b >= XS)
//! beta:
//!   c < limit:   gamma_core(a) * (gamma_core(b) / gamma_core(c))
//!   otherwise:   exp(ln_beta(a, b))
//! ```
//!
//! The middle form of `ln_beta` has no cancellation of large logarithms: it is the sum of
//! the three Stirling forms with `ln(a / c) = -ln_1p(b / a)`. `ln_gamma(a) + ln_gamma(b) -
//! ln_gamma(c)` loses all bits for `a = 1`, `b = 1e10`: the fixtures have such rows.

use crate::error::{Error, check_positive, value};
use crate::float::Float;
use crate::gamma::{
    XS, gamma_core, gamma_limit, ln_gamma_core, ln_gamma_difference, stirling_series,
};
use crate::generated::consts as k;
use crate::polygamma::digamma;
use crate::uncertain::{Measured, NRule, Propagated, Uncertain, UncertainError, nary, nary_u};

// Both arguments have been checked; sort before choosing a method for exact symmetry.
fn ordered<T: Float>(a: T, b: T) -> (T, T) {
    if a <= b { (a, b) } else { (b, a) }
}

// Arguments are positive and ordered, a <= b.
fn ln_beta_core<T: Float>(a: T, b: T) -> T {
    let c = a + b;
    if c < gamma_limit::<T>() - T::TWO {
        (gamma_core(a) * (gamma_core(b) / gamma_core(c))).ln()
    } else if a >= T::from_f64(XS) {
        (a - T::HALF) * -(b / a).ln_1p() + (b - T::HALF) * -(a / b).ln_1p() - T::HALF * c.ln()
            + T::from_f64(k::LN_SQRT_2PI)
            + stirling_series(a)
            + stirling_series(b)
            - stirling_series(c)
    } else {
        ln_gamma_core(a) - ln_gamma_difference(b, a)
    }
}

/// The beta function `B(a, b) = Gamma(a) Gamma(b) / Gamma(a + b)`.
/// It is the scale factor of the beta distribution, built from three gamma values.
///
/// # Usage
///
/// Use for beta integrals or the normalization of a beta density; use
/// [`ln_beta`] when working with logarithms or very small values.
/// Both inputs are dimensionless, finite shapes with `a > 0` and `b > 0`.
/// Zero and negative shapes are invalid. Underflow returns a rounded value,
/// possibly 0; use the logarithm if that would lose information.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: an argument is NaN, infinite or not positive;
///   `"a"` is checked before `"b"`.
/// - [`Error::NoValue`]: the result overflows the floating-point type.
///
/// # Examples
///
/// ```
/// use ricemath_special::beta;
/// // B(2, 3) = 1/12.
/// assert!((beta(2.0_f64, 3.0).unwrap() - 1.0 / 12.0).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use [`ln_beta`] when the value is very small or very large, and
/// [`beta_inc`](crate::incomplete_beta::beta_inc) for the chance up to a limit. The value comes
/// from [`gamma`](crate::gamma::gamma). See the [beta
/// function](https://en.wikipedia.org/wiki/Beta_function).
///
/// # See also
///
/// - [`ln_beta`]: natural logarithm of the same quantity.
/// - [`beta_inc`](crate::beta_inc()): regularized integral up to a chosen endpoint.
pub fn beta<T: Float>(a: T, b: T) -> Result<T, Error> {
    check_positive("a", a)?;
    check_positive("b", b)?;
    let (a, b) = ordered(a, b);
    let c = a + b;
    value(if c < gamma_limit::<T>() - T::TWO {
        gamma_core(a) * (gamma_core(b) / gamma_core(c))
    } else {
        ln_beta_core(a, b).exp()
    })
}

/// The natural logarithm of beta, `ln B(a, b)`.
/// It gives the logarithm of the beta function: use it when beta itself is too big or too small to
/// store.
///
/// # Usage
///
/// Use for log normalization without subtracting large gamma logarithms;
/// use [`beta`] when the unlogged value is needed.
/// Both inputs are dimensionless, finite shapes with `a > 0` and `b > 0`.
/// Zero and negative shapes are invalid. The result is a natural logarithm,
/// not a logarithm to base 10.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: an argument is NaN, infinite or not positive;
///   `"a"` is checked before `"b"`.
/// - [`Error::NoValue`]: the result is not finite in the floating-point type.
///
/// # Examples
///
/// ```
/// use ricemath_special::ln_beta;
/// // B(1, b) = 1/b, even when b is large.
/// assert!((ln_beta(1.0_f64, 1e10).unwrap() + 1e10_f64.ln()).abs() < 1e-13);
/// ```
///
/// # How it fits
///
/// [`beta`] gives the plain value. [`ln_gamma`](crate::gamma::ln_gamma) is the
/// one-argument version of the same idea. See the [beta
/// function](https://en.wikipedia.org/wiki/Beta_function).
///
/// # See also
///
/// - [`beta`]: unlogged beta function.
/// - [`ln_gamma`](crate::ln_gamma()): log absolute gamma for a single argument.
pub fn ln_beta<T: Float>(a: T, b: T) -> Result<T, Error> {
    check_positive("a", a)?;
    check_positive("b", b)?;
    let (a, b) = ordered(a, b);
    value(ln_beta_core(a, b))
}
