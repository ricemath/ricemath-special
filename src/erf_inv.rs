//! The inverse error function `erf_inv(p)` and the inverse complementary error function
//! `erfc_inv(q)`.
//!
//! Status: implemented. Row `INVERSE-ERF-AND-ERFC` writes this module and its test file
//! `tests/erf_inv.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn erf_inv<T: Float>(p: T) -> Result<T, Error>
//! pub fn erfc_inv<T: Float>(q: T) -> Result<T, Error>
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
//! `crate::erf::erfc` and `crate::erfcx::erfcx` (written by the rows in DEPENDS_ON).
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
