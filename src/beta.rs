//! The beta function `B(a, b) = Gamma(a) Gamma(b) / Gamma(a + b)` and `ln B(a, b)` for
//! `a > 0`, `b > 0`.
//!
//! Status: planned. Row `BETA-AND-LN-BETA` writes this module and its test file
//! `tests/beta.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn beta<T: Float>(a: T, b: T) -> Result<T, Error>
//! pub fn ln_beta<T: Float>(a: T, b: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/beta.yaml` | `beta`, `ln_beta` | `values.tsv beta`, `values.tsv ln_beta` |
//!
//! Input rules: `crate::error::check_positive("a", a)`, then `check_positive("b", b)`
//! (release 0.1 takes positive arguments only); the result through `crate::error::value`
//! (an overflow, for example `beta(1e-300, 1e-300)` in `f32`, is `NoValue`; an underflow
//! is returned rounded).
//!
//! Method (design point C5 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). Swap so that
//! `a <= b`; `c = a + b`; `limit = crate::gamma::gamma_limit::<T>() - 2`
//! (170 or 34: Gamma is finite below it); `XS = 10`;
//! `gamma_core`, `ln_gamma_core`, `stirling_series` (`S`) and `ln_gamma_difference` (`L`) are
//! the crate-internal helpers of `crate::gamma`:
//!
//! ```text
//! ln_beta:
//!   c < limit:   ln(gamma_core(a) * (gamma_core(b) / gamma_core(c)))
//!   a >= XS:     (a - 0.5) * -ln_1p(b / a) + (b - 0.5) * -ln_1p(a / b) - 0.5 * ln(c)
//!                + LN_SQRT_2PI + S(a) + S(b) - S(c)
//!   otherwise:   ln_gamma_core(a) - L(b, a)          (here b >= XS)
//! beta:
//!   c < limit:   gamma_core(a) * (gamma_core(b) / gamma_core(c))
//!   otherwise:   exp(ln_beta(a, b))
//! ```
//!
//! The middle form of `ln_beta` has no cancellation of large logarithms: it is the sum of
//! the three Stirling forms with `ln(a / c) = -ln_1p(b / a)`. `ln_gamma(a) + ln_gamma(b) -
//! ln_gamma(c)` loses all bits for `a = 1`, `b = 1e10`: the fixtures have such rows.
