//! The scaled complementary error function `erfcx(x) = exp(x^2) erfc(x)` and the Dawson
//! function `F(x) = exp(-x^2) * integral from 0 to x of exp(t^2) dt`.
//!
//! Status: planned. Row `ERFCX-AND-DAWSON` writes this module and its test file
//! `tests/erfcx.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn erfcx<T: Float>(x: T) -> Result<T, Error>
//! pub fn dawson<T: Float>(x: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/erfcx.yaml` | `erfcx` | `values.tsv erfcx` |
//! | `spec/dawson.yaml` | `dawson` | `values.tsv dawson` |
//!
//! Input rules: `crate::error::check_finite("x", x)`; the result of `erfcx` through
//! `crate::error::value` (`erfcx(x)` overflows below about `x = -26.6` for `f64`, `x = -9.4`
//! for `f32`: `NoValue`).
//!
//! Method (design point C6 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `series` and `cfx` are
//! the two parts that the module doc of `src/erf.rs` defines (write private copies here: the
//! row of `erf` runs at the same time and edits only its own file):
//!
//! ```text
//! erfcx:  x > 1:  cfx(x);  -1 <= x <= 1:  exp(x * x) * (1 - series(x));
//!         x < -1: 2 * exp(x * x) - cfx(-x)
//! dawson: |x| < 6.5:  copysign(exp(-x^2) * s, x), s = |x| + |x|^3/3 + |x|^5/(2! 5) + ...
//!                     (term t_n = t_(n-1) * x^2 / n, t_0 = |x|; add t_n / (2n + 1);
//!                     stop after the first added term <= s * EPSILON / 4; all terms positive)
//!         |x| >= 6.5: copysign(s / (2 |x|), x), s = 1 + 1/(2x^2) + 3/(2x^2)^2 + 15/(2x^2)^3 + ...
//!                     (term t_n = t_(n-1) * (2n - 1) / (2 x^2); stop before the first term that
//!                     does not fall, or after the first added term <= s * EPSILON / 4)
//! ```
//!
//! The alternating Taylor series of `dawson` loses all bits for `|x| > 5`; do not use it.
