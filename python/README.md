# pyrmathspecial

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb)

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.
The library needs no other package. It allocates no memory and it works without the standard library.

## Install

```sh
pip install pyrmathspecial
```

The package supports CPython 3.11 and later versions.
Each wheel is one abi3 wheel (`cp311-abi3`) for all these Python versions.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux).
- macOS x86_64 and arm64 (macOS 11.0 and later).
- Windows amd64.

A wheel has no runtime dependency.
You do not need a Rust toolchain or a compiler to install a wheel.
See the [install guide](https://github.com/ricemath/ricemath-special/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-special/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-special/blob/main/docs/python-notes.md).

Use this line to import the package:

```python
import pyrmathspecial as special
```

## Quick start

This program gets a result.
The first two lines use `f64`. The last line uses `f32`.

```python
import pyrmathspecial as special

print(f"{special.gamma(4.5):.17g}")
print(f"{special.erf(0.5):.17g}")
print(f"{special.gamma_f32(4.5):.9g}")
```

The example prints this output:

```text
11.63172839656745
0.52049987781304652
11.6317282
```

This program shows an error.
Gamma has no value at a negative whole number, so the call raises an exception.

```python
import pyrmathspecial as special

try:
    special.gamma(-3.0)
except special.NoValueError as error:
    print(error.kind_name)
```

The example prints this output:

```text
no_value
```

## Functions

Each function below has an `_f32` form, for example `gamma_f32`.
It takes the same arguments as the `f64` form.
All arguments and results are plain numbers with no unit.
Every function returns a Python `float`, so no result class exists.
The error classes are in the [Errors](#errors) section.
The package also gives `__version__`, the version of the library.

- [`gamma`](#gamma) and `gamma_f32`
- [`ln_gamma`](#ln_gamma) and `ln_gamma_f32`
- [`gamma_sign`](#gamma_sign) and `gamma_sign_f32`
- [`digamma`](#digamma) and `digamma_f32`
- [`trigamma`](#trigamma) and `trigamma_f32`
- [`beta`](#beta) and `beta_f32`
- [`ln_beta`](#ln_beta) and `ln_beta_f32`
- [`gamma_ratio`](#gamma_ratio) and `gamma_ratio_f32`
- [`pochhammer`](#pochhammer) and `pochhammer_f32`
- [`erf`](#erf) and `erf_f32`
- [`erfc`](#erfc) and `erfc_f32`
- [`erfcx`](#erfcx) and `erfcx_f32`
- [`dawson`](#dawson) and `dawson_f32`
- [`erf_inv`](#erf_inv) and `erf_inv_f32`
- [`erfc_inv`](#erfc_inv) and `erfc_inv_f32`
- [`gamma_p`](#gamma_p) and `gamma_p_f32`
- [`gamma_q`](#gamma_q) and `gamma_q_f32`
- [`gamma_p_inv`](#gamma_p_inv) and `gamma_p_inv_f32`
- [`gamma_q_inv`](#gamma_q_inv) and `gamma_q_inv_f32`
- [`beta_inc`](#beta_inc) and `beta_inc_f32`
- [`beta_inc_inv`](#beta_inc_inv) and `beta_inc_inv_f32`

### `gamma`

- **In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

- **Call:** `gamma(x: float) -> float`. The form `gamma_f32(x: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | none | a real number | Must be finite (not NaN and not infinite). |

- **Result:** `float`, no unit. The value of gamma at `x`. It is negative for some negative `x`.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `x` is not finite. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | `x` is 0 or a negative whole number. | Change the input so that the result is a finite number. |
| `NoValueError` (also `ArithmeticError`) | The result is larger than the biggest number of the type; for `f64` this starts at about `x = 171.62`. | Change the input so that the result is a finite number. |

- **Example:**

```python
import pyrmathspecial as special

print(special.gamma(4.5))
```

The example prints this output:

```text
11.63172839656745
```

- **Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### `ln_gamma`

- **In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

- **Call:** `ln_gamma(x: float) -> float`. The form `ln_gamma_f32(x: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | none | a real number | Must be finite. |

- **Result:** `float`, no unit. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `x` is not finite. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | `x` is 0 or a negative whole number. | Change the input so that the result is a finite number. |

- **Example:**

```python
import pyrmathspecial as special

print(special.ln_gamma(1000.0))
```

The example prints this output:

```text
5905.220423209181
```

- **Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### `gamma_sign`

- **In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

- **Call:** `gamma_sign(x: float) -> float`. The form `gamma_sign_f32(x: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | none | a real number | Must be finite. |

- **Result:** `float`, no unit. `1` if gamma(x) is positive, `-1` if it is negative.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `x` is not finite. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | `x` is 0 or a negative whole number. | Change the input so that the result is a finite number. |

- **Example:**

```python
import pyrmathspecial as special

print(special.gamma_sign(-2.5))
```

The example prints this output:

```text
-1.0
```

- **Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### `digamma`

- **In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

- **Call:** `digamma(x: float) -> float`. The form `digamma_f32(x: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | none | a real number | Must be finite. |

- **Result:** `float`, no unit. The value of digamma at `x`.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `x` is not finite. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | `x` is 0 or a negative whole number. | Change the input so that the result is a finite number. |

- **Example:**

```python
import pyrmathspecial as special

print(special.digamma(1.0))
```

The example prints this output:

```text
-0.5772156649015323
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `trigamma`

- **In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

- **Call:** `trigamma(x: float) -> float`. The form `trigamma_f32(x: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | none | a real number | Must be finite. |

- **Result:** `float`, no unit. The value of trigamma at `x`. It is positive for `x > 0`.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `x` is not finite. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | `x` is 0 or a negative whole number. | Change the input so that the result is a finite number. |

- **Example:**

```python
import pyrmathspecial as special

print(special.trigamma(1.0))
```

The example prints this output:

```text
1.6449340668482264
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `beta`

- **In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

- **Call:** `beta(a: float, b: float) -> float`. The form `beta_f32(a: float, b: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | none | shape | Must be finite and greater than 0. |
| `b` | `float` | none | shape | Must be finite and greater than 0. |

- **Result:** `float`, no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `a` or `b` is not finite or not above 0. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | The result is larger than the biggest number of the type. | Change the input so that the result is a finite number. |

- **Example:**

```python
import pyrmathspecial as special

print(special.beta(2.0, 3.0))
```

The example prints this output:

```text
0.08333333333333333
```

- **Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### `ln_beta`

- **In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

- **Call:** `ln_beta(a: float, b: float) -> float`. The form `ln_beta_f32(a: float, b: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | none | shape | Must be finite and greater than 0. |
| `b` | `float` | none | shape | Must be finite and greater than 0. |

- **Result:** `float`, no unit. The value of ln(beta(a, b)).
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `a` or `b` is not finite or not above 0. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | The result is not finite in the type. | Change the input so that the result is a finite number. |

- **Example:**

```python
import pyrmathspecial as special

print(special.ln_beta(2.5, 3.5))
```

The example prints this output:

```text
-3.301835269962053
```

- **Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### `gamma_ratio`

- **In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

- **Call:** `gamma_ratio(a: float, b: float) -> float`. The form `gamma_ratio_f32(a: float, b: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | none | the number in the top of the ratio | Must be finite and greater than 0. |
| `b` | `float` | none | the number in the bottom of the ratio | Must be finite and greater than 0. |

- **Result:** `float`, no unit. The value of gamma(a) / gamma(b).
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `a` or `b` is not finite or not above 0. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | The result is larger than the biggest number of the type. | Change the input so that the result is a finite number. |

- **Example:**

```python
import pyrmathspecial as special

print(special.gamma_ratio(10.0, 9.5))
```

The example prints this output:

```text
3.0419357093694575
```

- **Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### `pochhammer`

- **In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

- **Call:** `pochhammer(x: float, n: float) -> float`. The form `pochhammer_f32(x: float, n: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | none | start of the product | Must be finite and greater than 0. |
| `n` | `float` | none | count of factors | Must be finite and at least 0. |

- **Result:** `float`, no unit. The value of gamma(x + n) / gamma(x).
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `x` is not finite or not above 0. | Give a finite number inside the limits of the input. |
| `InvalidInputError` (also `ValueError`) | `n` is not finite or below 0. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | The result is larger than the biggest number of the type. | Change the input so that the result is a finite number. |

- **Example:**

```python
import pyrmathspecial as special

print(special.pochhammer(3.0, 4.0))
```

The example prints this output:

```text
360.0000000000007
```

- **Method:** It uses the gamma ratio method.

### `erf`

- **In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

- **Call:** `erf(x: float) -> float`. The form `erf_f32(x: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | none | a real number | Must be finite. |

- **Result:** `float`, no unit. A value from -1 to 1. It is 0 at `x = 0`.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `x` is not finite. | Give a finite number inside the limits of the input. |
| `NoConvergenceError` (also `ArithmeticError`) | The continued fraction does not converge; this is rare. | Change the input. The method did not reach a result in its step limit. |

- **Example:**

```python
import pyrmathspecial as special

print(special.erf(0.5))
```

The example prints this output:

```text
0.5204998778130465
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfc`

- **In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

- **Call:** `erfc(x: float) -> float`. The form `erfc_f32(x: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | none | a real number | Must be finite. |

- **Result:** `float`, no unit. A value from 0 to 2.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `x` is not finite. | Give a finite number inside the limits of the input. |
| `NoConvergenceError` (also `ArithmeticError`) | The continued fraction does not converge; this is rare. | Change the input. The method did not reach a result in its step limit. |

- **Example:**

```python
import pyrmathspecial as special

print(special.erfc(0.5))
```

The example prints this output:

```text
0.4795001221869535
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfcx`

- **In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

- **Call:** `erfcx(x: float) -> float`. The form `erfcx_f32(x: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | none | a real number | Must be finite. |

- **Result:** `float`, no unit. A positive value. It is 1 at `x = 0`.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `x` is not finite. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | The result is larger than the biggest number of the type, for a very negative `x`. | Change the input so that the result is a finite number. |
| `NoConvergenceError` (also `ArithmeticError`) | The continued fraction does not converge. | Change the input. The method did not reach a result in its step limit. |

- **Example:**

```python
import pyrmathspecial as special

print(special.erfcx(2.0))
```

The example prints this output:

```text
0.2553956763105056
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `dawson`

- **In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

- **Call:** `dawson(x: float) -> float`. The form `dawson_f32(x: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `float` | none | a real number | Must be finite. |

- **Result:** `float`, no unit. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `x` is not finite. | Give a finite number inside the limits of the input. |

- **Example:**

```python
import pyrmathspecial as special

print(special.dawson(1.0))
```

The example prints this output:

```text
0.5380795069127683
```

- **Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### `erf_inv`

- **In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

- **Call:** `erf_inv(p: float) -> float`. The form `erf_inv_f32(p: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `float` | none | a value of the error function | Must be finite and from -1 to 1. |

- **Result:** `float`, no unit. The `x` with `erf(x) = p`.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `p` is not finite or is outside -1 to 1. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | `p` is exactly -1 or 1. | Change the input so that the result is a finite number. |
| `NoConvergenceError` (also `ArithmeticError`) | The solver does not stop within 100 steps. | Change the input. The method did not reach a result in its step limit. |

- **Example:**

```python
import pyrmathspecial as special

print(special.erf_inv(0.5))
```

The example prints this output:

```text
0.4769362762044699
```

- **Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### `erfc_inv`

- **In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

- **Call:** `erfc_inv(q: float) -> float`. The form `erfc_inv_f32(q: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `float` | none | a value of the complementary error function | Must be finite and from 0 to 2. |

- **Result:** `float`, no unit. The `x` with `erfc(x) = q`.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `q` is not finite or is outside 0 to 2. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | `q` is exactly 0 or 2. | Change the input so that the result is a finite number. |
| `NoConvergenceError` (also `ArithmeticError`) | The solver does not stop within 100 steps. | Change the input. The method did not reach a result in its step limit. |

- **Example:**

```python
import pyrmathspecial as special

print(special.erfc_inv(0.5))
```

The example prints this output:

```text
0.4769362762044699
```

- **Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### `gamma_p`

- **In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

- **Call:** `gamma_p(a: float, x: float) -> float`. The form `gamma_p_f32(a: float, x: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | none | shape | Must be finite and greater than 0. |
| `x` | `float` | none | upper limit | Must be finite and at least 0. |

- **Result:** `float`, no unit. A value from 0 to 1 (the regularized lower incomplete gamma function).
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `a` is not finite or not above 0. | Give a finite number inside the limits of the input. |
| `InvalidInputError` (also `ValueError`) | `x` is not finite or is negative. | Give a finite number inside the limits of the input. |
| `NoConvergenceError` (also `ArithmeticError`) | A series or fraction does not converge. | Change the input. The method did not reach a result in its step limit. |
| `NoValueError` (also `ArithmeticError`) | The tail is not finite. | Change the input so that the result is a finite number. |

- **Example:**

```python
import pyrmathspecial as special

print(special.gamma_p(2.0, 1.5))
```

The example prints this output:

```text
0.4421745996289253
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_q`

- **In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

- **Call:** `gamma_q(a: float, x: float) -> float`. The form `gamma_q_f32(a: float, x: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | none | shape | Must be finite and greater than 0. |
| `x` | `float` | none | lower limit | Must be finite and at least 0. |

- **Result:** `float`, no unit. A value from 0 to 1. It is `1 - gamma_p(a, x)`.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `a` is not finite or not above 0. | Give a finite number inside the limits of the input. |
| `InvalidInputError` (also `ValueError`) | `x` is not finite or is negative. | Give a finite number inside the limits of the input. |
| `NoConvergenceError` (also `ArithmeticError`) | A series or fraction does not converge. | Change the input. The method did not reach a result in its step limit. |
| `NoValueError` (also `ArithmeticError`) | The tail is not finite. | Change the input so that the result is a finite number. |

- **Example:**

```python
import pyrmathspecial as special

print(special.gamma_q(2.0, 1.5))
```

The example prints this output:

```text
0.5578254003710748
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_p_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

- **Call:** `gamma_p_inv(a: float, p: float) -> float`. The form `gamma_p_inv_f32(a: float, p: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | none | shape | Must be finite and greater than 0. |
| `p` | `float` | none | a chance | Must be finite and from 0 to 1. |

- **Result:** `float`, no unit. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `a` or `p` is not valid. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | `p` is exactly 1. | Change the input so that the result is a finite number. |
| `NoConvergenceError` (also `ArithmeticError`) | The solver does not converge. | Change the input. The method did not reach a result in its step limit. |

- **Example:**

```python
import pyrmathspecial as special

print(special.gamma_p_inv(2.0, 0.5))
```

The example prints this output:

```text
1.678346990016661
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_q_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

- **Call:** `gamma_q_inv(a: float, q: float) -> float`. The form `gamma_q_inv_f32(a: float, q: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | none | shape | Must be finite and greater than 0. |
| `q` | `float` | none | a chance | Must be finite and from 0 to 1. |

- **Result:** `float`, no unit. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `a` or `q` is not valid. | Give a finite number inside the limits of the input. |
| `NoValueError` (also `ArithmeticError`) | `q` is exactly 0. | Change the input so that the result is a finite number. |
| `NoConvergenceError` (also `ArithmeticError`) | The solver does not converge. | Change the input. The method did not reach a result in its step limit. |

- **Example:**

```python
import pyrmathspecial as special

print(special.gamma_q_inv(2.0, 0.5))
```

The example prints this output:

```text
1.678346990016661
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `beta_inc`

- **In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

- **Call:** `beta_inc(a: float, b: float, x: float) -> float`. The form `beta_inc_f32(a: float, b: float, x: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | none | shape | Must be finite and greater than 0. |
| `b` | `float` | none | shape | Must be finite and greater than 0. |
| `x` | `float` | none | upper limit | Must be finite and from 0 to 1. |

- **Result:** `float`, no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `a`, `b` or `x` is not valid. | Give a finite number inside the limits of the input. |
| `NoConvergenceError` (also `ArithmeticError`) | The continued fraction does not converge. | Change the input. The method did not reach a result in its step limit. |
| `NoValueError` (also `ArithmeticError`) | The result is not finite. | Change the input so that the result is a finite number. |

- **Example:**

```python
import pyrmathspecial as special

print(special.beta_inc(2.0, 3.0, 0.4))
```

The example prints this output:

```text
0.5248
```

- **Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### `beta_inc_inv`

- **In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

- **Call:** `beta_inc_inv(a: float, b: float, p: float) -> float`. The form `beta_inc_inv_f32(a: float, b: float, p: float) -> float` takes the same arguments, rounds them to f32, calculates in f32 and returns the result as a `float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | none | shape | Must be finite and greater than 0. |
| `b` | `float` | none | shape | Must be finite and greater than 0. |
| `p` | `float` | none | a chance | Must be finite and from 0 to 1. Do not use percent. |

- **Result:** `float`, no unit. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.
- **Errors:**

| Exception | Cause | What to correct |
| --- | --- | --- |
| `InvalidInputError` (also `ValueError`) | `a`, `b` or `p` is not valid. | Give a finite number inside the limits of the input. |
| `NoConvergenceError` (also `ArithmeticError`) | The solver does not converge. | Change the input. The method did not reach a result in its step limit. |
| `NoValueError` (also `ArithmeticError`) | A step has no finite value. | Change the input so that the result is a finite number. |

- **Example:**

```python
import pyrmathspecial as special

print(special.beta_inc_inv(2.0, 3.0, 0.5))
```

The example prints this output:

```text
0.38572756813238956
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

## Errors

A failed call raises an exception. The function does not return an error value.

- `SpecialError`: the base class of a failed call.
- `InvalidInputError`: also a `ValueError`. An argument is not finite or is outside its domain.
- `NoValueError`: also an `ArithmeticError`. The result is a pole, an infinite endpoint value or an overflow.
- `NoConvergenceError`: also an `ArithmeticError`. The method reached its iteration limit.
- `LibraryNotFoundError`: also an `OSError`. The import cannot find the shared library.

A `SpecialError` has these attributes:

- `code`: the number of the error.
- `kind`: 1 for invalid input, 2 for no value, 3 for no convergence.
- `kind_name`: the name of the kind, as text.
- `position`: the zero-based index of the argument that caused the error, or -1.
- `name`: the name of that argument.
- `reason`: a short text that tells the cause.

This example catches an invalid input as a `ValueError` and reads the attributes:

```python
import pyrmathspecial as special

try:
    special.erf_inv(2.0)
except ValueError as error:
    print(type(error).__name__)
    print(error.kind_name, error.kind, error.position, error.name)
    print(error.reason)
    print(error.code)
```

The example prints this output:

```text
InvalidInputError
invalid_input 1 0 p
must be finite and inside the domain of the function
257
```

This example catches a pole as an `ArithmeticError`:

```python
import pyrmathspecial as special

try:
    special.gamma(0.0)
except ArithmeticError as error:
    print(type(error).__name__, error.kind_name)
```

The example prints this output:

```text
NoValueError no_value
```

An underflow can round to zero. An underflow is not an error.
The [Python guide](https://github.com/ricemath/ricemath-special/blob/main/docs/python.md) tells more about the package.

## Number types

- The functions without a suffix take `f64` arguments. A Python `float` is an `f64`.
- The `_f32` forms round the arguments to `f32` and calculate in `f32`.
- All functions return a Python `float`. A good `f32` result is widened exactly to `f64`.
- Every argument must be finite. NaN and infinity raise `InvalidInputError`.
- The functions check the arguments in signature order. The error names the first bad argument.

## Accuracy

The results of the package have the same bits as the results of the Rust crate.
The validation report covers 21 root functions with 7,196 test rows: 4,057 rows in `f64` and 3,139 rows in `f32`.
Each test row compares a result with a reference value. The reference values come from mpmath at 60 or more digits.
Other tests use identities and scipy.special.
The `worst` value in the report is the largest error divided by `eps * scale`.
The scale includes input sensitivity, so this value is not an ulp bound.
The largest `worst` value is 6.312 in `f64` (`beta`) and 18.44 in `f32` (`beta_inc_inv`).
These are results for the tested points, not guarantees over the full domain.
See the [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json).

## Release notes

- **Unreleased:** plain-language pages for the library and for each function.
- **0.1.1 (2026-12-11):** the package `pyrmathspecial` on PyPI. It has the 21 functions with their `_f32` forms, the error classes and type stubs. The results match the Rust results bit for bit.
- **0.1.0 (2026-12-08):** first release of the Rust library, with 21 functions for `f32` and `f64`. This version has no Python package.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-special/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
