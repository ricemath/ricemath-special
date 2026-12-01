//! The regularized incomplete gamma functions `P(a, x)` and `Q(a, x) = 1 - P(a, x)`.
//!
//! Status: planned. Row `INCOMPLETE-GAMMA-P-Q` writes this module and its test file
//! `tests/incomplete_gamma.rs`, and sets `status: implemented` in the spec file named below.
//! Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn gamma_p<T: Float>(a: T, x: T) -> Result<T, Error>
//! pub fn gamma_q<T: Float>(a: T, x: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/incomplete_gamma.yaml` | `gamma_p`, `gamma_q` | `values.tsv gamma_p`, `values.tsv gamma_q` |
//!
//! `P(a, x) = (1 / Gamma(a)) * integral from 0 to x of t^(a-1) e^(-t) dt`. Input rules:
//! `crate::error::check_positive("a", a)`, then `crate::error::check_non_negative("x", x)`.
//! `P(a, 0) = 0`, `Q(a, 0) = 1`. A result below the smallest normal value is returned
//! rounded (possibly 0).
//!
//! Method (design point C7 of `PLAN.md`; keep it: the tolerance factors of the fixture rows
//! were measured for it with a float mirror, `tools/oracle/mirror.py`). One private function
//! computes both values `(P, Q)`; `ln_gamma_core` and `ln_gamma_1p` are the crate-internal
//! helpers of `crate::gamma`:
//!
//! ```text
//! x >= a + 1 (continued fraction for Q):
//!   pre = exp(a ln x - x - ln_gamma_core(a))
//!   f = crate::cf::continued_fraction(x + 1 - a, |j| (-j (j - a), x + 2j + 1 - a), 200_000)
//!   Q = pre / f;  P = 1 - Q
//! x < a + 1 and a >= 1 (power series for P):
//!   pre = exp(a ln x - x - ln_gamma_core(a + 1))
//!   s = 1 + x/(a+1) + x^2/((a+1)(a+2)) + ...   (t_n = t_(n-1) * x / (a + n); stop after the
//!   first added term <= s * EPSILON / 4; NoConvergence after 200_000 terms)
//!   P = pre * s;  Q = 1 - P
//! x < a + 1 and a < 1 (both values without cancellation, also for a tiny a):
//!   e = a ln x - ln_gamma_1p(a);  u = exp(e)                 (u = x^a / Gamma(1 + a))
//!   r = sum for n >= 1 of (-x)^n / (n! (a + n))  (t_n = -t_(n-1) * x / n, t_0 = 1; add
//!       t_n / (a + n); stop after the first added term with |term| <= |r| * EPSILON / 4)
//!   P = u * (1 + a r);  Q = -exp_m1(e) - u * a * r
//! ```
//!
//! `1 - P` for `Q` (or `1 - Q` for `P`) is used only where the other value is at most about
//! 1/2; the fixtures have rows where the naive complement loses all bits (`a = 1e-10`,
//! the far tails).
