//! The digamma function `psi(x)` and the trigamma function `psi'(x)`.
//!
//! The module and its test file
//! `tests/polygamma.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/polygamma.yaml`.
pub fn digamma<T: Float>(x: T) -> Result<T, Error>
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/polygamma.yaml`.
pub fn trigamma<T: Float>(x: T) -> Result<T, Error>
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
///
/// # References
///
/// Method: `docs/methods/polygamma.md#digamma`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 5.2.2; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/polygamma.yaml`.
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
///
/// # References
///
/// Method: `docs/methods/polygamma.md#trigamma`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/polygamma.yaml`.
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
///
/// # References
///
/// Method: `docs/methods/polygamma.md#polygamma`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/polygamma_n.yaml`.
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
///
/// # References
///
/// Method: `docs/methods/polygamma.md#hurwitz_zeta`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/zeta.yaml`.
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
///
/// # References
///
/// Method: `docs/methods/polygamma.md#zeta`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/zeta.yaml`.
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
///
/// # References
///
/// Method: `docs/methods/polygamma.md#zetac`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/zeta.yaml`.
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
///
/// # References
///
/// Method: `docs/methods/polygamma.md#dilog`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: 25.12.1, 25.12.2; read directly; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/dilog.yaml`.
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
///
/// # References
///
/// Method: `docs/methods/polygamma.md#dirichlet_eta`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/dilog.yaml`.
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

// Uncertain forms. The slopes are exact: digamma' = trigamma, polygamma_n' = polygamma_(n+1),
// Hurwitz zeta in `q` is -s zeta(s + 1, q), and in `s` the derivative of the same Euler-Maclaurin
// sum as the plain function, term by term. Zeta below 0 uses the derivative of the reflection
// formula, and the Dirichlet eta function uses `eta = g(s) R(s) + h(s) T(s)` so that the pole of
// zeta at 1 does not cancel by subtraction.

use crate::uncertain::{
    Measured, NRule, Propagated, Rule, Unavailable, Uncertain, UncertainError, nary, nary_u, unary,
    unary_propagate,
};

/// The pieces of the sum `sum_n (q + n)^-s` of the plain function: the sum is `R + z^(1-s) / pole`.
/// Gives `R`, its derivative with respect to `s`, and `z`.
fn zeta_parts(s: f64, q: f64) -> (f64, f64, f64) {
    let (mut sum, mut dsum) = (0.0_f64, 0.0_f64);
    let mut n = 0_u32;
    while q + f64::from(n) < 10.0 + s {
        let w = q + f64::from(n);
        let term = w.powf(-s);
        sum += term;
        dsum -= w.ln() * term;
        if !sum.is_finite() || term == 0.0 {
            return (sum, dsum, w);
        }
        n += 1;
    }
    let z = q + f64::from(n);
    let power = z.powf(-s);
    let dpower = -z.ln() * power;
    let mut r = sum + 0.5 * power;
    let mut dr = dsum + 0.5 * dpower;
    let mut term = power * (s / z / 2.0);
    let mut dterm = dpower * (s / z / 2.0) + power / (2.0 * z);
    for (j, b) in (1_u32..=8).zip(k::TRIGAMMA_ASYMPTOTIC) {
        r += b * term;
        dr += b * dterm;
        let m = f64::from(2 * j);
        let f1 = (s + m - 1.0) / z / (m + 1.0);
        dterm = dterm * f1 + term / z / (m + 1.0);
        term *= f1;
        let f2 = (s + m) / z / (m + 2.0);
        dterm = dterm * f2 + term / z / (m + 2.0);
        term *= f2;
    }
    (r, dr, z)
}

/// The derivative with respect to `s` of the plain sum `zeta_sum(s, q, s - 1)`.
fn d_zeta_sum(s: f64, q: f64) -> f64 {
    let pole = s - 1.0;
    let (_, dr, z) = zeta_parts(s, q);
    let t = z.powf(1.0 - s);
    dr - z.ln() * t / pole - t / (pole * pole)
}

/// The derivative of the Riemann zeta function, in `f64`.
fn d_zeta(s: f64) -> f64 {
    if s >= 0.0 || s.abs() < f64::EPSILON {
        return d_zeta_sum(s, 1.0);
    }
    // zeta(s) = 2^s pi^(s-1) sin(pi s / 2) Gamma(1 - s) zeta(1 - s).
    let sp = 1.0 - s;
    let zp = zeta::<f64>(sp).unwrap_or(f64::NAN);
    let dzp = d_zeta_sum(sp, 1.0);
    let c = (s * core::f64::consts::LN_2 + (s - 1.0) * k::LN_PI).exp()
        * crate::gamma::gamma::<f64>(sp).unwrap_or(f64::NAN);
    let (sn, cs) = (sin_pi(s / 2.0), cos_pi(s / 2.0));
    let psi = digamma::<f64>(sp).unwrap_or(f64::NAN);
    c * (core::f64::consts::FRAC_PI_2 * cs * zp - sn * dzp
        + sn * zp * (core::f64::consts::LN_2 + k::LN_PI - psi))
}

/// `h(u) = (1 - 2^-u) / u` and its derivative, with `u = s - 1`.
fn eta_h(u: f64) -> (f64, f64) {
    let l = core::f64::consts::LN_2;
    if u.abs() < 0.1 {
        let (mut h, mut dh) = (0.0_f64, 0.0_f64);
        let mut c = l; // (-1)^k L^(k+1) / (k+1)!
        let (mut pw, mut pw_prev) = (1.0_f64, 0.0_f64); // u^k and u^(k-1)
        for i in 0..24_u32 {
            let kf = f64::from(i);
            h += c * pw;
            if i >= 1 {
                dh += c * kf * pw_prev;
            }
            c *= -l / (kf + 2.0);
            pw_prev = pw;
            pw *= u;
        }
        (h, dh)
    } else {
        let f = -(-u * l).exp_m1();
        (f / u, (l * (-u * l).exp() * u - f) / (u * u))
    }
}

/// The derivative of the Dirichlet eta function, in `f64`.
fn d_eta(s: f64) -> f64 {
    let l = core::f64::consts::LN_2;
    let u = s - 1.0;
    if (0.0..1.5).contains(&s) {
        let (r, dr, z) = zeta_parts(s, 1.0);
        let g = -(-u * l).exp_m1();
        let dg = (-u * l).exp() * l;
        let (h, dh) = eta_h(u);
        let t = z.powf(-u);
        let dt = -z.ln() * t;
        dh * t + h * dt + dg * r + g * dr
    } else {
        let e = (-u * l).exp();
        e * l * zeta::<f64>(s).unwrap_or(f64::NAN) + (1.0 - e) * d_zeta(s)
    }
}

/// The second derivative of digamma, also for `x < 0` (from the reflection formula).
fn psi2(x: f64) -> f64 {
    if x >= 0.0 {
        return polygamma::<f64>(2, x).unwrap_or(f64::NAN);
    }
    let (sn, cs) = (sin_pi(x), cos_pi(x));
    let pi = core::f64::consts::PI;
    polygamma::<f64>(2, 1.0 - x).unwrap_or(f64::NAN) - 2.0 * pi * pi * pi * cs / (sn * sn * sn)
}

/// The order of a whole `f64` value from 0 to 64; 65 when it is none (the plain call refuses it).
fn order(v: f64) -> u32 {
    (0..=64_u32)
        .find(|&i| f64::from(i).to_bits() == v.to_bits())
        .unwrap_or(65)
}

const DIGAMMA_RULE: Rule = Rule {
    plain64: digamma::<f64>,
    deriv: |x, _y| trigamma::<f64>(x).unwrap_or(f64::NAN),
    range: None,
    poles: true,
};

const TRIGAMMA_RULE: Rule = Rule {
    plain64: trigamma::<f64>,
    deriv: |x, _y| psi2(x),
    range: None,
    poles: true,
};

const POLYGAMMA_RULE: NRule<2> = NRule {
    names: ["n", "x"],
    lo: [f64::NEG_INFINITY, 0.0],
    hi: [f64::INFINITY, f64::INFINITY],
    plain64: |v| polygamma::<f64>(order(v[0]), v[1]),
    grad: |v, _y| {
        let n = order(v[0]);
        let slope = if n >= 64 {
            f64::NAN
        } else {
            polygamma::<f64>(n + 1, v[1]).unwrap_or(f64::NAN)
        };
        [0.0, slope]
    },
};

const HURWITZ_RULE: NRule<2> = NRule {
    names: ["s", "q"],
    lo: [1.0, 0.0],
    hi: [f64::INFINITY, f64::INFINITY],
    plain64: |v| hurwitz_zeta::<f64>(v[0], v[1]),
    grad: |v, _y| {
        let [s, q] = *v;
        [
            d_zeta_sum(s, q),
            -s * hurwitz_zeta::<f64>(s + 1.0, q).unwrap_or(f64::NAN),
        ]
    },
};

const ZETA_RULE: Rule = Rule {
    plain64: zeta::<f64>,
    deriv: |s, _y| d_zeta(s),
    range: None,
    poles: false,
};

const ZETAC_RULE: Rule = Rule {
    plain64: zetac::<f64>,
    deriv: |s, _y| d_zeta(s),
    range: None,
    poles: false,
};

const DILOG_RULE: Rule = Rule {
    plain64: dilog::<f64>,
    deriv: |x, _y| {
        if x == 0.0 {
            1.0
        } else if x - 1.0 == 0.0 {
            f64::INFINITY
        } else {
            -(-x).ln_1p() / x
        }
    },
    range: Some(("x", f64::NEG_INFINITY, 1.0)),
    poles: false,
};

const ETA_RULE: Rule = Rule {
    plain64: dirichlet_eta::<f64>,
    deriv: |s, _y| d_eta(s),
    range: None,
    poles: false,
};

/// Zeta has a pole at 1: an output within 2 standard deviations of it has no valid deviation.
fn zeta_pole<T: Float>(s: T, sd: T) -> Result<(), UncertainError> {
    let (s, sd) = (s.to_f64(), sd.to_f64());
    if sd > 0.0 && s - 1.0 != 0.0 && (s - 1.0).abs() <= 2.0 * sd {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "s is within 2 std_dev of the pole at 1",
        }));
    }
    Ok(())
}

/// [`polygamma`] for a measured `x`; the order `n` is a whole number and stays exact.
///
/// # Usage
///
/// `n` is plain. One [`Measured`] number for `x`. The value has the bits of the plain result.
/// For `n` 0 and 1 the call is [`digamma_u`] and [`trigamma_u`].
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite (also for `n = 64`,
/// whose slope is of order 65).
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::polygamma::{polygamma, polygamma_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = polygamma_u(3, x).unwrap();
/// assert_eq!(r.value.to_bits(), polygamma(3, 1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`polygamma`]: the plain call.
/// - [`polygamma_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`polygamma`]; method: `docs/methods/polygamma.md#polygamma`.
pub fn polygamma_u<T: Float>(n: u32, x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    match n {
        0 => digamma_u(x),
        1 => trigamma_u(x),
        _ => nary_u(
            [Measured::exact(T::from_f64(f64::from(n))), x],
            |v| polygamma(order(v[0].to_f64()), v[1]),
            &POLYGAMMA_RULE,
        ),
    }
}

/// [`polygamma`] with one-element arrays for `x`, an optional correlation matrix and the gradient.
///
/// # Usage
///
/// `n` is plain. The gradient holds the full derivative in `x`, also when `x` is exact.
///
/// # Errors
///
/// As [`polygamma_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::polygamma::polygamma_propagate;
/// let r = polygamma_propagate(2, [1.5_f64], [0.0], None).unwrap();
/// assert!(r.gradient[0] > 0.0);
/// ```
///
/// # See also
///
/// - [`polygamma_u`]: the form with a `Measured` argument.
///
/// # References
///
/// Same method and sources as [`polygamma`]; method: `docs/methods/polygamma.md#polygamma`.
pub fn polygamma_propagate<T: Float>(
    n: u32,
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    match n {
        0 => digamma_propagate(value, std_dev, correlation),
        1 => trigamma_propagate(value, std_dev, correlation),
        _ => {
            let [x] = value;
            let [s] = std_dev;
            let mut c = [[T::ONE, T::ZERO], [T::ZERO, T::ONE]];
            if let Some([[r]]) = correlation {
                if let Some(e) = c.get_mut(1).and_then(|row| row.get_mut(1)) {
                    *e = r;
                }
            }
            let r = nary(
                [T::from_f64(f64::from(n)), x],
                [T::ZERO, s],
                Some(c),
                |v| polygamma(order(v[0].to_f64()), v[1]),
                &POLYGAMMA_RULE,
            )?;
            let [_, g] = r.gradient;
            Ok(Propagated {
                output: r.output,
                gradient: [g],
            })
        }
    }
}

/// [`digamma`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`digamma`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// # Errors
///
/// The plain error of [`digamma`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::polygamma::{digamma, digamma_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = digamma_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), digamma(1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`digamma`]: the plain call.
/// - [`digamma_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`digamma`]; method: `docs/methods/polygamma.md#digamma`.
pub fn digamma_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, digamma::<T>, &DIGAMMA_RULE)
}

/// [`digamma`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`digamma_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::polygamma::digamma_propagate;
/// let p = digamma_propagate([1.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`digamma_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`digamma`]; method: `docs/methods/polygamma.md#digamma`.
pub fn digamma_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, digamma::<T>, &DIGAMMA_RULE)
}

/// [`trigamma`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`trigamma`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// # Errors
///
/// The plain error of [`trigamma`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::polygamma::{trigamma, trigamma_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = trigamma_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), trigamma(1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`trigamma`]: the plain call.
/// - [`trigamma_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`trigamma`]; method: `docs/methods/polygamma.md#trigamma`.
pub fn trigamma_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, trigamma::<T>, &TRIGAMMA_RULE)
}

/// [`trigamma`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`trigamma_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::polygamma::trigamma_propagate;
/// let p = trigamma_propagate([1.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`trigamma_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`trigamma`]; method: `docs/methods/polygamma.md#trigamma`.
pub fn trigamma_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, trigamma::<T>, &TRIGAMMA_RULE)
}

/// [`hurwitz_zeta`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`hurwitz_zeta`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// # Errors
///
/// The plain error of [`hurwitz_zeta`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::polygamma::{hurwitz_zeta, hurwitz_zeta_u};
/// let s = Measured::new(2.0_f64, 0.01).unwrap();
/// let q = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = hurwitz_zeta_u(s, q).unwrap();
/// assert_eq!(r.value.to_bits(), hurwitz_zeta(2.0_f64, 1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`hurwitz_zeta`]: the plain call.
/// - [`hurwitz_zeta_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`hurwitz_zeta`]; method: `docs/methods/polygamma.md#hurwitz_zeta`.
pub fn hurwitz_zeta_u<T: Float>(
    s: Measured<T>,
    q: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([s, q], |v| hurwitz_zeta(v[0], v[1]), &HURWITZ_RULE)
}

/// [`hurwitz_zeta`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`hurwitz_zeta_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::polygamma::hurwitz_zeta_propagate;
/// let p = hurwitz_zeta_propagate([2.0_f64, 1.5], [0.0; 2], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`hurwitz_zeta_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`hurwitz_zeta`]; method: `docs/methods/polygamma.md#hurwitz_zeta`.
pub fn hurwitz_zeta_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| hurwitz_zeta(v[0], v[1]),
        &HURWITZ_RULE,
    )
}

/// [`dilog`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`dilog`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// # Errors
///
/// The plain error of [`dilog`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::polygamma::{dilog, dilog_u};
/// let x = Measured::new(0.3_f64, 0.01).unwrap();
/// let r = dilog_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), dilog(0.3_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`dilog`]: the plain call.
/// - [`dilog_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`dilog`]; method: `docs/methods/polygamma.md#dilog`.
pub fn dilog_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, dilog::<T>, &DILOG_RULE)
}

/// [`dilog`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`dilog_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::polygamma::dilog_propagate;
/// let p = dilog_propagate([0.3_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`dilog_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`dilog`]; method: `docs/methods/polygamma.md#dilog`.
pub fn dilog_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, dilog::<T>, &DILOG_RULE)
}

/// [`dirichlet_eta`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`dirichlet_eta`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// # Errors
///
/// The plain error of [`dirichlet_eta`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::polygamma::{dirichlet_eta, dirichlet_eta_u};
/// let x = Measured::new(1.5_f64, 0.01).unwrap();
/// let r = dirichlet_eta_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), dirichlet_eta(1.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`dirichlet_eta`]: the plain call.
/// - [`dirichlet_eta_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`dirichlet_eta`]; method: `docs/methods/polygamma.md#dirichlet_eta`.
pub fn dirichlet_eta_u<T: Float>(s: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(s, dirichlet_eta::<T>, &ETA_RULE)
}

/// [`dirichlet_eta`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`dirichlet_eta_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::polygamma::dirichlet_eta_propagate;
/// let p = dirichlet_eta_propagate([1.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`dirichlet_eta_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`dirichlet_eta`]; method: `docs/methods/polygamma.md#dirichlet_eta`.
pub fn dirichlet_eta_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, dirichlet_eta::<T>, &ETA_RULE)
}

/// [`zeta`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`zeta`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// An input within 2 standard deviations of the pole at 1 gives `Unavailable`.
///
/// # Errors
///
/// The plain error of [`zeta`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::polygamma::{zeta, zeta_u};
/// let x = Measured::new(2.5_f64, 0.01).unwrap();
/// let r = zeta_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), zeta(2.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`zeta`]: the plain call.
/// - [`zeta_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`zeta`]; method: `docs/methods/polygamma.md#zeta`.
pub fn zeta_u<T: Float>(s: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    zeta_pole(s.value(), s.std_dev())?;
    unary(s, zeta::<T>, &ZETA_RULE)
}

/// [`zeta`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`zeta_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::polygamma::zeta_propagate;
/// let p = zeta_propagate([2.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`zeta_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`zeta`]; method: `docs/methods/polygamma.md#zeta`.
pub fn zeta_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    zeta_pole(value[0], std_dev[0])?;
    unary_propagate(value, std_dev, correlation, zeta::<T>, &ZETA_RULE)
}

/// [`zetac`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`zetac`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// An input within 2 standard deviations of the pole at 1 gives `Unavailable`.
///
/// # Errors
///
/// The plain error of [`zetac`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::polygamma::{zetac, zetac_u};
/// let x = Measured::new(2.5_f64, 0.01).unwrap();
/// let r = zetac_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), zetac(2.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`zetac`]: the plain call.
/// - [`zetac_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`zetac`]; method: `docs/methods/polygamma.md#zetac`.
pub fn zetac_u<T: Float>(s: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    zeta_pole(s.value(), s.std_dev())?;
    unary(s, zetac::<T>, &ZETAC_RULE)
}

/// [`zetac`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`zetac_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::polygamma::zetac_propagate;
/// let p = zetac_propagate([2.5_f64], [0.0; 1], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`zetac_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`zetac`]; method: `docs/methods/polygamma.md#zetac`.
pub fn zetac_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    zeta_pole(value[0], std_dev[0])?;
    unary_propagate(value, std_dev, correlation, zetac::<T>, &ZETAC_RULE)
}

#[rustfmt::skip]
#[path = "generated/polygamma.rs"]
mod forms;
pub use forms::*;
