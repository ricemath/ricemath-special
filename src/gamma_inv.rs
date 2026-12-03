//! The inverses in `x` of the regularized incomplete gamma functions: the `x` with
//! `P(a, x) = p`, and the `x` with `Q(a, x) = q`.
//!
//! Status: implemented. Row `INVERSE-INCOMPLETE-GAMMA` writes this module and its test file
//! `tests/gamma_inv.rs`, and sets `status: implemented` in the spec file named below.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn gamma_p_inv<T: Float>(a: T, p: T) -> Result<T, Error>
//! pub fn gamma_q_inv<T: Float>(a: T, q: T) -> Result<T, Error>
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
use crate::incomplete_gamma::gamma_pq;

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
/// # See also
///
/// - [`gamma_p`](crate::gamma_p()): forward lower-tail probability.
/// - [`gamma_q_inv`]: inverse from an upper-tail probability.
pub fn gamma_p_inv<T: Float>(a: T, p: T) -> Result<T, Error> {
    inverse(a, p, true)
}

/// The inverse in `x` of `Q(a, x)`: `Q(a, gamma_q_inv(a, q)) = q`.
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
/// # See also
///
/// - [`gamma_q`](crate::gamma_q()): forward upper-tail probability.
/// - [`gamma_p_inv`]: inverse from a lower-tail probability.
pub fn gamma_q_inv<T: Float>(a: T, q: T) -> Result<T, Error> {
    inverse(a, q, false)
}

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

    // Given logarithmic reference roots across a dense f32 upper-tail grid,
    // when residuals round alike, then the best root retains its exact bits.
    #[test]
    fn dense_exponential_solver_f32_bits() {
        for i in [
            5_u16, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
            27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 43, 44, 47, 48, 49, 50, 52, 53, 56, 57,
            58, 59, 61, 63, 66, 67, 68, 69, 70, 71, 72, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 87,
            89, 91, 92, 93, 94, 95, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110,
            111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127,
            128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144,
            145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 157, 159, 160, 161, 162, 163,
            164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180,
            182, 183, 184, 185, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199,
            200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216,
            217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233,
            234, 235, 236, 237, 238, 239, 240, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251,
            252, 254, 255, 256, 257, 258, 259, 260, 261, 262, 263, 264, 265, 266, 267, 268, 269,
            270, 271, 272, 273, 274, 275, 276, 277, 296, 320, 323, 332, 333, 359, 366, 376, 382,
            411, 428, 447, 450, 466, 472, 485, 487, 488, 508, 511, 522, 528, 530, 535, 536, 541,
            542, 545, 547, 548, 551, 553, 556, 558, 576, 578, 604, 609, 611, 629, 635, 636, 637,
            640, 641, 642, 647, 648, 652, 653, 654, 661, 664, 667, 673, 674, 675, 687, 689, 696,
            697, 704, 714, 717, 718, 720, 723, 724, 727, 729, 730, 735, 746, 748, 750, 751, 753,
            756, 760, 764, 765, 769, 781, 797, 802, 809, 810, 819, 823, 826, 829, 833, 835, 839,
            845, 847, 854, 858, 865, 867, 869, 875, 881, 882, 890, 895, 897, 906, 910, 912, 914,
            918, 919, 924, 927, 934, 939, 950, 959, 969, 970, 973, 974, 975, 976, 979, 981, 982,
            987, 990, 999, 1001, 1005, 1007, 1013, 1015, 1017, 1018, 1022,
        ] {
            let q = f32::from(i) / 2048.0;
            let got = solve(1.0_f32, q, false, f32::from_bits(1)).unwrap();
            assert_eq!(got.to_bits(), (-libm::logf(q)).to_bits(), "q={q}");
        }
    }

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
