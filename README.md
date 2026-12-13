# ricemath-special

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb)

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.
The Rust crate depends only on `libm`. It allocates no memory and it works without the standard library.

This Rust crate is for engineers and scientists. It forbids `unsafe` code.
Transcendental operations use `libm`, so results have the same bits on every platform.

## Install

```sh
cargo add ricemath-special
```

Or add this line to the `[dependencies]` section of `Cargo.toml`:

```toml
ricemath-special = "0.1"
```

The default feature is `std`. For `no_std`, set `default-features = false` on the dependency.

Requires Rust 1.85 or later (edition 2024).
The minimum version is declared; a Rust 1.85 build has not been measured.
Build checks cover the host, `thumbv7em-none-eabihf` without the standard library,
WebAssembly, and the Windows C target `x86_64-pc-windows-gnu`.
Other platforms have not all been tested.
Import a function with `use ricemath_special::gamma;`.

## Quick start

```rust
use ricemath_special::{Error, gamma, gamma_sign, ln_gamma};
fn main() -> Result<(), Error> {
    let value = gamma(4.5_f64)?;
    let log_magnitude = ln_gamma(4.5_f64)?;
    let sign = gamma_sign(4.5_f64)?;
    assert!(value > 0.0);
    assert!((value.ln() - log_magnitude).abs() <= 32.0 * f64::EPSILON);
    assert_eq!(sign, 1.0);
    assert!(gamma(4.5_f32)?.is_finite());
    println!("gamma={value}, ln|gamma|={log_magnitude}, sign={sign}");
    Ok(())
}
```

```output
gamma=11.63172839656745, ln|gamma|=2.4537365708424423, sign=1
```

This program handles a pole, a point with no finite value.

```rust
use ricemath_special::{Error, gamma};
fn main() -> Result<(), Error> {
    match gamma(0.0_f64) {
        Err(Error::NoValue { reason }) => println!("Cannot calculate gamma: {reason}"),
        other => panic!("expected a pole error, got {other:?}"),
    }
    Ok(())
}
```

```output
Cannot calculate gamma: the argument is a pole of the function
```

## Functions

All inputs and results are dimensionless: they have no physical unit.
Convert physical quantities to dimensionless arguments before a call.
Each call returns `Result<T, Error>`: `Ok` holds a value and `Err` holds an error.
`T: Float` means that `T` is `f32` or `f64`.
Use one type for all floating-point arguments of a call.

- **Gamma function:** the smooth version of the factorial. Gamma(n + 1) is n factorial for whole numbers n.
- **Pole:** a point where a function has no finite value, for example gamma at 0.
- **Regularized:** divided by a total, so that the result runs from 0 to 1 and you can read it as a chance.
- **Incomplete:** summed or integrated over part of the range only, up to a limit `x`.
- **Tail:** the chance of a value beyond a limit. The lower tail is the chance below the limit. The upper tail is the chance above it.
- **Inverse:** the function that runs backward. It takes a result and gives the input that made it.
- **Shape:** a number that sets the form of a distribution. The letters `a` and `b` name shapes.
- **Logarithm (ln):** the power to which you raise the number e (about 2.718) to get the value. It turns huge numbers into small ones.
- **Series:** a sum of many terms. **Continued fraction:** a fraction that holds a fraction in its denominator, and so on. Both are ways to calculate a function.
- **Newton solver:** a method that finds an input by repeated better guesses.
- **Degrees of freedom:** a shape number for the Student t or F distribution. It often counts independent pieces of data.
- **Asymptotic series:** a sum that approximates a function for large inputs.
- **Recurrence:** a formula that relates values at nearby inputs.
- **Reflection formula:** a formula that relates positive and negative inputs.
- **Derivative:** the rate of change of a function.
- **Bracket:** two limits that hold an answer between them. Bisection halves this interval.
- **Stirling series:** a series for the gamma function at large inputs.
- **Invalid input:** an input that the function does not accept, for example NaN (not a number) or a value out of range.

For complete workflows:

- [Compute gamma, log gamma, digamma and trigamma](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/compute-gamma-and-derivatives.md).
- [Compute beta, gamma ratios and rising factorials (Pochhammer symbols)](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/compute-beta-and-gamma-ratios.md).
- [Compute error functions, their inverses and Dawson's integral](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/compute-error-functions-and-inverses.md).
- [Compute regularized incomplete gamma functions and their inverses](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/compute-incomplete-gamma-and-inverses.md).
- [Compute regularized incomplete beta and its inverse](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/compute-incomplete-beta-and-inverse.md).

| Function | Returns (dimensionless) | Main inputs (dimensionless) | Note |
|---|---|---|---|
| [`beta`](#beta) | Beta function B(a, b) | a > 0, b > 0 | Gamma products and Stirling series. |
| [`ln_beta`](#ln_beta) | Natural logarithm ln B(a, b) | a > 0, b > 0 | Gamma differences avoid forming B. |
| [`beta_inc_inv`](#beta_inc_inv) | x such that I_x(a, b) = p | a > 0, b > 0, p in [0, 1] | Bracketed Newton steps on the smaller tail. |
| [`erf`](#erf) | Error function erf(x) | Real x | Taylor series and continued fraction. |
| [`erfc`](#erfc) | Complementary error function 1 - erf(x) | Real x | Calculates the positive tail directly. |
| [`erf_inv`](#erf_inv) | x such that erf(x) = p | p in [-1, 1] | No finite value at either endpoint. |
| [`erfc_inv`](#erfc_inv) | x such that erfc(x) = q | q in [0, 2] | No finite value at either endpoint. |
| [`erfcx`](#erfcx) | Scaled complement exp(x²) erfc(x) | Real x | Continued fraction; negative x can overflow. |
| [`dawson`](#dawson) | Dawson's integral exp(-x²) integral_0^x exp(t²) dt | Real x | Positive-term series and asymptotic expansion. |
| [`gamma`](#gamma) | Gamma function Gamma(x) | Real x except poles | Stirling series, recurrence and reflection. |
| [`gamma_sign`](#gamma_sign) | Sign of Gamma(x), +1 or -1 | Real x except poles | Returns the sign in the input float type. |
| [`ln_gamma`](#ln_gamma) | Natural logarithm ln(abs(Gamma(x))) | Real x except poles | Use with gamma_sign for negative Gamma. |
| [`gamma_p_inv`](#gamma_p_inv) | x such that P(a, x) = p | a > 0, p in [0, 1] | p = 0 gives 0; p = 1 has no finite value. |
| [`gamma_q_inv`](#gamma_q_inv) | x such that Q(a, x) = q | a > 0, q in [0, 1] | q = 1 gives 0; q = 0 has no finite value. |
| [`gamma_ratio`](#gamma_ratio) | Gamma(a) / Gamma(b) | a > 0, b > 0 | Avoids overflow of the separate gamma values. |
| [`pochhammer`](#pochhammer) | Rising factorial (x)_n = Gamma(x+n) / Gamma(x) | x > 0, real n >= 0 | Uses gamma ratios; n can be a non-integer. |
| [`beta_inc`](#beta_inc) | Regularized incomplete beta I_x(a, b) | a > 0, b > 0, x in [0, 1] | Continued fraction with symmetry. |
| [`gamma_p`](#gamma_p) | Lower regularized incomplete gamma P(a, x) | a > 0, x >= 0 | Power series or complement of Q. |
| [`gamma_q`](#gamma_q) | Upper regularized incomplete gamma Q(a, x) | a > 0, x >= 0 | Legendre continued fraction or small-a series. |
| [`digamma`](#digamma) | psi(x), derivative of ln(abs(Gamma(x))) | Real x except poles | Shifted asymptotic series and reflection. |
| [`trigamma`](#trigamma) | psi'(x), derivative of digamma | Real x except poles | Shifted asymptotic series and reflection. |

Additional public functions use module paths:

- [`polygamma`](#polygamma) | [`hurwitz_zeta`](#hurwitz_zeta) | [`zeta`](#zeta) | [`zetac`](#zetac) | [`dilog`](#dilog) | [`dirichlet_eta`](#dirichlet_eta)
- [`binomial`](#binomial) | [`ln_binomial`](#ln_binomial) | [`ln_pochhammer`](#ln_pochhammer)
- [`erfi`](#erfi) | [`ln_erfc`](#ln_erfc) | [`normal_cdf`](#normal_cdf) | [`ln_normal_cdf`](#ln_normal_cdf)
- [`normal_quantile`](#normal_quantile) | [`normal_quantile_upper`](#normal_quantile_upper) | [`ln_normal_quantile`](#ln_normal_quantile)
- [`beta_inc_c`](#beta_inc_c) | [`student_t_cdf`](#student_t_cdf) | [`f_cdf`](#f_cdf) | [`f_sf`](#f_sf) | [`binomial_cdf`](#binomial_cdf)
- [`expint_en`](#expint_en) | [`expint_e1`](#expint_e1)

### gamma

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

**Call:**

```rust,ignore
pub fn gamma<T: Float>(x: T) -> Result<T, Error>
```

The return type uses the public `Error` enum. It is non-exhaustive, so matches need a fallback arm.
It implements `Display` and `core::error::Error`. Its fields have no unit:

| Variant | Fields | Meaning |
|---|---|---|
| `InvalidInput` | `name: &'static str`, `reason: &'static str` | Argument name and what is wrong. |
| `NoValue` | `reason: &'static str` | Why no finite value is available. |
| `NoConvergence` | `reason: &'static str` | Which calculation reached its step limit. |

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite; exclude 0 and negative whole numbers |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The value of gamma at `x`. It is negative for some negative `x`.

**Errors:**

- `InvalidInput`: `x` is not finite. Supply a finite value. Checks follow signature order.
- `NoValue`: The argument is a pole or the result exceeds the finite range of the type. Move x away from zero and negative whole numbers. Use `f64` or a logarithmic form for a large result.

**Example:**

```rust
use ricemath_special::{Error, gamma};
fn main() -> Result<(), Error> {
    println!("{}", gamma(4.5_f64)?);
    Ok(())
}
```

```output
11.63172839656745
```

**Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### ln_gamma

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

**Call:**

```rust,ignore
pub fn ln_gamma<T: Float>(x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite; exclude 0 and negative whole numbers |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.

**Errors:**

- `InvalidInput`: `x` is not finite. Supply a finite value. Checks follow signature order.
- `NoValue`: The argument is a pole or the result exceeds the finite range of the type. Move x away from zero and negative whole numbers. Use `f64` or a logarithmic form for a large result.

**Example:**

```rust
use ricemath_special::{Error, ln_gamma};
fn main() -> Result<(), Error> {
    println!("{}", ln_gamma(1000.0_f64)?);
    Ok(())
}
```

```output
5905.220423209181
```

**Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### gamma_sign

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

**Call:**

```rust,ignore
pub fn gamma_sign<T: Float>(x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite; exclude 0 and negative whole numbers |

**Result:** `Result<T, Error>`. On success, `T` has no unit. `1` if gamma(x) is positive, `-1` if it is negative.

**Errors:**

- `InvalidInput`: `x` is not finite. Supply a finite value. Checks follow signature order.
- `NoValue`: The argument is a pole. Move x away from zero and negative whole numbers.

**Example:**

```rust
use ricemath_special::{Error, gamma_sign};
fn main() -> Result<(), Error> {
    println!("{}", gamma_sign(-0.5_f64)?);
    Ok(())
}
```

```output
-1
```

**Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### digamma

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

**Call:**

```rust,ignore
pub fn digamma<T: Float>(x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite; exclude 0 and negative whole numbers |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The value of digamma at `x`.

**Errors:**

- `InvalidInput`: `x` is not finite. Supply a finite value. Checks follow signature order.
- `NoValue`: The argument is a pole or the result exceeds the finite range of the type. Move x away from zero and negative whole numbers. Use `f64` or a logarithmic form for a large result.

**Example:**

```rust
use ricemath_special::{Error, digamma};
fn main() -> Result<(), Error> {
    println!("{}", digamma(4.5_f64)?);
    Ok(())
}
```

```output
1.388870926359529
```

**Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### trigamma

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

**Call:**

```rust,ignore
pub fn trigamma<T: Float>(x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite; exclude 0 and negative whole numbers |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The value of trigamma at `x`. It is positive for `x > 0`.

**Errors:**

- `InvalidInput`: `x` is not finite. Supply a finite value. Checks follow signature order.
- `NoValue`: The argument is a pole or the result exceeds the finite range of the type. Move x away from zero and negative whole numbers. Use `f64` or a logarithmic form for a large result.

**Example:**

```rust
use ricemath_special::{Error, trigamma};
fn main() -> Result<(), Error> {
    println!("{}", trigamma(4.5_f64)?);
    Ok(())
}
```

```output
0.24872510303901035
```

**Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### beta

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

**Call:**

```rust,ignore
pub fn beta<T: Float>(a: T, b: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | None | First shape or gamma argument | Finite; a > 0 |
| `b` | `T` | None | Second shape or gamma argument | Finite; b > 0 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).

**Errors:**

- `InvalidInput`: `a`, `b` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.

**Example:**

```rust
use ricemath_special::{Error, beta};
fn main() -> Result<(), Error> {
    println!("{}", beta(2.0_f64, 5.0)?);
    Ok(())
}
```

```output
0.03333333333333333
```

**Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### ln_beta

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

**Call:**

```rust,ignore
pub fn ln_beta<T: Float>(a: T, b: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | None | First shape or gamma argument | Finite; a > 0 |
| `b` | `T` | None | Second shape or gamma argument | Finite; b > 0 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The value of ln(beta(a, b)).

**Errors:**

- `InvalidInput`: `a`, `b` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.

**Example:**

```rust
use ricemath_special::{Error, ln_beta};
fn main() -> Result<(), Error> {
    println!("{}", ln_beta(100.0_f64, 200.0)?);
    Ok(())
}
```

```output
-192.13419227497894
```

**Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### gamma_ratio

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

**Call:**

```rust,ignore
pub fn gamma_ratio<T: Float>(a: T, b: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | None | First shape or gamma argument | Finite; a > 0 |
| `b` | `T` | None | Second shape or gamma argument | Finite; b > 0 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The value of gamma(a) / gamma(b).

**Errors:**

- `InvalidInput`: `a`, `b` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.

**Example:**

```rust
use ricemath_special::{Error, gamma_ratio};
fn main() -> Result<(), Error> {
    println!("{}", gamma_ratio(200.5_f64, 200.0)?);
    Ok(())
}
```

```output
14.133299559727927
```

**Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### pochhammer

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

**Call:**

```rust,ignore
pub fn pochhammer<T: Float>(x: T, n: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite; x > 0 |
| `n` | `T` | None | Number of factors, extended to real values | Finite; n >= 0 (need not be whole) |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The value of gamma(x + n) / gamma(x).

**Errors:**

- `InvalidInput`: `x`, `n` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.

**Example:**

```rust
use ricemath_special::{Error, pochhammer};
fn main() -> Result<(), Error> {
    println!("{}", pochhammer(4.5_f64, 0.5)?);
    Ok(())
}
```

```output
2.06332190554608
```

**Method:** It uses the gamma ratio method.

### erf

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

**Call:**

```rust,ignore
pub fn erf<T: Float>(x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite |

**Result:** `Result<T, Error>`. On success, `T` has no unit. A value from -1 to 1. It is 0 at `x = 0`.

**Errors:**

- `InvalidInput`: `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, erf};
fn main() -> Result<(), Error> {
    println!("{}", erf(0.5_f64)?);
    Ok(())
}
```

```output
0.5204998778130465
```

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### erfc

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

**Call:**

```rust,ignore
pub fn erfc<T: Float>(x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite |

**Result:** `Result<T, Error>`. On success, `T` has no unit. A value from 0 to 2.

**Errors:**

- `InvalidInput`: `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, erfc};
fn main() -> Result<(), Error> {
    println!("{}", erfc(5.0_f64)?);
    Ok(())
}
```

```output
0.0000000000015374597944280345
```

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### erfcx

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

**Call:**

```rust,ignore
pub fn erfcx<T: Float>(x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite |

**Result:** `Result<T, Error>`. On success, `T` has no unit. A positive value. It is 1 at `x = 0`.

**Errors:**

- `InvalidInput`: `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, erfcx};
fn main() -> Result<(), Error> {
    println!("{}", erfcx(30.0_f64)?);
    Ok(())
}
```

```output
0.01879588886141675
```

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### dawson

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

**Call:**

```rust,ignore
pub fn dawson<T: Float>(x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.

**Errors:**

- `InvalidInput`: `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.

**Example:**

```rust
use ricemath_special::{Error, dawson};
fn main() -> Result<(), Error> {
    println!("{}", dawson(0.5_f64)?);
    Ok(())
}
```

```output
0.4244363835020223
```

**Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### erf_inv

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

**Call:**

```rust,ignore
pub fn erf_inv<T: Float>(p: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | None | Value of erf to invert | Finite; -1 <= p <= 1 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The `x` with `erf(x) = p`.

**Errors:**

- `InvalidInput`: `p` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: p = -1 or p = 1 has an infinite inverse; an intermediate value or result can also exceed the finite range. Choose a chance with a finite limit; use `f64` for a larger range.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, erf_inv};
fn main() -> Result<(), Error> {
    println!("{}", erf_inv(0.95_f64)?);
    Ok(())
}
```

```output
1.3859038243496775
```

**Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### erfc_inv

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

**Call:**

```rust,ignore
pub fn erfc_inv<T: Float>(q: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` | None | Value of erfc to invert | Finite; 0 <= q <= 2 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The `x` with `erfc(x) = q`.

**Errors:**

- `InvalidInput`: `q` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: q = 0 or q = 2 has an infinite inverse; an intermediate value or result can also exceed the finite range. Choose a chance with a finite limit; use `f64` for a larger range.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, erfc_inv};
fn main() -> Result<(), Error> {
    println!("{}", erfc_inv(0.01_f64)?);
    Ok(())
}
```

```output
1.8213863677184499
```

**Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### gamma_p

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

**Call:**

```rust,ignore
pub fn gamma_p<T: Float>(a: T, x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | None | First shape or gamma argument | Finite; a > 0 |
| `x` | `T` | None | Upper integration limit; unit-scale gamma coordinate | Finite; x >= 0 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. A value from 0 to 1 (the regularized lower incomplete gamma function).

**Errors:**

- `InvalidInput`: `a`, `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, gamma_p};
fn main() -> Result<(), Error> {
    println!("{}", gamma_p(2.0_f64, 3.0)?);
    Ok(())
}
```

```output
0.8008517265285443
```

**Method:** A power series for small `x` and a continued fraction for large `x`.

### gamma_q

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

**Call:**

```rust,ignore
pub fn gamma_q<T: Float>(a: T, x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | None | First shape or gamma argument | Finite; a > 0 |
| `x` | `T` | None | Lower integration limit; unit-scale gamma coordinate | Finite; x >= 0 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. A value from 0 to 1. It is `1 - gamma_p(a, x)`.

**Errors:**

- `InvalidInput`: `a`, `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, gamma_q};
fn main() -> Result<(), Error> {
    println!("{}", gamma_q(2.0_f64, 3.0)?);
    Ok(())
}
```

```output
0.1991482734714557
```

**Method:** A power series for small `x` and a continued fraction for large `x`.

### gamma_p_inv

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

**Call:**

```rust,ignore
pub fn gamma_p_inv<T: Float>(a: T, p: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | None | First shape or gamma argument | Finite; a > 0 |
| `p` | `T` | None | Lower-tail chance | Finite; 0 <= p <= 1 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.

**Errors:**

- `InvalidInput`: `a`, `p` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: p = 1 has an infinite inverse; an intermediate value or result can also exceed the finite range. Choose a chance with a finite limit; use `f64` for a larger range.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, gamma_p_inv};
fn main() -> Result<(), Error> {
    println!("{}", gamma_p_inv(2.0_f64, 0.95)?);
    Ok(())
}
```

```output
4.743864518390577
```

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

### gamma_q_inv

**In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

**Call:**

```rust,ignore
pub fn gamma_q_inv<T: Float>(a: T, q: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | None | First shape or gamma argument | Finite; a > 0 |
| `q` | `T` | None | Upper-tail chance | Finite; 0 <= q <= 1 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.

**Errors:**

- `InvalidInput`: `a`, `q` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: q = 0 has an infinite inverse; an intermediate value or result can also exceed the finite range. Choose a chance with a finite limit; use `f64` for a larger range.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, gamma_q_inv};
fn main() -> Result<(), Error> {
    println!("{}", gamma_q_inv(2.0_f64, 0.05)?);
    Ok(())
}
```

```output
4.743864518390578
```

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

### beta_inc

**In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

**Call:**

```rust,ignore
pub fn beta_inc<T: Float>(a: T, b: T, x: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | None | First shape or gamma argument | Finite; a > 0 |
| `b` | `T` | None | Second shape or gamma argument | Finite; b > 0 |
| `x` | `T` | None | Upper limit in the beta distribution | Finite; 0 <= x <= 1 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.

**Errors:**

- `InvalidInput`: `a`, `b`, `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, beta_inc};
fn main() -> Result<(), Error> {
    println!("{}", beta_inc(2.0_f64, 5.0, 0.4)?);
    Ok(())
}
```

```output
0.76672
```

**Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### beta_inc_inv

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

**Call:**

```rust,ignore
pub fn beta_inc_inv<T: Float>(a: T, b: T, p: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | None | First shape or gamma argument | Finite; a > 0 |
| `b` | `T` | None | Second shape or gamma argument | Finite; b > 0 |
| `p` | `T` | None | Lower-tail chance | Finite; 0 <= p <= 1 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.

**Errors:**

- `InvalidInput`: `a`, `b`, `p` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, beta_inc_inv};
fn main() -> Result<(), Error> {
    println!("{}", beta_inc_inv(2.0_f64, 5.0, 0.95)?);
    Ok(())
}
```

```output
0.5818034092520259
```

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

### erfi

**In plain words:** Gives the imaginary error function for a real input. The result is real. Use it for integrals with a positive squared exponent.

**Call:**

```rust,ignore
pub fn erfi<T: Float>(x: T) -> Result<T, Error>
```

Import: `use ricemath_special::erfcx::erfi;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite |

**Result:** `Result<T, Error>`. On success, `T` has no unit. 2 exp(x²) dawson(x) / sqrt(pi).

**Errors:**

- `InvalidInput`: `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.

**Example:**

```rust
use ricemath_special::{Error, erfcx::erfi};
fn main() -> Result<(), Error> {
    println!("{}", erfi(0.5_f64)?);
    Ok(())
}
```

```output
0.614952094696511
```

**Method:** Dawson’s integral and a split exponential calculate the value.

### ln_erfc

**In plain words:** Gives the natural logarithm of erfc. Use it when the small tail is too small to store directly.

**Call:**

```rust,ignore
pub fn ln_erfc<T: Float>(x: T) -> Result<T, Error>
```

Import: `use ricemath_special::erfcx::ln_erfc;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite |

**Result:** `Result<T, Error>`. On success, `T` has no unit. ln(erfc(x)).

**Errors:**

- `InvalidInput`: `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: Positive infinity or a result outside the finite range has no finite logarithm. Use a finite x with a representable logarithm.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, erfcx::ln_erfc};
fn main() -> Result<(), Error> {
    println!("{}", ln_erfc(40.0_f64)?);
    Ok(())
}
```

```output
-1604.2615566532736
```

**Method:** Logarithms of erf or erfcx avoid tail underflow.

### normal_cdf

**In plain words:** Gives the chance that a standard normal random value is at most x. A standard normal distribution has mean 0 and variance 1.

**Call:**

```rust,ignore
pub fn normal_cdf<T: Float>(x: T) -> Result<T, Error>
```

Import: `use ricemath_special::erfcx::normal_cdf;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The lower-tail chance from 0 to 1.

**Errors:**

- `InvalidInput`: `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, erfcx::normal_cdf};
fn main() -> Result<(), Error> {
    println!("{}", normal_cdf(1.96_f64)?);
    Ok(())
}
```

```output
0.9750021048517796
```

**Method:** The formula erfc(-x / sqrt(2)) / 2 calculates the lower tail.

### ln_normal_cdf

**In plain words:** Gives the natural logarithm of the standard normal lower-tail chance. Use it for very small chances.

**Call:**

```rust,ignore
pub fn ln_normal_cdf<T: Float>(x: T) -> Result<T, Error>
```

Import: `use ricemath_special::erfcx::ln_normal_cdf;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite |

**Result:** `Result<T, Error>`. On success, `T` has no unit. ln(P(Z <= x)) for a standard normal value Z.

**Errors:**

- `InvalidInput`: `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, erfcx::ln_normal_cdf};
fn main() -> Result<(), Error> {
    println!("{}", ln_normal_cdf(-40.0_f64)?);
    Ok(())
}
```

```output
-804.6084420137536
```

**Method:** The formula ln_erfc(-x / sqrt(2)) - ln(2) avoids tail underflow.

### binomial

**In plain words:** Gives a binomial coefficient. For whole numbers, it counts the ways to choose k items from n items.

**Call:**

```rust,ignore
pub fn binomial<T: Float>(n: T, k: T) -> Result<T, Error>
```

Import: `use ricemath_special::gamma_ratio::binomial;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `T` | None | Total number of items, extended to real values | Finite; n > -1, k > -1, n - k > -1 |
| `k` | `T` | None | Number selected | Finite; n > -1, k > -1, n - k > -1 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The real coefficient C(n, k); k = 0 or k = n gives 1.

**Errors:**

- `InvalidInput`: `n`, `k` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.

**Example:**

```rust
use ricemath_special::{Error, gamma_ratio::binomial};
fn main() -> Result<(), Error> {
    println!("{}", binomial(20.0_f64, 5.0)?);
    Ok(())
}
```

```output
15504
```

**Method:** The beta function calculates 1 / ((n + 1) B(n - k + 1, k + 1)).

### ln_binomial

**In plain words:** Gives the natural logarithm of a binomial coefficient. Use it when the coefficient is too large to store.

**Call:**

```rust,ignore
pub fn ln_binomial<T: Float>(n: T, k: T) -> Result<T, Error>
```

Import: `use ricemath_special::gamma_ratio::ln_binomial;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `T` | None | Total number of items, extended to real values | Finite; n > -1, k > -1, n - k > -1 |
| `k` | `T` | None | Number selected | Finite; n > -1, k > -1, n - k > -1 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. ln(C(n, k)); k = 0 or k = n gives 0.

**Errors:**

- `InvalidInput`: `n`, `k` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.

**Example:**

```rust
use ricemath_special::{Error, gamma_ratio::ln_binomial};
fn main() -> Result<(), Error> {
    println!("{}", ln_binomial(1000.0_f64, 100.0)?);
    Ok(())
}
```

```output
321.9132874332646
```

**Method:** Log beta calculates -ln(n + 1) - ln B(n - k + 1, k + 1).

### ln_pochhammer

**In plain words:** Gives the natural logarithm of a rising factorial. Use it when the rising product is too large to store.

**Call:**

```rust,ignore
pub fn ln_pochhammer<T: Float>(x: T, n: T) -> Result<T, Error>
```

Import: `use ricemath_special::gamma_ratio::ln_pochhammer;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite; x > 0 |
| `n` | `T` | None | Number of factors, extended to real values | Finite; n >= 0 (need not be whole) |

**Result:** `Result<T, Error>`. On success, `T` has no unit. ln(Gamma(x + n) / Gamma(x)); n = 0 gives 0.

**Errors:**

- `InvalidInput`: `x`, `n` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.

**Example:**

```rust
use ricemath_special::{Error, gamma_ratio::ln_pochhammer};
fn main() -> Result<(), Error> {
    println!("{}", ln_pochhammer(100.0_f64, 20.0)?);
    Ok(())
}
```

```output
93.89069086892071
```

**Method:** A recurrence and a log-gamma difference preserve the increment n.

### beta_inc_c

**In plain words:** Gives the chance that a beta-distributed random value is above x. Use it to keep a small upper tail with full accuracy.

**Call:**

```rust,ignore
pub fn beta_inc_c<T: Float>(a: T, b: T, x: T) -> Result<T, Error>
```

Import: `use ricemath_special::incomplete_beta::beta_inc_c;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | None | First shape or gamma argument | Finite; a > 0 |
| `b` | `T` | None | Second shape or gamma argument | Finite; b > 0 |
| `x` | `T` | None | Lower limit in the beta distribution | Finite; 0 <= x <= 1 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. 1 - I_x(a, b), from 0 to 1; x = 0 gives 1 and x = 1 gives 0.

**Errors:**

- `InvalidInput`: `a`, `b`, `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, incomplete_beta::beta_inc_c};
fn main() -> Result<(), Error> {
    println!("{}", beta_inc_c(2.0_f64, 5.0, 0.9)?);
    Ok(())
}
```

```output
0.00005500000000000001
```

**Method:** A continued fraction and symmetry calculate the upper tail directly.

### student_t_cdf

**In plain words:** Gives the chance that a Student t random value is at most t. Use it for tests of a mean with an estimated spread.

**Call:**

```rust,ignore
pub fn student_t_cdf<T: Float>(df: T, t: T) -> Result<T, Error>
```

Import: `use ricemath_special::incomplete_beta::student_t_cdf;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `df` | `T` | None | Degrees of freedom | Finite; df > 0 |
| `t` | `T` | None | Student t value | Finite |

**Result:** `Result<T, Error>`. On success, `T` has no unit. P(T <= t), from 0 to 1.

**Errors:**

- `InvalidInput`: `df`, `t` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, incomplete_beta::student_t_cdf};
fn main() -> Result<(), Error> {
    println!("{}", student_t_cdf(10.0_f64, 2.0)?);
    Ok(())
}
```

```output
0.9633059826146299
```

**Method:** The incomplete beta function calculates the smaller tail.

### f_cdf

**In plain words:** Gives the chance that an F-distributed random value is at most x. Use it to compare estimates of variance.

**Call:**

```rust,ignore
pub fn f_cdf<T: Float>(d1: T, d2: T, x: T) -> Result<T, Error>
```

Import: `use ricemath_special::incomplete_beta::f_cdf;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `T` | None | Numerator degrees of freedom | Finite; d1 > 0 |
| `d2` | `T` | None | Denominator degrees of freedom | Finite; d2 > 0 |
| `x` | `T` | None | Function argument | Finite; x >= 0 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. P(F <= x), from 0 to 1.

**Errors:**

- `InvalidInput`: `d1`, `d2`, `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, incomplete_beta::f_cdf};
fn main() -> Result<(), Error> {
    println!("{}", f_cdf(5.0_f64, 10.0, 2.0)?);
    Ok(())
}
```

```output
0.8358050491002613
```

**Method:** The incomplete beta function uses a coordinate away from 1.

### f_sf

**In plain words:** Gives the chance that an F-distributed random value is above x. Use it for a small upper-tail chance.

**Call:**

```rust,ignore
pub fn f_sf<T: Float>(d1: T, d2: T, x: T) -> Result<T, Error>
```

Import: `use ricemath_special::incomplete_beta::f_sf;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `T` | None | Numerator degrees of freedom | Finite; d1 > 0 |
| `d2` | `T` | None | Denominator degrees of freedom | Finite; d2 > 0 |
| `x` | `T` | None | Function argument | Finite; x >= 0 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. P(F > x), from 0 to 1.

**Errors:**

- `InvalidInput`: `d1`, `d2`, `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, incomplete_beta::f_sf};
fn main() -> Result<(), Error> {
    println!("{}", f_sf(5.0_f64, 10.0, 2.0)?);
    Ok(())
}
```

```output
0.16419495089973865
```

**Method:** The incomplete beta function calculates the upper tail directly.

### binomial_cdf

**In plain words:** Gives the chance of at most k successes in n independent trials. Each trial has the same chance p of success.

**Call:**

```rust,ignore
pub fn binomial_cdf<T: Float>(k: T, n: T, p: T) -> Result<T, Error>
```

Import: `use ricemath_special::incomplete_beta::binomial_cdf;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `T` | None | Number selected | Finite whole number |
| `n` | `T` | None | Number of independent trials | Finite whole number >= 0 |
| `p` | `T` | None | Lower-tail chance | Finite; 0 <= p <= 1 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. P(X <= k), from 0 to 1; k below 0 gives 0 and k at least n gives 1.

**Errors:**

- `InvalidInput`: `k`, `n`, `p` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, incomplete_beta::binomial_cdf};
fn main() -> Result<(), Error> {
    println!("{}", binomial_cdf(3.0_f64, 10.0, 0.5)?);
    Ok(())
}
```

```output
0.17187500000000056
```

**Method:** The complementary incomplete beta function calculates the cumulative chance.

### polygamma

**In plain words:** Gives higher rates of change of digamma. Use the order to select the derivative.

**Call:**

```rust,ignore
pub fn polygamma<T: Float>(n: u32, x: T) -> Result<T, Error>
```

Import: `use ricemath_special::polygamma::polygamma;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32` | None | Derivative order | 0 to 64 |
| `x` | `T` | None | Function argument | Finite; exclude 0 and negative whole numbers; x > 0 for n >= 2 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The order n derivative of digamma.

**Errors:**

- `InvalidInput`: `n`, `x` has an invalid order (n > 64), non-finite x, or a negative non-whole x for n >= 2. Use n <= 64 and x > 0 for higher orders. Checks follow signature order.
- `NoValue`: The argument is a pole or the result exceeds the finite range of the type. Move x away from zero and negative whole numbers. Use `f64` or a logarithmic form for a large result.

**Example:**

```rust
use ricemath_special::{Error, polygamma::polygamma};
fn main() -> Result<(), Error> {
    println!("{}", polygamma(2, 1.0_f64)?);
    Ok(())
}
```

```output
-2.404113806319188
```

**Method:** A recurrence and an asymptotic series calculate the derivative.

### hurwitz_zeta

**In plain words:** Adds inverse powers of numbers that start at q. Use it for a power sum with a shifted start.

**Call:**

```rust,ignore
pub fn hurwitz_zeta<T: Float>(s: T, q: T) -> Result<T, Error>
```

Import: `use ricemath_special::polygamma::hurwitz_zeta;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `T` | None | Power exponent | Finite; s > 1 |
| `q` | `T` | None | Start of the power sum | Finite; q > 0 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The sum of (q + k)^(-s) for whole k from zero onward.

**Errors:**

- `InvalidInput`: `s`, `q` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.

**Example:**

```rust
use ricemath_special::{Error, polygamma::hurwitz_zeta};
fn main() -> Result<(), Error> {
    println!("{}", hurwitz_zeta(2.0_f64, 1.5)?);
    Ok(())
}
```

```output
0.9348022005446791
```

**Method:** Euler-Maclaurin summation adds correction terms to a finite sum.

### zeta

**In plain words:** Gives the Riemann zeta function. For s above 1, it adds the inverse s powers of the positive whole numbers.

**Call:**

```rust,ignore
pub fn zeta<T: Float>(s: T) -> Result<T, Error>
```

Import: `use ricemath_special::polygamma::zeta;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `T` | None | Power exponent | Finite |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The Riemann zeta value at s, including its extension to s below 1.

**Errors:**

- `InvalidInput`: `s` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: s = 1 is a pole, or the result overflows. Use s other than 1; use `f64` for a larger range.

**Example:**

```rust
use ricemath_special::{Error, polygamma::zeta};
fn main() -> Result<(), Error> {
    println!("{}", zeta(2.0_f64)?);
    Ok(())
}
```

```output
1.6449340668482264
```

**Method:** Euler-Maclaurin summation and reflection calculate the value.

### zetac

**In plain words:** Gives zeta(s) minus 1. Use it to keep the small remainder when zeta is close to 1.

**Call:**

```rust,ignore
pub fn zetac<T: Float>(s: T) -> Result<T, Error>
```

Import: `use ricemath_special::polygamma::zetac;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `T` | None | Power exponent | Finite |

**Result:** `Result<T, Error>`. On success, `T` has no unit. zeta(s) - 1.

**Errors:**

- `InvalidInput`: `s` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: s = 1 is a pole, or the result overflows. Use s other than 1; use `f64` for a larger range.

**Example:**

```rust
use ricemath_special::{Error, polygamma::zetac};
fn main() -> Result<(), Error> {
    println!("{}", zetac(20.0_f64)?);
    Ok(())
}
```

```output
0.000000953962033872796
```

**Method:** The power sum starts at 2 for s at least 2, to avoid subtraction.

### dilog

**In plain words:** Gives the real dilogarithm. It adds x^k divided by k squared for whole k from 1 onward when the series converges.

**Call:**

```rust,ignore
pub fn dilog<T: Float>(x: T) -> Result<T, Error>
```

Import: `use ricemath_special::polygamma::dilog;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite; x <= 1 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The real value Li_2(x).

**Errors:**

- `InvalidInput`: `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.

**Example:**

```rust
use ricemath_special::{Error, polygamma::dilog};
fn main() -> Result<(), Error> {
    println!("{}", dilog(0.5_f64)?);
    Ok(())
}
```

```output
0.5822405264650125
```

**Method:** Functional identities reduce x to a range where a power series converges.

### dirichlet_eta

**In plain words:** Gives the alternating form of the zeta power sum. Successive terms have opposite signs.

**Call:**

```rust,ignore
pub fn dirichlet_eta<T: Float>(s: T) -> Result<T, Error>
```

Import: `use ricemath_special::polygamma::dirichlet_eta;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `T` | None | Power exponent | Finite |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The Dirichlet eta value (1 - 2^(1-s)) zeta(s), with ln(2) at s = 1.

**Errors:**

- `InvalidInput`: `s` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: The result or an intermediate value exceeds the finite range of the type. Use `f64` or a logarithmic form if available; otherwise choose arguments with a representable result.

**Example:**

```rust
use ricemath_special::{Error, polygamma::dirichlet_eta};
fn main() -> Result<(), Error> {
    println!("{}", dirichlet_eta(2.0_f64)?);
    Ok(())
}
```

```output
0.8224670334241132
```

**Method:** The zeta function and exp_m1 preserve the factor near s = 1.

### expint_en

**In plain words:** Gives an exponential integral of whole-number order n. Use it for a decaying exponential divided by a power.

**Call:**

```rust,ignore
pub fn expint_en<T: Float>(n: u32, x: T) -> Result<T, Error>
```

Import: `use ricemath_special::incomplete_gamma::expint_en;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32` | None | Integral order | 0 to 1000 |
| `x` | `T` | None | Function argument | Finite; x >= 0 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. E_n(x) = integral from 1 to infinity of exp(-x t) / t^n dt; at x = 0 and n >= 2 it is 1/(n - 1).

**Errors:**

- `InvalidInput`: `n`, `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: x = 0 is a pole when n <= 1, or the result overflows. Use x > 0 at a pole; use `f64` for a larger range.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, incomplete_gamma::expint_en};
fn main() -> Result<(), Error> {
    println!("{}", expint_en(3, 2.0_f64)?);
    Ok(())
}
```

```output
0.03013337979781586
```

**Method:** A series for x at most 1 and a continued fraction otherwise calculate the integral.

### expint_e1

**In plain words:** Gives the order-one exponential integral. Use it to integrate exp(-t) / t from a positive limit to infinity.

**Call:**

```rust,ignore
pub fn expint_e1<T: Float>(x: T) -> Result<T, Error>
```

Import: `use ricemath_special::incomplete_gamma::expint_e1;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | None | Function argument | Finite; x >= 0 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. E_1(x) = integral from x to infinity of exp(-t) / t dt.

**Errors:**

- `InvalidInput`: `x` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: x = 0 is a pole, or the result overflows. Use x > 0 at a pole; use `f64` for a larger range.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, incomplete_gamma::expint_e1};
fn main() -> Result<(), Error> {
    println!("{}", expint_e1(2.0_f64)?);
    Ok(())
}
```

```output
0.04890051070806105
```

**Method:** The exponential integral method uses order n = 1.

### normal_quantile

**In plain words:** Finds the standard normal limit with lower-tail chance p. Use it to turn a chance into a limit.

**Call:**

```rust,ignore
pub fn normal_quantile<T: Float>(p: T) -> Result<T, Error>
```

Import: `use ricemath_special::erf_inv::normal_quantile;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | None | Lower-tail chance | Finite; 0 <= p <= 1 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The x with P(Z <= x) = p for a standard normal value Z.

**Errors:**

- `InvalidInput`: `p` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: p = 0 or p = 1 has an infinite inverse; an intermediate value or result can also exceed the finite range. Choose a chance with a finite limit; use `f64` for a larger range.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, erf_inv::normal_quantile};
fn main() -> Result<(), Error> {
    println!("{}", normal_quantile(0.975_f64)?);
    Ok(())
}
```

```output
1.9599639845400538
```

**Method:** Inverse error functions calculate the limit.

### normal_quantile_upper

**In plain words:** Finds the standard normal limit with upper-tail chance q. Use it when you know the small upper tail directly.

**Call:**

```rust,ignore
pub fn normal_quantile_upper<T: Float>(q: T) -> Result<T, Error>
```

Import: `use ricemath_special::erf_inv::normal_quantile_upper;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` | None | Upper-tail chance | Finite; 0 <= q <= 1 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The x with P(Z > x) = q for a standard normal value Z.

**Errors:**

- `InvalidInput`: `q` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: q = 0 or q = 1 has an infinite inverse; an intermediate value or result can also exceed the finite range. Choose a chance with a finite limit; use `f64` for a larger range.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, erf_inv::normal_quantile_upper};
fn main() -> Result<(), Error> {
    println!("{}", normal_quantile_upper(0.025_f64)?);
    Ok(())
}
```

```output
1.9599639845400547
```

**Method:** Symmetry and the normal lower-tail inverse calculate the limit.

### ln_normal_quantile

**In plain words:** Finds a standard normal limit from the natural logarithm of its lower-tail chance. Use it when the chance is too small to store.

**Call:**

```rust,ignore
pub fn ln_normal_quantile<T: Float>(ln_p: T) -> Result<T, Error>
```

Import: `use ricemath_special::erf_inv::ln_normal_quantile;`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ln_p` | `T` | None | Natural logarithm of a lower-tail chance | Finite; ln_p <= 0 |

**Result:** `Result<T, Error>`. On success, `T` has no unit. The x with ln(P(Z <= x)) = ln_p.

**Errors:**

- `InvalidInput`: `ln_p` fails an input limit above. Supply finite values in the stated ranges. Checks follow signature order.
- `NoValue`: ln_p = 0 has an infinite inverse; an intermediate value or result can also exceed the finite range. Choose a chance with a finite limit; use `f64` for a larger range.
- `NoConvergence`: a series, continued fraction or solver reaches its step limit. Try arguments farther from an extreme tail; report the inputs if the error persists.

**Example:**

```rust
use ricemath_special::{Error, erf_inv::ln_normal_quantile};
fn main() -> Result<(), Error> {
    println!("{}", ln_normal_quantile(-1000.0_f64)?);
    Ok(())
}
```

```output
-44.61574773196941
```

**Method:** Inverse error functions or a bracketed Newton solver use the logarithmic tail.

## Errors

All arguments must be finite. There is one exception: `ln_erfc(+infinity)` returns `NoValue`, because the logarithm is minus infinity.
Other non-finite inputs to `ln_erfc` return `InvalidInput`.
The [Error fields](#gamma) tell you which input failed or why no value was available.
Correct invalid arguments before you retry. A pole is zero or a negative whole number for the gamma family.
The inverse error functions have no finite result at their endpoints.
The incomplete gamma inverses have no finite result at `gamma_p_inv(a, 1)` and `gamma_q_inv(a, 0)`.
The incomplete beta function and its inverse return zero or one at their endpoints.
Underflow means that a number is too small to store. It rounds, possibly to zero, without an error.
See the [error contract](https://github.com/ricemath/ricemath-special/blob/main/src/error.rs) and [function specifications](https://github.com/ricemath/ricemath-special/blob/main/spec/).

## Number types

The sealed `Float` trait supports `f32` and `f64` only. Users cannot implement this trait for other types.
Use a suffix such as `4.5_f64` or `4.5_f32` to select the type.
The type sets the precision and the largest finite result.
In `f32`, each forward function computes in `f32` arithmetic. It converts constants with `from_f64`.
It does not compute a forward result in `f64` and then round.
The incomplete gamma inverses are an exception: they use `f64` during the root search and then round to the input type.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json) covers 21 root functions.
It has 4,057 cases for `f64` (319 expected errors) and 3,139 cases for `f32` (350 expected errors).
Results were compared with mpmath at 60 or more decimal digits.
A different formula or identity cross-checks those reference values.
A further comparison uses scipy.special in float64 where its values agree with the reference within the comparison limit.
Tests also check identities and whether values rise or fall as expected.
The largest measured error is 18.44 for `beta_inc_inv` in `f32`, in units of `eps * scale`.
Here `eps` is the number type's relative spacing near 1.
The scale includes the result size and its sensitivity to changes in the inputs.
This measure is not a count of the gaps between adjacent floating-point numbers (an ulp bound).
The report's `worst` field uses this measure.
These are measured cases, not guarantees over the full domain.
The additional functions in submodules are outside this report's 21-function scope.

## Sources

The code is written from mathematical definitions. It uses Stirling series, reflection formulas,
recurrences, power series and continued fractions. An asymptotic series gives an approximation for large inputs.
A recurrence relates values at nearby inputs. A reflection formula relates positive and negative inputs.
Inverse functions use a bracket, a pair of limits that holds the answer, and Newton steps.
A step that leaves the bracket uses bisection, which halves the bracket.
The reference calculations use mpmath 1.3.0, numpy 2.3.5 and scipy.special 1.16.3.
No handbook text or upstream library code was read or copied for the original methods.
The [source and citation record](https://github.com/ricemath/ricemath-special/blob/main/PROVENANCE.md) gives licences, use and reading status.
The scipy `xsf` code and Boost.Math tables supply no code or test tables here.
See the [provenance statement](https://github.com/ricemath/ricemath-special/blob/main/NOTICE).

## Release notes

### 0.1.1 (2026-12-08)

- The Rust crate `ricemath-special` is on crates.io.

### 0.1.0 (2026-12-08)

- First Rust release with 21 functions for `f32` and `f64`: the gamma family, beta and gamma ratios,
  error functions and their inverses, and regularized incomplete gamma and beta with their inverses.
- Each function checks inputs and returns a `Result` with an `Error`.
- The crate works without the standard library. It allocates no memory and forbids `unsafe` code.
- Results have the same bits on every platform through `libm`.
- A validation report gives the largest measured error for each function.

See the full [changelog](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.md).

## Help

Report a problem or ask for help on the [issues page](https://github.com/ricemath/ricemath-special/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
