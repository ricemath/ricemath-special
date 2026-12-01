//! The crate-internal evaluation of a continued fraction (seed). The rows of `erf`, `erfcx`,
//! `incomplete_gamma` and `incomplete_beta` use it.
//!
//! Method (design point C6 of `PLAN.md`): the modified Lentz rule. For
//! `f = b0 + a1 / (b1 + a2 / (b2 + ...))`: start `f = b0` (`TINY` when `b0` is 0), `C = f`,
//! `D = 0`; for `j = 1, 2, ...`: `D = b_j + a_j D`, `C = b_j + a_j / C` (each replaced by
//! `TINY` when it is 0), `D = 1 / D`, `delta = C D`, `f = f delta`. Stop when
//! `|delta - 1| <= EPSILON`. `TINY` is the smallest positive normal value of the type.

use crate::error::Error;
use crate::float::Float;

/// `b0 + a1 / (b1 + a2 / (b2 + ...))`, where `terms(j)` gives `(a_j, b_j)` for `j >= 1`.
///
/// Returns [`Error::NoConvergence`] when the stop rule is not met after `max_terms` terms
/// (also when a term is NaN).
pub(crate) fn continued_fraction<T: Float, F: FnMut(u32) -> (T, T)>(
    b0: T,
    mut terms: F,
    max_terms: u32,
) -> Result<T, Error> {
    let tiny = T::MIN_POSITIVE;
    let mut f = if b0 == T::ZERO { tiny } else { b0 };
    let (mut c, mut d) = (f, T::ZERO);
    for j in 1..=max_terms {
        let (a, b) = terms(j);
        d = b + a * d;
        if d == T::ZERO {
            d = tiny;
        }
        c = b + a / c;
        if c == T::ZERO {
            c = tiny;
        }
        d = T::ONE / d;
        let delta = c * d;
        f = f * delta;
        if (delta - T::ONE).abs() <= T::EPSILON {
            return Ok(f);
        }
    }
    Err(Error::NoConvergence {
        reason: "a continued fraction did not meet its stop rule within its term limit",
    })
}

#[cfg(test)]
mod tests {
    use super::continued_fraction;
    use crate::error::Error;
    use crate::float::Float;

    #[test]
    fn square_root_of_two() {
        // sqrt(2) = 1 + 1 / (2 + 1 / (2 + ...)); about 20 products of the rule, each rounded
        let v = continued_fraction(1.0_f64, |_| (1.0, 2.0), 100).unwrap();
        assert!((v - Float::sqrt(2.0_f64)).abs() <= 8.0 * f64::EPSILON);
        let v = continued_fraction(1.0_f32, |_| (1.0, 2.0), 100).unwrap();
        assert!((v - Float::sqrt(2.0_f32)).abs() <= 8.0 * f32::EPSILON);
    }

    #[test]
    #[expect(
        clippy::manual_midpoint,
        reason = "lint standard v1 baseline: refactory clears it"
    )]
    fn zero_start_and_golden_ratio() {
        // 0 + 1 / (1 + 1 / (1 + ...)) = 1 / phi
        let v = continued_fraction(0.0_f64, |_| (1.0, 1.0), 100).unwrap();
        let phi = (1.0 + Float::sqrt(5.0_f64)) / 2.0;
        assert!((v - 1.0 / phi).abs() <= 4.0 * f64::EPSILON);
    }

    #[test]
    fn the_term_limit_gives_an_error() {
        let r = continued_fraction(1.0_f64, |_| (1.0, 2.0), 3);
        assert!(matches!(r, Err(Error::NoConvergence { .. })));
        let r = continued_fraction(1.0_f64, |_| (f64::NAN, 2.0), 50);
        assert!(matches!(r, Err(Error::NoConvergence { .. })));
    }
}
