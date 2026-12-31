//! The scaled complementary error function `erfcx(x) = exp(x^2) erfc(x)` and the Dawson
//! function `F(x) = exp(-x^2) * integral from 0 to x of exp(t^2) dt`.
//!
//! The module and its test file
//! `tests/erfcx.rs`, and sets `status: implemented` in the spec files named below.
//! Also provides `erfi`, `ln_erfc`, `normal_cdf` and `ln_normal_cdf` (see `spec/erfi_normal.yaml`).
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/erfcx.yaml`.
pub fn erfcx<T: Float>(x: T) -> Result<T, Error>
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/dawson.yaml`.
pub fn dawson<T: Float>(x: T) -> Result<T, Error>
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
use crate::uncertain::{
    Measured, Propagated, Rule, Uncertain, UncertainError, unary, unary_propagate,
};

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
///
/// # References
///
/// Method: `docs/methods/erfcx.md#erfcx`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 7.2.3; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/erfcx.yaml`.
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
///
/// # References
///
/// Method: `docs/methods/erfcx.md#dawson`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 7.2.5; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/dawson.yaml`.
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
///
/// # References
///
/// Method: `docs/methods/erfcx.md#erfi`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 7.2.1; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/erfi_normal.yaml`.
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
///
/// # References
///
/// Method: `docs/methods/erfcx.md#ln_erfc`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 7.2.2; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/erfi_normal.yaml`.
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
///
/// # References
///
/// Method: `docs/methods/erfcx.md#normal_cdf`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 7.2.2; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/erfi_normal.yaml`.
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
///
/// # References
///
/// Method: `docs/methods/erfcx.md#ln_normal_cdf`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 7.2.2; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// A bulk call (`ricemath_special::bulk::call_batch`) uses this function for each row and has these sources.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/erfi_normal.yaml`.
pub fn ln_normal_cdf<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    value(ln_erfc(-x / T::TWO.sqrt())? - T::TWO.ln())
}
// Uncertain forms: `_u` takes a `Measured` number; `_propagate` takes arrays and gives the gradient.

const ERFCX_RULE: Rule = Rule {
    plain64: erfcx::<f64>,
    deriv: |x, y| 2.0 * x * y - core::f64::consts::FRAC_2_SQRT_PI,
    range: None,
    poles: false,
};

/// [`erfcx`] for a measured input: the same value and its standard deviation.
///
/// # Usage
///
/// Pass one [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// is `|g| * std_dev` with `g` the exact derivative. A warning `near_limit` names the input when
/// the value plus or minus 2 standard deviations leaves its range. An output with no finite slope
/// is an `Unavailable` error with the reason.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::erfcx::{erfcx, erfcx_u};
/// let x = Measured::new(0.5_f64, 0.01).unwrap();
/// let r = erfcx_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), erfcx(0.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`erfcx`]: the plain call.
/// - [`erfcx_propagate`]: arrays, correlation and gradient.
///
/// # Errors
///
/// The plain error of [`erfcx`], or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`erfcx`]; method: `docs/methods/erfcx.md#erfcx`.
pub fn erfcx_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, erfcx::<T>, &ERFCX_RULE)
}

/// [`erfcx`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Examples
///
/// ```
/// use ricemath_special::erfcx::erfcx_propagate;
/// let p = erfcx_propagate([0.5_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`erfcx_u`]: the form with one `Measured` argument.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, the plain error, or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`erfcx`]; method: `docs/methods/erfcx.md#erfcx`.
pub fn erfcx_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, erfcx::<T>, &ERFCX_RULE)
}

const DAWSON_RULE: Rule = Rule {
    plain64: dawson::<f64>,
    deriv: |x, y| 1.0 - 2.0 * x * y,
    range: None,
    poles: false,
};

/// [`dawson`] for a measured input: the same value and its standard deviation.
///
/// # Usage
///
/// Pass one [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// is `|g| * std_dev` with `g` the exact derivative. A warning `near_limit` names the input when
/// the value plus or minus 2 standard deviations leaves its range. An output with no finite slope
/// is an `Unavailable` error with the reason.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::erfcx::{dawson, dawson_u};
/// let x = Measured::new(0.5_f64, 0.01).unwrap();
/// let r = dawson_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), dawson(0.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`dawson`]: the plain call.
/// - [`dawson_propagate`]: arrays, correlation and gradient.
///
/// # Errors
///
/// The plain error of [`dawson`], or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`dawson`]; method: `docs/methods/erfcx.md#dawson`.
pub fn dawson_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, dawson::<T>, &DAWSON_RULE)
}

/// [`dawson`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Examples
///
/// ```
/// use ricemath_special::erfcx::dawson_propagate;
/// let p = dawson_propagate([0.5_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`dawson_u`]: the form with one `Measured` argument.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, the plain error, or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`dawson`]; method: `docs/methods/erfcx.md#dawson`.
pub fn dawson_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, dawson::<T>, &DAWSON_RULE)
}

const ERFI_RULE: Rule = Rule {
    plain64: erfi::<f64>,
    deriv: |x, _y| core::f64::consts::FRAC_2_SQRT_PI * (x * x).exp(),
    range: None,
    poles: false,
};

/// [`erfi`] for a measured input: the same value and its standard deviation.
///
/// # Usage
///
/// Pass one [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// is `|g| * std_dev` with `g` the exact derivative. A warning `near_limit` names the input when
/// the value plus or minus 2 standard deviations leaves its range. An output with no finite slope
/// is an `Unavailable` error with the reason.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::erfcx::{erfi, erfi_u};
/// let x = Measured::new(0.5_f64, 0.01).unwrap();
/// let r = erfi_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), erfi(0.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`erfi`]: the plain call.
/// - [`erfi_propagate`]: arrays, correlation and gradient.
///
/// # Errors
///
/// The plain error of [`erfi`], or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`erfi`]; method: `docs/methods/erfcx.md#erfi`.
pub fn erfi_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, erfi::<T>, &ERFI_RULE)
}

/// [`erfi`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Examples
///
/// ```
/// use ricemath_special::erfcx::erfi_propagate;
/// let p = erfi_propagate([0.5_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`erfi_u`]: the form with one `Measured` argument.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, the plain error, or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`erfi`]; method: `docs/methods/erfcx.md#erfi`.
pub fn erfi_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, erfi::<T>, &ERFI_RULE)
}

const LN_ERFC_RULE: Rule = Rule {
    plain64: ln_erfc::<f64>,
    deriv: |x, _y| match erfcx::<f64>(x) {
        Ok(e) => -core::f64::consts::FRAC_2_SQRT_PI / e,
        Err(_) => f64::NAN,
    },
    range: None,
    poles: false,
};

/// [`ln_erfc`] for a measured input: the same value and its standard deviation.
///
/// # Usage
///
/// Pass one [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// is `|g| * std_dev` with `g` the exact derivative. A warning `near_limit` names the input when
/// the value plus or minus 2 standard deviations leaves its range. An output with no finite slope
/// is an `Unavailable` error with the reason.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::erfcx::{ln_erfc, ln_erfc_u};
/// let x = Measured::new(0.5_f64, 0.01).unwrap();
/// let r = ln_erfc_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), ln_erfc(0.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ln_erfc`]: the plain call.
/// - [`ln_erfc_propagate`]: arrays, correlation and gradient.
///
/// # Errors
///
/// The plain error of [`ln_erfc`], or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`ln_erfc`]; method: `docs/methods/erfcx.md#ln_erfc`.
pub fn ln_erfc_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, ln_erfc::<T>, &LN_ERFC_RULE)
}

/// [`ln_erfc`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Examples
///
/// ```
/// use ricemath_special::erfcx::ln_erfc_propagate;
/// let p = ln_erfc_propagate([0.5_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`ln_erfc_u`]: the form with one `Measured` argument.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, the plain error, or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`ln_erfc`]; method: `docs/methods/erfcx.md#ln_erfc`.
pub fn ln_erfc_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, ln_erfc::<T>, &LN_ERFC_RULE)
}

const NORMAL_CDF_RULE: Rule = Rule {
    plain64: normal_cdf::<f64>,
    deriv: |x, _y| {
        core::f64::consts::FRAC_1_SQRT_2 * core::f64::consts::FRAC_2_SQRT_PI / 2.0
            * (-x * x / 2.0).exp()
    },
    range: None,
    poles: false,
};

/// [`normal_cdf`] for a measured input: the same value and its standard deviation.
///
/// # Usage
///
/// Pass one [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// is `|g| * std_dev` with `g` the exact derivative. A warning `near_limit` names the input when
/// the value plus or minus 2 standard deviations leaves its range. An output with no finite slope
/// is an `Unavailable` error with the reason.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::erfcx::{normal_cdf, normal_cdf_u};
/// let x = Measured::new(0.5_f64, 0.01).unwrap();
/// let r = normal_cdf_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), normal_cdf(0.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`normal_cdf`]: the plain call.
/// - [`normal_cdf_propagate`]: arrays, correlation and gradient.
///
/// # Errors
///
/// The plain error of [`normal_cdf`], or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`normal_cdf`]; method: `docs/methods/erfcx.md#normal_cdf`.
pub fn normal_cdf_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, normal_cdf::<T>, &NORMAL_CDF_RULE)
}

/// [`normal_cdf`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Examples
///
/// ```
/// use ricemath_special::erfcx::normal_cdf_propagate;
/// let p = normal_cdf_propagate([0.5_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`normal_cdf_u`]: the form with one `Measured` argument.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, the plain error, or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`normal_cdf`]; method: `docs/methods/erfcx.md#normal_cdf`.
pub fn normal_cdf_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(
        value,
        std_dev,
        correlation,
        normal_cdf::<T>,
        &NORMAL_CDF_RULE,
    )
}

const LN_NORMAL_CDF_RULE: Rule = Rule {
    plain64: ln_normal_cdf::<f64>,
    deriv: |x, _y| match erfcx::<f64>(-x * core::f64::consts::FRAC_1_SQRT_2) {
        Ok(e) => core::f64::consts::FRAC_2_SQRT_PI * core::f64::consts::FRAC_1_SQRT_2 / e,
        Err(_) => f64::NAN,
    },
    range: None,
    poles: false,
};

/// [`ln_normal_cdf`] for a measured input: the same value and its standard deviation.
///
/// # Usage
///
/// Pass one [`Measured`] number. The value has the bits of the plain result. The standard deviation
/// is `|g| * std_dev` with `g` the exact derivative. A warning `near_limit` names the input when
/// the value plus or minus 2 standard deviations leaves its range. An output with no finite slope
/// is an `Unavailable` error with the reason.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::erfcx::{ln_normal_cdf, ln_normal_cdf_u};
/// let x = Measured::new(0.5_f64, 0.01).unwrap();
/// let r = ln_normal_cdf_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), ln_normal_cdf(0.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ln_normal_cdf`]: the plain call.
/// - [`ln_normal_cdf_propagate`]: arrays, correlation and gradient.
///
/// # Errors
///
/// The plain error of [`ln_normal_cdf`], or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`ln_normal_cdf`]; method: `docs/methods/erfcx.md#ln_normal_cdf`.
pub fn ln_normal_cdf_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, ln_normal_cdf::<T>, &LN_NORMAL_CDF_RULE)
}

/// [`ln_normal_cdf`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Examples
///
/// ```
/// use ricemath_special::erfcx::ln_normal_cdf_propagate;
/// let p = ln_normal_cdf_propagate([0.5_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`ln_normal_cdf_u`]: the form with one `Measured` argument.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, the plain error, or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`ln_normal_cdf`]; method: `docs/methods/erfcx.md#ln_normal_cdf`.
pub fn ln_normal_cdf_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(
        value,
        std_dev,
        correlation,
        ln_normal_cdf::<T>,
        &LN_NORMAL_CDF_RULE,
    )
}

#[rustfmt::skip]
#[path = "generated/erfcx.rs"]
mod forms;
pub use forms::*;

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
