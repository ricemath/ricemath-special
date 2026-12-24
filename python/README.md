# pyrmathspecial

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb)

This package calculates special functions in Python. A special function is a named formula that many sciences need and that has no simple form. The package works on real numbers, in the `float` type of Python and in a 32-bit form.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the package to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function raises an exception and not a wrong number.
The package needs no other package. You do not need to know Rust: the compiled code is inside the wheel.

## Install

```sh
pip install pyrmathspecial
```

The package is on PyPI, and the newest version is 0.1.1. It supports CPython 3.11 and later versions.
One wheel (`cp311-abi3`) works for all these Python versions.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux).
- macOS x86_64 and arm64 (macOS 11.0 and later).
- Windows amd64.

A wheel has no runtime dependency.
You do not need a compiler to install a wheel.
Then use this import line:

```python
import pyrmathspecial as special
```

See the [install guide](https://github.com/ricemath/ricemath-special/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-special/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-special/blob/main/docs/python-notes.md).

## Quick start

This program calculates gamma, the error function and an f32 gamma value.
The format `.17g` prints 17 significant digits.

```python
import pyrmathspecial as special

print(f"{special.gamma(4.5):.17g}")
print(f"{special.erf(0.5):.17g}")
print(f"{special.gamma_f32(4.5):.9g}")
```

```text
11.63172839656745
0.52049987781304652
11.6317282
```

This program shows an error. The argument `a` must be greater than 0, so the call raises an exception.
The program reads three attributes of the exception.

```python
import pyrmathspecial as special

try:
    special.gamma_p(-1.0, 2.0)
except special.InvalidInputError as error:
    print(error.kind_name)
    print(error.name)
    print(error.reason)
```

```text
invalid_input
a
must be finite and greater than 0
```

## Functions

Each function has an f32 form with the suffix `_f32`, for example `gamma_f32`.
All arguments and results have no unit.
Click a name to go to its section.
The type `float` is the Python float. An f32 function rounds each argument to 32 bits and calculates in 32 bits.
Each section ends with a method line that names the formula. The words used there are plain: a series is a sum of many terms. A continued fraction is a fraction that holds a fraction in its denominator, and so on. A Newton solver is a method that finds an input by repeated better guesses.

| Function | f32 form | What it does |
| --- | --- | --- |
| [`gamma`](#gamma) | `gamma_f32` | Gives the gamma function. |
| [`ln_gamma`](#ln_gamma) | `ln_gamma_f32` | Gives the natural logarithm of the absolute value of gamma. |
| [`gamma_sign`](#gamma_sign) | `gamma_sign_f32` | Tells you if gamma is positive or negative at a point. |
| [`digamma`](#digamma) | `digamma_f32` | Gives the rate of change of ln(gamma) at a point. |
| [`trigamma`](#trigamma) | `trigamma_f32` | Gives the rate of change of digamma at a point. |
| [`beta`](#beta) | `beta_f32` | Gives the beta function. |
| [`ln_beta`](#ln_beta) | `ln_beta_f32` | Gives the natural logarithm of the beta function. |
| [`gamma_ratio`](#gamma_ratio) | `gamma_ratio_f32` | Gives gamma(a) divided by gamma(b) without storing the two big numbers. |
| [`pochhammer`](#pochhammer) | `pochhammer_f32` | Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. |
| [`erf`](#erf) | `erf_f32` | Gives the error function. |
| [`erfc`](#erfc) | `erfc_f32` | Gives 1 minus the error function. |
| [`erfcx`](#erfcx) | `erfcx_f32` | Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. |
| [`dawson`](#dawson) | `dawson_f32` | Gives Dawson's integral. |
| [`erf_inv`](#erf_inv) | `erf_inv_f32` | Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean. |
| [`erfc_inv`](#erfc_inv) | `erfc_inv_f32` | Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy. |
| [`gamma_p`](#gamma_p) | `gamma_p_f32` | Gives the chance that a gamma-distributed random value is at most `x`. |
| [`gamma_q`](#gamma_q) | `gamma_q_f32` | Gives the chance that a gamma-distributed random value is more than `x`. |
| [`gamma_p_inv`](#gamma_p_inv) | `gamma_p_inv_f32` | Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance. |
| [`gamma_q_inv`](#gamma_q_inv) | `gamma_q_inv_f32` | Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit. |
| [`beta_inc`](#beta_inc) | `beta_inc_f32` | Gives the chance that a beta-distributed random value is at most `x`. |
| [`beta_inc_inv`](#beta_inc_inv) | `beta_inc_inv_f32` | Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance. |
| [`struve_h0`](#struve_h0) | `struve_h0_f32` | Gives the Struve function H0 of `x`. It is odd. |
| [`struve_h1`](#struve_h1) | `struve_h1_f32` | Gives the Struve function H1 of `x`. It is even. |
| [`struve_l0`](#struve_l0) | `struve_l0_f32` | Gives the modified Struve function L0 of `x`. It is odd. |
| [`struve_l1`](#struve_l1) | `struve_l1_f32` | Gives the modified Struve function L1 of `x`. It is even. |

### `gamma`

- **In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

- **Call:** `def gamma(x: float) -> float`. The f32 form is `gamma_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Finite (not NaN and not infinite). |

- **Result:** `float`, no unit. The value of gamma at `x`. It is negative for some negative `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): `x` is 0 or a negative whole number. Change the input: the result has no finite value there.
  - `NoValueError` (also `ArithmeticError`): The result is larger than the biggest number of the type. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.gamma(4.5))
  ```

  ```text
  11.63172839656745
  ```

- **Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### `ln_gamma`

- **In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

- **Call:** `def ln_gamma(x: float) -> float`. The f32 form is `ln_gamma_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): `x` is 0 or a negative whole number. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.ln_gamma(1000.0))
  ```

  ```text
  5905.220423209181
  ```

- **Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### `gamma_sign`

- **In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

- **Call:** `def gamma_sign(x: float) -> float`. The f32 form is `gamma_sign_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit. `1` if gamma(x) is positive, `-1` if it is negative.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): `x` is 0 or a negative whole number. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.gamma_sign(-2.5))
  ```

  ```text
  -1.0
  ```

- **Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### `digamma`

- **In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

- **Call:** `def digamma(x: float) -> float`. The f32 form is `digamma_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit. The value of digamma at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): `x` is 0 or a negative whole number. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.digamma(1.0))
  ```

  ```text
  -0.5772156649015323
  ```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `trigamma`

- **In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

- **Call:** `def trigamma(x: float) -> float`. The f32 form is `trigamma_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit. The value of trigamma at `x`. It is positive for `x > 0`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): `x` is 0 or a negative whole number. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.trigamma(1.0))
  ```

  ```text
  1.6449340668482264
  ```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `beta`

- **In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

- **Call:** `def beta(a: float, b: float) -> float`. The f32 form is `beta_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | Shape. | Finite and greater than 0. |
  | `b` | `float` | none | Shape. | Finite and greater than 0. |

- **Result:** `float`, no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `a` or `b` is not finite or not above 0. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is larger than the biggest number of the type. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.beta(2.0, 3.0))
  ```

  ```text
  0.08333333333333333
  ```

- **Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### `ln_beta`

- **In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

- **Call:** `def ln_beta(a: float, b: float) -> float`. The f32 form is `ln_beta_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | Shape. | Finite and greater than 0. |
  | `b` | `float` | none | Shape. | Finite and greater than 0. |

- **Result:** `float`, no unit. The value of ln(beta(a, b)).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `a` or `b` is not finite or not above 0. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite in the type. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.ln_beta(2.0, 3.0))
  ```

  ```text
  -2.4849066497880004
  ```

- **Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### `gamma_ratio`

- **In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

- **Call:** `def gamma_ratio(a: float, b: float) -> float`. The f32 form is `gamma_ratio_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | No unit. | Finite and greater than 0. |
  | `b` | `float` | none | No unit. | Finite and greater than 0. |

- **Result:** `float`, no unit. The value of gamma(a) / gamma(b).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `a` or `b` is not finite or not above 0. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is larger than the biggest number of the type. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.gamma_ratio(5.0, 3.0))
  ```

  ```text
  12.0
  ```

- **Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### `pochhammer`

- **In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

- **Call:** `def pochhammer(x: float, n: float) -> float`. The f32 form is `pochhammer_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Start of the product. | Finite and greater than 0. |
  | `n` | `float` | none | Count of factors. | Finite and at least 0. |

- **Result:** `float`, no unit. The value of gamma(x + n) / gamma(x).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite or not above 0. Pass a finite value inside the limits of the inputs table.
  - `InvalidInputError` (also `ValueError`): `n` is not finite or below 0. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is larger than the biggest number of the type. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.pochhammer(3.0, 4.0))
  ```

  ```text
  360.0000000000007
  ```

- **Method:** It uses the gamma ratio method.

### `erf`

- **In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

- **Call:** `def erf(x: float) -> float`. The f32 form is `erf_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit. A value from -1 to 1. It is 0 at `x = 0`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value inside the limits of the inputs table.
  - `NoConvergenceError` (also `ArithmeticError`): The continued fraction does not converge. Change the input: the method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.erf(0.5))
  ```

  ```text
  0.5204998778130465
  ```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfc`

- **In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

- **Call:** `def erfc(x: float) -> float`. The f32 form is `erfc_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit. A value from 0 to 2.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value inside the limits of the inputs table.
  - `NoConvergenceError` (also `ArithmeticError`): The continued fraction does not converge. Change the input: the method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.erfc(0.5))
  ```

  ```text
  0.4795001221869535
  ```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfcx`

- **In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

- **Call:** `def erfcx(x: float) -> float`. The f32 form is `erfcx_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit. A positive value. It is 1 at `x = 0`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is larger than the biggest number of the type, for a very negative `x`. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The continued fraction does not converge. Change the input: the method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.erfcx(2.0))
  ```

  ```text
  0.2553956763105056
  ```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `dawson`

- **In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

- **Call:** `def dawson(x: float) -> float`. The f32 form is `dawson_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.dawson(1.0))
  ```

  ```text
  0.5380795069127683
  ```

- **Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### `erf_inv`

- **In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

- **Call:** `def erf_inv(p: float) -> float`. The f32 form is `erf_inv_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | none | A value of the error function. | Finite and from -1 to 1. |

- **Result:** `float`, no unit. The `x` with `erf(x) = p`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `p` is not finite or is outside -1 to 1. Pass a finite value inside the limits of the inputs table.
  - `NoConvergenceError` (also `ArithmeticError`): The solver does not stop within 100 steps. Change the input: the method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.erf_inv(0.5))
  ```

  ```text
  0.4769362762044699
  ```

- **Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### `erfc_inv`

- **In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

- **Call:** `def erfc_inv(q: float) -> float`. The f32 form is `erfc_inv_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | `float` | none | A value of the complementary error function. | Finite and from 0 to 2. |

- **Result:** `float`, no unit. The `x` with `erfc(x) = q`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `q` is not finite or is outside 0 to 2. Pass a finite value inside the limits of the inputs table.
  - `NoConvergenceError` (also `ArithmeticError`): The solver does not stop within 100 steps. Change the input: the method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.erfc_inv(0.5))
  ```

  ```text
  0.4769362762044699
  ```

- **Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### `gamma_p`

- **In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

- **Call:** `def gamma_p(a: float, x: float) -> float`. The f32 form is `gamma_p_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | Shape. | Finite and greater than 0. |
  | `x` | `float` | none | Upper limit. | Finite and at least 0. |

- **Result:** `float`, no unit. A value from 0 to 1 (the regularized lower incomplete gamma function).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `a` is not finite or not above 0. Pass a finite value inside the limits of the inputs table.
  - `InvalidInputError` (also `ValueError`): `x` is not finite or is negative. Pass a finite value inside the limits of the inputs table.
  - `NoConvergenceError` (also `ArithmeticError`): A series or fraction does not converge. Change the input: the method did not converge. Try a less extreme value.
  - `NoValueError` (also `ArithmeticError`): The tail is not finite. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.gamma_p(2.0, 1.5))
  ```

  ```text
  0.4421745996289253
  ```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_q`

- **In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

- **Call:** `def gamma_q(a: float, x: float) -> float`. The f32 form is `gamma_q_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | Shape. | Finite and greater than 0. |
  | `x` | `float` | none | Lower limit. | Finite and at least 0. |

- **Result:** `float`, no unit. A value from 0 to 1. It is `1 - gamma_p(a, x)`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `a` is not finite or not above 0. Pass a finite value inside the limits of the inputs table.
  - `InvalidInputError` (also `ValueError`): `x` is not finite or is negative. Pass a finite value inside the limits of the inputs table.
  - `NoConvergenceError` (also `ArithmeticError`): A series or fraction does not converge. Change the input: the method did not converge. Try a less extreme value.
  - `NoValueError` (also `ArithmeticError`): The tail is not finite. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.gamma_q(2.0, 1.5))
  ```

  ```text
  0.5578254003710748
  ```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_p_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

- **Call:** `def gamma_p_inv(a: float, p: float) -> float`. The f32 form is `gamma_p_inv_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | Shape. | Finite and greater than 0. |
  | `p` | `float` | none | A chance. | Finite and from 0 to 1. |

- **Result:** `float`, no unit. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `a` or `p` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoConvergenceError` (also `ArithmeticError`): The solver does not converge. Change the input: the method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.gamma_p_inv(2.0, 0.5))
  ```

  ```text
  1.678346990016661
  ```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_q_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

- **Call:** `def gamma_q_inv(a: float, q: float) -> float`. The f32 form is `gamma_q_inv_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | Shape. | Finite and greater than 0. |
  | `q` | `float` | none | A chance. | Finite and from 0 to 1. |

- **Result:** `float`, no unit. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `a` or `q` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoConvergenceError` (also `ArithmeticError`): The solver does not converge. Change the input: the method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.gamma_q_inv(2.0, 0.5))
  ```

  ```text
  1.678346990016661
  ```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `beta_inc`

- **In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

- **Call:** `def beta_inc(a: float, b: float, x: float) -> float`. The f32 form is `beta_inc_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | Shape. | Finite and greater than 0. |
  | `b` | `float` | none | Shape. | Finite and greater than 0. |
  | `x` | `float` | none | Upper limit. | Finite and from 0 to 1. |

- **Result:** `float`, no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `a`, `b` or `x` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoConvergenceError` (also `ArithmeticError`): The continued fraction does not converge. Change the input: the method did not converge. Try a less extreme value.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.beta_inc(2.0, 3.0, 0.4))
  ```

  ```text
  0.5248
  ```

- **Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### `beta_inc_inv`

- **In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

- **Call:** `def beta_inc_inv(a: float, b: float, p: float) -> float`. The f32 form is `beta_inc_inv_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | Shape. | Finite and greater than 0. |
  | `b` | `float` | none | Shape. | Finite and greater than 0. |
  | `p` | `float` | none | A chance. | Finite and from 0 to 1. Do not use percent. |

- **Result:** `float`, no unit. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `a`, `b` or `p` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoConvergenceError` (also `ArithmeticError`): The solver does not converge. Change the input: the method did not converge. Try a less extreme value.
  - `NoValueError` (also `ArithmeticError`): A step has no finite value. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.beta_inc_inv(2.0, 3.0, 0.5))
  ```

  ```text
  0.38572756813238956
  ```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `struve_h0`

- **In plain words:** Gives the Struve function H0 of `x`. It is odd. Use it for problems with waves and fluid flow.

- **Call:** `def struve_h0(x: float) -> float`. The f32 form is `struve_h0_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of H0 at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value.
  - `NoValueError` (also `ArithmeticError`): A step has no finite value. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.struve_h0(1.0))
  ```

  ```text
  0.568656627048288
  ```

- **Method:** A power series for small `abs(x)`. A Hankel expansion and an asymptotic series for large `abs(x)`.

### `struve_h1`

- **In plain words:** Gives the Struve function H1 of `x`. It is even. Use it for problems with waves and fluid flow.

- **Call:** `def struve_h1(x: float) -> float`. The f32 form is `struve_h1_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of H1 at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value.
  - `NoValueError` (also `ArithmeticError`): A step has no finite value. Change the input: the result has no finite value there.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.struve_h1(1.0))
  ```

  ```text
  0.19845733620194442
  ```

- **Method:** A power series for small `abs(x)`. A Hankel expansion and an asymptotic series for large `abs(x)`.

### `struve_l0`

- **In plain words:** Gives the modified Struve function L0 of `x`. It is odd. Use it for problems with waves and fluid flow.

- **Call:** `def struve_l0(x: float) -> float`. The f32 form is `struve_l0_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of L0 at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value.
  - `NoValueError` (also `ArithmeticError`): The result overflows. This happens when `abs(x)` is above about 713 in f64. Use a smaller `x`.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.struve_l0(1.0))
  ```

  ```text
  0.7102431859378909
  ```

- **Method:** A power series with positive terms.

### `struve_l1`

- **In plain words:** Gives the modified Struve function L1 of `x`. It is even. Use it for problems with waves and fluid flow.

- **Call:** `def struve_l1(x: float) -> float`. The f32 form is `struve_l1_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of L1 at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not finite. Pass a finite value.
  - `NoValueError` (also `ArithmeticError`): The result overflows. This happens when `abs(x)` is above about 713 in f64. Use a smaller `x`.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.struve_l1(1.0))
  ```

  ```text
  0.22676438105580865
  ```

- **Method:** A power series with positive terms.

The package also gives `__version__`, the version of the library, as a `str`.

## Errors

A failed call raises an exception. The function does not return an error value.
Every error class has `SpecialError` as base class.

- `SpecialError`: the base class of a failed call. Its base class is `Exception`.
- `InvalidInputError`: also a `ValueError`. An argument is not finite or is outside its limits. Correct the argument.
- `NoValueError`: also an `ArithmeticError`. The result is a pole, an infinite end value or an overflow. A pole is a point where the function has no finite value. Change the argument.
- `NoConvergenceError`: also an `ArithmeticError`. The method reached its iteration limit. Change the argument.
- `LibraryNotFoundError`: also an `OSError`. The import cannot find the shared library of the package. See the [Python guide](https://github.com/ricemath/ricemath-special/blob/main/docs/python.md).

A `SpecialError` has these attributes:

- `code`: the number of the error.
- `kind`: 1 for invalid input, 2 for no value, 3 for no convergence.
- `kind_name`: the kind as text: `invalid_input`, `no_value` or `no_convergence`.
- `position`: the zero-based index of the bad argument, or -1 when the result has no value.
- `name`: the name of the bad argument. It is empty when `position` is -1.
- `reason`: a short text that says why the call failed.

This program catches a pole of gamma:

```python
import pyrmathspecial as special

try:
    special.gamma(-3.0)
except special.NoValueError as error:
    print(error.kind_name)
    print(error.kind)
    print(error.position)
    print(error.reason)
except special.SpecialError as error:
    print("other error:", error.code)
```

```text
no_value
2
-1
the argument is a pole of the function
```

You can also catch the built-in base class. This program catches a `ValueError`:

```python
import pyrmathspecial as special

try:
    special.gamma_p(-1.0, 2.0)
except ValueError as error:
    print(type(error).__name__)
    print(error.position)
    print(error)
```

```text
InvalidInputError
0
invalid_input: a: must be finite and greater than 0
```

An underflow can round to zero. An underflow is not an error.
The functions check the arguments in signature order, so the first bad argument is the one that the error names.

## Number types

- The functions without a suffix take `float` arguments and calculate in f64 (64-bit floating point).
- The `_f32` functions round each argument to f32 (32-bit floating point) and calculate in f32.
- All functions return a Python `float`. A good f32 result is widened exactly to a Python `float`.
- Every argument must be finite: not NaN (not a number) and not infinite.
- The type stubs of the package (`py.typed`) give each function the type `float`.

## Accuracy

The results of the package have the same bits as the results of the Rust library that it uses.
The validation report covers 21 root functions with 7,196 test cases: 4,057 cases in f64 and 3,139 cases in f32.
The test cases compare the results with mpmath at 60 or more digits.
They also use other identities and scipy.special.
The `worst` value in the report is the largest error divided by `eps * scale`.
The word `eps` means the smallest step of the number type. The scale includes how much the input changes the result, so this value is not a bound in units in the last place.
The largest `worst` value is 6.312 in f64 (`beta`) and 18.44 in f32 (`beta_inc_inv`).
These are results for the test cases, not guarantees over the full domain.
See the [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json)
and the [Python guide](https://github.com/ricemath/ricemath-special/blob/main/docs/python.md) for the details.

## Release notes

Newest first. The [full changelog](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.md) has all notes.

- **0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1 (2026-12-11):** first release of `pyrmathspecial` on PyPI. It has the 21 functions below, each in f64 and in f32, with the error classes and the type stubs. Wheels contain a compiled module and need no dependency.
- **0.1.0 (2026-12-08):** first release of the library that the package uses. It has the 21 functions, input checks and a validation report. The package was not on PyPI in this version.

## Uncertain inputs

A guide for all languages: [numbers with an uncertainty](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/numbers-with-an-uncertainty.md).

A measurement is any object with numeric `nominal` and `std_dev` attributes. The same function
accepts it in place of a number, next to plain numbers or other measurements. Plain calls do not
change. This example compares the two calls side by side:

```python
import pyrmathspecial as special


class Measurement:
    """A first-order measurement: a nominal value and a standard deviation."""

    def __init__(self, nominal: float, std_dev: float) -> None:
        """Keep the two numbers."""
        self.nominal = nominal
        self.std_dev = std_dev

    def __sub__(self, shift: float) -> "Measurement":
        return Measurement(self.nominal - shift, self.std_dev)

    def __rmul__(self, scale: float) -> "Measurement":
        return Measurement(scale * self.nominal, abs(scale) * self.std_dev)

    def __radd__(self, shift: float) -> "Measurement":
        return Measurement(shift + self.nominal, self.std_dev)


plain = special.erf(0.5)
measured = special.erf(Measurement(0.5, 0.01))
print(plain)
print(measured.nominal, measured.std_dev)
```

```text
0.5204998778130465
0.5204998778130465 0.008787825789354447
```

The result is built with your operators as `value + sum(g[i] * (x[i] - x[i].nominal))`, where the
gradient `g` comes from the C library. If a measurement has a `covariance(other)` method, the
correlations go to the C library, and the same object in two arguments has correlation 1. A
nominal value out of range, or a negative or non-finite `std_dev`, raises the usual error classes
and the message names `std_dev` or the input. An input near a limit issues `special.NearLimitWarning`
(a `UserWarning`) that names the input. An output without a valid deviation raises
`special.SpecialError`. The Struve functions and `gamma_sign` take plain numbers only, and a list or
an array of measurements raises `TypeError`.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-special/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
