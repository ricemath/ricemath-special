//! The beta function `B(a, b) = Gamma(a) Gamma(b) / Gamma(a + b)` and `ln B(a, b)` for
//! `a > 0`, `b > 0`.
//!
//! The module and its test file
//! `tests/beta.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/beta.yaml`.
pub fn beta<T: Float>(a: T, b: T) -> Result<T, Error>
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/beta.yaml`.
pub fn ln_beta<T: Float>(a: T, b: T) -> Result<T, Error>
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
///
/// # References
///
/// Method: `docs/methods/beta.md#beta`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/beta.yaml`.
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
///
/// # References
///
/// Method: `docs/methods/beta.md#ln_beta`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/beta.yaml`.
pub fn ln_beta<T: Float>(a: T, b: T) -> Result<T, Error> {
    check_positive("a", a)?;
    check_positive("b", b)?;
    let (a, b) = ordered(a, b);
    value(ln_beta_core(a, b))
}

// Uncertain forms: `_u` takes `Measured` numbers; `_propagate` takes arrays and gives the gradient.

fn psi(x: f64) -> f64 {
    digamma::<f64>(x).unwrap_or(f64::NAN)
}

fn beta_grad(v: &[f64; 2], y: f64) -> [f64; 2] {
    let dab = psi(v[0] + v[1]);
    [y * (psi(v[0]) - dab), y * (psi(v[1]) - dab)]
}

fn ln_beta_grad(v: &[f64; 2], _y: f64) -> [f64; 2] {
    let dab = psi(v[0] + v[1]);
    [psi(v[0]) - dab, psi(v[1]) - dab]
}

const BETA_RULE: NRule<2> = NRule {
    names: ["a", "b"],
    lo: [0.0, 0.0],
    hi: [f64::INFINITY, f64::INFINITY],
    plain64: |v| beta::<f64>(v[0], v[1]),
    grad: beta_grad,
};

const LN_BETA_RULE: NRule<2> = NRule {
    names: ["a", "b"],
    lo: [0.0, 0.0],
    hi: [f64::INFINITY, f64::INFINITY],
    plain64: |v| ln_beta::<f64>(v[0], v[1]),
    grad: ln_beta_grad,
};

/// [`beta`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for `a` and one for `b`. The value has the bits of the plain result.
/// The warning `near_limit` names the input when its value plus or minus 2 standard deviations
/// reaches 0.
///
/// # Errors
///
/// The plain error of [`beta`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::beta::{beta, beta_u};
/// let a = Measured::new(2.0_f64, 0.01).unwrap();
/// let b = Measured::new(3.0_f64, 0.02).unwrap();
/// let r = beta_u(a, b).unwrap();
/// assert_eq!(r.value.to_bits(), beta(2.0_f64, 3.0).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`beta`]: the plain call.
/// - [`beta_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`beta`]; method: `docs/methods/beta.md#beta`.
pub fn beta_u<T: Float>(a: Measured<T>, b: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    nary_u([a, b], |v| beta(v[0], v[1]), &BETA_RULE)
}

/// [`beta`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`beta_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::beta::beta_propagate;
/// let p = beta_propagate([2.0_f64, 3.0], [0.0, 0.0], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0] < 0.0);
/// ```
///
/// # See also
///
/// - [`beta_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`beta`]; method: `docs/methods/beta.md#beta`.
pub fn beta_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| beta(v[0], v[1]),
        &BETA_RULE,
    )
}

/// [`ln_beta`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// As [`beta_u`], for the logarithm.
///
/// # Errors
///
/// The plain error of [`ln_beta`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::beta::{ln_beta, ln_beta_u};
/// let a = Measured::new(2.0_f64, 0.01).unwrap();
/// let b = Measured::new(3.0_f64, 0.02).unwrap();
/// let r = ln_beta_u(a, b).unwrap();
/// assert_eq!(r.value.to_bits(), ln_beta(2.0_f64, 3.0).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`ln_beta`]: the plain call.
/// - [`ln_beta_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`ln_beta`]; method: `docs/methods/beta.md#ln_beta`.
pub fn ln_beta_u<T: Float>(a: Measured<T>, b: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    nary_u([a, b], |v| ln_beta(v[0], v[1]), &LN_BETA_RULE)
}

/// [`ln_beta`] with arrays of value and standard deviation, an optional correlation matrix and
/// the gradient.
///
/// # Usage
///
/// As [`beta_propagate`].
///
/// # Errors
///
/// As [`ln_beta_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::beta::ln_beta_propagate;
/// let p = ln_beta_propagate([2.0_f64, 3.0], [0.1, 0.1], None).unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ln_beta_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`ln_beta`]; method: `docs/methods/beta.md#ln_beta`.
pub fn ln_beta_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| ln_beta(v[0], v[1]),
        &LN_BETA_RULE,
    )
}

#[rustfmt::skip]
#[path = "generated/beta.rs"]
mod forms;
pub use forms::*;
