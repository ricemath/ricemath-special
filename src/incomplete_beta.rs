//! The regularized incomplete beta function
//! `I_x(a, b) = (1 / B(a, b)) * integral from 0 to x of t^(a-1) (1 - t)^(b-1) dt`.
//!
//! Status: planned. Row `INCOMPLETE-BETA` writes this module and its test file
//! `tests/incomplete_beta.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn beta_inc<T: Float>(a: T, b: T, x: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/incomplete_beta.yaml` | `beta_inc` | `values.tsv beta_inc` |
//!
//! Input rules: `crate::error::check_positive("a", a)`, `check_positive("b", b)`, then
//! `crate::error::check_range("x", x, 0, 1)`. `I_0 = 0`, `I_1 = 1`. A result below the
//! smallest normal value is returned rounded (possibly 0).
//!
//! Method (design point C7 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). `ln_gamma_core` is the
//! crate-internal helper of `crate::gamma` (the row of `ln_beta` runs at the same time; do not
//! call it):
//!
//! ```text
//! lnb = ln_gamma_core(a) + ln_gamma_core(b) - ln_gamma_core(a + b)
//! x < (a + 1) / (a + b + 2):            (no swap)
//!   pre = exp(a ln x + b ln_1p(-x) - lnb - ln a);  (p, q, y) = (a, b, x)
//! otherwise:                            (swap: I_x(a, b) = 1 - I_(1-x)(b, a))
//!   pre = exp(b ln_1p(-x) + a ln x - lnb - ln b);  (p, q, y) = (b, a, 1 - x)
//! f = crate::cf::continued_fraction(1, |j| (d_j, 1), 200_000) with, for m >= 0,
//!   d_(2m+1) = -(p + m)(p + q + m) y / ((p + 2m)(p + 2m + 1))
//!   d_(2m)   = m (q - m) y / ((p + 2m - 1)(p + 2m))
//! v = pre / f;  I = v (no swap) or 1 - v (swap)
//! ```
//!
//! In the swapped case the prefactor uses `ln x` and `ln_1p(-x)` of the exact `x`, not of
//! the rounded `1 - x`.
