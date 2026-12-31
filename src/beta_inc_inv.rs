//! The inverse in `x` of the regularized incomplete beta function: the `x` in `[0, 1]` with
//! `I_x(a, b) = p`.
//!
//! The module and its test file
//! `tests/beta_inc_inv.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! /// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/beta_inc_inv.yaml`.
pub fn beta_inc_inv<T: Float>(a: T, b: T, p: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/beta_inc_inv.yaml` | `beta_inc_inv` | `values.tsv beta_inc_inv` |
//!
//! Input rules: `crate::error::check_positive("a", a)`, `check_positive("b", b)`, then
//! `crate::error::check_range("p", p, 0, 1)`. `p = 0` gives 0 and `p = 1` gives 1.
//!
//! Method (design point C8 of `PLAN.md`). The function calls `crate::incomplete_beta::beta_inc`
//! (written by the row in `DEPENDS_ON`).
//!
//! 1. Work with the smaller tail: when `p <= 1/2` solve `I_x(a, b) = p`; else solve
//!    `I_y(b, a) = 1 - p` for `y` and return `1 - y` (so a value of `p` near 1 keeps its
//!    accuracy).
//! 2. Solve in `x` on the bracket `[0, 1]` for the relative residual `I_x / target - 1`:
//!    Newton steps with the derivative `x^(a-1) (1 - x)^(b-1) / B(a, b)`, computed as
//!    `exp((a - 1) ln x + (b - 1) ln_1p(-x) - lnb)` with `lnb` as in `src/incomplete_beta.rs`;
//!    a step that leaves the bracket is replaced by bisection (in `ln x` when the bracket
//!    spans more than a factor 4). Stop when a step is below `4 EPSILON x`, or after 300 steps
//!    (`NoConvergence`).
//!
//! The fixture bound of an inverse is `256 eps scale` with the scale of the fixture header:
//! the condition of the root plus the error of the forward function over its slope.

use crate::error::{Error, check_positive, check_range, value};
use crate::float::Float;
use crate::gamma::ln_gamma_core;
use crate::incomplete_beta::beta_inc;
use crate::incomplete_beta::{beta_density, beta_inc_ab};
use crate::uncertain::{Measured, NRule, Propagated, Uncertain, UncertainError, nary, nary_u};

/// The quantile `x` in `[0, 1]` satisfying `I_x(a, b) = p`.
/// It answers: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.
///
/// # Usage
///
/// Use for a beta-distribution quantile; use [`beta_inc`]
/// to compute the cumulative probability at a known coordinate instead.
/// All inputs are dimensionless: finite shapes `a > 0`, `b > 0`, and finite
/// probability `p` in `[0, 1]`. The result lies in `[0, 1]`.
/// The endpoint probabilities return exactly 0 and 1; do not pass percentages
/// without converting them to probabilities.
///
/// # Errors
///
/// - [`Error::InvalidInput`]: invalid `a`, `b`, or `p`, checked in that order.
/// - [`Error::NoConvergence`]: the root solver or forward continued fraction
///   exceeds its iteration limit.
/// - [`Error::NoValue`]: an intermediate computation has no finite value.
///
/// # Examples
///
/// ```
/// use ricemath_special::beta_inc_inv;
/// assert_eq!(beta_inc_inv(2.0_f64, 3.0, 0.0).unwrap(), 0.0);
/// assert_eq!(beta_inc_inv(2.0_f64, 3.0, 1.0).unwrap(), 1.0);
/// // The uniform distribution has x = p, within 64 machine epsilons here.
/// assert!((beta_inc_inv(1.0_f64, 1.0, 0.25).unwrap() - 0.25).abs()
///     <= 64.0 * f64::EPSILON * 0.25);
/// ```
///
/// # How it fits
///
/// It is the inverse of [`beta_inc`]. The solver is [Newton's
/// method](https://en.wikipedia.org/wiki/Newton%27s_method) in a bracket.
///
/// # See also
///
/// - [`beta_inc`]: forward cumulative probability.
/// - [`beta`](crate::beta()): complete beta normalization.
///
/// # References
///
/// Method: `docs/methods/beta_inc_inv.md#beta_inc_inv`. Sources (a locator is written only if it was read):
///
/// - Abramowitz, M., Stegun, I. A. (1964), Handbook of Mathematical Functions with Formulas, Graphs, and Mathematical Tables (locator: missing; not read; role: formula)
/// - NIST (2026), NIST Digital Library of Mathematical Functions (locator: missing; not read; role: formula)
/// - `SciPy` developers (2025), `SciPy` special functions 1.16.3 (reference values only; its code was not read or ported) (locator: missing; not read; role: see-also)
///
/// Gap: no source was read for this method (read: none or no locator); only the handbook family is named.
/// Inputs and results are dimensionless. The generic form computes in f32 for
/// f32 inputs and in f64 for f64 inputs; method constants are rounded to that type.
/// Formula, domain and citation record: `spec/beta_inc_inv.yaml`.
pub fn beta_inc_inv<T: Float>(a: T, b: T, p: T) -> Result<T, Error> {
    check_positive("a", a)?;
    check_positive("b", b)?;
    check_range("p", p, T::ZERO, T::ONE)?;
    if p == T::ZERO || p == T::ONE {
        return Ok(p);
    }
    let x = if p <= T::HALF {
        solve(a, b, p)?.0
    } else {
        solve(b, a, T::ONE - p)?.1
    };
    value(x)
}

// Keep both coordinates: a root near one may have a representable tiny complement.
fn solve<T: Float>(a: T, b: T, target: T) -> Result<(T, T), Error> {
    let reflected = beta_inc(a, b, T::ONE - T::EPSILON)? < target;
    let x = if reflected {
        solve_coordinate(b, a, target, true)?
    } else {
        solve_coordinate(a, b, target, false)?
    };
    Ok(if reflected {
        (T::ONE - x, x)
    } else {
        (x, T::ONE - x)
    })
}

fn solve_coordinate<T: Float>(a: T, b: T, target: T, reflected: bool) -> Result<T, Error> {
    let lnb = ln_gamma_core(a) + ln_gamma_core(b) - ln_gamma_core(a + b);
    value(lnb)?;
    let four = T::from_f64(4.0);
    let tiny = T::MIN_POSITIVE * T::EPSILON;
    // I_x ~ x^a / (a B(a,b)) as x tends to zero.
    let initial_tail = if reflected { T::ONE - target } else { target };
    let estimate = ((initial_tail.ln() + a.ln() + lnb) / a).exp();
    let mut x = estimate.max(tiny).min(T::ONE - T::EPSILON);
    let (mut lo, mut hi) = (T::ZERO, T::ONE);
    for _ in 0..300 {
        let forward = beta_inc(a, b, x)?;
        let probability = if reflected { T::ONE - forward } else { forward };
        let residual = probability / target - T::ONE;
        if residual == T::ZERO {
            return Ok(x);
        }
        if (residual < T::ZERO) == reflected {
            hi = x;
        } else {
            lo = x;
        }
        // Scale before dividing by the density to keep tiny tails in range.
        let log_density = (a - T::ONE) * x.ln() + (b - T::ONE) * (-x).ln_1p() - lnb;
        let step = residual * (target.ln() - log_density).exp();
        let newton = if reflected { x + step } else { x - step };
        if step.is_finite() && step.abs() <= four * T::EPSILON * x {
            return Ok(x);
        }
        let next = if newton.is_finite() && newton > lo && newton < hi {
            newton
        } else if hi > four * lo.max(tiny) {
            ((lo.max(tiny).ln() + hi.ln()) * T::HALF).exp()
        } else {
            lo + (hi - lo) * T::HALF
        };
        if (next - x).abs() <= four * T::EPSILON * x {
            return Ok(next);
        }
        x = next;
    }
    Err(Error::NoConvergence {
        reason: "the inverse incomplete beta root solver exceeded 300 steps",
    })
}

// Uncertain forms. The slopes come from the implicit equation `I_x(a, b) = p` at the result:
// dx/dp = 1 / f(x), dx/da = -(dI/da) / f(x), dx/db = -(dI/db) / f(x), with `f` the beta density.

const INV_RULE: NRule<3> = NRule {
    names: ["a", "b", "p"],
    lo: [0.0, 0.0, 0.0],
    hi: [f64::INFINITY, f64::INFINITY, 1.0],
    plain64: |v| beta_inc_inv::<f64>(v[0], v[1], v[2]),
    grad: |v, x| {
        let [a, b, _p] = *v;
        let xc = 1.0 - x;
        let dens = beta_density(a, b, x, xc);
        if dens.is_infinite() {
            return [0.0, 0.0, 0.0];
        }
        if dens <= 0.0 || dens.is_nan() {
            return [f64::INFINITY; 3];
        }
        let [da, db] = beta_inc_ab(a, b, x, xc);
        [-da / dens, -db / dens, 1.0 / dens]
    },
};

/// [`beta_inc_inv`] for measured inputs: the same value and its standard deviation.
///
/// # Usage
///
/// One [`Measured`] number each for `a`, `b` and `p`. The value has the bits of the plain
/// result. The slopes come from the implicit equation `I_x(a, b) = p`, not from the root search.
///
/// # Errors
///
/// The plain error, `BadStdDev`, or `Unavailable` when a slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_special::uncertain::Measured;
/// use ricemath_special::beta_inc_inv::{beta_inc_inv, beta_inc_inv_u};
/// let a = Measured::new(2.0_f64, 0.01).unwrap();
/// let b = Measured::new(3.0_f64, 0.01).unwrap();
/// let p = Measured::new(0.4_f64, 0.01).unwrap();
/// let r = beta_inc_inv_u(a, b, p).unwrap();
/// assert_eq!(r.value.to_bits(), beta_inc_inv(2.0_f64, 3.0, 0.4).unwrap().to_bits());
/// ```
///
/// # See also
///
/// - [`beta_inc_inv`]: the plain call.
/// - [`beta_inc_inv_propagate`]: arrays, correlation and gradient.
///
/// # References
///
/// Same method and sources as [`beta_inc_inv`]; method: `docs/methods/beta_inc_inv.md#beta_inc_inv`.
pub fn beta_inc_inv_u<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    nary_u([a, b, p], |v| beta_inc_inv(v[0], v[1], v[2]), &INV_RULE)
}

/// [`beta_inc_inv`] with arrays of value and standard deviation, an optional correlation matrix
/// and the gradient.
///
/// # Usage
///
/// The gradient holds the full derivative, also for an exact input. A matrix that is not
/// symmetric, has a diagonal other than 1 or is not positive semidefinite is refused.
///
/// # Errors
///
/// As [`beta_inc_inv_u`], and `BadCorrelation` for a bad matrix.
///
/// # Examples
///
/// ```
/// use ricemath_special::beta_inc_inv::beta_inc_inv_propagate;
/// let r = beta_inc_inv_propagate([1.0_f64, 1.0, 0.25], [0.0; 3], None).unwrap();
/// assert!((r.gradient[2] - 1.0).abs() < 1e-9);
/// ```
///
/// # See also
///
/// - [`beta_inc_inv_u`]: the form with `Measured` arguments.
///
/// # References
///
/// Same method and sources as [`beta_inc_inv`]; method: `docs/methods/beta_inc_inv.md#beta_inc_inv`.
pub fn beta_inc_inv_propagate<T: Float>(
    value: [T; 3],
    std_dev: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    nary(
        value,
        std_dev,
        correlation,
        |v| beta_inc_inv(v[0], v[1], v[2]),
        &INV_RULE,
    )
}

#[rustfmt::skip]
#[path = "generated/beta_inc_inv.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{solve, solve_coordinate};

    // Given an exact upper-tail boundary, solving retains the exactly representable complement.
    #[test]
    fn uniform_upper_boundary_bits() {
        let p = 1.0_f64 - f64::EPSILON;
        let (x, y) = solve(1.0, 1.0, p).unwrap();
        assert_eq!(x.to_bits(), p.to_bits());
        assert_eq!(y.to_bits(), f64::EPSILON.to_bits());
        let p = 1.0_f32 - f32::EPSILON;
        let (x, y) = solve(1.0, 1.0, p).unwrap();
        assert_eq!(x.to_bits(), p.to_bits());
        assert_eq!(y.to_bits(), f32::EPSILON.to_bits());
    }

    // Given exactly representable uniform roots, both coordinate paths preserve their bits.
    #[test]
    fn exact_uniform_coordinate_bits() {
        for n in [
            1, 2, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15, 16, 17, 18, 19, 20, 22, 23, 24, 25, 26, 27,
            30, 31,
        ] {
            let p = f64::from(n) / 32.0;
            for reflected in [false, true] {
                let expected = if reflected { 1.0 - p } else { p };
                let x = solve_coordinate(1.0, 1.0, p, reflected).unwrap();
                assert_eq!(
                    x.to_bits(),
                    expected.to_bits(),
                    "n={n} reflected={reflected}"
                );
            }
        }
    }

    // Given exact complementary polynomial probabilities, reflected roots retain their bits.
    #[test]
    fn reflected_polynomial_coordinate_bits() {
        for (b, numerators) in [
            (1.0_f64, &[1, 5, 9, 13, 17, 21, 25, 31][..]),
            (2.0, &[3, 14, 18, 20, 26, 28][..]),
        ] {
            for &n in numerators {
                let x = f64::from(n) / 32.0;
                let p = if b.to_bits() == 1.0_f64.to_bits() {
                    1.0 - x * x
                } else {
                    1.0 - x * x * (3.0 - 2.0 * x)
                };
                let got = solve_coordinate(2.0, b, p, true).unwrap();
                assert_eq!(got.to_bits(), x.to_bits(), "b={b} n={n}");
            }
        }
    }
}
