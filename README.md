# ricemath-special

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb)

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.
The library needs no other package. It allocates no memory and it works without the standard library.

- `no_std`: the crate works without the standard library.
- No allocation: the crate allocates no memory.
- No unsafe code: the crate forbids `unsafe`.
- `f32` and `f64`: each function accepts both float types.
- Same bits on every platform: transcendental operations use `libm`.

**Words to know:**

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
- **Invalid input:** an input that the function does not accept, for example NaN (not a number) or a value out of range.

## Install

Run this command in your project:

```sh
cargo add ricemath-special
```

Or add this line to the `[dependencies]` section of `Cargo.toml`:

```toml
ricemath-special = "0.1"
```

- Versions: the crate needs Rust 1.85 or newer (edition 2024). The newest release is 0.1.2 on crates.io.
- Platforms: the crate has no code that depends on the platform. It uses `libm` for all transcendental math, so results are the same on every platform.
- Features: the default feature is `std`. For `no_std`, set `default-features = false` on the dependency.
- Import: `use ricemath_special::{gamma, erf};` (the crate name has an underscore in code).

The same library is also available in other languages. Use the Languages line at the top of this page.

- Python: `pip install pyrmathspecial` (PyPI, release 0.1.1).
- JavaScript: `npm install @ricemath/special` (npm, release 0.1.1).
- Go: `go get ricemath.com/special@v0.1.2` (proxy.golang.org). To build from a checkout of the repository, the steps are in [docs/go.md](https://github.com/ricemath/ricemath-special/blob/main/docs/go.md).
- Ada: `alr with ricemath_special` (Alire, when the crate is in the index). Or build it from a checkout; the steps are in [docs/ada.md](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md).
- C, MATLAB and Octave, Excel: they are in the repository and in no package registry. Build them from a checkout; see [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md).
- Perl: install with `cpanm Math::RiceMath::Special`. See [Perl install details](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md). For source builds, [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md), [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) and [Excel XLL](https://github.com/ricemath/ricemath-special/blob/main/docs/excel-xll.md).

## Quick start

This program gets a result. Run it in a new binary crate that depends on `ricemath-special`.

```rust
use ricemath_special::{Error, gamma, ln_gamma};
fn main() -> Result<(), Error> {
    let value = gamma(4.5_f64)?;
    let log_value = ln_gamma(4.5_f64)?;
    println!("gamma(4.5) = {value}");
    println!("ln gamma(4.5) = {log_value}");
    Ok(())
}
```

```text
gamma(4.5) = 11.63172839656745
ln gamma(4.5) = 2.4537365708424423
```

This program shows an error. Gamma has a pole at 0, so the call returns `Error::NoValue`.

```rust
use ricemath_special::{Error, gamma};
fn main() {
    match gamma(0.0_f64) {
        Ok(value) => println!("gamma(0) = {value}"),
        Err(Error::NoValue { reason }) => {
            println!("no value: {reason}");
        }
        Err(error) => println!("other error: {error}"),
    }
}
```

```text
no value: the argument is a pole of the function
```

## Functions

All inputs and outputs are dimensionless. Convert physical quantities to dimensionless arguments before you call a function.
Each function returns `Result<T, Error>` for `T: Float`, where `T` is `f32` or `f64`.
In `f32`, each function computes in `f32` arithmetic. It converts its constants with `from_f64`. It does not compute in `f64` and then round.
Use a suffix such as `4.5_f64` or `4.5_f32` to select the type.
Each example below is a function body. Put it in a function that returns `Result<(), ricemath_special::Error>`, as the Quick start shows.

Guides with more examples:

- [Compute gamma, log gamma, digamma and trigamma](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/compute-gamma-and-derivatives.md).
- [Compute beta, gamma ratios and rising factorials (Pochhammer symbols)](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/compute-beta-and-gamma-ratios.md).
- [Compute error functions, their inverses and Dawson's integral](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/compute-error-functions-and-inverses.md).
- [Compute regularized incomplete gamma functions and their inverses](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/compute-incomplete-gamma-and-inverses.md).
- [Compute regularized incomplete beta and its inverse](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/compute-incomplete-beta-and-inverse.md).

- [`beta`](#beta): returns Beta function B(a, b); inputs a > 0, b > 0. Gamma products and Stirling series.
- [`ln_beta`](#ln_beta): returns Natural logarithm ln B(a, b); inputs a > 0, b > 0. Gamma differences avoid forming B.
- [`beta_inc_inv`](#beta_inc_inv): returns x such that I_x(a, b) = p; inputs a > 0, b > 0, p in [0, 1]. Bracketed Newton steps on the smaller tail.
- [`erf`](#erf): returns Error function erf(x); inputs Real x. Taylor series and continued fraction.
- [`erfc`](#erfc): returns Complementary error function 1 - erf(x); inputs Real x. Calculates the positive tail directly.
- [`erf_inv`](#erf_inv): returns x such that erf(x) = p; inputs p in [-1, 1]. No finite value at either endpoint.
- [`erfc_inv`](#erfc_inv): returns x such that erfc(x) = q; inputs q in [0, 2]. No finite value at either endpoint.
- [`erfcx`](#erfcx): returns Scaled complement exp(x²) erfc(x); inputs Real x. Continued fraction; negative x can overflow.
- [`dawson`](#dawson): returns Dawson's integral exp(-x²) integral_0^x exp(t²) dt; inputs Real x. Positive-term series and asymptotic expansion.
- [`gamma`](#gamma): returns Gamma function Gamma(x); inputs Real x except poles. Stirling series, recurrence and reflection.
- [`gamma_sign`](#gamma_sign): returns Sign of Gamma(x), +1 or -1; inputs Real x except poles. Returns the sign in the input float type.
- [`ln_gamma`](#ln_gamma): returns Natural logarithm ln(abs(Gamma(x))); inputs Real x except poles. Use with gamma_sign for negative Gamma.
- [`gamma_p_inv`](#gamma_p_inv): returns x such that P(a, x) = p; inputs a > 0, p in [0, 1]. p = 0 gives 0; p = 1 has no finite value.
- [`gamma_q_inv`](#gamma_q_inv): returns x such that Q(a, x) = q; inputs a > 0, q in [0, 1]. q = 1 gives 0; q = 0 has no finite value.
- [`gamma_ratio`](#gamma_ratio): returns Gamma(a) / Gamma(b); inputs a > 0, b > 0. Avoids overflow of the separate gamma values.
- [`pochhammer`](#pochhammer): returns Rising factorial (x)_n = Gamma(x+n) / Gamma(x); inputs x > 0, real n >= 0. Uses gamma ratios; n can be a non-integer.
- [`beta_inc`](#beta_inc): returns Regularized incomplete beta I_x(a, b); inputs a > 0, b > 0, x in [0, 1]. Continued fraction with symmetry.
- [`gamma_p`](#gamma_p): returns Lower regularized incomplete gamma P(a, x); inputs a > 0, x >= 0. Power series or complement of Q.
- [`gamma_q`](#gamma_q): returns Upper regularized incomplete gamma Q(a, x); inputs a > 0, x >= 0. Legendre continued fraction or small-a series.
- [`digamma`](#digamma): returns psi(x), derivative of ln(abs(Gamma(x))); inputs Real x except poles. Shifted asymptotic series and reflection.
- [`trigamma`](#trigamma): returns psi'(x), derivative of digamma; inputs Real x except poles. Shifted asymptotic series and reflection.
- [`bessel_jn`](#bessel_jn): returns the Bessel function of the first kind J of integer order `n`; inputs see the limits. A power series for `|x| <= 25`, the Hankel asymptotic series for large `x`, and a recurrence in the stable direction for large orders.
- [`bessel_j0`](#bessel_j0): returns the Bessel function of the first kind J of integer order `n`; inputs see the limits. A power series for `|x| <= 25`, the Hankel asymptotic series for large `x`, and a recurrence in the stable direction for large orders.
- [`bessel_j1`](#bessel_j1): returns the Bessel function of the first kind J of integer order `n`; inputs see the limits. A power series for `|x| <= 25`, the Hankel asymptotic series for large `x`, and a recurrence in the stable direction for large orders.
- [`bessel_yn`](#bessel_yn): returns the Bessel function of the second kind Y of integer order `n`; inputs see the limits. The logarithmic series for `x <= 25`, the Hankel series for large `x`, and the forward recurrence for the order.
- [`bessel_y0`](#bessel_y0): returns the Bessel function of the second kind Y of integer order `n`; inputs see the limits. The logarithmic series for `x <= 25`, the Hankel series for large `x`, and the forward recurrence for the order.
- [`bessel_y1`](#bessel_y1): returns the Bessel function of the second kind Y of integer order `n`; inputs see the limits. The logarithmic series for `x <= 25`, the Hankel series for large `x`, and the forward recurrence for the order.
- [`bessel_in`](#bessel_in): returns the modified Bessel function I of integer order `n`; inputs see the limits. A power series for `|x| <= 25`, the asymptotic series for large `x`, and the backward recurrence for large orders.
- [`bessel_i0`](#bessel_i0): returns the modified Bessel function I of integer order `n`; inputs see the limits. A power series for `|x| <= 25`, the asymptotic series for large `x`, and the backward recurrence for large orders.
- [`bessel_i1`](#bessel_i1): returns the modified Bessel function I of integer order `n`; inputs see the limits. A power series for `|x| <= 25`, the asymptotic series for large `x`, and the backward recurrence for large orders.
- [`bessel_ine`](#bessel_ine): returns `exp(-|x|)` times [bessel_in](#bessel_in); inputs see the limits. The same methods as [bessel_in](#bessel_in), without the final factor.
- [`bessel_i0e`](#bessel_i0e): returns `exp(-|x|)` times [bessel_in](#bessel_in); inputs see the limits. The same methods as [bessel_in](#bessel_in), without the final factor.
- [`bessel_i1e`](#bessel_i1e): returns `exp(-|x|)` times [bessel_in](#bessel_in); inputs see the limits. The same methods as [bessel_in](#bessel_in), without the final factor.
- [`bessel_kn`](#bessel_kn): returns the modified Bessel function K of integer order `n`; inputs see the limits. The trapezoid rule on the integral of exp(-x cosh t) cosh(n t) for the orders 0 and 1, then the forward recurrence.
- [`bessel_k0`](#bessel_k0): returns the modified Bessel function K of integer order `n`; inputs see the limits. The trapezoid rule on the integral of exp(-x cosh t) cosh(n t) for the orders 0 and 1, then the forward recurrence.
- [`bessel_k1`](#bessel_k1): returns the modified Bessel function K of integer order `n`; inputs see the limits. The trapezoid rule on the integral of exp(-x cosh t) cosh(n t) for the orders 0 and 1, then the forward recurrence.
- [`bessel_kne`](#bessel_kne): returns `exp(x)` times [bessel_kn](#bessel_kn); inputs see the limits. The same methods as [bessel_kn](#bessel_kn), without the final factor.
- [`bessel_k0e`](#bessel_k0e): returns `exp(x)` times [bessel_kn](#bessel_kn); inputs see the limits. The same methods as [bessel_kn](#bessel_kn), without the final factor.
- [`bessel_k1e`](#bessel_k1e): returns `exp(x)` times [bessel_kn](#bessel_kn); inputs see the limits. The same methods as [bessel_kn](#bessel_kn), without the final factor.
- [`spherical_bessel_j`](#spherical_bessel_j): returns the spherical Bessel function j of integer order `n`; inputs see the limits. Closed forms with sine and cosine for the orders 0 and 1, a power series for `|x| <= 2`, then a recurrence in the stable direction.
- [`spherical_bessel_y`](#spherical_bessel_y): returns the spherical Bessel function y of integer order `n`; the second solution, which grows at 0; inputs see the limits. Closed forms for the orders 0 and 1, then the forward recurrence.
- [`bessel_j_fill`](#bessel_j_fill): returns Fills a caller-owned slice `out` with J of every order from 0 to `out; inputs see the limits. Series or asymptotic series for the start values, then the recurrence.
- [`bessel_y_fill`](#bessel_y_fill): returns Fills a caller-owned slice `out` with Y of every order from 0 to `out; inputs see the limits. Series or asymptotic series for the start values, then the recurrence.
- [`bessel_i_fill`](#bessel_i_fill): returns Fills a caller-owned slice `out` with I of every order from 0 to `out; inputs see the limits. Series or asymptotic series for the start values, then the recurrence.
- [`bessel_ie_fill`](#bessel_ie_fill): returns Fills a caller-owned slice `out` with the scaled I of every order from 0 to `out; inputs see the limits. Series or asymptotic series for the start values, then the recurrence.
- [`bessel_k_fill`](#bessel_k_fill): returns Fills a caller-owned slice `out` with K of every order from 0 to `out; inputs see the limits. Series or asymptotic series for the start values, then the recurrence.
- [`bessel_ke_fill`](#bessel_ke_fill): returns Fills a caller-owned slice `out` with the scaled K of every order from 0 to `out; inputs see the limits. Series or asymptotic series for the start values, then the recurrence.

Two more functions are in submodules and not in the table:

- `incomplete_beta::beta_inc_c(a, b, x)`: the complementary regularized incomplete beta 1 - I_x(a, b). It is for a > 0, b > 0 and x in [0, 1]. It calculates the upper tail directly.
- `erfcx::ln_erfc(x)`: the natural logarithm of erfc(x), for finite real x.

### `gamma`

- **In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

- **Call:**

```rust,ignore
pub fn gamma<T: Float>(x: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite (not NaN and not infinite) |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The value of gamma at `x`. It is negative for some negative `x`.

- **Errors:**

- `x` is not finite (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- `x` is 0 or a negative whole number (no value). **To correct:** Do not call the function at this point. A pole has no finite value.
- The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`. **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.

- **Example:**

```rust
use ricemath_special::gamma;
let value = gamma(5.0_f64)?;
println!("gamma(5.0) = {value}");
```

```text
gamma(5.0) = 24
```

- **Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

- **Types:** every function uses these public types.
  - `Float`: a sealed trait. Only `f32` and `f64` implement it. It has no field that you set.
  - `Error`: a non-exhaustive enum. It implements `Display` and `core::error::Error`. Its variants are `InvalidInput { name, reason }` (`name` is the argument name, `reason` says what is wrong), `NoValue { reason }` and `NoConvergence { reason }`. See the Errors section.

### `ln_gamma`

- **In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

- **Call:**

```rust,ignore
pub fn ln_gamma<T: Float>(x: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.

- **Errors:**

- `x` is not finite (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- `x` is 0 or a negative whole number (no value). **To correct:** Do not call the function at this point. A pole has no finite value.

- **Example:**

```rust
use ricemath_special::ln_gamma;
let value = ln_gamma(1000.0_f64)?;
println!("ln_gamma(1000.0) = {value}");
```

```text
ln_gamma(1000.0) = 5905.220423209181
```

- **Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### `gamma_sign`

- **In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

- **Call:**

```rust,ignore
pub fn gamma_sign<T: Float>(x: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. `1` if gamma(x) is positive, `-1` if it is negative.

- **Errors:**

- `x` is not finite (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- `x` is 0 or a negative whole number (no value). **To correct:** Do not call the function at this point. A pole has no finite value.

- **Example:**

```rust
use ricemath_special::gamma_sign;
let value = gamma_sign(-0.5_f64)?;
println!("gamma_sign(-0.5) = {value}");
```

```text
gamma_sign(-0.5) = -1
```

- **Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### `digamma`

- **In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

- **Call:**

```rust,ignore
pub fn digamma<T: Float>(x: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The value of digamma at `x`.

- **Errors:**

- `x` is not finite (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- `x` is 0 or a negative whole number (no value). **To correct:** Do not call the function at this point. A pole has no finite value.

- **Example:**

```rust
use ricemath_special::digamma;
let value = digamma(1.0_f64)?;
println!("digamma(1.0) = {value}");
```

```text
digamma(1.0) = -0.5772156649015323
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `trigamma`

- **In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

- **Call:**

```rust,ignore
pub fn trigamma<T: Float>(x: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The value of trigamma at `x`. It is positive for `x > 0`.

- **Errors:**

- `x` is not finite (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- `x` is 0 or a negative whole number (no value). **To correct:** Do not call the function at this point. A pole has no finite value.

- **Example:**

```rust
use ricemath_special::trigamma;
let value = trigamma(1.0_f64)?;
println!("trigamma(1.0) = {value}");
```

```text
trigamma(1.0) = 1.6449340668482264
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `beta`

- **In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

- **Call:**

```rust,ignore
pub fn beta<T: Float>(a: T, b: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`f32` or `f64`) | none | shape | Finite and greater than 0 |
| `b` | `T` (`f32` or `f64`) | none | shape | Finite and greater than 0 |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).

- **Errors:**

- `a` or `b` is not finite or not above 0 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- The result is larger than the biggest number of the type (no value). **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.

- **Example:**

```rust
use ricemath_special::beta;
let value = beta(2.0_f64, 3.0_f64)?;
println!("beta(2.0, 3.0) = {value}");
```

```text
beta(2.0, 3.0) = 0.08333333333333333
```

- **Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### `ln_beta`

- **In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

- **Call:**

```rust,ignore
pub fn ln_beta<T: Float>(a: T, b: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`f32` or `f64`) | none | shape | Finite and greater than 0 |
| `b` | `T` (`f32` or `f64`) | none | shape | Finite and greater than 0 |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The value of ln(beta(a, b)).

- **Errors:**

- `a` or `b` is not finite or not above 0 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- The result is not finite in the type (no value). **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.

- **Example:**

```rust
use ricemath_special::ln_beta;
let value = ln_beta(100.0_f64, 200.0_f64)?;
println!("ln_beta(100.0, 200.0) = {value}");
```

```text
ln_beta(100.0, 200.0) = -192.13419227497894
```

- **Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### `gamma_ratio`

- **In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

- **Call:**

```rust,ignore
pub fn gamma_ratio<T: Float>(a: T, b: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`f32` or `f64`) | none | a real number | Finite and greater than 0 |
| `b` | `T` (`f32` or `f64`) | none | a real number | Finite and greater than 0 |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The value of gamma(a) / gamma(b).

- **Errors:**

- `a` or `b` is not finite or not above 0 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- The result is larger than the biggest number of the type (no value). **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.

- **Example:**

```rust
use ricemath_special::gamma_ratio;
let value = gamma_ratio(100.5_f64, 100.0_f64)?;
println!("gamma_ratio(100.5, 100.0) = {value}");
```

```text
gamma_ratio(100.5, 100.0) = 9.987507861262516
```

- **Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### `pochhammer`

- **In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

- **Call:**

```rust,ignore
pub fn pochhammer<T: Float>(x: T, n: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | start of the product | Finite and greater than 0 |
| `n` | `T` (`f32` or `f64`) | none | count of factors | Finite and at least 0 |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The value of gamma(x + n) / gamma(x).

- **Errors:**

- `x` is not finite or not above 0 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- `n` is not finite or below 0 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- The result is larger than the biggest number of the type (no value). **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.

- **Example:**

```rust
use ricemath_special::pochhammer;
let value = pochhammer(3.0_f64, 2.0_f64)?;
println!("pochhammer(3.0, 2.0) = {value}");
```

```text
pochhammer(3.0, 2.0) = 11.999999999999993
```

- **Method:** It uses the gamma ratio method.

### `erf`

- **In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

- **Call:**

```rust,ignore
pub fn erf<T: Float>(x: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. A value from -1 to 1. It is 0 at `x = 0`.

- **Errors:**

- `x` is not finite (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- The continued fraction does not converge (no convergence); this is rare. **To correct:** Try a nearby input. This error is rare.

- **Example:**

```rust
use ricemath_special::erf;
let value = erf(0.5_f64)?;
println!("erf(0.5) = {value}");
```

```text
erf(0.5) = 0.5204998778130465
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfc`

- **In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

- **Call:**

```rust,ignore
pub fn erfc<T: Float>(x: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. A value from 0 to 2.

- **Errors:**

- `x` is not finite (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- The continued fraction does not converge (no convergence); this is rare. **To correct:** Try a nearby input. This error is rare.

- **Example:**

```rust
use ricemath_special::erfc;
let value = erfc(3.0_f64)?;
println!("erfc(3.0) = {value}");
```

```text
erfc(3.0) = 0.000022090496998585448
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfcx`

- **In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

- **Call:**

```rust,ignore
pub fn erfcx<T: Float>(x: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. A positive value. It is 1 at `x = 0`.

- **Errors:**

- `x` is not finite (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- The result is larger than the biggest number of the type, for a very negative `x` (no value). **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.
- The continued fraction does not converge (no convergence). **To correct:** Try a nearby input. This error is rare.

- **Example:**

```rust
use ricemath_special::erfcx;
let value = erfcx(10.0_f64)?;
println!("erfcx(10.0) = {value}");
```

```text
erfcx(10.0) = 0.056140992743822574
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `dawson`

- **In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

- **Call:**

```rust,ignore
pub fn dawson<T: Float>(x: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.

- **Errors:**

- `x` is not finite (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::dawson;
let value = dawson(1.0_f64)?;
println!("dawson(1.0) = {value}");
```

```text
dawson(1.0) = 0.5380795069127683
```

- **Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### `erf_inv`

- **In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

- **Call:**

```rust,ignore
pub fn erf_inv<T: Float>(p: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` (`f32` or `f64`) | none | a value of the error function | Finite and from -1 to 1 |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The `x` with `erf(x) = p`.

- **Errors:**

- `p` is not finite or is outside -1 to 1 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- `p` is exactly -1 or 1 (no value, because the answer is infinite). **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.
- The solver does not stop within 100 steps (no convergence). **To correct:** Try a nearby input. This error is rare.

- **Example:**

```rust
use ricemath_special::erf_inv;
let value = erf_inv(0.5_f64)?;
println!("erf_inv(0.5) = {value}");
```

```text
erf_inv(0.5) = 0.4769362762044699
```

- **Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### `erfc_inv`

- **In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

- **Call:**

```rust,ignore
pub fn erfc_inv<T: Float>(q: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` (`f32` or `f64`) | none | a value of the complementary error function | Finite and from 0 to 2 |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The `x` with `erfc(x) = q`.

- **Errors:**

- `q` is not finite or is outside 0 to 2 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- `q` is exactly 0 or 2 (no value, because the answer is infinite). **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.
- The solver does not stop within 100 steps (no convergence). **To correct:** Try a nearby input. This error is rare.

- **Example:**

```rust
use ricemath_special::erfc_inv;
let value = erfc_inv(0.5_f64)?;
println!("erfc_inv(0.5) = {value}");
```

```text
erfc_inv(0.5) = 0.4769362762044699
```

- **Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### `gamma_p`

- **In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

- **Call:**

```rust,ignore
pub fn gamma_p<T: Float>(a: T, x: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`f32` or `f64`) | none | shape | Finite and greater than 0 |
| `x` | `T` (`f32` or `f64`) | none | upper limit | Finite and at least 0 |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. A value from 0 to 1 (the regularized lower incomplete gamma function).

- **Errors:**

- `a` is not finite or not above 0 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- `x` is not finite or is negative (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- A series or fraction does not converge (no convergence). **To correct:** Try a nearby input. This error is rare.
- The tail is not finite (no value). **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.

- **Example:**

```rust
use ricemath_special::gamma_p;
let value = gamma_p(2.0_f64, 3.0_f64)?;
println!("gamma_p(2.0, 3.0) = {value}");
```

```text
gamma_p(2.0, 3.0) = 0.8008517265285443
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_q`

- **In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

- **Call:**

```rust,ignore
pub fn gamma_q<T: Float>(a: T, x: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`f32` or `f64`) | none | shape | Finite and greater than 0 |
| `x` | `T` (`f32` or `f64`) | none | lower limit | Finite and at least 0 |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. A value from 0 to 1. It is `1 - gamma_p(a, x)`.

- **Errors:**

- `a` is not finite or not above 0 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- `x` is not finite or is negative (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- A series or fraction does not converge (no convergence). **To correct:** Try a nearby input. This error is rare.
- The tail is not finite (no value). **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.

- **Example:**

```rust
use ricemath_special::gamma_q;
let value = gamma_q(2.5_f64, 4.0_f64)?;
println!("gamma_q(2.5, 4.0) = {value}");
```

```text
gamma_q(2.5, 4.0) = 0.15623562757772244
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_p_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

- **Call:**

```rust,ignore
pub fn gamma_p_inv<T: Float>(a: T, p: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`f32` or `f64`) | none | shape | Finite and greater than 0 |
| `p` | `T` (`f32` or `f64`) | none | a chance | Finite and from 0 to 1 |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.

- **Errors:**

- `a` or `p` is not valid (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- `p` is exactly 1 (no value, because the answer is infinite). **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.
- The solver does not converge (no convergence). **To correct:** Try a nearby input. This error is rare.

- **Example:**

```rust
use ricemath_special::gamma_p_inv;
let value = gamma_p_inv(2.0_f64, 0.5_f64)?;
println!("gamma_p_inv(2.0, 0.5) = {value}");
```

```text
gamma_p_inv(2.0, 0.5) = 1.678346990016661
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_q_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

- **Call:**

```rust,ignore
pub fn gamma_q_inv<T: Float>(a: T, q: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`f32` or `f64`) | none | shape | Finite and greater than 0 |
| `q` | `T` (`f32` or `f64`) | none | a chance | Finite and from 0 to 1 |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.

- **Errors:**

- `a` or `q` is not valid (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- `q` is exactly 0 (no value, because the answer is infinite). **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.
- The solver does not converge (no convergence). **To correct:** Try a nearby input. This error is rare.

- **Example:**

```rust
use ricemath_special::gamma_q_inv;
let value = gamma_q_inv(3.0_f64, 0.99_f64)?;
println!("gamma_q_inv(3.0, 0.99) = {value}");
```

```text
gamma_q_inv(3.0, 0.99) = 0.4360451650782934
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `beta_inc`

- **In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

- **Call:**

```rust,ignore
pub fn beta_inc<T: Float>(a: T, b: T, x: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`f32` or `f64`) | none | shape | Finite and greater than 0 |
| `b` | `T` (`f32` or `f64`) | none | shape | Finite and greater than 0 |
| `x` | `T` (`f32` or `f64`) | none | upper limit | Finite and from 0 to 1 |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.

- **Errors:**

- `a`, `b` or `x` is not valid (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- The continued fraction does not converge (no convergence). **To correct:** Try a nearby input. This error is rare.
- The result is not finite (no value). **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.

- **Example:**

```rust
use ricemath_special::beta_inc;
let value = beta_inc(2.0_f64, 3.0_f64, 0.4_f64)?;
println!("beta_inc(2.0, 3.0, 0.4) = {value}");
```

```text
beta_inc(2.0, 3.0, 0.4) = 0.5248
```

- **Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### `beta_inc_inv`

- **In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

- **Call:**

```rust,ignore
pub fn beta_inc_inv<T: Float>(a: T, b: T, p: T) -> Result<T, Error>
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`f32` or `f64`) | none | shape | Finite and greater than 0 |
| `b` | `T` (`f32` or `f64`) | none | shape | Finite and greater than 0 |
| `p` | `T` (`f32` or `f64`) | none | a chance | Finite and from 0 to 1. Do not use percent |

- **Result:** `Result<T, Error>`, with `T` equal to the input type (`f32` or `f64`). Unit: none. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.

- **Errors:**

- `a`, `b` or `p` is not valid (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.
- The solver does not converge (no convergence). **To correct:** Try a nearby input. This error is rare.
- A step has no finite value (no value). **To correct:** Use a smaller input, or the log form of the function, so that the result fits the type.

- **Example:**

```rust
use ricemath_special::beta_inc_inv;
let value = beta_inc_inv(2.0_f64, 3.0_f64, 0.5_f64)?;
println!("beta_inc_inv(2.0, 3.0, 0.5) = {value}");
```

```text
beta_inc_inv(2.0, 3.0, 0.5) = 0.38572756813238956
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `bessel_jn`

- **In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna.

- **Call:**

```rust,ignore
pub fn bessel_jn<T: Float>(n: i32, x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `i32` | none | the order, a whole number | `abs(n) <= 100000` |
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

- **Errors:**

- `x` is not finite or `|n|` is above 100000 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_jn;
let value = bessel_jn(2, 1.0_f64)?;
println!("bessel_jn(2, 1.0_f64) = {value}");
```

```text
bessel_jn(2, 1.0_f64) = 0.11490348493190046.
```

- **Method:** A power series for `|x| <= 25`, the Hankel asymptotic series for large `x`, and a recurrence in the stable direction for large orders.


### `bessel_j0`

- **In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 0 form of [bessel_jn](#bessel_jn) (no `n` argument).

- **Call:**

```rust,ignore
pub fn bessel_j0<T: Float>(x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

- **Errors:**

- `x` is not finite or `|n|` is above 100000 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_j0;
let value = bessel_j0(1.0_f64)?;
println!("bessel_j0(1.0_f64) = {value}");
```

```text
bessel_j0(1.0_f64) = 0.7651976865579666.
```

- **Method:** A power series for `|x| <= 25`, the Hankel asymptotic series for large `x`, and a recurrence in the stable direction for large orders.


### `bessel_j1`

- **In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 1 form of [bessel_jn](#bessel_jn) (no `n` argument).

- **Call:**

```rust,ignore
pub fn bessel_j1<T: Float>(x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

- **Errors:**

- `x` is not finite or `|n|` is above 100000 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_j1;
let value = bessel_j1(1.0_f64)?;
println!("bessel_j1(1.0_f64) = {value}");
```

```text
bessel_j1(1.0_f64) = 0.4400505857449335.
```

- **Method:** A power series for `|x| <= 25`, the Hankel asymptotic series for large `x`, and a recurrence in the stable direction for large orders.


### `bessel_yn`

- **In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0.

- **Call:**

```rust,ignore
pub fn bessel_yn<T: Float>(n: i32, x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `i32` | none | the order, a whole number | `abs(n) <= 100000` |
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of Y.

- **Errors:**

- `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_yn;
let value = bessel_yn(2, 1.0_f64)?;
println!("bessel_yn(2, 1.0_f64) = {value}");
```

```text
bessel_yn(2, 1.0_f64) = -1.650682606816254.
```

- **Method:** The logarithmic series for `x <= 25`, the Hankel series for large `x`, and the forward recurrence for the order.


### `bessel_y0`

- **In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 0 form of [bessel_yn](#bessel_yn) (no `n` argument).

- **Call:**

```rust,ignore
pub fn bessel_y0<T: Float>(x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of Y.

- **Errors:**

- `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_y0;
let value = bessel_y0(1.0_f64)?;
println!("bessel_y0(1.0_f64) = {value}");
```

```text
bessel_y0(1.0_f64) = 0.08825696421567696.
```

- **Method:** The logarithmic series for `x <= 25`, the Hankel series for large `x`, and the forward recurrence for the order.


### `bessel_y1`

- **In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 1 form of [bessel_yn](#bessel_yn) (no `n` argument).

- **Call:**

```rust,ignore
pub fn bessel_y1<T: Float>(x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of Y.

- **Errors:**

- `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_y1;
let value = bessel_y1(1.0_f64)?;
println!("bessel_y1(1.0_f64) = {value}");
```

```text
bessel_y1(1.0_f64) = -0.7812128213002887.
```

- **Method:** The logarithmic series for `x <= 25`, the Hankel series for large `x`, and the forward recurrence for the order.


### `bessel_in`

- **In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder.

- **Call:**

```rust,ignore
pub fn bessel_in<T: Float>(n: i32, x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `i32` | none | the order, a whole number | `abs(n) <= 100000` |
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

- **Errors:**

- `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there. **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_in;
let value = bessel_in(2, 1.0_f64)?;
println!("bessel_in(2, 1.0_f64) = {value}");
```

```text
bessel_in(2, 1.0_f64) = 0.1357476697670383.
```

- **Method:** A power series for `|x| <= 25`, the asymptotic series for large `x`, and the backward recurrence for large orders.


### `bessel_i0`

- **In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 0 form of [bessel_in](#bessel_in) (no `n` argument).

- **Call:**

```rust,ignore
pub fn bessel_i0<T: Float>(x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

- **Errors:**

- `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there. **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_i0;
let value = bessel_i0(1.0_f64)?;
println!("bessel_i0(1.0_f64) = {value}");
```

```text
bessel_i0(1.0_f64) = 1.2660658777520084.
```

- **Method:** A power series for `|x| <= 25`, the asymptotic series for large `x`, and the backward recurrence for large orders.


### `bessel_i1`

- **In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 1 form of [bessel_in](#bessel_in) (no `n` argument).

- **Call:**

```rust,ignore
pub fn bessel_i1<T: Float>(x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

- **Errors:**

- `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there. **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_i1;
let value = bessel_i1(1.0_f64)?;
println!("bessel_i1(1.0_f64) = {value}");
```

```text
bessel_i1(1.0_f64) = 0.565159103992485.
```

- **Method:** A power series for `|x| <= 25`, the asymptotic series for large `x`, and the backward recurrence for large orders.


### `bessel_ine`

- **In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`.

- **Call:**

```rust,ignore
pub fn bessel_ine<T: Float>(n: i32, x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `i32` | none | the order, a whole number | `abs(n) <= 100000` |
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The scaled value of I.

- **Errors:**

- `x` is not finite or `|n|` is above 100000 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_ine;
let value = bessel_ine(2, 1.0_f64)?;
println!("bessel_ine(2, 1.0_f64) = {value}");
```

```text
bessel_ine(0, 1000.0_f64) = 0.01261724045589126.
```

- **Method:** The same methods as [bessel_in](#bessel_in), without the final factor.


### `bessel_i0e`

- **In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 0 form of [bessel_ine](#bessel_ine) (no `n` argument).

- **Call:**

```rust,ignore
pub fn bessel_i0e<T: Float>(x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The scaled value of I.

- **Errors:**

- `x` is not finite or `|n|` is above 100000 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_i0e;
let value = bessel_i0e(1.0_f64)?;
println!("bessel_i0e(1.0_f64) = {value}");
```

```text
bessel_i0e(1.0_f64) = 0.4657596075936404.
```

- **Method:** The same methods as [bessel_in](#bessel_in), without the final factor.


### `bessel_i1e`

- **In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 1 form of [bessel_ine](#bessel_ine) (no `n` argument).

- **Call:**

```rust,ignore
pub fn bessel_i1e<T: Float>(x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The scaled value of I.

- **Errors:**

- `x` is not finite or `|n|` is above 100000 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_i1e;
let value = bessel_i1e(1.0_f64)?;
println!("bessel_i1e(1.0_f64) = {value}");
```

```text
bessel_i1e(1.0_f64) = 0.20791041534970845.
```

- **Method:** The same methods as [bessel_in](#bessel_in), without the final factor.


### `bessel_kn`

- **In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials.

- **Call:**

```rust,ignore
pub fn bessel_kn<T: Float>(n: i32, x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `i32` | none | the order, a whole number | `abs(n) <= 100000` |
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

- **Errors:**

- `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_kn;
let value = bessel_kn(2, 1.0_f64)?;
println!("bessel_kn(2, 1.0_f64) = {value}");
```

```text
bessel_kn(2, 1.0_f64) = 1.624838898635177.
```

- **Method:** The trapezoid rule on the integral of exp(-x cosh t) cosh(n t) for the orders 0 and 1, then the forward recurrence.


### `bessel_k0`

- **In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 0 form of [bessel_kn](#bessel_kn) (no `n` argument).

- **Call:**

```rust,ignore
pub fn bessel_k0<T: Float>(x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

- **Errors:**

- `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_k0;
let value = bessel_k0(1.0_f64)?;
println!("bessel_k0(1.0_f64) = {value}");
```

```text
bessel_k0(1.0_f64) = 0.4210244382407083.
```

- **Method:** The trapezoid rule on the integral of exp(-x cosh t) cosh(n t) for the orders 0 and 1, then the forward recurrence.


### `bessel_k1`

- **In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 1 form of [bessel_kn](#bessel_kn) (no `n` argument).

- **Call:**

```rust,ignore
pub fn bessel_k1<T: Float>(x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

- **Errors:**

- `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_k1;
let value = bessel_k1(1.0_f64)?;
println!("bessel_k1(1.0_f64) = {value}");
```

```text
bessel_k1(1.0_f64) = 0.6019072301972346.
```

- **Method:** The trapezoid rule on the integral of exp(-x cosh t) cosh(n t) for the orders 0 and 1, then the forward recurrence.


### `bessel_kne`

- **In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`.

- **Call:**

```rust,ignore
pub fn bessel_kne<T: Float>(n: i32, x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `i32` | none | the order, a whole number | `abs(n) <= 100000` |
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The scaled value of K.

- **Errors:**

- As [bessel_kn](#bessel_kn), but it does not fall to 0. **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_kne;
let value = bessel_kne(2, 1.0_f64)?;
println!("bessel_kne(2, 1.0_f64) = {value}");
```

```text
bessel_kne(0, 1000.0_f64) = 0.03962832160075422.
```

- **Method:** The same methods as [bessel_kn](#bessel_kn), without the final factor.


### `bessel_k0e`

- **In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 0 form of [bessel_kne](#bessel_kne) (no `n` argument).

- **Call:**

```rust,ignore
pub fn bessel_k0e<T: Float>(x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The scaled value of K.

- **Errors:**

- As [bessel_kn](#bessel_kn), but it does not fall to 0. **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_k0e;
let value = bessel_k0e(1.0_f64)?;
println!("bessel_k0e(1.0_f64) = {value}");
```

```text
bessel_k0e(1.0_f64) = 1.1444630798068948.
```

- **Method:** The same methods as [bessel_kn](#bessel_kn), without the final factor.


### `bessel_k1e`

- **In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 1 form of [bessel_kne](#bessel_kne) (no `n` argument).

- **Call:**

```rust,ignore
pub fn bessel_k1e<T: Float>(x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The scaled value of K.

- **Errors:**

- As [bessel_kn](#bessel_kn), but it does not fall to 0. **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_k1e;
let value = bessel_k1e(1.0_f64)?;
println!("bessel_k1e(1.0_f64) = {value}");
```

```text
bessel_k1e(1.0_f64) = 1.636153486263258.
```

- **Method:** The same methods as [bessel_kn](#bessel_kn), without the final factor.


### `spherical_bessel_j`

- **In plain words:** Gives the spherical Bessel function j of integer order `n`. Use it for waves in three dimensions and for scattering.

- **Call:**

```rust,ignore
pub fn spherical_bessel_j<T: Float>(n: u32, x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32` | none | the order, a whole number | `n <= 100000` |
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of j. `j(n, -x) = (-1)^n j(n, x)`.

- **Errors:**

- `x` is not finite or `n` is above 100000 (invalid input). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::spherical_bessel_j;
let value = spherical_bessel_j(2, 1.0_f64)?;
println!("spherical_bessel_j(2, 1.0_f64) = {value}");
```

```text
spherical_bessel_j(2, 1.0_f64) = 0.06203505201137384.
```

- **Method:** Closed forms with sine and cosine for the orders 0 and 1, a power series for `|x| <= 2`, then a recurrence in the stable direction.


### `spherical_bessel_y`

- **In plain words:** Gives the spherical Bessel function y of integer order `n`; the second solution, which grows at 0.

- **Call:**

```rust,ignore
pub fn spherical_bessel_y<T: Float>(n: u32, x: T) -> Result<T, Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `u32` | none | the order, a whole number | `n <= 100000` |
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |

- **Result:** `Result<T, Error>`, with `T` equal to the input type. Unit: none. The value of y.

- **Errors:**

- `x` is negative or not finite, or `n` is above 100000 (invalid input). `x` is 0 or the result is too large (no value). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::spherical_bessel_y;
let value = spherical_bessel_y(2, 1.0_f64)?;
println!("spherical_bessel_y(2, 1.0_f64) = {value}");
```

```text
spherical_bessel_y(2, 1.0_f64) = -3.605017566159969.
```

- **Method:** Closed forms for the orders 0 and 1, then the forward recurrence.


### `bessel_j_fill`

- **In plain words:** Fills a caller-owned slice `out` with J of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:**

```rust,ignore
pub fn bessel_j_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |
| `out` | `&mut [T]` | none | the slice to fill with orders 0 to len-1 | At most 100001 values |

- **Result:** `Result<(), Error>`; the slice holds the values.

- **Errors:**

- `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_j_fill;
let mut out = [0.0_f64; 4];
bessel_j_fill(1.0_f64, &mut out)?;
println!("bessel_j_fill(1.0) = {out:?}");
```

- **Method:** Series or asymptotic series for the start values, then the recurrence.


### `bessel_y_fill`

- **In plain words:** Fills a caller-owned slice `out` with Y of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:**

```rust,ignore
pub fn bessel_y_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |
| `out` | `&mut [T]` | none | the slice to fill with orders 0 to len-1 | At most 100001 values |

- **Result:** `Result<(), Error>`; the slice holds the values.

- **Errors:**

- `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_y_fill;
let mut out = [0.0_f64; 4];
bessel_y_fill(1.0_f64, &mut out)?;
println!("bessel_y_fill(1.0) = {out:?}");
```

- **Method:** Series or asymptotic series for the start values, then the recurrence.


### `bessel_i_fill`

- **In plain words:** Fills a caller-owned slice `out` with I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:**

```rust,ignore
pub fn bessel_i_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |
| `out` | `&mut [T]` | none | the slice to fill with orders 0 to len-1 | At most 100001 values |

- **Result:** `Result<(), Error>`; the slice holds the values.

- **Errors:**

- `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_i_fill;
let mut out = [0.0_f64; 4];
bessel_i_fill(1.0_f64, &mut out)?;
println!("bessel_i_fill(1.0) = {out:?}");
```

- **Method:** Series or asymptotic series for the start values, then the recurrence.


### `bessel_ie_fill`

- **In plain words:** Fills a caller-owned slice `out` with the scaled I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:**

```rust,ignore
pub fn bessel_ie_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |
| `out` | `&mut [T]` | none | the slice to fill with orders 0 to len-1 | At most 100001 values |

- **Result:** `Result<(), Error>`; the slice holds the values.

- **Errors:**

- `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_ie_fill;
let mut out = [0.0_f64; 4];
bessel_ie_fill(1.0_f64, &mut out)?;
println!("bessel_ie_fill(1.0) = {out:?}");
```

- **Method:** Series or asymptotic series for the start values, then the recurrence.


### `bessel_k_fill`

- **In plain words:** Fills a caller-owned slice `out` with K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:**

```rust,ignore
pub fn bessel_k_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |
| `out` | `&mut [T]` | none | the slice to fill with orders 0 to len-1 | At most 100001 values |

- **Result:** `Result<(), Error>`; the slice holds the values.

- **Errors:**

- `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_k_fill;
let mut out = [0.0_f64; 4];
bessel_k_fill(1.0_f64, &mut out)?;
println!("bessel_k_fill(1.0) = {out:?}");
```

- **Method:** Series or asymptotic series for the start values, then the recurrence.


### `bessel_ke_fill`

- **In plain words:** Fills a caller-owned slice `out` with the scaled K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:**

```rust,ignore
pub fn bessel_ke_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>;
```

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`f32` or `f64`) | none | a real number | Finite |
| `out` | `&mut [T]` | none | the slice to fill with orders 0 to len-1 | At most 100001 values |

- **Result:** `Result<(), Error>`; the slice holds the values.

- **Errors:**

- `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). **To correct:** Pass a finite value that is inside the limits in **Inputs**.

- **Example:**

```rust
use ricemath_special::bessel_ke_fill;
let mut out = [0.0_f64; 4];
bessel_ke_fill(1.0_f64, &mut out)?;
println!("bessel_ke_fill(1.0) = {out:?}");
```

- **Method:** Series or asymptotic series for the start values, then the recurrence.

## Errors

All arguments must be finite. There is one exception: `ln_erfc(+infinity)` returns `NoValue`, because the logarithm is minus infinity.
Other non-finite inputs to `ln_erfc` return `InvalidInput`.
The public `Error` enum is non-exhaustive. It implements `Display` and `core::error::Error`.

- `InvalidInput { name, reason }`: NaN, infinity or an argument outside the domain in the table. The checks run in signature order.
- `NoValue { reason }`: a pole, an infinite endpoint value or an overflow of the result type. Gamma, log gamma, gamma sign, digamma and trigamma have poles at zero and at negative integers.
- `NoConvergence { reason }`: a series, continued fraction or root solver reaches its iteration limit.

The inverse error functions return `NoValue` at the endpoints in the table.
The incomplete gamma inverses return `NoValue` at `gamma_p_inv(a, 1)` and `gamma_q_inv(a, 0)`.
The incomplete beta and its inverse return the applicable endpoint, zero or one.
Underflow rounds, possibly to zero. Underflow is not an error.
See [the error contract](https://github.com/ricemath/ricemath-special/blob/main/src/error.rs) and [the function specs](https://github.com/ricemath/ricemath-special/blob/main/spec/) for more data.

## Number types

The sealed `Float` trait supports `f32` and `f64`.
Use a suffix such as `4.5_f64` or `4.5_f32` to select the type.
Both types give results with the same bits on every platform.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json) covers 21 root functions.
It has 4,057 test rows for `f64` (319 expected errors) and 3,139 test rows for `f32` (350 expected errors).

- Each result was compared with a high-precision value from the mpmath library (60 or more digits).
- A second formula or identity cross-checked those high-precision values.
- Results in `f64` were also compared with `scipy.special` where the report keeps rows.
- Identity and monotonic checks ran on the results.

The report gives, for each function, a `worst` value. It is the largest error, divided by the machine epsilon of the type and by a scale for the input sensitivity.
The largest `worst` value is 18.44, for `beta_inc_inv` in `f32`.
This value is not a bound in ulps (units in the last place). These are results on test rows, not guarantees over the full domain.

## Sources

The code is written new, from the mathematical definitions. No code of another library was copied or ported.

- Methods: Stirling series, reflection formulas, recurrences, Taylor series, continued fractions and bracketed Newton steps.
- Reference values for tests come from the mpmath, numpy and scipy libraries (documentation only).
- The book of Abramowitz and Stegun (1964) and the NIST Digital Library of Mathematical Functions give the same formulas. No source text of them was read for this crate, so no locator is given.

[PROVENANCE.md](https://github.com/ricemath/ricemath-special/blob/main/PROVENANCE.md) has the full list of sources, their licences and the citation table.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.md).

- **0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1 (2026-12-08):** release on crates.io. The Rust API is the same as in 0.1.0.
- **0.1.0 (2026-12-08):** first release, with 21 functions for `f32` and `f64`.
  - Gamma family: `gamma`, `ln_gamma`, `gamma_sign`, `digamma`, `trigamma`.
  - Beta function and ratios: `beta`, `ln_beta`, `gamma_ratio`, `pochhammer`.
  - Error functions: `erf`, `erfc`, `erfcx`, `dawson`, `erf_inv`, `erfc_inv`.
  - Incomplete gamma: `gamma_p`, `gamma_q`, `gamma_p_inv`, `gamma_q_inv`.
  - Incomplete beta: `beta_inc`, `beta_inc_inv`.
  - Every function checks its inputs and returns a `Result` with an `Error`.
  - The crate works without the standard library, allocates no memory and has no `unsafe` code.

## Help

To report a problem or ask a question, open an issue: https://github.com/ricemath/ricemath-special/issues

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
