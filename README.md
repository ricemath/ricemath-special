# ricemath-special

Special functions of real arguments in Rust for `f32` and `f64`: the gamma function, `ln |Gamma|` and its
sign, digamma and trigamma, the beta function and `ln B`, the gamma ratio and the rising factorial
(Pochhammer), the error functions `erf`, `erfc`, `erfcx` and their inverses, the Dawson function, and the
regularized incomplete gamma functions `P(a, x)`, `Q(a, x)` and incomplete beta function `I_x(a, b)` with
their inverses in `x`. `no_std`, no allocation, no unsafe code, results bit-identical on every platform
(all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

All rows of release 0.1 are done: the float trait, the error type, the 21 functions below, the oracle
fixtures and the gate. The owner publishes the first release (`docs/release-checklist-0.1.md`). Nothing is
on crates.io yet; the crate still has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits (a second formula or an identity must
agree), against scipy.special in float64, and by properties (recurrences, reflection formulas,
complements, monotonic runs). The bound of each fixture row is stated in units of the machine epsilon
times a scale that holds the condition of the problem (`PLAN.md`, design point C9).

```rust
use ricemath_special::{gamma, ln_gamma};

let g = gamma(4.5_f64).unwrap(); // 11.6317...
let l = ln_gamma(1e10_f64).unwrap(); // 2.2025850928881e11
let p = ricemath_special::gamma_p(2.0_f64, 1.0).unwrap(); // 0.2642411176571153
```

## Functions

Largest route O error per function and type, in units of `eps * scale` (`docs/validation-report.json`).

| Function | Gives | Domain | Method | Max route O error f64 | f32 |
|---|---|---|---|---|---|
| `gamma` | the gamma function Gamma(x) | x finite; NoValue at the poles 0, -1, -2, ... | Stirling series for x >= 10, recurrence up, reflection for x < 0 | 2.56 | 7.40 |
| `ln_gamma` | ln |Gamma(x)| | x finite; NoValue at the poles | Stirling series, recurrence, reflection | 0.93 | 6.58 |
| `gamma_sign` | the sign of Gamma(x) | x finite; NoValue at the poles | sign from the reflection and the pole parity | 0.00 | 0.00 |
| `digamma` | psi(x) = d ln Gamma(x) / dx | x finite; NoValue at the poles | asymptotic series after a shift up, reflection | 1.12 | 1.45 |
| `trigamma` | psi'(x) | x finite; NoValue at the poles and on overflow | asymptotic series after a shift up, reflection | 0.81 | 0.63 |
| `beta` | B(a, b) | a, b finite and > 0; NoValue on overflow | gamma functions, Stirling series for large arguments | 6.31 | 6.60 |
| `ln_beta` | ln B(a, b) | a, b finite and > 0 | gamma differences, Stirling series | 2.08 | 3.82 |
| `gamma_ratio` | Gamma(a) / Gamma(b) | a, b finite and > 0; NoValue on overflow | gamma ratio without overflow of the parts | 2.41 | 4.32 |
| `pochhammer` | (x)_n = Gamma(x + n) / Gamma(x) | x > 0, n >= 0 (real n); NoValue on overflow | gamma ratio without overflow of the parts | 3.99 | 1.47 |
| `erf` | erf(x) | x finite | series for abs(x) <= 1, continued fraction for x > 1 | 0.46 | 0.49 |
| `erfc` | erfc(x) = 1 - erf(x) | x finite; underflows to 0 for large x | series for abs(x) <= 1, continued fraction for x > 1 | 0.97 | 1.07 |
| `erfcx` | erfcx(x) = exp(x^2) erfc(x) | x finite; NoValue for x below about -26.6 (f64), -9.4 (f32) | series and continued fraction | 1.88 | 2.13 |
| `erf_inv` | x with erf(x) = p | p in [-1, 1]; NoValue at +-1 | Newton steps on erf, smaller tail | 0.71 | 0.45 |
| `erfc_inv` | x with erfc(x) = q | q in [0, 2]; NoValue at 0 and 2 | Newton steps on the erfcx form, smaller tail | 1.99 | 0.42 |
| `dawson` | Dawson function F(x) = exp(-x^2) int_0^x exp(t^2) dt | x finite | series and continued fraction (erf family) | 1.63 | 0.76 |
| `gamma_p` | regularized incomplete gamma P(a, x) | a > 0, x >= 0, finite | series for x < a + 1, continued fraction otherwise | 0.50 | 0.61 |
| `gamma_q` | regularized incomplete gamma Q(a, x) = 1 - P(a, x) | a > 0, x >= 0, finite | series for x < a + 1, continued fraction otherwise | 4.68 | 2.04 |
| `gamma_p_inv` | x with P(a, x) = p | a > 0, p in [0, 1]; NoValue at p = 1 | Newton steps in ln x with a bracket, smaller tail | 0.48 | 0.06 |
| `gamma_q_inv` | x with Q(a, x) = q | a > 0, q in [0, 1]; NoValue at q = 0 | Newton steps in ln x with a bracket, smaller tail | 0.95 | 0.14 |
| `beta_inc` | regularized incomplete beta I_x(a, b) | a, b > 0, x in [0, 1] | continued fraction with symmetry swap | 0.70 | 1.05 |
| `beta_inc_inv` | x with I_x(a, b) = p | a, b > 0, p in [0, 1] | Newton steps with a bracket, smaller tail | 1.88 | 18.44 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
