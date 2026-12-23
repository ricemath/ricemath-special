//! The error function `erf(x)` and the complementary error function `erfc(x) = 1 - erf(x)`.
//!
//! Status: implemented. Row `ERF-AND-ERFC` writes this module and its test file `tests/erf.rs`,
//! and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn erf<T: Float>(x: T) -> Result<T, Error>
//! pub fn erfc<T: Float>(x: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/erf.yaml` | `erf`, `erfc` | `values.tsv erf`, `values.tsv erfc` |
//!
//! Input rules: `crate::error::check_finite("x", x)` (release 0.1 does not take infinite
//! arguments). `erfc` underflows to 0 above about `x = 26.5` (`f64`) and `x = 10` (`f32`).
//!
//! Method (design point C6 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`):
//!
//! ```text
//! series(x), |x| <= 1:  FRAC_2_SQRT_PI * (x - x^3/3 + x^5/(2! 5) - ...)
//!                       term t_n = -t_(n-1) * x^2 / n (t_0 = x), add t_n / (2n + 1);
//!                       stop after the first added term with |term| <= |sum| * EPSILON / 4
//! cfx(x), x > 1:        erfcx(x) = (1 / sqrt(pi)) / f, f = x + (1/2) / (x + 1 / (x + (3/2) / (x + ...)))
//!                       crate::cf::continued_fraction(x, |j| (j / 2, x), 5000), j = 1, 2, ...
//!                       (about 190 terms at x = 1, 10 at x = 10)
//! erf:   |x| <= 1:  series(x);  |x| > 1:  copysign(1 - exp(-x * x) * cfx(|x|), x)
//! erfc:  |x| <= 1:  1 - series(x);  x > 1:  exp(-x * x) * cfx(x);  x < -1:  2 - exp(-x * x) * cfx(-x)
//! ```
//!
//! `1 / sqrt(pi)` is `T::FRAC_2_SQRT_PI * T::HALF`. Do not compute `erfc(x)` as
//! `1 - erf(x)` for `x > 1`: it loses all bits for a large `x`; the fixtures have such rows.

use crate::cf::continued_fraction;
use crate::error::{Error, check_finite, value};
use crate::float::Float;

/// Taylor series of `erf` for `|x| <= 1` (module doc). `t_0 = x`; then
/// `t_n = -t_(n-1) * x^2 / n` and the added term is `t_n / (2n + 1)`.
fn series<T: Float>(x: T) -> T {
    let x2 = x * x;
    let mut t = x;
    let mut sum = x;
    let mut n: u32 = 0;
    let four = T::TWO + T::TWO;
    loop {
        n += 1;
        let n_f = T::from_f64(f64::from(n));
        t = -t * x2 / n_f;
        let term = t / T::from_f64(f64::from(2 * n + 1));
        sum = sum + term;
        if term.abs() <= sum.abs() * T::EPSILON / four {
            break;
        }
    }
    sum * T::FRAC_2_SQRT_PI
}

/// `erfcx(x)` for `x > 1`: `(1 / sqrt(pi)) / f`, `f` the continued fraction of the module doc.
/// About 190 terms at `x = 1`. The coefficient `j / 2` is formed in the float type.
fn cfx<T: Float>(x: T) -> Result<T, Error> {
    let f = continued_fraction(
        x,
        |j| {
            let a = T::from_f64(f64::from(j)) * T::HALF;
            (a, x)
        },
        5000,
    )?;
    Ok((T::FRAC_2_SQRT_PI * T::HALF) / f)
}

/// The error function `erf(x)`.
/// It gives the chance that a normal random value lies within a set distance of its mean, after a
/// scale change: use it in statistics and heat flow.
///
/// # Usage
///
/// Use for integrals of `exp(-t^2)` with finite, dimensionless real `x`.
/// Use [`erfc`] for a small complementary tail instead of
/// subtracting this result from 1. Infinite inputs are rejected even where
/// a finite limit exists; a large finite input can round the result to a limit.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
/// - [`Error::NoConvergence`]: the continued fraction did not meet its stop rule
///   within 5000 terms.
///
/// # Examples
///
/// ```
/// use ricemath_special::erf;
/// assert_eq!(erf(0.0_f64).unwrap(), 0.0);
/// let v = erf(0.5_f64).unwrap();
/// assert_eq!(erf(-0.5_f64).unwrap(), -v);
/// ```
///
/// # How it fits
///
/// [`erfc`] gives the tail, and [`erf_inv`](crate::erf_inv::erf_inv) runs it
/// backward. [`normal_cdf`](crate::erfcx::normal_cdf) is the same curve for the standard normal
/// distribution. The method is a power series for small `|x|` and a [continued
/// fraction](https://en.wikipedia.org/wiki/Continued_fraction) for large `|x|`. See the [error
/// function](https://en.wikipedia.org/wiki/Error_function).
///
/// # See also
///
/// - [`erfc`]: complementary tail without subtraction.
/// - [`erf_inv`](crate::erf_inv()): recover the argument from the value.
/// - [`erfcx`](crate::erfcx()): scaled complementary tail.
pub fn erf<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    if x.abs() <= T::ONE {
        return value(series(x));
    }
    let e = (-(x * x)).exp() * cfx(x.abs())?;
    value((T::ONE - e).copysign(x))
}

/// The complementary error function `erfc(x) = 1 - erf(x)`.
/// It gives 1 minus the error function: use it for a small tail value that keeps all its digits.
///
/// # Usage
///
/// Use for complementary Gaussian integrals with finite, dimensionless real `x`;
/// use [`erf`] for the integral from zero instead.
/// Avoid `1 - erf(x)` for a large positive `x`: subtraction loses tail digits.
/// Large positive inputs can underflow to 0; use [`erfcx`](crate::erfcx())
/// for the scaled tail. Prefer `f64` for a wider tail range than `f32`.
/// Infinite inputs are rejected even where a finite limit exists.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
/// - [`Error::NoConvergence`]: the continued fraction did not meet its stop rule
///   within 5000 terms.
///
/// # Examples
///
/// ```
/// use ricemath_special::erfc;
/// assert_eq!(erfc(0.0_f64).unwrap(), 1.0);
/// // Above about x = 26.5 the value underflows; it is returned as 0.
/// assert_eq!(erfc(30.0_f64).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// Call it in place of `1 - erf(x)` for large `x`. [`erfcx`](crate::erfcx::erfcx) goes further when
/// even this value underflows. [`erfc_inv`](crate::erf_inv::erfc_inv) runs it backward. See the
/// [error function](https://en.wikipedia.org/wiki/Error_function).
///
/// # See also
///
/// - [`erf`]: integral from zero.
/// - [`erfc_inv`](crate::erfc_inv()): recover the argument from the tail.
/// - [`erfcx`](crate::erfcx()): scaled tail with a wider positive range.
pub fn erfc<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    if x.abs() <= T::ONE {
        return value(T::ONE - series(x));
    }
    let e = (-(x * x)).exp() * cfx(x.abs())?;
    if x > T::ZERO {
        value(e)
    } else {
        value(T::TWO - e)
    }
}

#[cfg(test)]
mod tests {
    use super::{cfx, series};
    use crate::float::Float;

    /// `1 / sqrt(pi)`, the first term of the `erfcx` asymptotic series, in the type `T`.
    fn inv_sqrt_pi<T: Float>() -> T {
        T::FRAC_2_SQRT_PI * T::HALF
    }

    #[test]
    fn series_is_zero_at_zero_and_odd() {
        assert_eq!(series(0.0_f64), 0.0);
        assert_eq!(series(0.0_f32), 0.0);
        for x in [1.0e-8_f64, 0.2, 0.5, 1.0] {
            assert_eq!(series(-x), -series(x));
        }
        let x = 1.0_f32;
        assert_eq!(series(-x), -series(x));
    }

    #[test]
    fn series_at_one_lies_between_zero_and_the_leading_factor() {
        let y = series(1.0_f64);
        assert!(y > Float::ZERO);
        assert!(y < <f64 as Float>::FRAC_2_SQRT_PI);
        let y = series(1.0_f32);
        assert!(y > Float::ZERO);
        assert!(y < <f32 as Float>::FRAC_2_SQRT_PI);
    }

    #[test]
    fn cfx_at_one_converges_and_stays_below_the_first_asymptotic_term() {
        // erfcx(x) < 1 / (x sqrt(pi)) for x > 0. At x = 1 the fraction needs about 190 terms.
        let v = cfx(1.0_f64).unwrap();
        assert!(v > Float::ZERO);
        assert!(v < inv_sqrt_pi::<f64>());
        let x = 6.0_f64;
        let v = cfx(x).unwrap();
        let tail = inv_sqrt_pi::<f64>() / x;
        assert!(v > Float::ZERO);
        assert!(Float::abs(tail - v) <= tail / (x * x));
        let x = 5.0_f32;
        let v = cfx(x).unwrap();
        let tail = inv_sqrt_pi::<f32>() / x;
        assert!(v > Float::ZERO);
        assert!(v < tail);
    }
}
