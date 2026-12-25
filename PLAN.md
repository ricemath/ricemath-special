# PLAN: ricemath-special

Status 2026-12-01: all rows of release 0.1 are done (21 functions, validation report, README table, version
0.1.0). The owner publishes (`docs/release-checklist-0.1.md`). Nothing is published. The rows below were
drafted for the SkyBuild project of this repository; a row key is written here by its tail (the service adds
the project prefix `SPECIAL-`). Plan source: the
owner's `ricemathplan` directory (domains/num-numerics-core.md row NUM-1; 08-owner-decisions.md;
14-citations-and-validation.md).

## Scope of release 0.1: a first slice of plan row NUM-1

Plan row NUM-1 is large (gamma family, error functions, Bessel, Airy, elliptic integrals, zeta, polylog,
incomplete gamma and beta, hypergeometric). Release 0.1 takes real arguments and these 21 functions, for
`f32` and `f64`:

- Gamma family: `gamma`, `ln_gamma` (`ln |Gamma|`), `gamma_sign` (seed); `digamma`, `trigamma`; `beta`,
  `ln_beta`; `gamma_ratio` (`Gamma(a) / Gamma(b)` without overflow of the parts); `pochhammer` (the
  rising factorial `(x)_n` for a real `n >= 0`).
- Error functions: `erf`, `erfc`, `erfcx` (`exp(x^2) erfc(x)`), `erf_inv`, `erfc_inv`, `dawson`.
- Incomplete gamma: `gamma_p`, `gamma_q` (regularized) and their inverses in `x`, `gamma_p_inv`,
  `gamma_q_inv`.
- Incomplete beta: `beta_inc` (regularized `I_x(a, b)`) and its inverse in `x`, `beta_inc_inv`.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate (a private git dependency cannot be fetched by the
offline gate); dependency `libm` only, no dev-dependency.

Cuts of this slice (2026-11-30), each a decision the owner can change:

1. Real arguments only. No complex arguments.
2. Every argument must be finite: an infinite argument is `InvalidInput`, also where a limit exists
   (`erf(inf) = 1`). A later release may take the limits.
3. `beta`, `ln_beta`, `gamma_ratio` take positive arguments only; `pochhammer` takes `x > 0` and a real
   `n >= 0` (no negative `x`, no integer-only form). The incomplete functions take `a > 0`, `b > 0`.
4. `beta_inc` gives `I_x(a, b)` only; there is no separate complement function (`1 - I`); the identity
   `I_x(a, b) = 1 - I_(1-x)(b, a)` is the way to the complement when `1 - x` is exact.
5. `ln_gamma` and `gamma_sign` are two functions, not one function that returns a pair.
6. The plan row asks to check the crates `complex-bessel`, `special` and `puruspe` first. There was no
   network in the seed session: this check is open for the owner.
7. Later, not in 0.1: the `_u` forms of the integer-order
   Bessel functions (Bessel functions of real order and their `_u` forms are in `src/bessel_real.rs`; the integer-order functions are in `src/bessel.rs`; the Airy functions are in `src/airy.rs`; the Lambert W and Wright omega functions are in `src/lambert_w.rs`), elliptic integrals (see the crate
   elliptic-modular), hypergeometric functions (the polylogarithm of real order and the Fermi-Dirac and Bose-Einstein integrals are in `src/polylog.rs`), complex arguments (except the Faddeeva function, the complex error functions and the Voigt profile, which are in `src/faddeeva.rs`), polygamma of order 2
   and up, the incomplete gamma for `a <= 0`, a comparison with the Boost.Math test tables (licence
   check first), the Python package, other languages, the platform matrix.

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants and operations the methods need (`abs`, `min`, `max`, `copysign`, `floor`, `ceil`, `round`, `sqrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `powf`, `sin`, `cos`, `from_f64`, `to_f64`). All of them except `abs`, `min`, `max` go through `libm`. |
| C2 | Every public function is a free function generic over `T: Float` that returns `Result<T, Error>`, in one public module per row. Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }` (NaN, infinite, outside the domain; checked first, in the order of the signature), `NoValue { reason }` (a pole, a limit of the domain such as `erf_inv(1)`, or a result above the largest finite value of the type), `NoConvergence { reason }` (an iteration limit). A result below the smallest normal value is returned rounded (possibly 0); the fixtures hold no such rows. Helpers: `crate::error::{check_finite, check_positive, check_non_negative, check_range, value, POLE}`. |
| C4 | Method constants: `src/generated/consts.rs`, written by the generator from mpmath: `ln sqrt(2 pi)`, `sqrt(2 pi)`, `ln pi`, `sqrt(pi)`, `pi^2`, the Euler constant, the Stirling coefficients `B_2k / (2k (2k - 1))`, the digamma and trigamma coefficients `B_2k / (2k)` and `B_2k` (k = 1 to 8), and `(-1)^k zeta(k) / k` (k = 2 to 30) for `ln Gamma(1 + a)`. Each is the nearest `f64`; `f32` takes `from_f64`. The MANIFEST holds its sha256. |
| C5 | The gamma family (module doc of `src/gamma.rs`): Stirling series with 8 terms for `x >= 10` (`Gamma(x) = h e^(-x) h sqrt(2 pi) exp(S(x))`, `h = x^((x - 1/2) / 2)`: the base `x` is exact, so there is no error of a shifted base); the recurrence up for `0 < x < 10`; the reflection with `sin_pi` (exact reduction) for `x < 0`; `ln Gamma(1 + a)` by its zeta series near the zeros of `ln Gamma` at 1 and 2. Crate-internal helpers for the rows: `sin_pi`, `cos_pi`, `poly`, `stirling_series`, `shift`, `ln_gamma_1p`, `ln_gamma_difference` (`ln Gamma(y + n) - ln Gamma(y)` without cancellation), `gamma_core`, `ln_gamma_core`. Digamma and trigamma: the recurrence up to 10 and the asymptotic series; the reflection for `x < 0`. Beta and the gamma ratio: the module docs. |
| C6 | Continued fractions (`src/cf.rs`, crate-internal): the modified Lentz rule with the stop rule `abs(delta - 1) <= EPSILON` and a term limit (then `NoConvergence`). The error functions: the Taylor series for `abs(x) <= 1`; for `abs(x) > 1` the continued fraction of `erfcx(x) = (1 / sqrt(pi)) / (x + (1/2) / (x + 1 / (x + ...)))` (about 190 terms at `x = 1`) and `erfc = exp(-x^2) erfcx`. Dawson: the series with positive terms `exp(-x^2) sum x^(2n+1) / (n! (2n + 1))` for `abs(x) < 6.5`, the asymptotic series above. |
| C7 | Incomplete gamma: the power series of `P` for `x < a + 1` (`a >= 1`), the continued fraction of Legendre for `Q` for `x >= a + 1`, and for `a < 1`, `x < a + 1` the form `P = u (1 + a r)`, `Q = -exp_m1(e) - u a r` (`e = a ln x - ln Gamma(1 + a)`, `u = exp(e)`, `r = sum (-x)^n / (n! (a + n))`) that has no cancellation for a tiny `a`. The prefactor is `exp(a ln x - x - ln Gamma(a + 1))`. Incomplete beta: the continued fraction of `I_x(a, b)` for `x < (a + 1) / (a + b + 2)`, else `1 - I_(1-x)(b, a)`, with the prefactor `exp(a ln x + b ln_1p(-x) - ln B(a, b) - ln a)` from the exact `x`. |
| C8 | Inverse functions: private root solvers in each inverse module (a bracket, Newton steps, bisection when a step leaves the bracket, a step limit), on the smaller tail (`p <= 1/2`, else the complement) and in `t = ln x` where the root can be tiny, so that a target of `1e-300` keeps its relative accuracy. The method of each is in its stub doc. |
| C9 | Accuracy. Each fixture row holds its bound: `abs(y - o) <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale = abs(o) + sum over the arguments u of abs(u d o / d u)` (the condition of the problem: the error that a relative change of one eps in each argument causes) plus a method term where the stated method computes an exponent of large terms (the header of `values.tsv` gives each: the rounding of `a + b` in `beta`; the prefactor exponent of the incomplete gamma and beta functions; for an inverse, the forward term over the slope). `k` of a forward function is the smallest power of two at least 4 times the largest error of a float mirror of its stated method in the same type (`tools/oracle/mirror.py`, numpy), at least 16; the inverse functions have `k = 256` (not measured). A value row whose bound would be above `2^-12 abs(o)` is not written (the check would be empty), for example the `f32` rows of a large `a` near `x = a`. Measured numbers: section "Accuracy table". |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are the
definitions, series, continued fractions and reflection formulas as the handbooks give them. Each spec
cites them with `read: none` and no locator. No scipy `xsf`, Cephes or Boost code was read or copied.

| Route | What | Where |
|---|---|---|
| O | mpmath at 60 digits (more where a complement or a difference needs it): `gamma`, `loggamma`, `psi`, `beta`, `gammaprod`, `rf`, `erf`, `erfc`, `erfi`, `erfinv`; the power series and the continued fraction of Legendre of the incomplete gamma function and the continued fraction of the incomplete beta function evaluated in mpmath; Newton roots at 60 digits for the inverses | `tools/oracle/formulas.py`, the `o` column |
| S | A second formula or an identity at more digits: the recurrence and the reflection of Gamma, digamma and trigamma; `ln Gamma` sums for beta and the ratios; `1 - erfc`, `Q(1/2, x^2)` for `erfc` and `erfcx`; Kummer's form `x M(1, 3/2, -x^2)` for Dawson; mpmath's `gammainc` for `P` and `Q`; mpmath's `betainc` (or `mpmath.quad` of the density where its series does not converge) for `I_x`; one Newton step of the forward function for an inverse (the round trip). The generator stops when O and S differ by more than `1e-45 scale` | the generator only |
| X | scipy.special in float64 (a coarse check; a value farther than `1e-6 scale` from `o` is dropped) | the `x` column |
| P | Properties: the `mono` column (a function that rises or falls over a group of rows); the identities in the test files (recurrences, reflections, duplication, `P + Q = 1`, `erf + erfc = 1`, the symmetry of `I_x`, the round trip of each inverse); `f32` agrees with `f64` | `tests/common/`, the test files |

There is no independent special-function package route in this seed beyond scipy (Boost.Math tables
were not read).

Hard cases in the fixtures: the poles of Gamma (0, -0.0, -1, -2, -1e20) and points `2^-30` and `2^-40` from
them (in the `f64` file); very large arguments (`1e15`, `1e300`, `1e306` where `ln_gamma` overflows) and the overflow points
of Gamma (171.62 and 35.04); tiny arguments (`1e-300`); the zeros of `ln Gamma` at 1 and 2 and of digamma
at 1.4616 and -0.5041; `x` at the switch points of the methods (1 for the error functions, 6.5 for Dawson,
10 for Stirling, `a + 1` for the incomplete gamma, `(a + 1) / (a + b + 2)` for the incomplete beta);
`a = 1e-10` and `a = 1e6` in the incomplete gamma functions with `x` near `a +- sqrt(a)`; the far tails
(`erfc(26.5)`, `Q` and `I` below `1e-100`); `p` and `q` next to their limits for the inverses
(`1 - 2^-53`, `2 - 2^-51`, `1e-300`). The `f32` file holds the same arguments rounded to `f32`, without the
values outside the `f32` range.

## Accuracy table

Largest route O error of each function and type, in units of `eps * scale` (from `docs/validation-report.json`).

| Function | f64 | f32 |
|---|---|---|
| `gamma` | 2.56 | 7.40 |
| `ln_gamma` | 0.93 | 6.58 |
| `gamma_sign` | 0.00 | 0.00 |
| `digamma` | 1.12 | 1.45 |
| `trigamma` | 0.81 | 0.63 |
| `beta` | 6.31 | 6.60 |
| `ln_beta` | 2.08 | 3.82 |
| `gamma_ratio` | 2.41 | 4.32 |
| `pochhammer` | 3.99 | 1.47 |
| `erf` | 0.46 | 0.49 |
| `erfc` | 0.97 | 1.07 |
| `erfcx` | 1.88 | 2.13 |
| `erf_inv` | 0.71 | 0.45 |
| `erfc_inv` | 1.99 | 0.42 |
| `dawson` | 1.63 | 0.76 |
| `gamma_p` | 0.50 | 0.61 |
| `gamma_q` | 4.68 | 2.04 |
| `gamma_p_inv` | 0.48 | 0.06 |
| `gamma_q_inv` | 0.95 | 0.14 |
| `beta_inc` | 0.70 | 1.05 |
| `beta_inc_inv` | 1.88 | 18.44 |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, the method constants or `tests/common/`. The
tolerances of the stub functions are set from the condition of the problem and from a float mirror of the
stated method in the generator, not from the code of the row. If a row cannot meet a tolerance with a
correct method, the author does not change the fixture and writes in the commit message: the function, the
fixture rows (arguments), the largest measured error in units of the fixture bound, and the method used. The
owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, continued fraction rule, method constants, `gamma`, oracle, fixtures, stubs, specs, gate | - |
| POLYGAMMA-DIGAMMA-TRIGAMMA | `polygamma`: `digamma`, `trigamma` | - |
| BETA-AND-LN-BETA | `beta`: `beta`, `ln_beta` | - |
| GAMMA-RATIO-AND-POCHHAMMER | `gamma_ratio`: `gamma_ratio`, `pochhammer` | - |
| ERF-AND-ERFC | `erf`: `erf`, `erfc` | - |
| ERFCX-AND-DAWSON | `erfcx`: `erfcx`, `dawson` | - |
| INCOMPLETE-GAMMA-P-Q | `incomplete_gamma`: `gamma_p`, `gamma_q` | - |
| INCOMPLETE-BETA | `incomplete_beta`: `beta_inc` | - |
| INVERSE-ERF-AND-ERFC | `erf_inv`: `erf_inv`, `erfc_inv` | erf row, erfcx row |
| INVERSE-INCOMPLETE-GAMMA | `gamma_inv`: `gamma_p_inv`, `gamma_q_inv` | incomplete gamma row |
| INVERSE-INCOMPLETE-BETA | `beta_inc_inv`: `beta_inc_inv` | incomplete beta row |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 21 functions in f64 and f32, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module `wasm/` with a plain C ABI, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Python package `python/ricemath_special` (ctypes over the C library), stubs, fixture replay with equal bits, thread test, docs/python.md | WASM-1 to -4 |

Each function row edits only its own module file and spec files and creates its own test file, so the seven
rows without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- The tolerance factor of the inverse functions (`k = 256`) is not measured by a float mirror.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float mirror
  uses numpy's `exp`, `log`, `pow` and `sin`, the crate uses `libm`; the factor 4 covers the difference.
- No comparison with the Boost.Math test tables or with another special-function crate (not read, nothing
  downloaded). The check of the crates `complex-bessel`, `special` and `puruspe` is open for the owner.
- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Left out of the fixtures because one mpmath oracle value takes more than 10 s (minutes for
  `psi` at a large negative `x`): `digamma` and `trigamma` at non-integer `x` below -1000;
  `gamma_p_inv` and `gamma_q_inv` at `a >= 1e5`; `beta_inc_inv` at `a` or `b` = 1e4 (the grid
  stops at 1e3); `beta_inc` at `a` or `b` above 1e4. The roots of `beta_inc_inv` within `1e-50` of
  1 (`b = 1e-3`) are not written (they are 1 in every type).
- The generator takes about 1.5 minutes with 6 processes.
- Speed is not measured. The continued fractions near `x = 1` (erfc) and the series near `x = a` for a
  large `a` take hundreds to thousands of terms.
