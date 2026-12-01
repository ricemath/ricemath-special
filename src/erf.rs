//! The error function `erf(x)` and the complementary error function `erfc(x) = 1 - erf(x)`.
//!
//! Status: planned. Row `ERF-AND-ERFC` writes this module and its test file `tests/erf.rs`,
//! and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn erf<T: Float>(x: T) -> Result<T, Error>
//! pub fn erfc<T: Float>(x: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/erf.yaml` | `erf`, `erfc` | `values.tsv erf`, `values.tsv erfc` |
//!
//! Input rules: `crate::error::check_finite("x", x)` (release 0.1 does not take infinite
//! arguments). `erfc` underflows to 0 above about `x = 26.5` (`f64`) and `x = 10` (`f32`).
//!
//! Method (design point C6 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`):
//!
//! ```text
//! series(x), |x| <= 1:  FRAC_2_SQRT_PI * (x - x^3/3 + x^5/(2! 5) - ...)
//!                       term t_n = -t_(n-1) * x^2 / n (t_0 = x), add t_n / (2n + 1);
//!                       stop after the first added term with |term| <= |sum| * EPSILON / 4
//! cfx(x), x > 1:        erfcx(x) = (1 / sqrt(pi)) / f, f = x + (1/2) / (x + 1 / (x + (3/2) / (x + ...)))
//!                       crate::cf::continued_fraction(x, |j| (j / 2, x), 5000), j = 1, 2, ...
//!                       (about 190 terms at x = 1, 10 at x = 10)
//! erf:   |x| <= 1:  series(x);  |x| > 1:  copysign(1 - exp(-x * x) * cfx(|x|), x)
//! erfc:  |x| <= 1:  1 - series(x);  x > 1:  exp(-x * x) * cfx(x);  x < -1:  2 - exp(-x * x) * cfx(-x)
//! ```
//!
//! `1 / sqrt(pi)` is `T::FRAC_2_SQRT_PI * T::HALF`. Do not compute `erfc(x)` as
//! `1 - erf(x)` for `x > 1`: it loses all bits for a large `x`; the fixtures have such rows.
