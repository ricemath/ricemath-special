//! The inverse in `x` of the regularized incomplete beta function: the `x` in `[0, 1]` with
//! `I_x(a, b) = p`.
//!
//! Status: implemented. Row `INVERSE-INCOMPLETE-BETA` writes this module and its test file
//! `tests/beta_inc_inv.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn beta_inc_inv<T: Float>(a: T, b: T, p: T) -> Result<T, Error>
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

/// The quantile `x` in `[0, 1]` satisfying `I_x(a, b) = p`.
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
/// # See also
///
/// - [`beta_inc`]: forward cumulative probability.
/// - [`beta`](crate::beta()): complete beta normalization.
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

#[cfg(test)]
mod tests {
    use super::{solve, solve_coordinate};
    use crate::float::Float;

    // Given power-law CDFs with exact dyadic roots, both coordinate solvers recover those roots.
    #[test]
    fn power_coordinates() {
        for p in [0.125_f64, 0.25, 0.5, 0.75, 0.875] {
            for (a, root) in [(0.5, p * p), (0.25, p * p * p * p), (1.0, p)] {
                for reflected in [false, true] {
                    let target = if reflected { 1.0 - p } else { p };
                    let x = solve_coordinate(a, 1.0, target, reflected).unwrap();
                    assert!(
                        Float::abs(x - root) <= 32.0 * f64::EPSILON * root,
                        "a={a} p={p} reflected={reflected} x={x} root={root}"
                    );
                }
            }
        }
    }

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

    // Given the complement of the quadratic CDF, reflected Newton steps recover dyadic roots.
    #[test]
    fn reflected_quadratic_coordinates() {
        for x in [0.125_f64, 0.25, 0.5, 0.75, 0.875] {
            let target = (1.0 - x) * (1.0 - x);
            let actual = solve_coordinate(1.0, 2.0, target, true).unwrap();
            assert_eq!(actual.to_bits(), x.to_bits(), "x={x}");
        }
    }

    // Given either coordinate of a uniform CDF, when solved, then the exact dyadic root is recovered.
    #[test]
    fn uniform_coordinates() {
        for p in [0.125_f64, 0.25, 0.5, 0.75, 0.875] {
            for reflected in [false, true] {
                let expected = if reflected { 1.0 - p } else { p };
                let x = solve_coordinate(1.0, 1.0, p, reflected).unwrap();
                assert!(Float::abs(x - expected) <= 4.0 * f64::EPSILON * expected);
            }
            let (x, y) = solve(1.0, 1.0, p).unwrap();
            assert!(Float::abs(x - p) <= 4.0 * f64::EPSILON * p);
            assert!(Float::abs(y - (1.0 - p)) <= 4.0 * f64::EPSILON);
        }
    }
}
