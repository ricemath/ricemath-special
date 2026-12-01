//! The gamma ratio `Gamma(a) / Gamma(b)` and the rising factorial (Pochhammer symbol)
//! `(x)_n = Gamma(x + n) / Gamma(x)`, without overflow of the parts.
//!
//! Status: planned. Row `GAMMA-RATIO-AND-POCHHAMMER` writes this module and its test file
//! `tests/gamma_ratio.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn gamma_ratio<T: Float>(a: T, b: T) -> Result<T, Error>
//! pub fn pochhammer<T: Float>(x: T, n: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/gamma_ratio.yaml` | `gamma_ratio`, `pochhammer` | `values.tsv gamma_ratio`, `values.tsv pochhammer` |
//!
//! Input rules: `gamma_ratio`: `crate::error::check_positive("a", a)`, then
//! `check_positive("b", b)`. `pochhammer`: `check_positive("x", x)`, then
//! `crate::error::check_non_negative("n", n)` (`n` is real, not only an integer). Release 0.1
//! takes these arguments only. The result through `crate::error::value`.
//!
//! Method (design point C5 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `limit =
//! crate::gamma::gamma_limit::<T>() - 2` (170 or 34: Gamma is finite below it); the helpers
//! are those of `crate::gamma`:
//!
//! ```text
//! gamma_ratio:
//!   a < limit and b < limit:  gamma_core(a) / gamma_core(b)
//!   otherwise:                exp(ln_gamma_core(a) - ln_gamma_core(b))
//! pochhammer:
//!   n == 0:  1
//!   k = shift(x); w = x + n; y = x + k
//!   p = product over i = 1 .. k-1 of ((x + i) / (w + i))
//!   v = p * exp(ln_gamma_difference(y, n))
//!   pochhammer = v * (x / w)   when k > 0 (the factor i = 0, multiplied last);  v when k = 0
//! ```
//!
//! `gamma_ratio(x + n, x)` is not a correct `pochhammer`: the rounding of `x + n` costs
//! `|(x + n) digamma(x + n)|` units, far above the bound when `n` is small next to `x`; the
//! fixtures have such rows.
