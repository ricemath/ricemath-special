//! The inverses in `x` of the regularized incomplete gamma functions: the `x` with
//! `P(a, x) = p`, and the `x` with `Q(a, x) = q`.
//!
//! Status: planned. Row `INVERSE-INCOMPLETE-GAMMA` writes this module and its test file
//! `tests/gamma_inv.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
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
