//! The digamma function `psi(x)` and the trigamma function `psi'(x)`.
//!
//! Status: planned. Row `POLYGAMMA-DIGAMMA-TRIGAMMA` writes this module and its test file
//! `tests/polygamma.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn digamma<T: Float>(x: T) -> Result<T, Error>
//! pub fn trigamma<T: Float>(x: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/polygamma.yaml` | `digamma`, `trigamma` | `values.tsv digamma`, `values.tsv trigamma` |
//!
//! Input rules: `crate::error::check_finite("x", x)` first; at a pole
//! (`crate::gamma::is_pole(x)`) return `Err(crate::error::POLE)`; pass the result through
//! `crate::error::value` (an overflow, for example `trigamma(1e-300)`, is `NoValue`).
//!
//! Method (design point C5 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `XS = 10`
//! (`crate::gamma::XS`), `n = crate::gamma::shift(x)`, `z = x + n`, `r = 1 / z^2`,
//! `poly` is `crate::gamma::poly`, the tables are in `crate::generated::consts`:
//!
//! ```text
//! digamma, x > 0:  sum s = 1/x + 1/(x+1) + ... + 1/(x+n-1)   (each term 1 / (x + i))
//!                  digamma = (ln z - 0.5 / z - r * poly(DIGAMMA_ASYMPTOTIC, r)) - s
//! digamma, x < 0:  digamma(1 - x) - PI * cos_pi(x) / sin_pi(x)
//! trigamma, x > 0: sum s = sum of u * u with u = 1 / (x + i), i = 0 .. n-1
//!                  u = 1 / z; trigamma = (u + 0.5 * u * u + u * r * poly(TRIGAMMA_ASYMPTOTIC, r)) + s
//! trigamma, x < 0: -trigamma(1 - x) + PI_SQUARED / (sin_pi(x) * sin_pi(x))
//! ```
//!
//! `sin_pi` and `cos_pi` are `crate::gamma::sin_pi` and `crate::gamma::cos_pi`; `PI_SQUARED`
//! is `crate::generated::consts::PI_SQUARED`. Do not compute `1 / (x + i)^2` as `1 / x.powf(2)`:
//! use `u * u` with `u = 1 / (x + i)`, so a tiny `x` overflows to infinity (then `NoValue`)
//! and does not lose bits in a subnormal square.
