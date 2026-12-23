//! The scaled complementary error function `erfcx(x) = exp(x^2) erfc(x)` and the Dawson
//! function `F(x) = exp(-x^2) * integral from 0 to x of exp(t^2) dt`.
//!
//! Status: implemented. Row `ERFCX-AND-DAWSON` writes this module and its test file
//! `tests/erfcx.rs`, and sets `status: implemented` in the spec files named below.
//! Also provides `erfi`, `ln_erfc`, `normal_cdf` and `ln_normal_cdf` (see `spec/erfi_normal.yaml`).
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn erfcx<T: Float>(x: T) -> Result<T, Error>
//! pub fn dawson<T: Float>(x: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/erfcx.yaml` | `erfcx` | `values.tsv erfcx` |
//! | `spec/dawson.yaml` | `dawson` | `values.tsv dawson` |
//!
//! Input rules: `crate::error::check_finite("x", x)`; the result of `erfcx` through
//! `crate::error::value` (`erfcx(x)` overflows below about `x = -26.6` for `f64`, `x = -9.4`
//! for `f32`: `NoValue`).
//!
//! Method (design point C6 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `series` and `cfx` are
//! the two parts that the module doc of `src/erf.rs` defines (write private copies here: the
//! row of `erf` runs at the same time and edits only its own file):
//!
//! ```text
//! erfcx:  x > 1:  cfx(x);  -1 <= x <= 1:  exp(x * x) * (1 - series(x));
//!         x < -1: 2 * exp(x * x) - cfx(-x)
//! dawson: |x| < 6.5:  copysign(exp(-x^2) * s, x), s = |x| + |x|^3/3 + |x|^5/(2! 5) + ...
//!                     (term t_n = t_(n-1) * x^2 / n, t_0 = |x|; add t_n / (2n + 1);
//!                     stop after the first added term <= s * EPSILON / 4; all terms positive)
//!         |x| >= 6.5: copysign(s / (2 |x|), x), s = 1 + 1/(2x^2) + 3/(2x^2)^2 + 15/(2x^2)^3 + ...
//!                     (term t_n = t_(n-1) * (2n - 1) / (2 x^2); stop before the first term that
//!                     does not fall, or after the first added term <= s * EPSILON / 4)
//! ```
//!
//! The alternating Taylor series of `dawson` loses all bits for `|x| > 5`; do not use it.

use crate::cf::continued_fraction;
use crate::error::{Error, check_finite, value};
use crate::float::Float;

/// A term index as a float. Every index used here is far below `2^53`.
fn idx<T: Float>(n: u32) -> T {
    T::from_f64(f64::from(n))
}

/// Taylor series of `erf` for `|x| <= 1` (a private copy of the series in `src/erf.rs`).
///
/// `t_0 = x`, `t_n = -t_(n-1) * x^2 / n`, add `t_n / (2n + 1)`, and stop after the first
/// added term with `|term| <= |sum| * EPSILON / 4`. The factor `2 / sqrt(pi)` is applied
/// at the end. The limit is only a backstop: for `|x| <= 1` the stop rule fires first.
fn series<T: Float>(x: T) -> T {
    let x2 = x * x;
    let mut t = x;
    let mut s = x;
    for n in 1..512u32 {
        t = -t * x2 / idx(n);
        let term = t / idx(2 * n + 1);
        s = s + term;
        if term.abs() <= s.abs() * T::EPSILON / idx(4) {
            break;
        }
    }
    s * T::FRAC_2_SQRT_PI
}

/// `erfcx(x)` for `x > 1`: `(1 / sqrt(pi)) / f` with
/// `f = x + (1/2) / (x + 1 / (x + (3/2) / (x + ...)))`.
fn cfx<T: Float>(x: T) -> Result<T, Error> {
    let f = continued_fraction(x, |j| (idx::<T>(j) * T::HALF, x), 5000)?;
    Ok(T::FRAC_2_SQRT_PI * T::HALF / f)
}

/// Dawson series for `|x| < 6.5`, with positive terms.
///
/// `t_0 = |x|`, `t_n = t_(n-1) * x^2 / n`, add `t_n / (2n + 1)`, and stop after the first
/// added term `<= s * EPSILON / 4`. The result is `copysign(exp(-x^2) * s, x)`.
fn dawson_series<T: Float>(x: T) -> T {
    let ax = x.abs();
    let x2 = x * x;
    let mut t = ax;
    let mut s = ax;
    for n in 1..512u32 {
        t = t * x2 / idx(n);
        let term = t / idx(2 * n + 1);
        s = s + term;
        if term <= s * T::EPSILON / idx(4) {
            break;
        }
    }
    ((-x2).exp() * s).copysign(x)
}

/// Asymptotic series of Dawson for `|x| >= 6.5`.
///
/// `s = 1 + 1/(2x^2) + 3/(2x^2)^2 + ...`, `t_n = t_(n-1) * (2n - 1) / (2 x^2)`.
/// Stop before the first term that does not fall, or after the first added term
/// `<= s * EPSILON / 4`. The result is `copysign(s / (2 |x|), x)`.
fn dawson_asymptotic<T: Float>(x: T) -> T {
    let ax = x.abs();
    let u = T::ONE / (T::TWO * ax * ax);
    let mut t = T::ONE;
    let mut s = T::ONE;
    for n in 1..512u32 {
        let tn = t * idx(2 * n - 1) * u;
        if tn >= t {
            break;
        }
        t = tn;
        s = s + t;
        if t <= s * T::EPSILON / idx(4) {
            break;
        }
    }
    (s / (T::TWO * ax)).copysign(x)
}

/// The scaled complementary error function `erfcx(x) = exp(x^2) erfc(x)`.
/// It gives the complementary error function times a growth factor that cancels its fast fall: use
/// it when `erfc(x)` is too small to store.
///
/// # Usage
///
/// Use for `exp(x^2) erfc(x)` without forming an overflowing exponential;
/// use [`erfc`](crate::erfc()) when the unscaled tail is needed.
/// The input is a finite, dimensionless real `x`. For large positive inputs,
/// the result is about `1 / (x sqrt(pi))`, even when `erfc` underflows.
/// Negative inputs can overflow below about `-26.6` for `f64` or `-9.4` for
/// `f32`; prefer `f64` when that wider range is needed. Infinity is invalid.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
/// - [`Error::NoValue`]: the result is above the largest finite value of the type.
///
/// - [`Error::NoConvergence`]: the continued fraction for `|x| > 1`
///   does not meet its stop rule within 5000 terms.
///
/// # Examples
///
/// ```
/// use ricemath_special::erfcx;
/// assert_eq!(erfcx(0.0_f64).unwrap(), 1.0);
/// let x = 1e4_f64;
/// let tail = x * erfcx(x).unwrap() * core::f64::consts::PI.sqrt();
/// assert!((tail - 1.0).abs() < 1e-8);
/// ```
///
/// # How it fits
///
/// It extends the range of [`erfc`](crate::erf::erfc). [`erfc_inv`](crate::erf_inv::erfc_inv) calls
/// it inside its solver, and [`ln_erfc`] gives the logarithm.
/// [`dawson`] is a relative. See the [error
/// function](https://en.wikipedia.org/wiki/Error_function).
///
/// # See also
///
/// - [`erfc`](crate::erfc()): unscaled complementary tail.
/// - [`erf`](crate::erf()): unscaled integral from zero.
/// - [`dawson`]: exponentially scaled integral of exp(t^2).
pub fn erfcx<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    let y = if x > T::ONE {
        cfx(x)?
    } else if x >= -T::ONE {
        (x * x).exp() * (T::ONE - series(x))
    } else {
        T::TWO * (x * x).exp() - cfx(-x)?
    };
    value(y)
}

/// The Dawson function `F(x) = exp(-x^2) * integral from 0 to x of exp(t^2) dt`.
/// It gives Dawson's integral: use it in plasma physics and in spectral line shapes.
///
/// # Usage
///
/// Use for the scaled integral of `exp(t^2)` over a finite interval;
/// use [`erf`](crate::erf()) for the integral of `exp(-t^2)` instead.
/// The input is any finite, dimensionless real `x`; negative inputs give
/// negative values and `F(0) = 0`. For large `|x|`, `2 x F(x)` tends to 1.
/// Do not pass infinity or form the unscaled integral and exponential separately.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"x"`: `x` is NaN or infinite.
///
/// # Examples
///
/// ```
/// use ricemath_special::dawson;
/// assert_eq!(dawson(0.0_f64).unwrap(), 0.0);
/// let x = 1e4_f64;
/// let tail = 2.0 * x * dawson(x).unwrap();
/// assert!((tail - 1.0).abs() < 1e-7);
/// ```
///
/// # How it fits
///
/// It is a relative of [`erfcx`], and [`erfi`] is built
/// from it. See the [Dawson function](https://en.wikipedia.org/wiki/Dawson_function).
///
/// # See also
///
/// - [`erf`](crate::erf()): integral with a negative squared exponent.
/// - [`erfcx`]: scaled complementary error function.
pub fn dawson<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    let y = if x.abs() < T::from_f64(6.5) {
        dawson_series(x)
    } else {
        dawson_asymptotic(x)
    };
    Ok(y)
}
/// The imaginary error function, real on real inputs.
/// # Usage
/// Computes `2 exp(x^2) dawson(x) / sqrt(pi)` for finite `x`.
/// # Errors
/// NaN or infinity gives [`Error::InvalidInput`] `"x"`; overflow gives [`Error::NoValue`].
/// # Examples
/// ```
/// assert_eq!(ricemath_special::erfcx::erfi(0.0_f64).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// It is built from [`dawson`]. [`erf`](crate::erf::erf) is the real
/// counterpart. See the [error
/// function](https://en.wikipedia.org/wiki/Error_function).
///
/// # See also
/// [`dawson`], [`crate::erf::erf`].
pub fn erfi<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    // Split the exponential to avoid overflow before multiplying by the small Dawson value.
    let half_exp = (x * x * T::HALF).exp();
    value(((T::FRAC_2_SQRT_PI * dawson(x)?) * half_exp) * half_exp)
}
/// Natural logarithm of the complementary error function, without tail underflow.
/// # Usage
/// Uses `ln_1p(-erf(x))` below 0.5 and `ln(erfcx(x)) - x^2` otherwise.
/// # Errors
/// NaN/-inf gives [`Error::InvalidInput`] `"x"`; +inf or overflow gives [`Error::NoValue`].
/// The continued fraction can give [`Error::NoConvergence`].
/// # Examples
/// ```
/// assert!(ricemath_special::erfcx::ln_erfc(40.0_f64).unwrap().is_finite());
/// ```
///
/// # How it fits
///
/// It is the logarithm of [`erfc`](crate::erf::erfc) without tail underflow. It uses
/// [`erfcx`] for `x` of 0.5 or more.
///
/// # See also
/// [`erfcx`], [`crate::erf::erfc`].
pub fn ln_erfc<T: Float>(x: T) -> Result<T, Error> {
    if x == T::INFINITY {
        return value(-T::INFINITY);
    }
    check_finite("x", x)?;
    value(if x < T::HALF {
        (-crate::erf::erf(x)?).ln_1p()
    } else {
        erfcx(x)?.ln() - x * x
    })
}
/// Standard normal cumulative distribution function.
/// # Usage
/// Computes `erfc(-x / sqrt(2)) / 2` for finite `x`; far tails can round to zero or one.
/// # Errors
/// NaN or infinity gives [`Error::InvalidInput`] `"x"`.
/// The continued fraction can give [`Error::NoConvergence`].
/// # Examples
/// ```
/// assert_eq!(ricemath_special::erfcx::normal_cdf(0.0_f64).unwrap(), 0.5);
/// ```
///
/// # How it fits
///
/// It is [`erfc`](crate::erf::erfc) rescaled to the standard normal curve.
/// [`ln_normal_cdf`] gives the logarithm.
/// [`normal_quantile`](crate::erf_inv::normal_quantile) is its inverse. See the [normal
/// distribution](https://en.wikipedia.org/wiki/Normal_distribution).
///
/// # See also
/// [`ln_normal_cdf`], [`crate::erf::erfc`].
pub fn normal_cdf<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    Ok(crate::erf::erfc(-x / T::TWO.sqrt())? * T::HALF)
}
/// Natural logarithm of the standard normal cumulative distribution function.
/// # Usage
/// Computes `ln_erfc(-x / sqrt(2)) - ln(2)` without tail underflow, for finite `x`.
/// # Errors
/// NaN or infinity gives [`Error::InvalidInput`] `"x"`.
/// An unrepresentable result gives [`Error::NoValue`]; iteration can give [`Error::NoConvergence`].
/// # Examples
/// ```
/// assert!(ricemath_special::erfcx::ln_normal_cdf(-40.0_f64).unwrap() < -800.0);
/// ```
///
/// # How it fits
///
/// It is the logarithm of [`normal_cdf`] and it uses
/// [`ln_erfc`]. [`ln_normal_quantile`](crate::erf_inv::ln_normal_quantile)
/// is its inverse. See the [normal
/// distribution](https://en.wikipedia.org/wiki/Normal_distribution).
///
/// # See also
/// [`normal_cdf`], [`ln_erfc`].
pub fn ln_normal_cdf<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    value(ln_erfc(-x / T::TWO.sqrt())? - T::TWO.ln())
}
#[cfg(test)]
mod tests {
    use super::{cfx, series};
    use crate::float::Float;

    #[test]
    fn series_is_odd_and_zero_at_zero() {
        assert_eq!(series(0.0_f64), 0.0);
        assert_eq!(series(0.0_f32), 0.0);
        for x in [0.25_f64, 0.5, 1.0] {
            assert_eq!(series(-x), -series(x));
        }
        let x = 0.5_f32;
        assert_eq!(series(-x), -series(x));
    }

    #[test]
    fn cfx_of_a_large_argument_tracks_the_leading_term() {
        // erfcx(x) ~ 1 / (x sqrt(pi)); the relative gap is about 1 / (2 x^2).
        let x = 40.0_f64;
        let v = cfx(x).unwrap();
        let want = (<f64 as Float>::FRAC_2_SQRT_PI * <f64 as Float>::HALF) / x;
        assert!(<f64 as Float>::abs(v - want) < 1e-4, "{v} {want}");
    }
}
