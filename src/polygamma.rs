//! The digamma function `psi(x)` and the trigamma function `psi'(x)`.
//!
//! Status: implemented. Row `POLYGAMMA-DIGAMMA-TRIGAMMA` writes this module and its test file
//! `tests/polygamma.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn digamma<T: Float>(x: T) -> Result<T, Error>
//! pub fn trigamma<T: Float>(x: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/polygamma.yaml` | `digamma`, `trigamma` | `values.tsv digamma`, `values.tsv trigamma` |
//!
//! Input rules: `crate::error::check_finite("x", x)` first; at a pole
//! (`crate::gamma::is_pole(x)`) return `Err(crate::error::POLE)`; pass the result through
//! `crate::error::value` (an overflow, for example `trigamma(1e-300)`, is `NoValue`).
//!
//! Method (design point C5 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `XS = 10`
//! (`crate::gamma::XS`), `n = crate::gamma::shift(x)`, `z = x + n`, `r = 1 / z^2`,
//! `poly` is `crate::gamma::poly`, the tables are in `crate::generated::consts`:
//!
//! ```text
//! digamma, x > 0:  sum s = 1/x + 1/(x+1) + ... + 1/(x+n-1)   (each term 1 / (x + i))
//!                  digamma = (ln z - 0.5 / z - r * poly(DIGAMMA_ASYMPTOTIC, r)) - s
//! digamma, x < 0:  digamma(1 - x) - PI * cos_pi(x) / sin_pi(x)
//! trigamma, x > 0: sum s = sum of u * u with u = 1 / (x + i), i = 0 .. n-1
//!                  u = 1 / z; trigamma = (u + 0.5 * u * u + u * r * poly(TRIGAMMA_ASYMPTOTIC, r)) + s
//! trigamma, x < 0: -trigamma(1 - x) + PI_SQUARED / (sin_pi(x) * sin_pi(x))
//! ```
//!
//! `sin_pi` and `cos_pi` are `crate::gamma::sin_pi` and `crate::gamma::cos_pi`; `PI_SQUARED`
//! is `crate::generated::consts::PI_SQUARED`. Do not compute `1 / (x + i)^2` as `1 / x.powf(2)`:
//! use `u * u` with `u = 1 / (x + i)`, so a tiny `x` overflows to infinity (then `NoValue`)
//! and does not lose bits in a subnormal square.

use crate::error::{Error, POLE, check_finite, value};
use crate::float::Float;
use crate::gamma::{cos_pi, is_pole, poly, shift, sin_pi};
use crate::generated::consts as k;

/// The digamma function `psi(x) = d ln Gamma(x) / dx`.
///
/// For `x > 0`, `psi(x + 1) = psi(x) + 1 / x`, and for `z >= 10`
/// `psi(z) = ln z - 1 / (2 z) - sum B_2k / (2 k z^(2 k))`. For `x < 0`,
/// `psi(x) = psi(1 - x) - pi cot(pi x)`. `psi(1) = -gamma_E`.
///
/// `x` must be finite. The poles are 0 and the negative integers (`-0.0` included).
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
/// - [`Error::NoValue`]: `x` is a pole, or the result is above the largest finite value of
///   the type.
///
/// # Examples
///
/// ```
/// let v = ricemath_special::polygamma::digamma(1.0_f64).unwrap();
/// let euler = 0.577_215_664_901_532_9;
/// // psi(1) = -gamma_E, within 16 units of machine epsilon.
/// assert!((v + euler).abs() <= 16.0 * f64::EPSILON * euler);
/// assert!(ricemath_special::polygamma::digamma(0.0_f64).is_err());
/// ```
pub fn digamma<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    if is_pole(x) {
        return Err(POLE);
    }
    value(digamma_core(x))
}

/// Digamma at a finite argument that is not a pole. An overflow is infinite.
fn digamma_core<T: Float>(x: T) -> T {
    if x < T::ZERO {
        let d = digamma_core(T::ONE - x);
        return d - T::PI * cos_pi(x) / sin_pi(x);
    }
    let n = shift(x);
    let mut s = T::ZERO;
    for i in 0..n {
        s = s + T::ONE / (x + T::from_f64(f64::from(i)));
    }
    let z = x + T::from_f64(f64::from(n));
    let r = T::ONE / (z * z);
    let asym = z.ln() - T::HALF / z - r * poly(&k::DIGAMMA_ASYMPTOTIC, r);
    asym - s
}

/// The trigamma function `psi'(x)`, the derivative of [`digamma`].
///
/// For `x > 0`, `psi'(x + 1) = psi'(x) - 1 / x^2`, and for `z >= 10`
/// `psi'(z) = 1 / z + 1 / (2 z^2) + sum B_2k / z^(2 k + 1)`. For `x < 0`,
/// `psi'(x) = -psi'(1 - x) + pi^2 / sin^2(pi x)`. `psi'(1) = pi^2 / 6`.
///
/// `x` must be finite. The poles are 0 and the negative integers (`-0.0` included).
/// A tiny `x` makes the result overflow.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
/// - [`Error::NoValue`]: `x` is a pole, or the result is above the largest finite value of
///   the type (for example `trigamma` of a tiny `x`).
///
/// # Examples
///
/// ```
/// let v = ricemath_special::polygamma::trigamma(1.0_f64).unwrap();
/// let pi2_6 = core::f64::consts::PI * core::f64::consts::PI / 6.0;
/// // psi'(1) = pi^2 / 6, within 16 units of machine epsilon.
/// assert!((v - pi2_6).abs() <= 16.0 * f64::EPSILON * pi2_6);
/// assert!(ricemath_special::polygamma::trigamma(-1.0_f64).is_err());
/// ```
pub fn trigamma<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    if is_pole(x) {
        return Err(POLE);
    }
    value(trigamma_core(x))
}

/// Trigamma at a finite argument that is not a pole. An overflow is infinite.
fn trigamma_core<T: Float>(x: T) -> T {
    if x < T::ZERO {
        let t = trigamma_core(T::ONE - x);
        let s = sin_pi(x);
        return -t + T::from_f64(k::PI_SQUARED) / (s * s);
    }
    let n = shift(x);
    let mut s = T::ZERO;
    for i in 0..n {
        // `u * u`, not a power: a tiny `x` overflows to infinity and becomes `NoValue`.
        let u = T::ONE / (x + T::from_f64(f64::from(i)));
        s = s + u * u;
    }
    let z = x + T::from_f64(f64::from(n));
    let r = T::ONE / (z * z);
    let u = T::ONE / z;
    let asym = u + T::HALF * u * u + u * r * poly(&k::TRIGAMMA_ASYMPTOTIC, r);
    asym + s
}
