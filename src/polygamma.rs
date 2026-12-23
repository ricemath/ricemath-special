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
/// It is the rate of change of the logarithm of gamma: use it to fit gamma or beta models in
/// statistics.
///
/// For `x > 0`, `psi(x + 1) = psi(x) + 1 / x`, and for `z >= 10`
/// `psi(z) = ln z - 1 / (2 z) - sum B_2k / (2 k z^(2 k))`. For `x < 0`,
/// `psi(x) = psi(1 - x) - pi cot(pi x)`. `psi(1) = -gamma_E`.
///
/// # Usage
///
/// Use this for the logarithmic derivative of Gamma, for example when differentiating
/// a log-likelihood with a dimensionless shape parameter `x`.
/// `x` must be finite and dimensionless; negative nonintegers are supported.
/// Avoid the poles at 0 and the negative integers (`-0.0` included).
/// Use [`trigamma`] for the derivative of this function, or
/// [`crate::ln_gamma`] for the logarithm itself rather than its derivative.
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
/// use ricemath_special::digamma;
///
/// let v = digamma(1.0_f64).unwrap();
/// let euler = 0.577_215_664_901_532_9;
/// // psi(1) = -gamma_E, within 16 units of machine epsilon.
/// assert!((v + euler).abs() <= 16.0 * f64::EPSILON * euler);
/// assert!(digamma(0.0_f64).is_err());
/// ```
///
/// # How it fits
///
/// [`trigamma`] is the next rate of change.
/// [`polygamma`] gives higher orders. Both use the recurrence of
/// [`gamma`](crate::gamma::gamma). See the [digamma
/// function](https://en.wikipedia.org/wiki/Digamma_function).
///
/// # See also
///
/// - [`trigamma`]: the derivative of digamma.
/// - [`crate::ln_gamma`]: the logarithm of the absolute value of Gamma.
/// - [`crate::gamma()`]: the complete gamma function.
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
/// It is the rate of change of digamma: use it for the variance of an estimate in a gamma or beta
/// model.
///
/// For `x > 0`, `psi'(x + 1) = psi'(x) - 1 / x^2`, and for `z >= 10`
/// `psi'(z) = 1 / z + 1 / (2 z^2) + sum B_2k / z^(2 k + 1)`. For `x < 0`,
/// `psi'(x) = -psi'(1 - x) + pi^2 / sin^2(pi x)`. `psi'(1) = pi^2 / 6`.
///
/// # Usage
///
/// Use this for the derivative of [`digamma`], for example when computing curvature
/// of a log-likelihood with a dimensionless shape parameter `x`.
/// `x` must be finite and dimensionless; negative nonintegers are supported.
/// Avoid the poles at 0 and the negative integers (`-0.0` included); a tiny `x`
/// can overflow even when it is not a pole. Use [`digamma`] for the first logarithmic
/// derivative of Gamma rather than this second derivative.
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
/// use ricemath_special::trigamma;
///
/// let v = trigamma(1.0_f64).unwrap();
/// let pi2_6 = core::f64::consts::PI * core::f64::consts::PI / 6.0;
/// // psi'(1) = pi^2 / 6, within 16 units of machine epsilon.
/// assert!((v - pi2_6).abs() <= 16.0 * f64::EPSILON * pi2_6);
/// assert!(trigamma(-1.0_f64).is_err());
/// ```
///
/// # How it fits
///
/// Call it with [`digamma`]. [`polygamma`]
/// covers higher orders. See the [trigamma
/// function](https://en.wikipedia.org/wiki/Trigamma_function).
///
/// # See also
///
/// - [`digamma`]: the first logarithmic derivative of Gamma.
/// - [`crate::ln_gamma`]: the logarithm of the absolute value of Gamma.
/// - [`crate::gamma()`]: the complete gamma function.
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

/// The order `n` derivative of digamma, `psi^(n)(x)`, for `0 <= n <= 64`.
///
/// # Usage
///
/// Use this function for derivatives of digamma through order 64. The order,
/// argument and returned value are dimensionless. The type of `x` selects
/// `f32` or `f64`.
///
/// Orders 0 and 1 delegate to [`digamma`] and [`trigamma`], including their
/// negative arguments. Higher orders require `x > 0`; recurrence shifts to
/// `z >= 10 + n`, followed by eight Bernoulli asymptotic terms.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"n"`: `n > 64`, checked before `x`.
/// - [`Error::InvalidInput`] `"x"`: nonfinite, or negative and nonintegral
///   for `n >= 2`.
/// - [`Error::NoValue`]: a pole or a result exceeding the finite type range.
///
/// # Examples
///
/// ```
/// let p = ricemath_special::polygamma::polygamma(2, 1.0_f64).unwrap();
/// assert!((p + 2.404_113_806_319_188_5).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Orders 0 and 1 are [`digamma`] and
/// [`trigamma`]. [`hurwitz_zeta`] is a
/// related sum. See the [polygamma function](https://en.wikipedia.org/wiki/Polygamma_function).
///
/// # See also
///
/// [`digamma`] and [`trigamma`] are the order-zero and order-one cases.
pub fn polygamma<T: Float>(n: u32, x: T) -> Result<T, Error> {
    if n == 0 {
        return digamma(x);
    }
    if n == 1 {
        return trigamma(x);
    }
    if n > 64 {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "must be at most 64",
        });
    }
    check_finite("x", x)?;
    if is_pole(x) {
        return Err(POLE);
    }
    if x < T::ZERO {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be greater than 0",
        });
    }
    let mut steps = 0;
    let mut sum = T::ZERO;
    let target = T::from_f64(crate::gamma::XS + f64::from(n));
    while x + T::from_f64(f64::from(steps)) < target {
        let u = T::ONE / (x + T::from_f64(f64::from(steps)));
        sum = sum + factorial_power(n, u);
        steps += 1;
    }
    let u = T::ONE / (x + T::from_f64(f64::from(steps)));
    let base = factorial_power(n - 1, u);
    let mut asym = base + T::HALF * (base * (T::from_f64(f64::from(n)) * u));
    let mut term = base;
    for (j, bernoulli) in (1_u32..=8).zip(k::TRIGAMMA_ASYMPTOTIC) {
        term =
            term * (T::from_f64(f64::from(n + 2 * j - 2)) * u / T::from_f64(f64::from(2 * j - 1)));
        term = term * (T::from_f64(f64::from(n + 2 * j - 1)) * u / T::from_f64(f64::from(2 * j)));
        asym = asym + T::from_f64(bernoulli) * term;
    }
    let result = asym + sum;
    value(if n % 2 == 0 { -result } else { result })
}

/// `n! u^(n+1)`, multiplying scaled factors to avoid factorial overflow.
fn factorial_power<T: Float>(n: u32, u: T) -> T {
    let mut product = u;
    for j in 1..=n {
        product = product * (T::from_f64(f64::from(j)) * u);
    }
    product
}

/// The Hurwitz zeta function, `sum (q + k)^(-s)` for nonnegative integer `k`.
///
/// # Usage
/// Use dimensionless `s > 1` and `q > 0` for a convergent power sum.
/// Eight Euler-Maclaurin corrections follow the sum through `q + N >= 10 + s`.
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite or out-of-domain `s`, then `q`.
/// Returns [`Error::NoValue`] when the result overflows.
/// # Examples
/// ```
/// let z = ricemath_special::polygamma::hurwitz_zeta(2.0_f64, 1.0).unwrap();
/// assert!((z - core::f64::consts::PI.powi(2) / 6.0).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// [`zeta`] is the case `q = 1`. [`zetac`] and
/// [`polygamma`] are related. See the [Hurwitz zeta
/// function](https://en.wikipedia.org/wiki/Hurwitz_zeta_function).
///
/// # See also
/// [`zeta`], [`zetac`] and [`polygamma`].
pub fn hurwitz_zeta<T: Float>(s: T, q: T) -> Result<T, Error> {
    check_finite("s", s)?;
    if s <= T::ONE {
        return Err(Error::InvalidInput {
            name: "s",
            reason: "must be greater than 1",
        });
    }
    crate::error::check_positive("q", q)?;
    value(zeta_sum(s, q, s - T::ONE))
}

/// Euler-Maclaurin continuation for `s != 1`, including `0 <= s < 1`.
fn zeta_sum<T: Float>(s: T, q: T, pole_distance: T) -> T {
    let mut sum = T::ZERO;
    let mut n = 0_u32;
    while q + T::from_f64(f64::from(n)) < T::from_f64(10.0) + s {
        let term = (q + T::from_f64(f64::from(n))).powf(-s);
        sum = sum + term;
        // Large exponents can exhaust the representable tail before the shift.
        if !sum.is_finite() || term == T::ZERO {
            return sum;
        }
        n += 1;
    }
    let z = q + T::from_f64(f64::from(n));
    let power = z.powf(-s);
    sum = sum + (z.powf(T::ONE - s) / pole_distance + T::HALF * power);
    let mut term = power * (s / z / T::TWO);
    for (j, b) in (1_u32..=8).zip(k::TRIGAMMA_ASYMPTOTIC) {
        sum = sum + T::from_f64(b) * term;
        let m = T::from_f64(f64::from(2 * j));
        term = term * ((s + m - T::ONE) / z / (m + T::ONE));
        term = term * ((s + m) / z / (m + T::TWO));
    }
    sum
}

/// The Riemann zeta function for finite real arguments other than its pole at 1.
///
/// # Usage
/// Use for dimensionless power sums and their real analytic continuation.
/// Negative arguments use reflection in logarithmic form; negative even integers
/// return exact zero. Nonnegative arguments use eight Euler-Maclaurin terms.
/// # Errors
/// Returns [`Error::InvalidInput`] `"s"` for NaN or infinity, and [`Error::NoValue`]
/// at `s = 1` or when the result overflows.
/// # Examples
/// ```
/// assert_eq!(ricemath_special::polygamma::zeta(-2.0_f64).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// [`hurwitz_zeta`] is the general form.
/// [`zetac`] gives zeta minus 1, and
/// [`dirichlet_eta`] is an alternating form. See the [Riemann zeta
/// function](https://en.wikipedia.org/wiki/Riemann_zeta_function).
///
/// # See also
/// [`hurwitz_zeta`] and [`zetac`].
pub fn zeta<T: Float>(s: T) -> Result<T, Error> {
    check_finite("s", s)?;
    if s == T::ONE {
        return Err(POLE);
    }
    if s >= T::ZERO {
        return value(zeta_sum(s, T::ONE, s - T::ONE));
    }
    // Preserve the pole distance in reflection even when 1 - s rounds to 1.
    if s.abs() < T::EPSILON {
        return Ok(-T::HALF);
    }
    let half = s * T::HALF;
    if half == half.floor() {
        return Ok(T::ZERO);
    }
    let sine = sin_pi(half);
    let log = s * T::TWO.ln()
        + (s - T::ONE) * T::from_f64(k::LN_PI)
        + sine.abs().ln()
        + crate::gamma::ln_gamma_core(T::ONE - s)
        + zeta_sum(T::ONE - s, T::ONE, -s).ln();
    value(log.exp().copysign(sine))
}

/// `zeta(s) - 1`, retaining small positive tails at large `s`.
///
/// # Usage
/// Use for the power sum starting at 2. For `s >= 2`, summation starts at 2
/// directly, avoiding subtraction from a value rounded to 1.
/// # Errors
/// Returns the same input, pole and overflow errors as [`zeta`].
/// # Examples
/// ```
/// assert!(ricemath_special::polygamma::zetac(100.0_f32).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// It is [`zeta`] minus 1. [`hurwitz_zeta`]
/// is the general form. See the [Riemann zeta
/// function](https://en.wikipedia.org/wiki/Riemann_zeta_function).
///
/// # See also
/// [`zeta`] and [`hurwitz_zeta`].
pub fn zetac<T: Float>(s: T) -> Result<T, Error> {
    check_finite("s", s)?;
    if s >= T::TWO {
        value(zeta_sum(s, T::TWO, s - T::ONE))
    } else {
        value(zeta(s)? - T::ONE)
    }
}

/// The real dilogarithm `Li_2(x)` for finite `x <= 1`.
///
/// # Usage
/// Use for the dimensionless integral of `-ln(1-x)/x`. Functional equations
/// reduce the argument to the power series on `|x| <= 1/2`.
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite `x` or `x > 1`.
/// # Examples
/// ```
/// assert_eq!(ricemath_special::polygamma::dilog(0.0_f64).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// [`dirichlet_eta`] and [`zeta`] are
/// related. See the [dilogarithm](https://en.wikipedia.org/wiki/Spence%27s_function).
///
/// # See also
/// [`dirichlet_eta`] and [`zeta`].
pub fn dilog<T: Float>(x: T) -> Result<T, Error> {
    check_finite("x", x)?;
    if x > T::ONE {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be at most 1",
        });
    }
    let sixth = T::from_f64(k::PI_SQUARED) / T::from_f64(6.0);
    if x == T::ONE {
        return Ok(sixth);
    }
    if x < -T::ONE {
        let log = (-x).ln();
        return value(-sixth - T::HALF * log * log - dilog(T::ONE / x)?);
    }
    if x < -T::HALF {
        let log = (-x).ln_1p();
        return value(-dilog(x / (x - T::ONE))? - T::HALF * log * log);
    }
    if x > T::HALF {
        return value(sixth - x.ln() * (-x).ln_1p() - dilog(T::ONE - x)?);
    }
    let mut sum = x;
    let mut power = x;
    for n in 2_u32..=128 {
        power = power * x;
        let index = T::from_f64(f64::from(n));
        let term = power / (index * index);
        let next = sum + term;
        if next == sum {
            return Ok(sum);
        }
        sum = next;
    }
    value(sum)
}

/// The Dirichlet eta function `(1 - 2^(1-s)) zeta(s)` for finite real `s`.
///
/// # Usage
/// Use for alternating power sums and their real analytic continuation.
/// `exp_m1` preserves the factor near `s = 1`, where the value is `ln(2)`.
/// # Errors
/// Returns [`Error::InvalidInput`] for nonfinite `s`, or [`Error::NoValue`]
/// when the factor or result overflows the selected float type.
/// # Examples
/// ```
/// assert_eq!(ricemath_special::polygamma::dirichlet_eta(0.0_f64).unwrap(), 0.5);
/// ```
///
/// # How it fits
///
/// It is [`zeta`] times a factor. [`zetac`] and
/// [`dilog`] are related. See the [Dirichlet eta
/// function](https://en.wikipedia.org/wiki/Dirichlet_eta_function).
///
/// # See also
/// [`zeta`], [`zetac`] and [`dilog`].
pub fn dirichlet_eta<T: Float>(s: T) -> Result<T, Error> {
    check_finite("s", s)?;
    let log_two = T::TWO.ln();
    if s == T::ONE {
        return Ok(log_two);
    }
    let z = zeta(s)?;
    // Preserve trivial zeros even when the exponential factor would overflow.
    if z == T::ZERO {
        return Ok(T::ZERO);
    }
    value(-((T::ONE - s) * log_two).exp_m1() * z)
}
