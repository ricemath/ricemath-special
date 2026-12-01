//! The inverse in `x` of the regularized incomplete beta function: the `x` in `[0, 1]` with
//! `I_x(a, b) = p`.
//!
//! Status: planned. Row `INVERSE-INCOMPLETE-BETA` writes this module and its test file
//! `tests/beta_inc_inv.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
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
