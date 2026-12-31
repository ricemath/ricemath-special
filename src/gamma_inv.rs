//! The inverses in `x` of the regularized incomplete gamma functions: the `x` with
//! `P(a, x) = p`, and the `x` with `Q(a, x) = q`.
//!
//! The module and its test file
//! `tests/gamma_inv.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/gamma_inv.yaml`.
pub fn gamma_p_inv<T: Float>(a: T, p: T) -> Result<T, Error>
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/gamma_inv.yaml`.
pub fn gamma_q_inv<T: Float>(a: T, q: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/gamma_inv.yaml` | `gamma_p_inv`, `gamma_q_inv` | `values.tsv gamma_p_inv`, `values.tsv gamma_q_inv` |
//!
//! Input rules: `crate::error::check_positive("a", a)`, then
//! `crate::error::check_range("p", p, 0, 1)` (or `"q"`). `gamma_p_inv(a, 0) = 0`,
//! `gamma_p_inv(a, 1)`: `NoValue` (infinite); `gamma_q_inv(a, 1) = 0`, `gamma_q_inv(a, 0)`:
//! `NoValue`.
//!
//! Method (design point C8 of `PLAN.md`). The functions call the private `(P, Q)` function or
//! `gamma_p` and `gamma_q` of `crate::incomplete_gamma` (written by the row in `DEPENDS_ON`).
//!
//! 1. Work with the smaller tail: when `p <= 1/2` solve `P(a, x) = p`; else solve
//!    `Q(a, x) = 1 - p` (for `gamma_q_inv` the same with the roles changed). Solve in
//!    `t = ln x` for the residual `ln(value(x)) - ln(target)`, so a tail value of `1e-300`
//!    keeps its relative accuracy.
//! 2. Bracket: start at `x = a` (or `x = 1` for `a < 1`), multiply or divide by 4 until the
//!    residual changes its sign; at most 2000 steps, else `NoConvergence`.
//! 3. Newton steps in `t` with the derivative `d P / d x = exp((a - 1) ln x - x -
//!    ln_gamma(a))` (`d Q / d x` is its negative); a step that leaves the bracket is replaced
//!    by bisection in `t`. Stop when a step is below `4 EPSILON` in `t`, or after 200 steps
//!    (`NoConvergence`).
//!
//! The fixture bound of an inverse is `256 eps scale` with the scale of the fixture header:
//! the condition of the root plus the error of the forward function over its slope.

use crate::error::{Error, check_positive, check_range, value};
use crate::float::Float;
use crate::gamma::ln_gamma_core;
use crate::incomplete_gamma::{gamma_density, gamma_p_da, gamma_pq};
use crate::uncertain::{Measured, NRule, Propagated, Uncertain, UncertainError, nary, nary_u};

fn tail<T: Float>(a: T, x: T, lower: bool) -> Result<T, Error> {
    let (p, q) = gamma_pq(a, x)?;
    Ok(if lower { p } else { q })
}

enum Bracket<T> {
    Root(T),
    Span(T, T),
}

fn bracket<T: Float>(a: T, log_target: T, lower: bool, min_x: T) -> Result<Bracket<T>, Error> {
    let four = T::from_f64(4.0);
    let signed = |v: T| if lower { v } else { -v };
    let residual = |x| tail(a, x, lower).map(|v| signed(v.ln() - log_target));
    let x = a.max(T::ONE);
    let r = residual(x)?;
    if r == T::ZERO {
        return Ok(Bracket::Root(x));
    }
    let mut lo = x;
    let mut hi = x;
    for _ in 0..2000 {
        if r < T::ZERO {
            hi = (hi * four).min(T::MAX);
            if residual(hi)? >= T::ZERO {
                return Ok(Bracket::Span(lo, hi));
            }
            if hi == T::MAX {
                return Err(Error::NoValue {
                    reason: "the inverse exceeds the finite range",
                });
            }
            lo = hi;
        } else {
            lo = (lo / four).max(min_x);
            let r_lo = residual(lo)?;
            if lo == min_x && r_lo > T::ZERO {
                // Check the destination type's smallest subnormal before rounding.
                return Ok(Bracket::Root(T::ZERO));
            }
            if r_lo == T::ZERO {
                return Ok(Bracket::Root(lo));
            }
            if r_lo < T::ZERO {
                return Ok(Bracket::Span(lo, hi));
            }
            hi = lo;
        }
    }
    Err(Error::NoConvergence {
        reason: "the inverse gamma bracket reached its step limit",
    })
}

fn solve<T: Float>(a: T, target: T, lower: bool, min_x: T) -> Result<T, Error> {
    let four = T::from_f64(4.0);
    let log_target = target.ln();
    let signed = |v: T| if lower { v } else { -v };
    let residual = |x| tail(a, x, lower).map(|v| signed(v.ln() - log_target));
    let (lo, hi) = match bracket(a, log_target, lower, min_x)? {
        Bracket::Root(v) => return value(v),
        Bracket::Span(lo, hi) => (lo, hi),
    };
    let mut x;
    let mut lt = lo.ln();
    let mut ht = hi.ln();
    let mut t = (lt + ht) * T::HALF;
    let lg = ln_gamma_core(a);
    let mut best_x = t.exp();
    let mut best_error = T::INFINITY;
    for _ in 0..200 {
        x = t.exp();
        let v = tail(a, x, lower)?;
        let log_v = v.ln();
        let r = signed(log_v - log_target);
        if r.abs() < best_error {
            best_error = r.abs();
            best_x = x;
        }
        if r == T::ZERO {
            return value(x);
        }
        if r < T::ZERO {
            lt = t;
        } else {
            ht = t;
        }
        // x times the density is the derivative with respect to ln(x).
        let derivative = (a * t - x - lg - log_v).exp();
        let step = r / derivative;
        if step.is_finite() && step.abs() <= four * T::EPSILON {
            // Apply the small logarithmic correction before rounding ln(x).
            let corrected = x * (-step).exp();
            return value(if residual(corrected)?.abs() < best_error {
                corrected
            } else {
                best_x
            });
        }
        let mut next = t - step;
        if !next.is_finite() || next <= lt || next >= ht {
            next = (lt + ht) * T::HALF;
        }
        if (next - t).abs() <= four * T::EPSILON {
            let corrected = x * (-step).exp();
            return value(
                if corrected.is_finite()
                    && corrected > T::ZERO
                    && residual(corrected)?.abs() < best_error
                {
                    corrected
                } else {
                    best_x
                },
            );
        }
        t = next;
    }
    Err(Error::NoConvergence {
        reason: "the inverse gamma Newton iteration reached its step limit",
    })
}

fn inverse<T: Float>(a: T, probability: T, lower: bool) -> Result<T, Error> {
    check_positive("a", a)?;
    check_range(if lower { "p" } else { "q" }, probability, T::ZERO, T::ONE)?;
    if probability == if lower { T::ZERO } else { T::ONE } {
        return Ok(T::ZERO);
    }
    if probability == if lower { T::ONE } else { T::ZERO } {
        return Err(Error::NoValue {
            reason: "the inverse is infinite at this endpoint",
        });
    }
    let (target, lower) = if probability <= T::HALF {
        (probability, lower)
    } else {
        (T::ONE - probability, !lower)
    };
    // The f32 inputs are exact in f64; retain precision through the root iteration.
    let min_x = (T::MIN_POSITIVE * T::EPSILON).to_f64();
    value(T::from_f64(solve(
        a.to_f64(),
        target.to_f64(),
        lower,
        min_x,
    )?))
}

/// The inverse in `x` of `P(a, x)`: `P(a, gamma_p_inv(a, p)) = p`.
/// It answers: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.
///
/// # Usage
///
/// Use for a unit-scale gamma-distribution quantile from a lower-tail probability;
/// use [`gamma_q_inv`] when the upper tail is known.
/// Inputs are dimensionless: finite shape `a > 0` and finite `p` in `[0, 1]`.
/// The result is a nonnegative dimensionless coordinate, not the gamma function.
/// At `p = 0` the result is 0; at `p = 1` the inverse is infinite and errors.
/// Tiny roots can round to 0. Pass a known small upper tail directly to its inverse.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `a`, then `p`, [`Error::NoValue`]
/// at `p = 1` or overflow, and [`Error::NoConvergence`] at an iteration limit.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma_p_inv;
/// assert_eq!(gamma_p_inv(2.0_f64, 0.0).unwrap(), 0.0);
/// assert!((gamma_p_inv(1.0_f64, 0.5).unwrap() - libm::log(2.0)).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// It is the inverse of [`gamma_p`](crate::incomplete_gamma::gamma_p). Use
/// [`gamma_q_inv`] when you know the upper tail. The solver is
/// [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) in a bracket.
///
/// # See also
///
/// - [`gamma_p`](crate::gamma_p()): forward lower-tail probability.
/// - [`gamma_q_inv`]: inverse from an upper-tail probability.
///
/// # References
///
/// Method: `docs/methods/gamma_inv.md#gamma_p_inv`. Sources (a locator is written only if it was read):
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
/// Formula, domain and citation record: `spec/gamma_inv.yaml`.
pub fn gamma_p_inv<T: Float>(a: T, p: T) -> Result<T, Error> {
    inverse(a, p, true)
}

/// The inverse in `x` of `Q(a, x)`: `Q(a, gamma_q_inv(a, q)) = q`.
/// It answers: which `x` gives `gamma_q(a, x) = q`? Use it when you know a small upper tail, for
/// example a p-value, and need the limit.
///
/// # Usage
///
/// Use for a unit-scale gamma-distribution quantile from an upper-tail probability;
/// use [`gamma_p_inv`] when the lower tail is known.
/// Inputs are dimensionless: finite shape `a > 0` and finite `q` in `[0, 1]`.
/// The result is a nonnegative dimensionless coordinate, not the gamma function.
/// At `q = 1` the result is 0; at `q = 0` the inverse is infinite and errors.
/// Tiny roots can round to 0. Avoid forming `1 - q` for a tiny known upper tail.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid `a`, then `q`, [`Error::NoValue`]
/// at `q = 0` or overflow, and [`Error::NoConvergence`] at an iteration limit.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma_q_inv;
/// assert_eq!(gamma_q_inv(2.0_f32, 1.0).unwrap(), 0.0);
/// assert!((gamma_q_inv(1.0_f64, 0.5).unwrap() - libm::log(2.0)).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// It is the inverse of [`gamma_q`](crate::incomplete_gamma::gamma_q).
/// [`gamma_p_inv`] takes the lower tail. The solver is [Newton's
/// method](https://en.wikipedia.org/wiki/Newton%27s_method) in a bracket.
///
/// # See also
///
/// - [`gamma_q`](crate::gamma_q()): forward upper-tail probability.
/// - [`gamma_p_inv`]: inverse from a lower-tail probability.
///
/// # References
///
/// Method: `docs/methods/gamma_inv.md#gamma_q_inv`. Sources (a locator is written only if it was read):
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
/// Formula, domain and citation record: `spec/gamma_inv.yaml`.
pub fn gamma_q_inv<T: Float>(a: T, q: T) -> Result<T, Error> {
    inverse(a, q, false)
}

// Uncertain forms. The slopes come from the implicit equation `P(a, x) = p` (or `Q(a, x) = q`)
// at the result: dx/dp = 1 / f(x), dx/da = -(dP/da) / f(x), with `f` the gamma density.

fn inv_grad(sign: f64, v: &[f64; 2], x: f64) -> [f64; 2] {
    let a = v[0];
    let dens = gamma_density(a, x);
    if dens.is_infinite() {
        return [0.0, 0.0];
    }
    if dens <= 0.0 || dens.is_nan() {
        return [f64::INFINITY; 2];
    }
    [-gamma_p_da(a, x) / dens, sign / dens]
}

const GAMMA_P_INV_RULE: NRule<2> = NRule {
    names: ["a", "p"],
    lo: [0.0, 0.0],
    hi: [f64::INFINITY, 1.0],
    plain64: |v| gamma_p_inv::<f64>(v[0], v[1]),
    grad: |v, x| inv_grad(1.0, v, x),
};

const GAMMA_Q_INV_RULE: NRule<2> = NRule {
    names: ["a", "q"],
    lo: [0.0, 0.0],
    hi: [f64::INFINITY, 1.0],
    plain64: |v| gamma_q_inv::<f64>(v[0], v[1]),
    grad: |v, x| inv_grad(-1.0, v, x),
};

/// [`gamma_p_inv`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`gamma_p_inv`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// The slopes come from the implicit equation, not from the root search.
///
/// # Errors
///
/// The plain error of [`gamma_p_inv`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::gamma_inv::{gamma_p_inv, gamma_p_inv_u};
/// let a = Measured::new(2.0_f64, 0.01).unwrap();
/// let p = Measured::new(0.4_f64, 0.01).unwrap();
/// let r = gamma_p_inv_u(a, p).unwrap();
/// assert_eq!(r.value.to_bits(), gamma_p_inv(2.0_f64, 0.4_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gamma_p_inv`]: the plain call.
/// - [`gamma_p_inv_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`gamma_p_inv`]; method: `docs/methods/gamma_inv.md#gamma_p_inv`.
pub fn gamma_p_inv_u<T: Float>(
    a: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([a, p], |v| gamma_p_inv(v[0], v[1]), &GAMMA_P_INV_RULE)
}

/// [`gamma_p_inv`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`gamma_p_inv_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma_inv::gamma_p_inv_propagate;
/// let p = gamma_p_inv_propagate([2.0_f64, 0.4], [0.0; 2], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`gamma_p_inv_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`gamma_p_inv`]; method: `docs/methods/gamma_inv.md#gamma_p_inv`.
pub fn gamma_p_inv_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| gamma_p_inv(v[0], v[1]),
        &GAMMA_P_INV_RULE,
    )
}

/// [`gamma_q_inv`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number for each real input, in the order of [`gamma_q_inv`]. The value has the bits of
/// the plain result. The standard deviation comes from the exact derivative. A warning `near_limit`
/// names an input when its value plus or minus 2 standard deviations leaves its range.
///
/// The slopes come from the implicit equation, not from the root search.
///
/// # Errors
///
/// The plain error of [`gamma_q_inv`], `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::gamma_inv::{gamma_q_inv, gamma_q_inv_u};
/// let a = Measured::new(2.0_f64, 0.01).unwrap();
/// let q = Measured::new(0.4_f64, 0.01).unwrap();
/// let r = gamma_q_inv_u(a, q).unwrap();
/// assert_eq!(r.value.to_bits(), gamma_q_inv(2.0_f64, 0.4_f64).unwrap().to_bits());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// - [`gamma_q_inv`]: the plain call.
/// - [`gamma_q_inv_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`gamma_q_inv`]; method: `docs/methods/gamma_inv.md#gamma_q_inv`.
pub fn gamma_q_inv_u<T: Float>(
    a: Measured<T>,
    q: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([a, q], |v| gamma_q_inv(v[0], v[1]), &GAMMA_Q_INV_RULE)
}

/// [`gamma_q_inv`] with arrays of value and standard deviation, an optional correlation matrix and the
/// gradient.
///
/// # Usage
///
/// The gradient holds the full derivative of every input, also of an exact input. A matrix that is
/// not symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`gamma_q_inv_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::gamma_inv::gamma_q_inv_propagate;
/// let p = gamma_q_inv_propagate([2.0_f64, 0.4], [0.0; 2], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// assert!(p.gradient[0].is_finite());
/// ```
///
/// # See also
///
/// - [`gamma_q_inv_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`gamma_q_inv`]; method: `docs/methods/gamma_inv.md#gamma_q_inv`.
pub fn gamma_q_inv_propagate<T: Float>(
    value: [T; 2],
    std_dev: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| gamma_q_inv(v[0], v[1]),
        &GAMMA_Q_INV_RULE,
    )
}

#[rustfmt::skip]
#[path = "generated/gamma_inv.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutation_tests {
    use super::{Bracket, bracket, tail};

    // Given a lower-tail root beyond four, when bracketed, then expansion uses
    // factors of four and returns the first pair enclosing the root.
    #[test]
    fn expanding_bracket_endpoints() {
        let min_x = f64::from_bits(1);
        let target = -libm::expm1(-8.0);
        let result = bracket(1.0, libm::log(target), true, min_x).unwrap();
        assert!(matches!(result, Bracket::Span(lo, hi)
            if lo.to_bits() == 4.0_f64.to_bits() && hi.to_bits() == 16.0_f64.to_bits()));
    }

    // Given a root exactly at the initial point or a contracted endpoint, when
    // bracketed, then it is returned directly, without a containing span.
    #[test]
    fn exact_bracket_roots() {
        for x in [1.0_f64, 0.25, 0.0625] {
            // Use the forward tail to place the floating-point residual exactly at zero.
            let log_target = libm::log(tail(1.0, x, false).unwrap());
            let result = bracket(1.0, log_target, false, f64::from_bits(1)).unwrap();
            assert!(matches!(result, Bracket::Root(root) if root.to_bits() == x.to_bits()));
        }
    }
}

#[cfg(test)]
mod rounding_tests {
    use super::solve;

    // Given single-precision exponential quantiles, when the private generic
    // solver runs, then its selected root has the logarithmic identity's bits.
    #[test]
    fn exponential_solver_f32_bits() {
        for i in [1_u16, 4, 5, 6, 7, 8, 10, 18, 20, 22] {
            let q = f32::from(i) / 64.0;
            let got = solve(1.0_f32, q, false, f32::from_bits(1)).unwrap();
            assert_eq!(got.to_bits(), (-libm::logf(q)).to_bits(), "q={q}");
        }
    }
}
