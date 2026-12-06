# Expansion plan after release 0.1 (SPECIAL-SVERIF-3-EXPAND)

Scope: crate `ricemath-special` (catalog shelf row NUM-1). This document writes no code. It lists 14 candidates
for rows after release 0.1. Sources read: PLAN.md (item 7 of "not in 0.1"), PROVENANCE.md, the names in
`spec/` and the `pub use` lines of `src/lib.rs`. No network was used and no upstream code was read.
`SKIPPED: download of the scipy 1.16.3 docs (no network use in this row; function names are from the
scipy.special reference as known, version pin to be checked by the row that starts the work).`

Notes for the columns:
- Oracle route: O = mpmath at 60 digits, X = scipy.special float64, P = property checks, as in `spec/`.
- Size: rows of size m. "+bind" means each done-bar binding (C, wasm, Go, ctypes, pyo3) adds work after the Rust row.
- Licence: scipy and mpmath are BSD-3-Clause and are reference values only. Nothing is ported. NIST DLMF terms are not checked (owner check).

## Candidates

| # | Kind | Name and Rust sketch | Why a user wants it (source) | Source and licence | Oracle | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `chi2_cdf(x, k)`, `chi2_sf(x, k)` -> `Result<T, Error>` | Users hold a statistic and degrees of freedom, not the gamma shape (scipy `chdtr`, `chdtrc`) | scipy.special, BSD-3; formula `gamma_p(k/2, x/2)` | O, X, P | 1 row, +bind | new module only |
| 2 | Convenience | `poisson_cdf(k, lambda)`, `poisson_sf` | Counting data tails (scipy `pdtr`, `pdtrc`) | scipy, BSD-3; `gamma_q(k+1, l)` | O, X, P | 1 row, +bind | none |
| 3 | Convenience | `student_t_ppf(p, nu)` | Critical values for confidence intervals; inverse form of `student_t_cdf` (scipy `stdtrit`) | scipy, BSD-3; via `beta_inc_inv` | O, X, P | 1 row, +bind | none |
| 4 | Convenience | `binomial_sf(k, n, p)`, `binomial_pmf(k, n, p)` | Upper tail without `1 - cdf` cancellation (scipy `bdtrc`) | scipy, BSD-3; `beta_inc` | O, X, P | 1 row, +bind | none |
| 5 | Convenience | `chi2_isf(p, k)`, `f_ppf(p, d1, d2)` | Inverse forms of candidates and of `f_cdf` for tests (scipy `chdtri`, `fdtri`) | scipy, BSD-3; `gamma_q_inv`, `beta_inc_inv` | O, X, P | 1 row | candidates 1 first |
| 6 | Convenience | `ln_gamma_p(a, x)`, `ln_gamma_q(a, x)` | Tail values below the smallest normal number stay usable in log form (frequent use in likelihood code) | own mathematics; no upstream | O, P | 2 rows | new method (log of series and continued fraction), research |
| 7 | Adjacent | `expit(x)`, `logit(p)`, `log_expit(x)` | Logistic regression and softmax code (scipy `expit`, `logit`, `log_expit`) | scipy, BSD-3 | O, X, P | 1 row, +bind | none; may belong to a stats crate (owner decides) |
| 8 | Adjacent | `lambert_w0(x)`, `lambert_wm1(x)` | Closed forms of delay and growth equations (scipy `lambertw`, real branches) | scipy, BSD-3; method from the handbook | O, X, P | 2 rows, +bind | research (start values at the branch point) |
| 9 | Adjacent | `owens_t(h, a)` | Bivariate normal probabilities (scipy `owens_t`) | scipy xsf BSD-3 (not to be read); a paper by Patefield and Tandy (2000) for the method | O, X, P | 2 rows | licence check of the paper method, owner check |
| 10 | Sibling | `bessel_j0`, `bessel_j1`, `bessel_jn`, `bessel_y0`, `bessel_y1` real order | Wave and heat problems (PLAN.md item 7: Bessel later) | scipy.special names; method from A and S | O, X, P | 4 rows, +bind | research; reason of PLAN.md (not in 0.1) still holds; crate `bessel` may own it |
| 11 | Sibling | `airy_ai(x)`, `airy_bi(x)` | Turning-point problems (PLAN.md item 7: Airy later) | scipy `airy`, BSD-3; DLMF chapter 9 | O, X, P | 2 rows | Bessel row first or own series; reason still holds |
| 12 | Sibling | `ellip_k(m)`, `ellip_e(m)` | Pendulum and arc length (PLAN.md item 7 names the crate elliptic-modular) | scipy `ellipk`, `ellipe`, BSD-3; AGM method | O, X, P | 2 rows | owner: the elliptic-modular crate owns it; reason still holds |
| 13 | Sibling | `polylog(s, x)` for real `s` | Fermi-Dirac and Bose-Einstein integrals (PLAN.md item 7: zeta and polylog; `dilog` and `zeta` exist, so only order other than 2 is open) | mpmath only for values; no scipy function | O, P | 3 rows | research; scipy has no real polylog, so route X is empty and needs a decision |
| 14 | Sibling | `hyp2f1(a, b, c, x)` real | Many distribution CDFs and Legendre functions (PLAN.md item 7: hypergeometric later) | scipy `hyp2f1`, BSD-3 | O, X, P | 4 rows | research; transformations near `x = 1`; reason still holds |

Not repeated here: complex arguments, polygamma of order 2 and up (`polygamma` exists now), and the
incomplete gamma for `a <= 0` stay as PLAN.md lists them. The Boost.Math table comparison needs a licence
check of BSL-1.0 first and adds a source row to PROVENANCE.md; it is not a function candidate.

## Draft specs

The files are in `docs/sverif/proposed/` (status `proposed`; outside `spec/` so `tools/check_specs.py`
does not read them): `chi2.yaml` (1), `poisson.yaml` (2), `student_t_ppf.yaml` (3), `binomial_sf.yaml` (4),
`logistic.yaml` (7), `lambert_w.yaml` (8).

## Ranked list (best ratio of use to size first)

1. `chi2` (`proposed/chi2.yaml`): decide the module name and whether `k` may be a non-integer.
2. `poisson` (`proposed/poisson.yaml`): decide whether `k` is a float or an integer type (C1 allows floats only).
3. `student_t_ppf` (`proposed/student_t_ppf.yaml`): decide the accuracy bound for tiny `p` and large `nu`.
4. `binomial_sf` (`proposed/binomial_sf.yaml`): decide whether the point probability stays in the same row.
5. `logistic` (`proposed/logistic.yaml`): decide whether this crate or a stats crate owns it.
6. `lambert_w` (`proposed/lambert_w.yaml`): decide the start values and the tolerance near `-1/e`.
7. Candidates 5 and 6: decide after 1 to 4 are done; 6 needs a method decision.
8. Candidates 10 to 14: decide the crate owner (Bessel, elliptic-modular) before any row; each needs a research row first.
9. Candidate 9: decide the licence of the paper method before any work.
