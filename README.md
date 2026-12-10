# ricemath-special

This Rust crate calculates real special functions: gamma, beta, error functions and regularized incomplete functions.
It is for engineers and scientists who need these functions in Rust code.
It uses Stirling series, reflection formulas, recurrences and continued fractions.
Each function checks its inputs and returns a `Result`.

- `no_std`: the crate works without the standard library.
- No allocation: the crate allocates no memory.
- No unsafe code: the crate forbids `unsafe`.
- `f32` and `f64`: each function accepts both float types.
- Same bits on every platform: transcendental operations use `libm`.

## Install

```sh
cargo add ricemath-special
```

Or add this line to the `[dependencies]` section of `Cargo.toml`:

```toml
ricemath-special = "0.1"
```

The default feature is `std`. For `no_std`, set `default-features = false` on the dependency.

## Example

This example calculates gamma and log gamma, checks the sign and handles a pole.
Put the body in a function that returns `Result<(), ricemath_special::Error>`.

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

## What you can calculate

- [Compute gamma, log gamma, digamma and trigamma](docs/guide/compute-gamma-and-derivatives.md).
- [Compute beta, gamma ratios and rising factorials (Pochhammer symbols)](docs/guide/compute-beta-and-gamma-ratios.md).
- [Compute error functions, their inverses and Dawson's integral](docs/guide/compute-error-functions-and-inverses.md).
- [Compute regularized incomplete gamma functions and their inverses](docs/guide/compute-incomplete-gamma-and-inverses.md).
- [Compute regularized incomplete beta and its inverse](docs/guide/compute-incomplete-beta-and-inverse.md).

## Functions

The table lists the root functions of [src/lib.rs](src/lib.rs).
All inputs and outputs are dimensionless.
Convert physical quantities to dimensionless arguments before you call a function.
Each function returns `Result<T, Error>` for `T: Float`.
The later functions in [spec/](spec/) are also dimensionless.
In `f32`, each function computes in `f32` arithmetic. It converts its constants with `from_f64`.
It does not compute in `f64` and then round.

| Function | Returns (dimensionless) | Main inputs (dimensionless) | Note |
|---|---|---|---|
| `beta` | Beta function B(a, b) | a > 0, b > 0 | Gamma products and Stirling series. |
| `ln_beta` | Natural logarithm ln B(a, b) | a > 0, b > 0 | Gamma differences avoid forming B. |
| `beta_inc_inv` | x such that I_x(a, b) = p | a > 0, b > 0, p in [0, 1] | Bracketed Newton steps on the smaller tail. |
| `erf` | Error function erf(x) | Real x | Taylor series and continued fraction. |
| `erfc` | Complementary error function 1 - erf(x) | Real x | Calculates the positive tail directly. |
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
| `pochhammer` | Rising factorial (x)_n = Gamma(x+n) / Gamma(x) | x > 0, real n >= 0 | Uses gamma ratios; n can be a non-integer. |
| `beta_inc` | Regularized incomplete beta I_x(a, b) | a > 0, b > 0, x in [0, 1] | Continued fraction with symmetry. |
| `gamma_p` | Lower regularized incomplete gamma P(a, x) | a > 0, x >= 0 | Power series or complement of Q. |
| `gamma_q` | Upper regularized incomplete gamma Q(a, x) | a > 0, x >= 0 | Legendre continued fraction or small-a series. |
| `digamma` | psi(x), derivative of ln(abs(Gamma(x))) | Real x except poles | Shifted asymptotic series and reflection. |
| `trigamma` | psi'(x), derivative of digamma | Real x except poles | Shifted asymptotic series and reflection. |

Two functions are in submodules and not in the table:

- `incomplete_beta::beta_inc_c(a, b, x)`: the complementary regularized incomplete beta 1 - I_x(a, b).
  It is dimensionless, for a > 0, b > 0 and x in [0, 1]. It calculates the upper tail directly.
- `ln_erfc(x)`: the natural logarithm of erfc(x). It is dimensionless, for finite real x.

## Errors and number types

All arguments must be finite. There is one exception: `ln_erfc(+infinity)` returns `NoValue`, because the logarithm is minus infinity.
Other non-finite inputs to `ln_erfc` return `InvalidInput`.
The public `Error` enum is non-exhaustive. It implements `Display` and `core::error::Error`.

- `InvalidInput { name, reason }`: NaN, infinity or an argument outside the domain in the table. The checks run in signature order.
- `NoValue { reason }`: a pole, an infinite endpoint value or an overflow of the result type.
  Gamma, log gamma, gamma sign, digamma and trigamma have poles at zero and at negative integers.
- `NoConvergence { reason }`: a series, continued fraction or root solver reaches its iteration limit.

The inverse error functions return `NoValue` at the endpoints in the table.
The incomplete gamma inverses return `NoValue` at `gamma_p_inv(a, 1)` and `gamma_q_inv(a, 0)`.
The incomplete beta and its inverse return the applicable endpoint, zero or one.
Underflow rounds, possibly to zero. Underflow is not an error.
See [the error contract](src/error.rs) and [the function specs](spec/) for more data.

The sealed `Float` trait supports `f32` and `f64`.
Use a suffix such as `4.5_f64` or `4.5_f32` to select the type.

## Accuracy and validation

The [validation report](docs/validation-report.json) covers 21 root functions.
It has 4,057 rows for `f64` (319 expected errors) and 3,139 rows for `f32` (350 expected errors).
Route O compares with mpmath at 60 or more digits.
Route S cross-checks the oracle with a different formula or identity.
Route X compares with scipy.special in float64 where the rows are kept.
Route P checks identities and monotonicity.
The `worst` value of the report is the largest route O error divided by `eps * scale`.
The scale includes input sensitivity, so this value is not an ulp bound.
These are fixture results, not guarantees over the full domain.
See [PLAN.md](PLAN.md) for tolerances and cases that have no measurement.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python.
The package `pyrmathspecial` in `python/` uses ctypes (standard library only) and gives each function in f64 and f32,
replayed bit for bit against the fixtures. Its PyPI name is `pyrmathspecial`. Status: complete, not yet published.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains the C library for C.
The `capi/` crate gives each function in `f64` and `f32`, with the bits of the Rust result. Status: complete, not yet published.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly build of this crate for WebAssembly and JavaScript.
The `wasm/` module and the `wasm/js/` wrapper give all 21 functions in `f64` and `f32`. Status: complete, not yet published.
Install the JavaScript package from npm:

```sh
npm install @ricemath/special
```

See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go.
The `go/` package `special` uses only the standard library, in `float32` and `float64`. Status: complete, not yet published.
Install: `go get ricemath.com/special@latest`. Documentation: https://pkg.go.dev/ricemath.com/special.
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl.
The module `Math::RiceMath::Special` uses FFI::Platypus. Status: complete, not yet published.
See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel (Office add-in). Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (XLL add-in), for 64-bit Excel for Windows. Status: complete, not yet published.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave, in `ricemath.special`. Status: complete, not yet published.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specs](spec/) record these citations with `read: none`:

- Mathematical definitions, series, continued fractions, recurrences and reflection formulas; locator: `missing`.
- M. Abramowitz and I. A. Stegun (1964), *Handbook of Mathematical Functions*, and the NIST *Digital Library of Mathematical Functions*; locator: `missing`. No source text was read.
- scipy.special 1.16.3 (BSD-3-Clause); locator: route X values only; source not read or ported.

[PROVENANCE.md](PROVENANCE.md) records mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3 as oracle and generator dependencies.
Their documentation is permitted.
It also records the `xsf` code of scipy and the Boost.Math test tables as unread sources for later consideration.
Neither supplies code or test tables here.
See [NOTICE](NOTICE) for the provenance statement. Licence: **MIT OR Apache-2.0**, as declared in `Cargo.toml`.
