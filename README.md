# ricemath-special

Compute real gamma, beta, error and regularized incomplete functions in Rust for engineers and scientists, using Stirling series, reflection formulas and continued fractions.

## What you can compute

- [Compute gamma, log gamma, digamma and trigamma](docs/guide/compute-gamma-and-derivatives.md).
- [Compute beta, gamma ratios and rising factorials (Pochhammer symbols)](docs/guide/compute-beta-and-gamma-ratios.md).
- [Compute error functions, their inverses and Dawson's integral](docs/guide/compute-error-functions-and-inverses.md).
- [Compute regularized incomplete gamma functions and their inverses](docs/guide/compute-incomplete-gamma-and-inverses.md).
- [Compute regularized incomplete beta and its inverse](docs/guide/compute-incomplete-beta-and-inverse.md).

These guide links reserve the page names for the forthcoming guides; the function index below covers the current root API.

## Install and compute the gamma function

The package version is `0.1.0`. Publication is pending: `Cargo.toml` has `publish = false`.
For a local checkout, add this dependency, adjusting the path:

```toml
[dependencies]
ricemath-special = { path = "../ricemath-special" }
```

After publication, the version dependency will be `ricemath-special = "0.1.0"`.
This quick start computes gamma and log gamma, checks the sign and handles a pole.
The body can run inside a function returning `Result<(), ricemath_special::Error>`.

```rust
use ricemath_special::{Error, gamma, gamma_sign, ln_gamma};
let value = gamma(4.5_f64)?;
let log_magnitude = ln_gamma(4.5_f64)?;
let sign = gamma_sign(4.5_f64)?;
assert!(value > 0.0);
assert!((value.ln() - log_magnitude).abs() <= 32.0 * f64::EPSILON);
assert_eq!(sign, 1.0);
assert!(matches!(gamma(0.0_f64), Err(Error::NoValue { .. })));
assert!(gamma(4.5_f32)?.is_finite());
Ok::<(), Error>(())
```

## Function index

This table follows the function re-exports in [src/lib.rs](src/lib.rs).
All inputs and outputs are dimensionless; convert physical quantities to dimensionless arguments before calling.
Every function returns `Result<T, Error>` for `T: Float`.
The table lists the root functions; the later functions in [spec/](spec/) are likewise dimensionless.
The f32 rule: in `f32` every function computes in `f32` arithmetic with constants converted by `from_f64`; it does not compute in `f64` and round.

| Function | Returns (dimensionless) | Main inputs (dimensionless) | Note |
|---|---|---|---|
| `beta` | Beta function B(a, b) | a > 0, b > 0 | Gamma products and Stirling series. |
| `ln_beta` | Natural logarithm ln B(a, b) | a > 0, b > 0 | Gamma differences avoid forming B. |
| `beta_inc_inv` | x such that I_x(a, b) = p | a > 0, b > 0, p in [0, 1] | Bracketed Newton steps on the smaller tail. |
| `erf` | Error function erf(x) | Real x | Taylor series and continued fraction. |
| `erfc` | Complementary error function 1 - erf(x) | Real x | Computes the positive tail directly. |
| `erf_inv` | x such that erf(x) = p | p in [-1, 1] | No finite value at either endpoint. |
| `erfc_inv` | x such that erfc(x) = q | q in [0, 2] | No finite value at either endpoint. |
| `erfcx` | Scaled complement exp(x²) erfc(x) | Real x | Continued fraction; negative x can overflow. |
| `dawson` | Dawson's integral exp(-x²) integral_0^x exp(t²) dt | Real x | Positive-term series and asymptotic expansion. |
| `gamma` | Gamma function Gamma(x) | Real x except poles | Stirling series, recurrence and reflection. |
| `gamma_sign` | Sign of Gamma(x), +1 or -1 | Real x except poles | Returns the sign in the input float type. |
| `ln_gamma` | Natural logarithm ln(abs(Gamma(x))) | Real x except poles | Use with gamma_sign for negative Gamma. |
| `gamma_p_inv` | x such that P(a, x) = p | a > 0, p in [0, 1] | p = 0 gives 0; p = 1 has no finite value. |
| `gamma_q_inv` | x such that Q(a, x) = q | a > 0, q in [0, 1] | q = 1 gives 0; q = 0 has no finite value. |
| `gamma_ratio` | Gamma(a) / Gamma(b) | a > 0, b > 0 | Avoids overflow of the separate gamma values. |
| `pochhammer` | Rising factorial (x)_n = Gamma(x+n) / Gamma(x) | x > 0, real n >= 0 | Uses gamma ratios; n need not be an integer. |
| `beta_inc` | Regularized incomplete beta I_x(a, b) | a > 0, b > 0, x in [0, 1] | Continued fraction with symmetry. |
| `gamma_p` | Lower regularized incomplete gamma P(a, x) | a > 0, x >= 0 | Power series or complement of Q. |
| `gamma_q` | Upper regularized incomplete gamma Q(a, x) | a > 0, x >= 0 | Legendre continued fraction or small-a series. |
| `digamma` | psi(x), derivative of ln(abs(Gamma(x))) | Real x except poles | Shifted asymptotic series and reflection. |
| `trigamma` | psi'(x), derivative of digamma | Real x except poles | Shifted asymptotic series and reflection. |

Two functions in submodules are not in the table, which follows the root re-exports:

- `incomplete_beta::beta_inc_c(a, b, x)`: complementary regularized incomplete beta 1 - I_x(a, b), dimensionless, for a > 0, b > 0 and x in [0, 1]; it computes the upper tail directly.
- `ln_erfc(x)`: natural logarithm of erfc(x), dimensionless, for finite real x. `ln_erfc(+infinity)` returns `NoValue`; other non-finite inputs return `InvalidInput`.

## Handle errors and choose a float type

All arguments must be finite, with one exception: `ln_erfc(+infinity)` returns `NoValue` (the logarithm is minus infinity), and other non-finite inputs return `InvalidInput`.
The public, non-exhaustive `Error` enum implements `Display` and `core::error::Error`:

- `InvalidInput { name, reason }`: NaN, infinity or an argument outside the table's domain. Checks run in signature order.
- `NoValue { reason }`: a pole, an infinite endpoint value or an overflow of the result type. Gamma, log gamma, gamma sign, digamma and trigamma have poles at zero and negative integers.
- `NoConvergence { reason }`: a series, continued fraction or root solver reaches its iteration limit.

Inverse error functions return `NoValue` at the endpoints shown above.
Incomplete gamma inverses return `NoValue` at `gamma_p_inv(a, 1)` and `gamma_q_inv(a, 0)`.
Incomplete beta and its inverse return the corresponding endpoint, zero or one.
Underflow is rounded, possibly to zero; it is not an error.
See [the error contract](src/error.rs) and [function specs](spec/) for details.

The sealed `Float` trait supports `f32` and `f64`. Use a suffix such as `4.5_f64` or `4.5_f32` to select the type.
The crate allocates nothing and forbids unsafe code. Transcendental operations use `libm`.
For `no_std`, set `default-features = false` on the dependency; the default feature is `std`.

## Accuracy and validation

The [validation report](docs/validation-report.json) covers 21 root functions: 4,057 rows for `f64` (319 expected errors) and 3,139 rows for `f32` (350 expected errors).
Route O compares with mpmath at 60 or more digits; route S cross-checks the oracle with another formula or identity.
Route X compares with scipy.special in float64 where retained; route P checks identities and monotonicity.
The report's `worst` is the largest route O error divided by `eps * scale`, where scale includes input sensitivity; it is not an ulp bound.
These are fixture results, not guarantees over the full domain; see [PLAN.md](PLAN.md) for tolerances and unmeasured cases.

## C library

The C library `capi/` gives every function to C in `f64` and `f32`, with the bits of the Rust result. It uses
`unsafe` only at the C boundary (the Rust crate has no unsafe code), it builds without `std`, and it is not
published. See [docs/c-api.md](docs/c-api.md).

## JavaScript and WebAssembly

The WebAssembly module `wasm/` exposes all 21 functions in `f64` and `f32` through the JavaScript wrapper
`wasm/js/`, which is private and not published. See [docs/wasm.md](docs/wasm.md) for the build, API and Node example.

A pure Go port of every function is in `go/` (package `special`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## Python

The package `pyrmathspecial` in `python/` binds the C library with ctypes (standard library only),
with every function in f64 and f32, replayed bit for bit against the fixtures.
The PyPI package is `pyrmathspecial` (`pip install pyrmathspecial`), a platform wheel with the C library inside.
See [docs/python.md](docs/python.md).

The Perl module `Math::RiceMath::Special` in `perl/` binds the C library with FFI::Platypus and is not on CPAN; see [docs/perl.md](docs/perl.md).

- MATLAB/Octave functions in `ricemath.special` bind the C library; see [docs/matlab.md](docs/matlab.md).
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)

## Citations and licence

The [specs](spec/) record these citations with `read: none`:

- Mathematical definitions, series, continued fractions, recurrences and reflection formulas; locator: `missing`.
- M. Abramowitz and I. A. Stegun (1964), *Handbook of Mathematical Functions*, and the NIST *Digital Library of Mathematical Functions*; locator: `missing`. No source text was read.
- scipy.special 1.16.3 (BSD-3-Clause); locator: route X values only; source not read or ported.

[PROVENANCE.md](PROVENANCE.md) records mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3 as oracle and generator dependencies, with documentation permitted.
It also records scipy's `xsf` code and Boost.Math test tables as unread sources for later consideration; neither supplies code or test tables here.
See [NOTICE](NOTICE) for the provenance statement. Licence: **MIT OR Apache-2.0**, as declared in `Cargo.toml`.
