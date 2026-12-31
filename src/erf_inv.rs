//! The inverse error function `erf_inv(p)` and the inverse complementary error function
//! `erfc_inv(q)`.
//!
//! The module and its test file
//! `tests/erf_inv.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/erf_inv.yaml`.
pub fn erf_inv<T: Float>(p: T) -> Result<T, Error>
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/erf_inv.yaml`.
pub fn erfc_inv<T: Float>(q: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/erf_inv.yaml` | `erf_inv`, `erfc_inv` | `values.tsv erf_inv`, `values.tsv erfc_inv` |
//!
//! Input rules: `crate::error::check_range("p", p, -1, 1)`; `p = -1` or `1`: `NoValue`
//! (the value is infinite). `check_range("q", q, 0, 2)`; `q = 0` or `2`: `NoValue`.
//! `erf_inv(0) = 0` and `erfc_inv(1) = 0` exactly.
//!
//! Method (design point C8 of `PLAN.md`). The functions call `crate::erf::erf`,
//! `crate::erf::erfc` and `crate::erfcx::erfcx` (written by the rows in `DEPENDS_ON`).
//!
//! 1. `erf_inv(p)`: `erf_inv(-p) = -erf_inv(p)`. For `|p| <= 1/2` solve `erf(x) = |p|`; for
//!    `|p| > 1/2` return `erfc_inv(1 - |p|)` with the sign of `p` (`1 - |p|` is exact there).
//! 2. `erfc_inv(q)`: for `q > 1` return `-erfc_inv(2 - q)`. For `1/2 <= q <= 1` return
//!    `erf_inv(1 - q)` (exact). For `q < 1/2` solve `erfc(x) = q` for `x > 0` in the relative
//!    form `g(x) = erfcx(x) - q exp(x^2)`, written `erfcx(x) - exp(ln q + x^2)` so that no
//!    part overflows; `g'(x) = 2 x erfcx(x) - 2/sqrt(pi) - 2 x exp(ln q + x^2)`.
//! 3. The solver (private, no allocation): a bracket that holds the root (`[0, 1]` for step
//!    1; `[0, 2 sqrt(-ln q) + 1]` for step 2), a start inside it, Newton steps; a step that
//!    leaves the bracket is replaced by bisection; the bracket shrinks at each step. Stop
//!    when a step is below `4 EPSILON |x|` or after 100 steps (`NoConvergence`).
//!
//! The fixture bound of an inverse is `256 eps scale` with the scale of the fixture header:
//! the condition of the root plus the error of the forward function over its slope.

use crate::erf::erf;
use crate::erfcx::{erfcx, ln_normal_cdf};
use crate::error::{Error, check_range, value};
use crate::float::Float;
use crate::uncertain::{
    Measured, Propagated, Rule, Uncertain, UncertainError, unary, unary_propagate,
};

/// Newton steps before [`Error::NoConvergence`].
const MAX_STEPS: u32 = 100;

/// The inverse is infinite at `p = ±1` and at `q = 0` or `q = 2`.
const INFINITE_INVERSE: Error = Error::NoValue {
    reason: "the inverse is infinite at the end of the domain",
};

fn no_convergence() -> Error {
    Error::NoConvergence {
        reason: "inverse root",
    }
}

/// `exp(ln q + x^2)`. When `q exp(x^2)` is finite it is that value: `ln q + x^2` cancels
/// for a small `q`, and `q exp(x^2)` is the product the forward `erfc` inverts. When the
/// product overflows, the sum in the exponent is used instead, as the module doc states.
fn exp_ln_q_x2<T: Float>(q: T, ln_q: T, x: T) -> T {
    let a = x * x;
    let by_product = q * a.exp();
    if by_product.is_finite() {
        by_product
    } else {
        (ln_q + a).exp()
    }
}

/// One sample of `g` and `g'` for `erfc(x) = q`, `x > 0` (module doc, step 2).
fn erfc_tail<T: Float>(q: T, ln_q: T, x: T) -> Result<(T, T), Error> {
    let ex = erfcx(x)?;
    let e = exp_ln_q_x2(q, ln_q, x);
    let g = ex - e;
    // g'(x) = 2 x erfcx(x) - 2/sqrt(pi) - 2 x exp(ln q + x^2) = 2 x g - 2/sqrt(pi).
    let gp = T::TWO * x * g - T::FRAC_2_SQRT_PI;
    Ok((g, gp))
}

/// Root of `sample` on `(lo, hi)`. `rising` is true when the function increases.
///
/// The bracket shrinks at every finite sample. A Newton step that leaves the bracket, or
/// a derivative that is not finite and nonzero, is replaced by the midpoint.
fn newton_solve<T, F>(
    mut lo: T,
    mut hi: T,
    mut x: T,
    rising: bool,
    mut sample: F,
) -> Result<T, Error>
where
    T: Float,
    F: FnMut(T) -> Result<(T, T), Error>,
{
    let limit = T::from_f64(4.0) * T::EPSILON;
    for _ in 0..MAX_STEPS {
        if !(x.is_finite() && lo < x && x < hi) {
            return Err(no_convergence());
        }
        let (y, yp) = sample(x)?;
        if y == T::ZERO {
            return value(x);
        }
        let mut next = T::NAN;
        if y.is_finite() {
            if (y > T::ZERO) == rising {
                hi = x;
            } else {
                lo = x;
            }
            if yp.is_finite() && yp != T::ZERO {
                let trial = x + (-y / yp);
                if trial == x || (trial.is_finite() && trial > lo && trial < hi) {
                    next = trial;
                }
            }
        }
        if !next.is_finite() {
            next = (lo + hi) * T::HALF;
            if !(next > lo && next < hi) {
                return if y.is_finite() {
                    value(x)
                } else {
                    Err(no_convergence())
                };
            }
        }
        let delta = (next - x).abs();
        x = next;
        if delta <= limit * x.abs() {
            return value(x);
        }
    }
    Err(no_convergence())
}

/// Solve `erf(x) = p` for `p` in `(0, 1/2]`. The root lies in `(0, 1)`.
fn solve_erf<T: Float>(p: T) -> Result<T, Error> {
    let x0 = p / T::FRAC_2_SQRT_PI;
    newton_solve(T::ZERO, T::ONE, x0, true, |x| {
        let y = erf(x)? - p;
        let yp = T::FRAC_2_SQRT_PI * (-(x * x)).exp();
        Ok((y, yp))
    })
}

/// Solve `erfc(x) = q` for `q` in `(0, 1/2)`. The bracket is `[0, 2 sqrt(-ln q) + 1]`.
fn solve_erfc<T: Float>(q: T) -> Result<T, Error> {
    let ln_q = q.ln();
    let s = (-ln_q).sqrt();
    let hi = T::TWO * s + T::ONE;
    newton_solve(T::ZERO, hi, s, false, |x| erfc_tail(q, ln_q, x))
}

/// The inverse error function `erf_inv(p)`, the `x` with `erf(x) = p`.
/// It answers: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.
///
/// # Usage
///
/// Use to recover a dimensionless argument from an error-function value;
/// use [`erfc_inv`] when the complementary tail is known.
/// The dimensionless input `p` must be finite and in `[-1, 1]`.
/// The endpoints have infinite inverses and return an error; `p = 0` gives 0.
/// Do not form `1 - q` for a tiny known tail `q`: it can round to 1.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"p"`: `p` is NaN, infinite, or outside `[-1, 1]`.
/// - [`Error::NoValue`]: `p` is `-1` or `1` (the inverse is infinite).
/// - [`Error::NoConvergence`]: the bracketed Newton iteration did not stop within 100 steps.
///
/// # Examples
///
/// ```
/// use ricemath_special::erf_inv;
/// assert_eq!(erf_inv(0.0_f64).unwrap(), 0.0);
/// let p = 0.5_f64;
/// let x = erf_inv(p).unwrap();
/// let back = ricemath_special::erf(x).unwrap();
/// assert!((back - p).abs() <= 64.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// It is the inverse of [`erf`]. For a tail chance known with full accuracy, call
/// [`erfc_inv`]. [`normal_quantile`]
/// works with the normal curve directly. The solver is [Newton's
/// method](https://en.wikipedia.org/wiki/Newton%27s_method) in a bracket.
///
/// # See also
///
/// - [`erf`]: forward error function.
/// - [`erfc_inv`]: inverse from the complementary tail.
///
/// # References
///
/// Method: `docs/methods/erf_inv.md#erf_inv`. Sources (a locator is written only if it was read):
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
/// Formula, domain and citation record: `spec/erf_inv.yaml`.
pub fn erf_inv<T: Float>(p: T) -> Result<T, Error> {
    check_range("p", p, -T::ONE, T::ONE)?;
    if p == T::ONE || p == -T::ONE {
        return Err(INFINITE_INVERSE);
    }
    if p == T::ZERO {
        return value(T::ZERO);
    }
    if p < T::ZERO {
        return value(-erf_inv(-p)?);
    }
    if p <= T::HALF {
        return solve_erf(p);
    }
    // `|p| > 1/2` and `p > 0`: `1 - p` is exact, and it is below `1/2`.
    erfc_inv(T::ONE - p)
}

/// The inverse complementary error function `erfc_inv(q)`, the `x` with `erfc(x) = q`.
/// It answers: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance known with
/// full accuracy.
///
/// # Usage
///
/// Use to invert a complementary Gaussian integral, especially a tiny tail;
/// use [`erf_inv`] when the error-function value is known.
/// The dimensionless input `q` must be finite and in `[0, 2]`.
/// The endpoints have infinite inverses; `q = 1` gives 0.
/// Pass a small tail directly rather than converting it to `1 - q`, which can
/// round to 1. Values above 1 give negative arguments.
///
/// # Errors
///
/// - [`Error::InvalidInput`] `"q"`: `q` is NaN, infinite, or outside `[0, 2]`.
/// - [`Error::NoValue`]: `q` is `0` or `2` (the inverse is infinite).
/// - [`Error::NoConvergence`]: the bracketed Newton iteration did not stop within 100 steps.
///
/// # Examples
///
/// ```
/// use ricemath_special::erfc_inv;
/// assert_eq!(erfc_inv(1.0_f64).unwrap(), 0.0);
/// let q = 0.5_f64;
/// let x = erfc_inv(q).unwrap();
/// assert_eq!(x, ricemath_special::erf_inv(q).unwrap());
/// let back = ricemath_special::erfc(x).unwrap();
/// assert!((back - q).abs() <= 64.0 * f64::EPSILON);
/// ```
///
/// # How it fits
///
/// It is the inverse of [`erfc`](crate::erf::erfc). [`erf_inv`] calls it
/// for `p` near 1. [`normal_quantile_upper`] works with the
/// normal curve directly. The solver is [Newton's
/// method](https://en.wikipedia.org/wiki/Newton%27s_method) in a bracket.
///
/// # See also
///
/// - [`erfc`](crate::erfc()): forward complementary error function.
/// - [`erf_inv`]: inverse from the error-function value.
///
/// # References
///
/// Method: `docs/methods/erf_inv.md#erfc_inv`. Sources (a locator is written only if it was read):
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
/// Formula, domain and citation record: `spec/erf_inv.yaml`.
pub fn erfc_inv<T: Float>(q: T) -> Result<T, Error> {
    check_range("q", q, T::ZERO, T::TWO)?;
    if q == T::ZERO || q == T::TWO {
        return Err(INFINITE_INVERSE);
    }
    if q == T::ONE {
        return value(T::ZERO);
    }
    if q > T::ONE {
        return value(-erfc_inv(T::TWO - q)?);
    }
    if q >= T::HALF {
        // `1 - q` is exact on `[1/2, 1]`.
        return erf_inv(T::ONE - q);
    }
    solve_erfc(q)
}

/// Standard normal quantile, the `x` with `Phi(x) = p`.
/// # Usage
/// Pass a finite probability in `[0, 1]`; use [`normal_quantile_upper`] for a known upper tail.
/// # Errors
/// Invalid `p` gives [`Error::InvalidInput`]; endpoints give [`Error::NoValue`].
/// The inverse iteration can give [`Error::NoConvergence`] after 100 steps.
/// # Examples
/// ```
/// assert_eq!(ricemath_special::erf_inv::normal_quantile(0.5_f64).unwrap(), 0.0);
/// ```
///
/// # How it fits
///
/// It is the inverse of [`normal_cdf`](crate::erfcx::normal_cdf) and it uses
/// [`erf_inv`] and [`erfc_inv`]. See the
/// [quantile function](https://en.wikipedia.org/wiki/Quantile_function).
///
/// # See also
/// [`ln_normal_quantile`], [`crate::erfcx::normal_cdf`].
///
/// # References
///
/// Method: `docs/methods/erf_inv.md#normal_quantile`. Sources (a locator is written only if it was read):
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
/// Formula, domain and citation record: `spec/normal_quantile.yaml`.
pub fn normal_quantile<T: Float>(p: T) -> Result<T, Error> {
    check_range("p", p, T::ZERO, T::ONE)?;
    if p == T::ZERO || p == T::ONE {
        return Err(INFINITE_INVERSE);
    }
    if p < T::HALF {
        value(-T::TWO.sqrt() * erfc_inv(T::TWO * p)?)
    } else {
        value(T::TWO.sqrt() * erf_inv(T::TWO * p - T::ONE)?)
    }
}

/// Standard normal upper-tail quantile, the `x` with `1 - Phi(x) = q`.
/// # Usage
/// Pass a finite probability in `[0, 1]`, preserving small upper tails directly.
/// # Errors
/// Invalid `q` gives [`Error::InvalidInput`]; endpoints give [`Error::NoValue`].
/// The inverse iteration can give [`Error::NoConvergence`] after 100 steps.
/// # Examples
/// ```
/// assert!(ricemath_special::erf_inv::normal_quantile_upper(0.1_f64).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// Use it with a small upper tail. For a lower tail call
/// [`normal_quantile`]. It is the inverse of the upper tail of
/// [`normal_cdf`](crate::erfcx::normal_cdf).
///
/// # See also
/// [`normal_quantile`], [`ln_normal_quantile`].
///
/// # References
///
/// Method: `docs/methods/erf_inv.md#normal_quantile_upper`. Sources (a locator is written only if it was read):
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
/// Formula, domain and citation record: `spec/normal_quantile.yaml`.
pub fn normal_quantile_upper<T: Float>(q: T) -> Result<T, Error> {
    check_range("q", q, T::ZERO, T::ONE)?;
    value(-normal_quantile(q)?)
}

/// Standard normal quantile from the natural logarithm of a probability.
/// # Usage
/// Pass finite `ln_p <= 0`; logarithmic tails can reach below the smallest probability.
/// # Errors
/// Invalid `ln_p` gives [`Error::InvalidInput`]; zero gives [`Error::NoValue`].
/// The bracketed Newton iteration can give [`Error::NoConvergence`] after 100 steps.
/// # Examples
/// ```
/// assert!(ricemath_special::erf_inv::ln_normal_quantile(-1000.0_f64).unwrap() < -40.0);
/// ```
///
/// # How it fits
///
/// It is the inverse of [`ln_normal_cdf`]. Use it when the chance is
/// too small to store and you hold its logarithm.
///
/// # See also
/// [`normal_quantile`], [`ln_normal_cdf`].
///
/// # References
///
/// Method: `docs/methods/erf_inv.md#ln_normal_quantile`. Sources (a locator is written only if it was read):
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
/// Formula, domain and citation record: `spec/normal_quantile.yaml`.
pub fn ln_normal_quantile<T: Float>(ln_p: T) -> Result<T, Error> {
    check_range("ln_p", ln_p, -T::MAX, T::ZERO)?;
    if ln_p == T::ZERO {
        return Err(INFINITE_INVERSE);
    }
    if ln_p > -T::TWO.ln() {
        return normal_quantile_upper(-ln_p.exp_m1());
    }
    let p = ln_p.exp();
    if p >= T::MIN_POSITIVE {
        return normal_quantile(p);
    }
    // Split the square root to avoid overflowing -2 ln_p.
    let s = (-ln_p).sqrt();
    newton_solve(
        -T::TWO * s - T::ONE,
        T::ZERO,
        -T::TWO.sqrt() * s,
        true,
        |x| {
            let log_cdf = match ln_normal_cdf(x) {
                Ok(y) => y,
                // Overflow of the negative log CDF puts this sample below the root.
                Err(Error::NoValue { .. }) => return Ok((-T::MAX, T::ZERO)),
                Err(e) => return Err(e),
            };
            let slope = (-(x * T::HALF) * x - (T::TWO * T::PI).ln() * T::HALF - log_cdf).exp();
            Ok((log_cdf - ln_p, slope))
        },
    )
}

// Uncertain forms: `_u` takes a `Measured` number; `_propagate` takes arrays and gives the gradient.

const ERF_INV_RULE: Rule = Rule {
    plain64: erf_inv::<f64>,
    deriv: |_x, y| (y * y).exp() / core::f64::consts::FRAC_2_SQRT_PI,
    range: Some(("p", -1.0, 1.0)),
    poles: false,
};

/// [`erf_inv`] for a measured input: the same value and its standard deviation.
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
/// use ricemath_special::erf_inv::{erf_inv, erf_inv_u};
/// let x = Measured::new(0.3_f64, 0.01).unwrap();
/// let r = erf_inv_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), erf_inv(0.3_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`erf_inv`]: the plain call.
/// - [`erf_inv_propagate`]: arrays, correlation and gradient.
///
/// # Errors
///
/// The plain error of [`erf_inv`], or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`erf_inv`]; method: `docs/methods/erf_inv.md#erf_inv`.
pub fn erf_inv_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, erf_inv::<T>, &ERF_INV_RULE)
}

/// [`erf_inv`] with arrays of value and standard deviation, an optional correlation matrix and the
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
/// use ricemath_special::erf_inv::erf_inv_propagate;
/// let p = erf_inv_propagate([0.3_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`erf_inv_u`]: the form with one `Measured` argument.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, the plain error, or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`erf_inv`]; method: `docs/methods/erf_inv.md#erf_inv`.
pub fn erf_inv_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, erf_inv::<T>, &ERF_INV_RULE)
}

const ERFC_INV_RULE: Rule = Rule {
    plain64: erfc_inv::<f64>,
    deriv: |_x, y| -(y * y).exp() / core::f64::consts::FRAC_2_SQRT_PI,
    range: Some(("q", 0.0, 2.0)),
    poles: false,
};

/// [`erfc_inv`] for a measured input: the same value and its standard deviation.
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
/// use ricemath_special::erf_inv::{erfc_inv, erfc_inv_u};
/// let x = Measured::new(0.7_f64, 0.01).unwrap();
/// let r = erfc_inv_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), erfc_inv(0.7_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`erfc_inv`]: the plain call.
/// - [`erfc_inv_propagate`]: arrays, correlation and gradient.
///
/// # Errors
///
/// The plain error of [`erfc_inv`], or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`erfc_inv`]; method: `docs/methods/erf_inv.md#erfc_inv`.
pub fn erfc_inv_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, erfc_inv::<T>, &ERFC_INV_RULE)
}

/// [`erfc_inv`] with arrays of value and standard deviation, an optional correlation matrix and the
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
/// use ricemath_special::erf_inv::erfc_inv_propagate;
/// let p = erfc_inv_propagate([0.7_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`erfc_inv_u`]: the form with one `Measured` argument.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, the plain error, or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`erfc_inv`]; method: `docs/methods/erf_inv.md#erfc_inv`.
pub fn erfc_inv_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(value, std_dev, correlation, erfc_inv::<T>, &ERFC_INV_RULE)
}

const NORMAL_QUANTILE_RULE: Rule = Rule {
    plain64: normal_quantile::<f64>,
    deriv: |_x, y| (2.0 * core::f64::consts::PI).sqrt() * (y * y / 2.0).exp(),
    range: Some(("p", 0.0, 1.0)),
    poles: false,
};

/// [`normal_quantile`] for a measured input: the same value and its standard deviation.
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
/// use ricemath_special::erf_inv::{normal_quantile, normal_quantile_u};
/// let x = Measured::new(0.3_f64, 0.01).unwrap();
/// let r = normal_quantile_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), normal_quantile(0.3_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`normal_quantile`]: the plain call.
/// - [`normal_quantile_propagate`]: arrays, correlation and gradient.
///
/// # Errors
///
/// The plain error of [`normal_quantile`], or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`normal_quantile`]; method: `docs/methods/erf_inv.md#normal_quantile`.
pub fn normal_quantile_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, normal_quantile::<T>, &NORMAL_QUANTILE_RULE)
}

/// [`normal_quantile`] with arrays of value and standard deviation, an optional correlation matrix and the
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
/// use ricemath_special::erf_inv::normal_quantile_propagate;
/// let p = normal_quantile_propagate([0.3_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`normal_quantile_u`]: the form with one `Measured` argument.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, the plain error, or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`normal_quantile`]; method: `docs/methods/erf_inv.md#normal_quantile`.
pub fn normal_quantile_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(
        value,
        std_dev,
        correlation,
        normal_quantile::<T>,
        &NORMAL_QUANTILE_RULE,
    )
}

const NORMAL_QUANTILE_UPPER_RULE: Rule = Rule {
    plain64: normal_quantile_upper::<f64>,
    deriv: |_x, y| -(2.0 * core::f64::consts::PI).sqrt() * (y * y / 2.0).exp(),
    range: Some(("q", 0.0, 1.0)),
    poles: false,
};

/// [`normal_quantile_upper`] for a measured input: the same value and its standard deviation.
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
/// use ricemath_special::erf_inv::{normal_quantile_upper, normal_quantile_upper_u};
/// let x = Measured::new(0.3_f64, 0.01).unwrap();
/// let r = normal_quantile_upper_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), normal_quantile_upper(0.3_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`normal_quantile_upper`]: the plain call.
/// - [`normal_quantile_upper_propagate`]: arrays, correlation and gradient.
///
/// # Errors
///
/// The plain error of [`normal_quantile_upper`], or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`normal_quantile_upper`]; method: `docs/methods/erf_inv.md#normal_quantile_upper`.
pub fn normal_quantile_upper_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, normal_quantile_upper::<T>, &NORMAL_QUANTILE_UPPER_RULE)
}

/// [`normal_quantile_upper`] with arrays of value and standard deviation, an optional correlation matrix and the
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
/// use ricemath_special::erf_inv::normal_quantile_upper_propagate;
/// let p = normal_quantile_upper_propagate([0.3_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`normal_quantile_upper_u`]: the form with one `Measured` argument.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, the plain error, or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`normal_quantile_upper`]; method: `docs/methods/erf_inv.md#normal_quantile_upper`.
pub fn normal_quantile_upper_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(
        value,
        std_dev,
        correlation,
        normal_quantile_upper::<T>,
        &NORMAL_QUANTILE_UPPER_RULE,
    )
}

const LN_NORMAL_QUANTILE_RULE: Rule = Rule {
    plain64: ln_normal_quantile::<f64>,
    deriv: |_x, y| match erfcx::<f64>(-y * core::f64::consts::FRAC_1_SQRT_2) {
        Ok(e) => core::f64::consts::FRAC_PI_2.sqrt() * e,
        Err(_) => f64::NAN,
    },
    range: Some(("ln_p", -f64::MAX, 0.0)),
    poles: false,
};

/// [`ln_normal_quantile`] for a measured input: the same value and its standard deviation.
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
/// use ricemath_special::erf_inv::{ln_normal_quantile, ln_normal_quantile_u};
/// let x = Measured::new(-0.5_f64, 0.01).unwrap();
/// let r = ln_normal_quantile_u(x).unwrap();
/// assert_eq!(r.value.to_bits(), ln_normal_quantile(-0.5_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`ln_normal_quantile`]: the plain call.
/// - [`ln_normal_quantile_propagate`]: arrays, correlation and gradient.
///
/// # Errors
///
/// The plain error of [`ln_normal_quantile`], or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`ln_normal_quantile`]; method: `docs/methods/erf_inv.md#ln_normal_quantile`.
pub fn ln_normal_quantile_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    unary(x, ln_normal_quantile::<T>, &LN_NORMAL_QUANTILE_RULE)
}

/// [`ln_normal_quantile`] with arrays of value and standard deviation, an optional correlation matrix and the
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
/// use ricemath_special::erf_inv::ln_normal_quantile_propagate;
/// let p = ln_normal_quantile_propagate([-0.5_f64], [0.01], None).unwrap();
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`ln_normal_quantile_u`]: the form with one `Measured` argument.
///
/// # Errors
///
/// `BadStdDev`, `BadCorrelation`, the plain error, or `Unavailable` when the slope is not finite.
///
/// # References
///
/// Same method and sources as [`ln_normal_quantile`]; method: `docs/methods/erf_inv.md#ln_normal_quantile`.
pub fn ln_normal_quantile_propagate<T: Float>(
    value: [T; 1],
    std_dev: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    unary_propagate(
        value,
        std_dev,
        correlation,
        ln_normal_quantile::<T>,
        &LN_NORMAL_QUANTILE_RULE,
    )
}

#[rustfmt::skip]
#[path = "generated/erf_inv.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::newton_solve;
    use crate::float::Float;

    // Given invalid starts, when solving, then no sample is evaluated.
    #[test]
    fn rejects_nonfinite_and_closed_bracket_starts() {
        for x in [f64::NAN, f64::INFINITY, -1.0, 0.0, 1.0, 2.0] {
            let mut calls = 0;
            let result = newton_solve(0.0, 1.0, x, true, |_| {
                calls += 1;
                Ok((0.0, 1.0))
            });
            assert!(matches!(result, Err(crate::Error::NoConvergence { .. })));
            assert_eq!(calls, 0);
        }
    }

    // Given an unusable derivative or boundary trial, then bisection samples the midpoint.
    #[test]
    fn invalid_derivatives_and_boundary_trials_bisect() {
        for residual in [-1.0, 1.0] {
            for derivative in [0.0, f64::NAN, f64::INFINITY, -f64::INFINITY, 2.0, -2.0] {
                let mut calls = 0;
                let midpoint = if residual > 0.0 { 0.25 } else { 0.75 };
                let root = newton_solve(0.0, 1.0, 0.5, true, |x| {
                    calls += 1;
                    if calls == 1 {
                        assert_eq!(x, 0.5);
                        Ok((residual, derivative))
                    } else {
                        assert_eq!(x, midpoint);
                        Ok((0.0, 1.0))
                    }
                })
                .unwrap();
                assert_eq!(root, midpoint);
                assert_eq!(calls, 2);
            }
        }
    }

    // Given adjacent endpoints after shrinking, then return the last interior sample.
    #[test]
    fn exhausted_bracket_preserves_last_sample_bits() {
        let lo = 1.0_f64;
        let hi = f64::from_bits(lo.to_bits() + 2);
        let x = f64::from_bits(lo.to_bits() + 1);
        for residual in [-1.0, 1.0] {
            let mut calls = 0;
            let root = newton_solve(lo, hi, x, true, |_| {
                calls += 1;
                Ok((residual, 0.0))
            })
            .unwrap();
            assert_eq!(root.to_bits(), x.to_bits());
            assert_eq!(calls, 1);
        }
    }

    // Given an erfc tail sample, then its reported slope agrees with finite differences.
    #[test]
    fn tail_slope_matches_change_in_residual() {
        let q = 0.01_f64;
        let x = 2.0;
        let h = 1.0 / 65536.0;
        let (_, slope) = super::erfc_tail(q, Float::ln(q), x).unwrap();
        let (left, _) = super::erfc_tail(q, Float::ln(q), x - h).unwrap();
        let (right, _) = super::erfc_tail(q, Float::ln(q), x + h).unwrap();
        assert!(Float::abs(slope - (right - left) / (2.0 * h)) < 1e-7);
    }

    #[test]
    fn newton_finds_a_rising_root_and_bisects_a_wild_step() {
        // x^2 = 1/4 on [0, 1]. The derivative is honest, so the step stays in the bracket.
        let root = newton_solve(0.0_f64, 1.0, 0.2, true, |x| Ok((x * x - 0.25, 2.0 * x))).unwrap();
        assert!(Float::abs(root - 0.5) <= 4.0 * f64::EPSILON);
        let root = newton_solve(0.0_f32, 1.0, 0.3, true, |x| Ok((x * x - 0.25, 2.0 * x))).unwrap();
        assert!(Float::abs(root - 0.5_f32) <= 4.0 * f32::EPSILON);
        // A tiny derivative throws the Newton step out of [0, 1]; the midpoint replaces it.
        let root = newton_solve(0.0_f64, 1.0, 0.2, true, |x| Ok((x - 0.3, 1.0e-12))).unwrap();
        assert!(Float::abs(root - 0.3) <= 4.0 * f64::EPSILON * 0.3);
    }
}
