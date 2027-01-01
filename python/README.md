# pyrmathspecial

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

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

If the registry does not have this version, build it from the source; see the [source build steps](https://github.com/ricemath/ricemath-special/blob/main/docs/python-install.md).

The package is on PyPI. It supports CPython 3.11 and later versions.
One wheel (`cp311-abi3`) works for all these Python versions.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux).
- macOS x86_64 and arm64 (macOS 11.0 and later).
- Windows amd64.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS, Windows (CPython 3.11 and later) | wheel `cp311-abi3` | on PyPI |
| Other platforms with a Rust compiler (for example FreeBSD, riscv64, ppc64le) | source package (`.tar.gz`) | build from source |
| Free-threaded Python 3.14t | wheel built with the `free-threaded` feature | install from source if needed |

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
| [`fresnel_c`](#fresnel_c) | `fresnel_c_f32` | Gives the Fresnel cosine integral C(x), the integral of cos(pi t^2 / 2) from 0 to x. |
| [`fresnel_s`](#fresnel_s) | `fresnel_s_f32` | Gives the Fresnel sine integral S(x), the integral of sin(pi t^2 / 2) from 0 to x. |
| [`fresnel_f`](#fresnel_f) | `fresnel_f_f32` | Gives the Fresnel auxiliary function f(x) (DLMF 7.2.10) for the large-argument form of C and S. |
| [`fresnel_g`](#fresnel_g) | `fresnel_g_f32` | Gives the Fresnel auxiliary function g(x) (DLMF 7.2.11) for the large-argument form of C and S. |
| [`sin_integral`](#sin_integral) | `sin_integral_f32` | Gives the sine integral Si(x), the integral of sin(t) / t from 0 to x. |
| [`sin_integral_si`](#sin_integral_si) | `sin_integral_si_f32` | Gives the shifted sine integral si(x) = Si(x) - pi/2. |
| [`cos_integral`](#cos_integral) | `cos_integral_f32` | Gives the cosine integral Ci(x), gamma + ln(x) plus the integral of (cos(t) - 1) / t from 0 to x. |
| [`cos_integral_cin`](#cos_integral_cin) | `cos_integral_cin_f32` | Gives the entire cosine integral Cin(x), the integral of (1 - cos(t)) / t from 0 to x. |
| [`sinh_integral`](#sinh_integral) | `sinh_integral_f32` | Gives the hyperbolic sine integral Shi(x), the integral of sinh(t) / t from 0 to x. |
| [`cosh_integral`](#cosh_integral) | `cosh_integral_f32` | Gives the hyperbolic cosine integral Chi(x), gamma + ln(x) plus the integral of (cosh(t) - 1) / t from 0 to x. |
| [`trig_integral_f`](#trig_integral_f) | `trig_integral_f_f32` | Gives the auxiliary function f(x) (DLMF 6.2.17) of the sine and cosine integrals. |
| [`trig_integral_g`](#trig_integral_g) | `trig_integral_g_f32` | Gives the auxiliary function g(x) (DLMF 6.2.18) of the sine and cosine integrals. |
| [`fresnel`](#fresnel) | `fresnel_f32` | Gives both Fresnel integrals, S(x) and C(x), as a pair in one call. |
| [`sin_cos_integral`](#sin_cos_integral) | `sin_cos_integral_f32` | Gives the sine integral Si(x) and the cosine integral Ci(x) as a pair in one call. |
| [`expint_ein`](#expint_ein) | `expint_ein_f32` | Gives the entire exponential integral Ein(x), the integral of (1 - exp(-t)) / t from 0 to x. |
| [`expint_ei`](#expint_ei) | `expint_ei_f32` | Gives the exponential integral Ei(x), the principal value of the integral of exp(t) / t from minus infinity to x. |
| [`expint_ei_scaled`](#expint_ei_scaled) | `expint_ei_scaled_f32` | Gives exp(-x) times Ei(x). |
| [`log_integral`](#log_integral) | `log_integral_f32` | Gives the logarithmic integral li(x), the integral of 1 / ln(t) from 0 to x. |
| [`log_integral_offset`](#log_integral_offset) | `log_integral_offset_f32` | Gives the offset logarithmic integral Li(x) = li(x) - li(2). |
| [`log1pexp`](#log1pexp) | `log1pexp_f32` | Gives ln(1 + e^x) without overflow. It is the softplus function. |
| [`log1mexp`](#log1mexp) | `log1mexp_f32` | Gives ln(1 - e^x) for x at most 0. It stays exact for small absolute x. |
| [`logaddexp`](#logaddexp) | `logaddexp_f32` | Gives ln(e^a + e^b) without overflow. |
| [`logsubexp`](#logsubexp) | `logsubexp_f32` | Gives ln(e^a - e^b) for a at least b. |
| [`logit`](#logit) | `logit_f32` | Gives ln(p / (1 - p)), the inverse of expit. |
| [`expit`](#expit) | `expit_f32` | Gives 1 / (1 + e^-x), the logistic function. |
| [`log_expit`](#log_expit) | `log_expit_f32` | Gives ln(expit(x)) without loss for large |x|. |
| [`xlogy`](#xlogy) | `xlogy_f32` | Gives x times ln(y), and 0 when x is 0. |
| [`xlog1py`](#xlog1py) | `xlog1py_f32` | Gives x times ln(1 + y), and 0 when x is 0. |
| [`entr`](#entr) | `entr_f32` | Gives the entropy term -x ln(x) for x at least 0. |
| [`rel_entr`](#rel_entr) | `rel_entr_f32` | Gives the relative entropy term x ln(x / y). |
| [`sinc`](#sinc) | `sinc_f32` | Gives sin(x) / x, and 1 at 0. |
| [`sinc_pi`](#sinc_pi) | `sinc_pi_f32` | Gives sin(pi x) / (pi x), and 1 at 0. It is the NumPy sinc. |
| [`cosm1`](#cosm1) | `cosm1_f32` | Gives cos(x) - 1 without loss for small x. |
| [`exprel`](#exprel) | `exprel_f32` | Gives (e^x - 1) / x, and 1 at 0. |
| [`powm1`](#powm1) | `powm1_f32` | Gives x^y - 1 without loss when x^y is near 1. |
| [`sqrt1pm1`](#sqrt1pm1) | `sqrt1pm1_f32` | Gives sqrt(1 + x) - 1 without loss for small x. |
| [`log1pmx`](#log1pmx) | `log1pmx_f32` | Gives ln(1 + x) - x without loss for small x. |
| [`hypot3`](#hypot3) | `hypot3_f32` | Gives sqrt(x^2 + y^2 + z^2) without overflow. |
| [`logsumexp`](#logsumexp) | `logsumexp_f32` | Gives ln(e^x0 + e^x1 + ...) for a list of numbers, without overflow. |
| [`logsumexp_weighted`](#logsumexp_weighted) | `logsumexp_weighted_f32` | Gives ln|sum(w_i e^x_i)| and the sign of the sum. |
| [`hyp1f1`](#hyp1f1) | `hyp1f1_f32` | Gives Kummer's confluent hypergeometric function M(a, b, x), also written 1F1. |
| [`hyp1f1_regularized`](#hyp1f1_regularized) | `hyp1f1_regularized_f32` | Gives M(a, b, x) divided by gamma(b). It stays finite when b is 0 or a negative whole number. |
| [`hyperu`](#hyperu) | `hyperu_f32` | Gives the Tricomi confluent hypergeometric function U(a, b, x). |
| [`hyp2f1`](#hyp2f1) | `hyp2f1_f32` | Gives the Gauss hypergeometric function 2F1(a, b; c; x) for a real `x`. |
| [`hyp2f1_regularized`](#hyp2f1_regularized) | `hyp2f1_regularized_f32` | Gives 2F1(a, b; c; x) divided by gamma(c). It stays finite when c is 0 or a negative whole number. |
| [`polylog`](#polylog) | `polylog_f32` | Gives the polylogarithm Li_s(x) of real order `s`. |
| [`fermi_dirac`](#fermi_dirac) | `fermi_dirac_f32` | Gives the complete Fermi-Dirac integral of real order `s`. |
| [`fermi_dirac_minus_half`](#fermi_dirac_minus_half) | `fermi_dirac_minus_half_f32` | Gives the Fermi-Dirac integral of order -1/2. |
| [`fermi_dirac_half`](#fermi_dirac_half) | `fermi_dirac_half_f32` | Gives the Fermi-Dirac integral of order 1/2. |
| [`fermi_dirac_three_halves`](#fermi_dirac_three_halves) | `fermi_dirac_three_halves_f32` | Gives the Fermi-Dirac integral of order 3/2. |
| [`bose_einstein`](#bose_einstein) | `bose_einstein_f32` | Gives the complete Bose-Einstein integral of real order `s`. |
| [`ln_hyp1f1`](#ln_hyp1f1) | `ln_hyp1f1_f32` | Gives the natural logarithm of |M(a, b, x)| and the sign of M, as a pair. Use it when M is too big to store. |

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

### `beta_inc_c`

- **In plain words:** Gives the upper tail `1 - beta_inc(a, b, x)` without loss of digits near 1. Use it when the chance is very close to 1.

- **Call:** `def beta_inc_c(a: float, b: float, x: float) -> float`. The f32 form is `beta_inc_c_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | Shape. | Finite and greater than 0. |
  | `b` | `float` | none | Shape. | Finite and greater than 0. |
  | `x` | `float` | none | Upper limit. | Finite and from 0 to 1. |

- **Result:** `float`, no unit. A value from 0 to 1 (the complement of the regularized incomplete beta function).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `a`, `b`, `x` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.beta_inc_c(2.0, 3.0, 0.4))
  ```

  ```text
  0.47519999999999996
  ```

- **Method:** The same continued fraction as `beta_inc`, taken from the other side.

### `binomial`

- **In plain words:** Gives the binomial coefficient: the number of ways to choose `k` items from `n`.

- **Call:** `def binomial(n: float, k: float) -> float`. The f32 form is `binomial_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `float` | none | Number of items. | Finite. |
  | `k` | `float` | none | Number chosen. | Finite. |

- **Result:** `float`, no unit. A `float` (the binomial coefficient). It is 1 for `k = 0`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n`, `k` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.binomial(10.0, 3.0))
  ```

  ```text
  120.0
  ```

- **Method:** A ratio of gamma functions, rounded for whole `k`.

### `binomial_cdf`

- **In plain words:** Gives the chance of at most `k` successes in `n` trials with success chance `p`.

- **Call:** `def binomial_cdf(k: float, n: float, p: float) -> float`. The f32 form is `binomial_cdf_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | `float` | none | Number of successes. | Finite and from 0 to `n`. |
  | `n` | `float` | none | Number of trials. | Finite and 0 or more. |
  | `p` | `float` | none | Chance of one success. | Finite and from 0 to 1. |

- **Result:** `float`, no unit. A value from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `k`, `n`, `p` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.binomial_cdf(3.0, 10.0, 0.4))
  ```

  ```text
  0.3822806016000005
  ```

- **Method:** The regularized incomplete beta function.

### `dilog`

- **In plain words:** Gives the dilogarithm (Spence function) of `x`.

- **Call:** `def dilog(x: float) -> float`. The f32 form is `dilog_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Argument. | Finite and at most 1. |

- **Result:** `float`, no unit. A `float`, no unit. `dilog(0)` is 0 and `dilog(1)` is pi squared over 6.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.dilog(0.5))
  ```

  ```text
  0.5822405264650125
  ```

- **Method:** Series and inversion formulas by range.

### `dirichlet_eta`

- **In plain words:** Gives the Dirichlet eta function, the alternating zeta series.

- **Call:** `def dirichlet_eta(s: float) -> float`. The f32 form is `dirichlet_eta_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s` | `float` | none | Argument. | Finite. |

- **Result:** `float`, no unit. A `float`, no unit. `dirichlet_eta(1)` is ln 2.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `s` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.dirichlet_eta(2.0))
  ```

  ```text
  0.8224670334241132
  ```

- **Method:** Computed from the zeta function: `(1 - 2^(1-s)) * zeta(s)`.

### `expint_e1`

- **In plain words:** Gives the exponential integral E1 of `x`.

- **Call:** `def expint_e1(x: float) -> float`. The f32 form is `expint_e1_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Argument. | Finite and greater than 0. |

- **Result:** `float`, no unit. A `float`, no unit. It is positive.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.expint_e1(1.0))
  ```

  ```text
  0.2193839343955205
  ```

- **Method:** A series for small `x` and a continued fraction for large `x`.

### `expint_en`

- **In plain words:** Gives the exponential integral E_n of `x` for a whole order `n`.

- **Call:** `def expint_en(n: float, x: float) -> float`. The f32 form is `expint_en_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `float` | none | Order (a whole number). | 0 or more. |
  | `x` | `float` | none | Argument. | Finite and 0 or more. |

- **Result:** `float`, no unit. A `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n`, `x` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.expint_en(2, 1.0))
  ```

  ```text
  0.14849550677592194
  ```

- **Method:** A recurrence from E1 and a continued fraction.

### `f_cdf`

- **In plain words:** Gives the chance that an F-distributed value is at most `x`.

- **Call:** `def f_cdf(d1: float, d2: float, x: float) -> float`. The f32 form is `f_cdf_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d1` | `float` | none | Degrees of freedom of the numerator. | Finite and greater than 0. |
  | `d2` | `float` | none | Degrees of freedom of the denominator. | Finite and greater than 0. |
  | `x` | `float` | none | Value. | Finite and 0 or more. |

- **Result:** `float`, no unit. A value from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `d1`, `d2`, `x` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.f_cdf(3.0, 5.0, 2.0))
  ```

  ```text
  0.7673760819999214
  ```

- **Method:** The regularized incomplete beta function.

### `f_sf`

- **In plain words:** Gives the chance that an F-distributed value is greater than `x` (the upper tail).

- **Call:** `def f_sf(d1: float, d2: float, x: float) -> float`. The f32 form is `f_sf_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d1` | `float` | none | Degrees of freedom of the numerator. | Finite and greater than 0. |
  | `d2` | `float` | none | Degrees of freedom of the denominator. | Finite and greater than 0. |
  | `x` | `float` | none | Value. | Finite and 0 or more. |

- **Result:** `float`, no unit. A value from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `d1`, `d2`, `x` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.f_sf(3.0, 5.0, 2.0))
  ```

  ```text
  0.23262391800007862
  ```

- **Method:** The complement of the incomplete beta function, without loss of digits.

### `hurwitz_zeta`

- **In plain words:** Gives the Hurwitz zeta function: the sum of `1/(k+q)^s` for `k` from 0.

- **Call:** `def hurwitz_zeta(s: float, q: float) -> float`. The f32 form is `hurwitz_zeta_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s` | `float` | none | Exponent. | Finite and greater than 1. |
  | `q` | `float` | none | Shift. | Finite and greater than 0. |

- **Result:** `float`, no unit. A `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `s`, `q` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.hurwitz_zeta(2.0, 1.0))
  ```

  ```text
  1.6449340668482264
  ```

- **Method:** Euler-Maclaurin summation.

### `ln_binomial`

- **In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too large for a `float`.

- **Call:** `def ln_binomial(n: float, k: float) -> float`. The f32 form is `ln_binomial_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `float` | none | Number of items. | Finite. |
  | `k` | `float` | none | Number chosen. | Finite. |

- **Result:** `float`, no unit. A `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n`, `k` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.ln_binomial(100.0, 40.0))
  ```

  ```text
  64.79056241713451
  ```

- **Method:** Differences of `ln_gamma` values.

### `ln_erfc`

- **In plain words:** Gives the natural logarithm of `erfc(x)` without underflow for large `x`.

- **Call:** `def ln_erfc(x: float) -> float`. The f32 form is `ln_erfc_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Argument. | Finite. |

- **Result:** `float`, no unit. A `float`, no unit. It is 0 or less.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.ln_erfc(10.0))
  ```

  ```text
  -102.87988902484489
  ```

- **Method:** Uses `erfcx` for large `x`.

### `ln_normal_cdf`

- **In plain words:** Gives the natural logarithm of the standard normal distribution function without underflow in the far tail.

- **Call:** `def ln_normal_cdf(x: float) -> float`. The f32 form is `ln_normal_cdf_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Argument. | Finite. |

- **Result:** `float`, no unit. A `float`, no unit. It is 0 or less.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.ln_normal_cdf(-10.0))
  ```

  ```text
  -53.23128515051246
  ```

- **Method:** Uses `ln_erfc`.

### `ln_normal_quantile`

- **In plain words:** Gives the `x` for which the natural logarithm of the standard normal distribution function is `ln_p`.

- **Call:** `def ln_normal_quantile(ln_p: float) -> float`. The f32 form is `ln_normal_quantile_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `ln_p` | `float` | none | Logarithm of a chance. | Finite and 0 or less. |

- **Result:** `float`, no unit. A `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `ln_p` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.ln_normal_quantile(-2.0))
  ```

  ```text
  -1.1015196284987503
  ```

- **Method:** A start value, then Newton steps on `ln_normal_cdf`.

### `ln_pochhammer`

- **In plain words:** Gives the natural logarithm of the rising factorial `x (x+1) ... (x+n-1)`.

- **Call:** `def ln_pochhammer(x: float, n: float) -> float`. The f32 form is `ln_pochhammer_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Start. | Finite. |
  | `n` | `float` | none | Number of factors. | Finite and 0 or more. |

- **Result:** `float`, no unit. A `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x`, `n` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.ln_pochhammer(2.5, 4.0))
  ```

  ```text
  5.377879189384223
  ```

- **Method:** Difference of `ln_gamma` values.

### `normal_cdf`

- **In plain words:** Gives the chance that a standard normal value is at most `x`.

- **Call:** `def normal_cdf(x: float) -> float`. The f32 form is `normal_cdf_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | Argument. | Finite. |

- **Result:** `float`, no unit. A value from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.normal_cdf(1.0))
  ```

  ```text
  0.8413447460685428
  ```

- **Method:** Computed with `erfc` for good relative accuracy in the tails.

### `normal_quantile`

- **In plain words:** Gives the `x` for which `normal_cdf(x) = p`.

- **Call:** `def normal_quantile(p: float) -> float`. The f32 form is `normal_quantile_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | none | A chance. | Finite and from 0 to 1. Do not use percent. |

- **Result:** `float`, no unit. A `float`, no unit. It is minus infinity for `p = 0` only as an error.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `p` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.normal_quantile(0.975))
  ```

  ```text
  1.9599639845400538
  ```

- **Method:** A rational start value and refinement.

### `normal_quantile_upper`

- **In plain words:** Gives the `x` for which the upper tail of the standard normal distribution is `q`.

- **Call:** `def normal_quantile_upper(q: float) -> float`. The f32 form is `normal_quantile_upper_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | `float` | none | An upper-tail chance. | Finite and from 0 to 1. Do not use percent. |

- **Result:** `float`, no unit. A `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `q` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.normal_quantile_upper(0.025))
  ```

  ```text
  1.9599639845400547
  ```

- **Method:** The same solver as `normal_quantile`, on the upper tail.

### `polygamma`

- **In plain words:** Gives the polygamma function: the `n`-th derivative of `digamma`.

- **Call:** `def polygamma(n: float, x: float) -> float`. The f32 form is `polygamma_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `float` | none | Order (a whole number). | 0 or more. |
  | `x` | `float` | none | Argument. | Finite and greater than 0. |

- **Result:** `float`, no unit. A `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n`, `x` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.polygamma(2, 1.5))
  ```

  ```text
  -0.82879664423432
  ```

- **Method:** Recurrence to a large `x`, then an asymptotic series.

### `student_t_cdf`

- **In plain words:** Gives the chance that a Student t value with `df` degrees of freedom is at most `t`.

- **Call:** `def student_t_cdf(df: float, t: float) -> float`. The f32 form is `student_t_cdf_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `df` | `float` | none | Degrees of freedom. | Finite and greater than 0. |
  | `t` | `float` | none | Value. | Finite. |

- **Result:** `float`, no unit. A value from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `df`, `t` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.student_t_cdf(5.0, 2.0))
  ```

  ```text
  0.9490302605850708
  ```

- **Method:** The regularized incomplete beta function.

### `zeta`

- **In plain words:** Gives the Riemann zeta function.

- **Call:** `def zeta(s: float) -> float`. The f32 form is `zeta_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s` | `float` | none | Argument. | Finite and not 1. |

- **Result:** `float`, no unit. A `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `s` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.zeta(2.0))
  ```

  ```text
  1.6449340668482264
  ```

- **Method:** Euler-Maclaurin summation and the reflection formula.

### `zetac`

- **In plain words:** Gives `zeta(s) - 1` without loss of digits for large `s`.

- **Call:** `def zetac(s: float) -> float`. The f32 form is `zetac_f32` with the same arguments. A measured argument (an object with `nominal` and `std_dev`) gives a result with `nominal` and `std_dev`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s` | `float` | none | Argument. | Finite and not 1. |

- **Result:** `float`, no unit. A `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `s` is not valid. Pass a finite value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The result is not finite. Change the input: the result has no finite value there.
  - `NoConvergenceError` (also `ArithmeticError`): The method did not converge. Try a less extreme value.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.zetac(10.0))
  ```

  ```text
  0.0009945751278180855
  ```

- **Method:** A direct series for large `s`, otherwise `zeta(s) - 1`.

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

### `log1pexp`

- **In plain words:** Gives ln(1 + e^x) without overflow. It is the softplus function.

- **Call:** `def log1pexp(x: float) -> float`. The f32 form is `log1pexp_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. ln(1 + e^x).
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.log1pexp(30.0))
  ```

  ```text
  30.000000000000092
  ```

- **Method:** x + ln(1 + e^-x) above 0, ln(1 + e^x) below.

### `log1mexp`

- **In plain words:** Gives ln(1 - e^x) for x at most 0. It stays exact for small absolute x.

- **Call:** `def log1mexp(x: float) -> float`. The f32 form is `log1mexp_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | At most 0. |

- **Result:** `float`, no unit. ln(1 - e^x). It is -infinity at 0.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is more than 0. Pass a value at most 0.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.log1mexp(-1e-10))
  ```

  ```text
  -23.025850929990458
  ```

- **Method:** ln(-expm1(x)) near 0 and ln_1p(-e^x) far from 0.

### `logaddexp`

- **In plain words:** Gives ln(e^a + e^b) without overflow.

- **Call:** `def logaddexp(a: float, b: float) -> float`. The f32 form is `logaddexp_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | A real number. | Any. |
  | `b` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. ln(e^a + e^b).
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.logaddexp(1000.0, 1000.0))
  ```

  ```text
  1000.6931471805599
  ```

- **Method:** The larger argument plus ln_1p of e to the difference.

### `logsubexp`

- **In plain words:** Gives ln(e^a - e^b) for a at least b.

- **Call:** `def logsubexp(a: float, b: float) -> float`. The f32 form is `logsubexp_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | A real number. | At least `b`. |
  | `b` | `float` | none | A real number. | At most `a`. |

- **Result:** `float`, no unit. ln(e^a - e^b).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `a` is less than `b`. Swap or change the arguments.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.logsubexp(2.0, 1.0))
  ```

  ```text
  1.5413248546129181
  ```

- **Method:** a + log1mexp(b - a).

### `logit`

- **In plain words:** Gives ln(p / (1 - p)), the inverse of expit.

- **Call:** `def logit(p: float) -> float`. The f32 form is `logit_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | none | A chance. | From 0 to 1. |

- **Result:** `float`, no unit. ln(p / (1 - p)). It is -infinity at 0 and +infinity at 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `p` is outside 0 to 1. Pass a chance.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.logit(0.25))
  ```

  ```text
  -1.0986122886681096
  ```

- **Method:** ln_1p of (2p - 1) / (1 - p) near the middle, ln(p) - ln_1p(-p) elsewhere.

### `expit`

- **In plain words:** Gives 1 / (1 + e^-x), the logistic function.

- **Call:** `def expit(x: float) -> float`. The f32 form is `expit_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. A value from 0 to 1.
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.expit(0.0))
  ```

  ```text
  0.5
  ```

- **Method:** One form for x below 0 and the mirror form above, so e^|x| never overflows.

### `log_expit`

- **In plain words:** Gives ln(expit(x)) without loss for large |x|.

- **Call:** `def log_expit(x: float) -> float`. The f32 form is `log_expit_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. ln(1 / (1 + e^-x)). It is at most 0.
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.log_expit(-40.0))
  ```

  ```text
  -40.0
  ```

- **Method:** -log1pexp(-x).

### `xlogy`

- **In plain words:** Gives x times ln(y), and 0 when x is 0.

- **Call:** `def xlogy(x: float, y: float) -> float`. The f32 form is `xlogy_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Any. |
  | `y` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. x ln(y), with 0 when x = 0.
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.xlogy(0.0, 0.0))
  ```

  ```text
  0.0
  ```

- **Method:** A check for x = 0 before the product.

### `xlog1py`

- **In plain words:** Gives x times ln(1 + y), and 0 when x is 0.

- **Call:** `def xlog1py(x: float, y: float) -> float`. The f32 form is `xlog1py_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Any. |
  | `y` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. x ln(1 + y), with 0 when x = 0.
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.xlog1py(2.0, 1e-20))
  ```

  ```text
  2e-20
  ```

- **Method:** A check for x = 0 and ln_1p for the logarithm.

### `entr`

- **In plain words:** Gives the entropy term -x ln(x) for x at least 0.

- **Call:** `def entr(x: float) -> float`. The f32 form is `entr_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. -x ln(x). It is 0 at 0 and -infinity for x below 0.
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.entr(0.5))
  ```

  ```text
  0.34657359027997264
  ```

- **Method:** A check for x = 0 and for x below 0.

### `rel_entr`

- **In plain words:** Gives the relative entropy term x ln(x / y).

- **Call:** `def rel_entr(x: float, y: float) -> float`. The f32 form is `rel_entr_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Any. |
  | `y` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. x ln(x / y), with 0 when x = y = 0.
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.rel_entr(0.5, 0.25))
  ```

  ```text
  0.34657359027997264
  ```

- **Method:** Cases for zero and negative arguments, then x ln(x / y).

### `sinc`

- **In plain words:** Gives sin(x) / x, and 1 at 0.

- **Call:** `def sinc(x: float) -> float`. The f32 form is `sinc_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. sin(x) / x.
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.sinc(3.0))
  ```

  ```text
  0.0470400026866224
  ```

- **Method:** A series near 0 and the quotient elsewhere.

### `sinc_pi`

- **In plain words:** Gives sin(pi x) / (pi x), and 1 at 0. It is the NumPy sinc.

- **Call:** `def sinc_pi(x: float) -> float`. The f32 form is `sinc_pi_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. sin(pi x) / (pi x).
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.sinc_pi(0.5))
  ```

  ```text
  0.6366197723675814
  ```

- **Method:** A reduction of x modulo 2 so that the zeros are exact.

### `cosm1`

- **In plain words:** Gives cos(x) - 1 without loss for small x.

- **Call:** `def cosm1(x: float) -> float`. The f32 form is `cosm1_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. cos(x) - 1.
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.cosm1(1e-05))
  ```

  ```text
  -4.9999999999583335e-11
  ```

- **Method:** -2 sin(x / 2)^2.

### `exprel`

- **In plain words:** Gives (e^x - 1) / x, and 1 at 0.

- **Call:** `def exprel(x: float) -> float`. The f32 form is `exprel_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. (e^x - 1) / x.
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.exprel(1e-10))
  ```

  ```text
  1.00000000005
  ```

- **Method:** expm1(x) / x with a series near 0.

### `powm1`

- **In plain words:** Gives x^y - 1 without loss when x^y is near 1.

- **Call:** `def powm1(x: float, y: float) -> float`. The f32 form is `powm1_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | A negative `x` needs a whole `y`. |
  | `y` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. x^y - 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is negative and `y` is not a whole number. Change `y`.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.powm1(1.0000001, 3.0))
  ```

  ```text
  3.000000301751612e-07
  ```

- **Method:** expm1(y ln(x)) for positive x.

### `sqrt1pm1`

- **In plain words:** Gives sqrt(1 + x) - 1 without loss for small x.

- **Call:** `def sqrt1pm1(x: float) -> float`. The f32 form is `sqrt1pm1_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | At least -1. |

- **Result:** `float`, no unit. sqrt(1 + x) - 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is less than -1. Pass `x` at least -1.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.sqrt1pm1(1e-10))
  ```

  ```text
  4.999999999875e-11
  ```

- **Method:** x / (sqrt(1 + x) + 1).

### `log1pmx`

- **In plain words:** Gives ln(1 + x) - x without loss for small x.

- **Call:** `def log1pmx(x: float) -> float`. The f32 form is `log1pmx_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | More than -1. |

- **Result:** `float`, no unit. ln(1 + x) - x.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is -1 or less. Pass `x` more than -1.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.log1pmx(0.0001))
  ```

  ```text
  -4.999666691664667e-09
  ```

- **Method:** A series for |x| below 1/2 and ln_1p(x) - x elsewhere.

### `hypot3`

- **In plain words:** Gives sqrt(x^2 + y^2 + z^2) without overflow.

- **Call:** `def hypot3(x: float, y: float, z: float) -> float`. The f32 form is `hypot3_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Any. |
  | `y` | `float` | none | A real number. | Any. |
  | `z` | `float` | none | A real number. | Any. |

- **Result:** `float`, no unit. The length of the vector (x, y, z).
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.hypot3(3.0, 4.0, 12.0))
  ```

  ```text
  13.0
  ```

- **Method:** Scaling by the largest magnitude.

### `logsumexp`

- **In plain words:** Gives ln(e^x0 + e^x1 + ...) for a list of numbers, without overflow.

- **Call:** `def logsumexp(x: Iterable[float]) -> float`. The f32 form is `logsumexp_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `sequence of float` | none | Any sequence of numbers, or a NumPy array, which is not copied. | Any length. An empty list gives -infinity. |

- **Result:** `float`, no unit. ln of the sum of e to each item.
- **Errors:**
  - No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.logsumexp([1.0, 2.0, 3.0]))
  ```

  ```text
  3.40760596444438
  ```

- **Method:** The largest item plus ln of the sum of e to the differences.

### `logsumexp_weighted`

- **In plain words:** Gives ln|sum(w_i e^x_i)| and the sign of the sum.

- **Call:** `def logsumexp_weighted(x: Iterable[float], w: Iterable[float]) -> tuple[float, float]`. The f32 form is `logsumexp_weighted_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `sequence of float` | none | Any sequence of numbers. | Any length. |
  | `w` | `sequence of float` | none | Weights, a sequence of numbers. | The same length as `x`. |

- **Result:** `tuple`, no unit. A tuple (value, sign). The sign is 1, -1 or 0.
- **Errors:**
  - `ValueError`: `x` and `w` have different lengths. Pass lists of the same length. It is not a `SpecialError`; the classes of the Errors section, for example `InvalidInputError` (also `ValueError`), do not occur.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.logsumexp_weighted([0.0, 0.0], [1.0, -3.0]))
  ```

  ```text
  (0.6931471805599453, -1.0)
  ```

- **Method:** The largest item as scale, then a signed sum of the weights.

The package also gives `__version__`, the version of the library, as a `str`.

### `fresnel_c`

- **In plain words:** Gives the Fresnel cosine integral C(x), the integral of cos(pi t squared / 2) from 0 to x. Use it for diffraction, antenna work and transition curves (clothoids) of roads and rails.

- **Call:** `def fresnel_c(x: float) -> float`. The f32 form is `fresnel_c_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of C(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.fresnel_c(1.0))
  ```

  ```text
  0.7798934003768228
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `fresnel_s`

- **In plain words:** Gives the Fresnel sine integral S(x), the integral of sin(pi t squared / 2) from 0 to x. Use it with `fresnel_c` for diffraction and clothoid curves.

- **Call:** `def fresnel_s(x: float) -> float`. The f32 form is `fresnel_s_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of S(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.fresnel_s(1.0))
  ```

  ```text
  0.43825914739035476
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `fresnel_f`

- **In plain words:** Gives the Fresnel auxiliary function f(x). It is smooth, and `fresnel_c` and `fresnel_s` for large `x` are made from it.

- **Call:** `def fresnel_f(x: float) -> float`. The f32 form is `fresnel_f_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite and at least 0. |

- **Result:** `float`, no unit. The value of f(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.fresnel_f(1.0))
  ```

  ```text
  0.2798934003768228
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `fresnel_g`

- **In plain words:** Gives the Fresnel auxiliary function g(x), the companion of `fresnel_f`.

- **Call:** `def fresnel_g(x: float) -> float`. The f32 form is `fresnel_g_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite and at least 0. |

- **Result:** `float`, no unit. The value of g(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.fresnel_g(1.0))
  ```

  ```text
  0.061740852609645236
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `sin_integral`

- **In plain words:** Gives the sine integral Si(x), the integral of sin(t)/t from 0 to x. Use it in signal processing (the Gibbs effect) and in diffraction.

- **Call:** `def sin_integral(x: float) -> float`. The f32 form is `sin_integral_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of Si(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.sin_integral(1.0))
  ```

  ```text
  0.946083070367183
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `sin_integral_si`

- **In plain words:** Gives si(x), which is Si(x) minus pi/2, without the loss of digits that the subtraction has for large `x`.

- **Call:** `def sin_integral_si(x: float) -> float`. The f32 form is `sin_integral_si_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of si(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.sin_integral_si(1.0))
  ```

  ```text
  -0.6247132564277136
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `cos_integral`

- **In plain words:** Gives the cosine integral Ci(x) for positive `x`. Use it in signal processing and in the study of oscillating integrals.

- **Call:** `def cos_integral(x: float) -> float`. The f32 form is `cos_integral_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite and more than 0. |

- **Result:** `float`, no unit. The value of Ci(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.cos_integral(1.0))
  ```

  ```text
  0.3374039229009682
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `cos_integral_cin`

- **In plain words:** Gives the entire cosine integral Cin(x), the integral of (1 - cos t)/t from 0 to x. It is defined for all `x`, also at 0 and below.

- **Call:** `def cos_integral_cin(x: float) -> float`. The f32 form is `cos_integral_cin_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of Cin(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.cos_integral_cin(1.0))
  ```

  ```text
  0.2398117420005647
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `sinh_integral`

- **In plain words:** Gives the hyperbolic sine integral Shi(x), the integral of sinh(t)/t from 0 to x.

- **Call:** `def sinh_integral(x: float) -> float`. The f32 form is `sinh_integral_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of Shi(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): `x` is above about 713 and the result has no finite value. Use a smaller `x`.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.sinh_integral(1.0))
  ```

  ```text
  1.0572508753757286
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `cosh_integral`

- **In plain words:** Gives the hyperbolic cosine integral Chi(x) for positive `x`.

- **Call:** `def cosh_integral(x: float) -> float`. The f32 form is `cosh_integral_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite and more than 0. |

- **Result:** `float`, no unit. The value of Chi(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): `x` is above about 713 and the result has no finite value. Use a smaller `x`.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.cosh_integral(1.0))
  ```

  ```text
  0.8378669409802082
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `trig_integral_f`

- **In plain words:** Gives the auxiliary function f(x) = Ci(x) sin x - si(x) cos x for positive `x`. It is smooth, and it is the base of the large-`x` values of Si and Ci.

- **Call:** `def trig_integral_f(x: float) -> float`. The f32 form is `trig_integral_f_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite and more than 0. |

- **Result:** `float`, no unit. The value of f(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.trig_integral_f(1.0))
  ```

  ```text
  0.6214496242358134
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `trig_integral_g`

- **In plain words:** Gives the auxiliary function g(x) = -Ci(x) cos x - si(x) sin x for positive `x`, the companion of `trig_integral_f`.

- **Call:** `def trig_integral_g(x: float) -> float`. The f32 form is `trig_integral_g_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite and more than 0. |

- **Result:** `float`, no unit. The value of g(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.trig_integral_g(1.0))
  ```

  ```text
  0.34337796155642697
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `fresnel`

- **In plain words:** Gives the pair (S(x), C(x)) of the two Fresnel integrals in one call.

- **Call:** `def fresnel(x: float) -> tuple[float, float]`. The f32 form is `fresnel_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `tuple[float, float]`, no unit. The pair (S, C); the first value is S.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.fresnel(1.0))
  ```

  ```text
  (0.43825914739035476, 0.7798934003768228)
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `sin_cos_integral`

- **In plain words:** Gives the pair (Si(x), Ci(x)) in one call, for positive `x`.

- **Call:** `def sin_cos_integral(x: float) -> tuple[float, float]`. The f32 form is `sin_cos_integral_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite and more than 0. |

- **Result:** `tuple[float, float]`, no unit. The pair (Si, Ci); the first value is Si.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.sin_cos_integral(1.0))
  ```

  ```text
  (0.946083070367183, 0.3374039229009682)
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `expint_ein`

- **In plain words:** Gives the entire function `Ein(x)`, the integral of `(1 - e^-t) / t` from 0 to `x`, for every real `x`.

- **Call:** `def expint_ein(x: float) -> float`. The f32 form is `expint_ein_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of Ein(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): `x` is below about -710 and the result has no finite value. Use a larger `x`.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.expint_ein(1.0))
  ```

  ```text
  0.7965995992970534
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `expint_ei`

- **In plain words:** Gives the exponential integral `Ei(x)` for a real `x`. For negative `x` it is minus the function `E1` of `-x`.

- **Call:** `def expint_ei(x: float) -> float`. The f32 form is `expint_ei_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of Ei(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): `x` is above about 713 and the result has no finite value. Use a smaller `x`.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.expint_ei(1.0))
  ```

  ```text
  1.895117816355937
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `expint_ei_scaled`

- **In plain words:** Gives `e^-x Ei(x)`. Use it for large `x`, where `Ei(x)` itself does not fit in the type.

- **Call:** `def expint_ei_scaled(x: float) -> float`. The f32 form is `expint_ei_scaled_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite. |

- **Result:** `float`, no unit. The value of exp(-x) Ei(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.expint_ei_scaled(1.0))
  ```

  ```text
  0.6971748832350662
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `log_integral`

- **In plain words:** Gives the logarithmic integral `li(x)`, the integral of `1 / ln t` from 0 to `x`. It estimates the number of primes up to `x`.

- **Call:** `def log_integral(x: float) -> float`. The f32 form is `log_integral_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite and at least 0. |

- **Result:** `float`, no unit. The value of li(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.log_integral(2.0))
  ```

  ```text
  1.0451637801174927
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `log_integral_offset`

- **In plain words:** Gives `li(x) - li(2)` for `x` of at least 2. Use it as the estimate of the number of primes up to `x`.

- **Call:** `def log_integral_offset(x: float) -> float`. The f32 form is `log_integral_offset_f32` with the same argument.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | The point. | Finite and at least 2. |

- **Result:** `float`, no unit. The value of Li(x) at `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is not in the limits. Pass a value that is in the limits.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.log_integral_offset(3.0))
  ```

  ```text
  1.1184248145496993
  ```

- **Method:** A series for small `abs(x)` and fitted auxiliary functions for large `abs(x)`.

### `chi2_cdf`

- **In plain words:** Chance that a chi-square value with `k` degrees of freedom is at most `x`.

- **Call:** `def chi2_cdf(x: float, k: float) -> float`. The f32 form is `chi2_cdf_f32` with the same arguments.
- **Inputs:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, no unit, finite and greater than 0.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none, except as the line above says | Argument `x`. | As the line above says. |
  | `k` | `float` | none, except as the line above says | Argument `k`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.chi2_cdf(2.0, 2.0))
  ```

  ```text
  0.6321205588285578
  ```

- **Method:** P(k/2, x/2) with `gamma_p`.

### `hyp1f1`

- **In plain words:** Gives Kummer's function M(a, b, x), the sum of the series (a)(a+1)... x^s / ((b)(b+1)... s!).

- **Call:** `def hyp1f1(a: float, b: float, x: float) -> float`. The f32 form is `hyp1f1_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | A real number. | Finite. |
  | `b` | `float` | none | A real number. | Finite. |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not finite or is outside the region. Pass a value inside the region.
  - `NoValueError` (also `ArithmeticError`): the result has no finite value here, or the library cannot reach its accuracy at this point (the reason is "not supported"). Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.hyp1f1(1.0, 2.0, 0.5))
  ```

  ```text
  1.2974425414002564
  ```

- **Method:** see the note `docs/expansion/kummer-hypergeometric-rs.md`. Region: |a| <= 50, 1e-3 <= |b| <= 100 (b not within 1e-9 of 0 or a negative whole number), |x| <= 700. A few sub-regions of large |a| answer "not supported".

### `chi2_sf`

- **In plain words:** Chance that a chi-square value is above `x`: the p-value of a chi-square test.

- **Call:** `def chi2_sf(x: float, k: float) -> float`. The f32 form is `chi2_sf_f32` with the same arguments.
- **Inputs:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, finite and greater than 0.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none, except as the line above says | Argument `x`. | As the line above says. |
  | `k` | `float` | none, except as the line above says | Argument `k`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.chi2_sf(100.0, 3.0))
  ```

  ```text
  1.5541594313896034e-21
  ```

- **Method:** Q(k/2, x/2) with `gamma_q`; a tiny tail keeps its digits.

### `hyp1f1_regularized`

- **In plain words:** Gives M(a, b, x) divided by gamma(b). Unlike [hyp1f1](#hyp1f1) it has a finite value also when `b` is 0, -1, -2, ...

- **Call:** `def hyp1f1_regularized(a: float, b: float, x: float) -> float`. The f32 form is `hyp1f1_regularized_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | A real number. | Finite. |
  | `b` | `float` | none | A real number. | Finite. |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not finite or is outside the region. Pass a value inside the region.
  - `NoValueError` (also `ArithmeticError`): the result has no finite value here, or the library cannot reach its accuracy at this point (the reason is "not supported"). Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.hyp1f1_regularized(1.0, 2.0, 0.5))
  ```

  ```text
  1.2974425414002564
  ```

- **Method:** see the note `docs/expansion/kummer-hypergeometric-rs.md`. Region: |a| <= 50, |b| <= 100, |x| <= 700. A few sub-regions of large |a| answer "not supported".

### `chi_square_quantile`

- **In plain words:** The `x` where the chi-square chance of at most `x` is `p`.

- **Call:** `def chi_square_quantile(p: float, k: float) -> float`. The f32 form is `chi_square_quantile_f32` with the same arguments.
- **Inputs:** `p`: chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | none, except as the line above says | Argument `p`. | As the line above says. |
  | `k` | `float` | none, except as the line above says | Argument `k`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.chi_square_quantile(0.95, 9.0))
  ```

  ```text
  16.918977604620448
  ```

- **Method:** 2 times `gamma_p_inv(k/2, p)`.

### `hyperu`

- **In plain words:** Gives Tricomi's function U(a, b, x), the second solution of Kummer's equation, which decays like x^(-a) for large x.

- **Call:** `def hyperu(a: float, b: float, x: float) -> float`. The f32 form is `hyperu_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | A real number. | Finite. |
  | `b` | `float` | none | A real number. | Finite. |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not finite or is outside the region. Pass a value inside the region.
  - `NoValueError` (also `ArithmeticError`): the result has no finite value here, or the library cannot reach its accuracy at this point (the reason is "not supported"). Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.hyperu(1.0, 2.0, 0.5))
  ```

  ```text
  2.0
  ```

- **Method:** see the note `docs/expansion/kummer-hypergeometric-rs.md`. Region: x > 0 up to the limits in the note. Some sub-regions answer "not supported".

### `chi_square_quantile_upper`

- **In plain words:** The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value.

- **Call:** `def chi_square_quantile_upper(q: float, k: float) -> float`. The f32 form is `chi_square_quantile_upper_f32` with the same arguments.
- **Inputs:** `q`: upper-tail chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | `float` | none, except as the line above says | Argument `q`. | As the line above says. |
  | `k` | `float` | none, except as the line above says | Argument `k`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.chi_square_quantile_upper(0.05, 9.0))
  ```

  ```text
  16.91897760462045
  ```

- **Method:** 2 times `gamma_q_inv(k/2, q)`.

### `hyp2f1`

- **In plain words:** Gives the Gauss hypergeometric function `F(a, b; c; x)`.

- **Call:** `def hyp2f1(a: float, b: float, c: float, x: float) -> float`. The f32 form is `hyp2f1_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | A real number. | Finite. |
  | `b` | `float` | none | A real number. | Finite. |
  | `c` | `float` | none | A real number. | Finite. |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not finite or is outside the region. Pass a value inside the region.
  - `NoValueError` (also `ArithmeticError`): the result has no finite value here, or the library cannot reach its accuracy at this point (the reason is "not supported"). Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.hyp2f1(1.0, 2.0, 3.0, 0.5))
  ```

  ```text
  1.5451774444795625
  ```

- **Method:** see the note `docs/expansion/gauss-hypergeometric-rs.md`. Region: -1 <= x <= 0.9 (and the polynomial case). Other points answer "not supported".

### `poisson_cdf`

- **In plain words:** Chance of at most `k` events when `mean` events are expected.

- **Call:** `def poisson_cdf(k: float, mean: float) -> float`. The f32 form is `poisson_cdf_f32` with the same arguments.
- **Inputs:** `k`: whole number of events, 0 or more. `mean`: expected count, finite and at least 0.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | `float` | none, except as the line above says | Argument `k`. | As the line above says. |
  | `mean` | `float` | none, except as the line above says | Argument `mean`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.poisson_cdf(3.0, 2.5))
  ```

  ```text
  0.7575761331330659
  ```

- **Method:** Q(k + 1, mean).

### `hyp2f1_regularized`

- **In plain words:** Gives the regularized Gauss hypergeometric function `F(a, b; c; x) / Gamma(c)`.

- **Call:** `def hyp2f1_regularized(a: float, b: float, c: float, x: float) -> float`. The f32 form is `hyp2f1_regularized_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | A real number. | Finite. |
  | `b` | `float` | none | A real number. | Finite. |
  | `c` | `float` | none | A real number. | Finite. |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not finite or is outside the region. Pass a value inside the region.
  - `NoValueError` (also `ArithmeticError`): the result has no finite value here, or the library cannot reach its accuracy at this point (the reason is "not supported"). Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.hyp2f1_regularized(1.0, 2.0, 3.0, 0.5))
  ```

  ```text
  0.7725887222397813
  ```

- **Method:** see the note `docs/expansion/gauss-hypergeometric-rs.md`. Region: -1 <= x <= 0.9 (and the polynomial case). Other points answer "not supported".

### `poisson_sf`

- **In plain words:** Chance of more than `k` events when `mean` events are expected.

- **Call:** `def poisson_sf(k: float, mean: float) -> float`. The f32 form is `poisson_sf_f32` with the same arguments.
- **Inputs:** As `poisson_cdf`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | `float` | none, except as the line above says | Argument `k`. | As the line above says. |
  | `mean` | `float` | none, except as the line above says | Argument `mean`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.poisson_sf(3.0, 2.5))
  ```

  ```text
  0.24242386686693404
  ```

- **Method:** P(k + 1, mean).

### `polylog`

- **In plain words:** Gives the polylogarithm `Li_s(x)` of real order `s` for real `x` up to 1.

- **Call:** `def polylog(s: float, x: float) -> float`. The f32 form is `polylog_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s` | `float` | none | A real number. | Finite. |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not finite or is outside the region. Pass a value inside the region.
  - `NoValueError` (also `ArithmeticError`): the result has no finite value here, or the library cannot reach its accuracy at this point (the reason is "not supported"). Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.polylog(2.0, 0.5))
  ```

  ```text
  0.5822405264650125
  ```

- **Method:** see the note `docs/expansion/polylog-and-fermi-dirac-rs.md`. Region: x <= 1. Some points of negative order and negative x answer "not supported".

### `student_t_sf`

- **In plain words:** Chance that a Student t value is above `t`.

- **Call:** `def student_t_sf(t: float, df: float) -> float`. The f32 form is `student_t_sf_f32` with the same arguments.
- **Inputs:** `t`: finite, no unit. `df`: degrees of freedom, finite and greater than 0.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `t` | `float` | none, except as the line above says | Argument `t`. | As the line above says. |
  | `df` | `float` | none, except as the line above says | Argument `df`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.student_t_sf(0.0, 5.0))
  ```

  ```text
  0.5
  ```

- **Method:** Built on `student_t_cdf` with the symmetry of the distribution.

### `fermi_dirac`

- **In plain words:** Gives the Fermi-Dirac integral `F_s(x)` of order `s`: the integral of `t^s / (e^(t-x) + 1)` from 0 to infinity, divided by `Gamma(s+1)`.

- **Call:** `def fermi_dirac(s: float, x: float) -> float`. The f32 form is `fermi_dirac_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s` | `float` | none | A real number. | Finite. |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not finite or is outside the region. Pass a value inside the region.
  - `NoValueError` (also `ArithmeticError`): the result has no finite value here, or the library cannot reach its accuracy at this point (the reason is "not supported"). Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.fermi_dirac(0.5, 1.0))
  ```

  ```text
  1.5756407761512998
  ```

- **Method:** see the note `docs/expansion/polylog-and-fermi-dirac-rs.md`. Region: the orders and arguments of the note. Other points answer "not supported".

### `student_t_ppf`

- **In plain words:** The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text).

- **Call:** `def student_t_ppf(p: float, df: float) -> float`. The f32 form is `student_t_ppf_f32` with the same arguments.
- **Inputs:** `p`: chance, greater than 0 and less than 1. `df`: finite and greater than 0.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | none, except as the line above says | Argument `p`. | As the line above says. |
  | `df` | `float` | none, except as the line above says | Argument `df`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.student_t_ppf(0.975, 326.0))
  ```

  ```text
  1.9672675222597515
  ```

- **Method:** The smaller tail goes through `beta_inc_inv`; closed forms for `df` = 1 and 2. It fails with no value at `p` = 0 and 1.

### `fermi_dirac_minus_half`

- **In plain words:** Gives the Fermi-Dirac integral of order -1/2, with the factor `1/Gamma(1/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

- **Call:** `def fermi_dirac_minus_half(x: float) -> float`. The f32 form is `fermi_dirac_minus_half_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not finite or is outside the region. Pass a value inside the region.
  - `NoValueError` (also `ArithmeticError`): the result has no finite value here, or the library cannot reach its accuracy at this point (the reason is "not supported"). Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.fermi_dirac_minus_half(1.0))
  ```

  ```text
  1.0270571254743506
  ```

- **Method:** see the note `docs/expansion/polylog-and-fermi-dirac-rs.md`. Region as for `fermi_dirac`.

### `student_t_two_sided_quantile`

- **In plain words:** Critical value of a two-sided Student t interval.

- **Call:** `def student_t_two_sided_quantile(confidence: float, df: float) -> float`. The f32 form is `student_t_two_sided_quantile_f32` with the same arguments.
- **Inputs:** `confidence`: from 0 to 1. `df`: finite and greater than 0.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `confidence` | `float` | none, except as the line above says | Argument `confidence`. | As the line above says. |
  | `df` | `float` | none, except as the line above says | Argument `df`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.student_t_two_sided_quantile(0.95, 326.0))
  ```

  ```text
  1.9672675222597515
  ```

- **Method:** `student_t_ppf((1 + confidence)/2, df)`.

### `fermi_dirac_half`

- **In plain words:** Gives the Fermi-Dirac integral of order 1/2, with the factor `1/Gamma(3/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

- **Call:** `def fermi_dirac_half(x: float) -> float`. The f32 form is `fermi_dirac_half_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not finite or is outside the region. Pass a value inside the region.
  - `NoValueError` (also `ArithmeticError`): the result has no finite value here, or the library cannot reach its accuracy at this point (the reason is "not supported"). Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.fermi_dirac_half(1.0))
  ```

  ```text
  1.5756407761512998
  ```

- **Method:** see the note `docs/expansion/polylog-and-fermi-dirac-rs.md`. Region as for `fermi_dirac`.

### `gamma_dist_cdf`

- **In plain words:** Chance that a gamma value is at most `x`.

- **Call:** `def gamma_dist_cdf(x: float, shape: float, scale: float) -> float`. The f32 form is `gamma_dist_cdf_f32` with the same arguments.
- **Inputs:** `x`: value in the unit of `scale`, finite and at least 0. `shape` and `scale`: finite and greater than 0.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none, except as the line above says | Argument `x`. | As the line above says. |
  | `shape` | `float` | none, except as the line above says | Argument `shape`. | As the line above says. |
  | `scale` | `float` | none, except as the line above says | Argument `scale`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.gamma_dist_cdf(4.0, 2.0, 3.0))
  ```

  ```text
  0.3849400110633041
  ```

- **Method:** P(shape, x/scale).

### `fermi_dirac_three_halves`

- **In plain words:** Gives the Fermi-Dirac integral of order 3/2, with the factor `1/Gamma(5/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

- **Call:** `def fermi_dirac_three_halves(x: float) -> float`. The f32 form is `fermi_dirac_three_halves_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not finite or is outside the region. Pass a value inside the region.
  - `NoValueError` (also `ArithmeticError`): the result has no finite value here, or the library cannot reach its accuracy at this point (the reason is "not supported"). Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.fermi_dirac_three_halves(1.0))
  ```

  ```text
  2.002258148778465
  ```

- **Method:** see the note `docs/expansion/polylog-and-fermi-dirac-rs.md`. Region as for `fermi_dirac`.

### `gamma_dist_sf`

- **In plain words:** Chance that a gamma value is above `x`.

- **Call:** `def gamma_dist_sf(x: float, shape: float, scale: float) -> float`. The f32 form is `gamma_dist_sf_f32` with the same arguments.
- **Inputs:** As `gamma_dist_cdf`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | none, except as the line above says | Argument `x`. | As the line above says. |
  | `shape` | `float` | none, except as the line above says | Argument `shape`. | As the line above says. |
  | `scale` | `float` | none, except as the line above says | Argument `scale`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.gamma_dist_sf(4.0, 2.0, 3.0))
  ```

  ```text
  0.6150599889366959
  ```

- **Method:** Q(shape, x/scale).

### `bose_einstein`

- **In plain words:** Gives the Bose-Einstein integral `G_s(x)` of order `s`: the integral of `t^s / (e^(t-x) - 1)` from 0 to infinity, divided by `Gamma(s+1)`.

- **Call:** `def bose_einstein(s: float, x: float) -> float`. The f32 form is `bose_einstein_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s` | `float` | none | A real number. | Finite. |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not finite or is outside the region. Pass a value inside the region.
  - `NoValueError` (also `ArithmeticError`): the result has no finite value here, or the library cannot reach its accuracy at this point (the reason is "not supported"). Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.bose_einstein(2.0, -1.0))
  ```

  ```text
  0.3869954242101997
  ```

- **Method:** see the note `docs/expansion/polylog-and-fermi-dirac-rs.md`. Region: x < 0 as in the note. Other points answer "not supported".

### `gamma_dist_quantile`

- **In plain words:** The `x` where the gamma chance of at most `x` is `p`.

- **Call:** `def gamma_dist_quantile(p: float, shape: float, scale: float) -> float`. The f32 form is `gamma_dist_quantile_f32` with the same arguments.
- **Inputs:** `p`: chance from 0 to 1. `shape` and `scale`: finite and greater than 0; the result has the unit of `scale`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | none, except as the line above says | Argument `p`. | As the line above says. |
  | `shape` | `float` | none, except as the line above says | Argument `shape`. | As the line above says. |
  | `scale` | `float` | none, except as the line above says | Argument `scale`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.gamma_dist_quantile(0.3849400110633042, 2.0, 3.0))
  ```

  ```text
  4.0
  ```

- **Method:** scale times `gamma_p_inv(shape, p)`.

### `ln_hyp1f1`

- **In plain words:** Gives the natural logarithm of the absolute value of M(a, b, x), and the sign of M.

- **Call:** `def ln_hyp1f1(a: float, b: float, x: float) -> tuple[float, float]`. The f32 form is `ln_hyp1f1_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | `float` | none | A real number. | Finite. |
  | `b` | `float` | none | A real number. | Finite. |
  | `x` | `float` | none | A real number. | Finite. |

- **Result:** A pair `(ln|M|, sign)`, no unit. The sign is 1.0 or -1.0.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not finite or is outside the region. Pass a value inside the region.
  - `NoValueError` (also `ArithmeticError`): the result has no finite value here, or the library cannot reach its accuracy at this point (the reason is "not supported"). Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.ln_hyp1f1(1.0, 2.0, 3.0))
  ```

  ```text
  (1.8503185303891887, 1.0)
  ```

- **Method:** see the note `docs/expansion/kummer-hypergeometric-rs.md`. Region as for `hyp1f1`.

### `f_quantile`

- **In plain words:** The `x` where the F chance of at most `x` is `p`.

- **Call:** `def f_quantile(p: float, d1: float, d2: float) -> float`. The f32 form is `f_quantile_f32` with the same arguments.
- **Inputs:** `p`: from 0 to 1. `d1`, `d2`: degrees of freedom, finite and greater than 0.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `float` | none, except as the line above says | Argument `p`. | As the line above says. |
  | `d1` | `float` | none, except as the line above says | Argument `d1`. | As the line above says. |
  | `d2` | `float` | none, except as the line above says | Argument `d2`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.f_quantile(0.95, 2.0, 12.0))
  ```

  ```text
  3.885293834652394
  ```

- **Method:** `x = d2 y / (d1 (1 - y))` with `y` from `beta_inc_inv`.

### `f_quantile_upper`

- **In plain words:** The `x` where the F chance of more than `x` is `q` (an F critical value).

- **Call:** `def f_quantile_upper(q: float, d1: float, d2: float) -> float`. The f32 form is `f_quantile_upper_f32` with the same arguments.
- **Inputs:** `q`: from 0 to 1. `d1`, `d2`: finite and greater than 0.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | `float` | none, except as the line above says | Argument `q`. | As the line above says. |
  | `d1` | `float` | none, except as the line above says | Argument `d1`. | As the line above says. |
  | `d2` | `float` | none, except as the line above says | Argument `d2`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.f_quantile_upper(0.05, 2.0, 12.0))
  ```

  ```text
  3.885293834652394
  ```

- **Method:** The complement inverse keeps the digits of a small `q`.

### `binomial_sf`

- **In plain words:** Chance of more than `k` successes in `n` trials.

- **Call:** `def binomial_sf(k: float, n: float, p: float) -> float`. The f32 form is `binomial_sf_f32` with the same arguments.
- **Inputs:** `k`, `n`: whole numbers, `n` at least 0. `p`: success chance from 0 to 1.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | `float` | none, except as the line above says | Argument `k`. | As the line above says. |
  | `n` | `float` | none, except as the line above says | Argument `n`. | As the line above says. |
  | `p` | `float` | none, except as the line above says | Argument `p`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.binomial_sf(7.0, 10.0, 0.5))
  ```

  ```text
  0.05468750000000016
  ```

- **Method:** I_p(k + 1, n - k) with `beta_inc`; no 1 - cdf cancellation.

### `neg_binomial_cdf`

- **In plain words:** Chance of at most `k` failures before the `r`-th success.

- **Call:** `def neg_binomial_cdf(k: float, r: float, p: float) -> float`. The f32 form is `neg_binomial_cdf_f32` with the same arguments.
- **Inputs:** `k`: whole number, 0 or more. `r`: finite and greater than 0. `p`: success chance from 0 to 1.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `k` | `float` | none, except as the line above says | Argument `k`. | As the line above says. |
  | `r` | `float` | none, except as the line above says | Argument `r`. | As the line above says. |
  | `p` | `float` | none, except as the line above says | Argument `p`. | As the line above says. |

- **Result:** `float`. A real number; for a chance, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.
  - `NoValueError` (also `ArithmeticError`): the result is not finite.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.neg_binomial_cdf(2.0, 3.0, 0.5))
  ```

  ```text
  0.5
  ```

- **Method:** I_p(r, k + 1) with `beta_inc`.

### `bessel_j_nu`

- **In plain words:** Gives the Bessel function J of real order `nu`. Use it for heat conduction in wedges and Airy-type solutions.

- **Call:** `def bessel_j_nu(nu: float, x: float) -> float)`. The f32 form is `bessel_j_nu_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nu` | `float` | none | Order, a real number. | Finite. |
  | `x` | `float` | none | Argument. | Finite; the region of the note. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `nu` or `x` is not finite or is outside the region. Pass a value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The region is not answered (the reason is "not supported"), or the result has no finite value here. Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.bessel_j_nu(0.5, 2.0))
  ```

  ```text
  0.5130161365618278
  ```

- **Method:** see the note `docs/expansion/bessel-real-order-rs.md`.

### `bessel_y_nu`

- **In plain words:** Gives the Bessel function Y of real order `nu`; it gives `-infinity` at `x = 0` for `nu >= 0`.

- **Call:** `def bessel_y_nu(nu: float, x: float) -> float)`. The f32 form is `bessel_y_nu_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nu` | `float` | none | Order, a real number. | Finite. |
  | `x` | `float` | none | Argument. | Finite; the region of the note. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `nu` or `x` is not finite or is outside the region. Pass a value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The region is not answered (the reason is "not supported"), or the result has no finite value here. Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.bessel_y_nu(0.5, 2.0))
  ```

  ```text
  0.2347857104062485
  ```

- **Method:** see the note `docs/expansion/bessel-real-order-rs.md`.

### `bessel_i_nu`

- **In plain words:** Gives the modified Bessel function I of real order `nu`. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** `def bessel_i_nu(nu: float, x: float) -> float)`. The f32 form is `bessel_i_nu_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nu` | `float` | none | Order, a real number. | Finite. |
  | `x` | `float` | none | Argument. | Finite; the region of the note. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `nu` or `x` is not finite or is outside the region. Pass a value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The region is not answered (the reason is "not supported"), or the result has no finite value here. Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.bessel_i_nu(0.5, 2.0))
  ```

  ```text
  2.0462368630890553
  ```

- **Method:** see the note `docs/expansion/bessel-real-order-rs.md`.

### `bessel_k_nu`

- **In plain words:** Gives the modified Bessel function K of real order `nu`; it gives `+infinity` at `x = 0`. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** `def bessel_k_nu(nu: float, x: float) -> float)`. The f32 form is `bessel_k_nu_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nu` | `float` | none | Order, a real number. | Finite. |
  | `x` | `float` | none | Argument. | Finite; the region of the note. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `nu` or `x` is not finite or is outside the region. Pass a value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The region is not answered (the reason is "not supported"), or the result has no finite value here. Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.bessel_k_nu(0.5, 2.0))
  ```

  ```text
  0.1199377719680614
  ```

- **Method:** see the note `docs/expansion/bessel-real-order-rs.md`.

### `bessel_i_nu_scaled`

- **In plain words:** Gives `exp(-x)` times [bessel_i_nu](#bessel_i_nu); it does not overflow for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** `def bessel_i_nu_scaled(nu: float, x: float) -> float)`. The f32 form is `bessel_i_nu_scaled_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nu` | `float` | none | Order, a real number. | Finite. |
  | `x` | `float` | none | Argument. | Finite; the region of the note. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `nu` or `x` is not finite or is outside the region. Pass a value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The region is not answered (the reason is "not supported"), or the result has no finite value here. Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.bessel_i_nu_scaled(0.5, 2.0))
  ```

  ```text
  0.2769280454353551
  ```

- **Method:** see the note `docs/expansion/bessel-real-order-rs.md`.

### `bessel_k_nu_scaled`

- **In plain words:** Gives `exp(x)` times [bessel_k_nu](#bessel_k_nu); it does not fall to 0 for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** `def bessel_k_nu_scaled(nu: float, x: float) -> float)`. The f32 form is `bessel_k_nu_scaled_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nu` | `float` | none | Order, a real number. | Finite. |
  | `x` | `float` | none | Argument. | Finite; the region of the note. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `nu` or `x` is not finite or is outside the region. Pass a value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The region is not answered (the reason is "not supported"), or the result has no finite value here. Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.bessel_k_nu_scaled(0.5, 2.0))
  ```

  ```text
  0.8862269254527576
  ```

- **Method:** see the note `docs/expansion/bessel-real-order-rs.md`.

### `bessel_jy_nu`

- **In plain words:** Gives J and Y of real order `nu` in one call.

- **Call:** `def bessel_jy_nu(nu: float, x: float) -> tuple[float, float])`. The f32 form is `bessel_jy_nu_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nu` | `float` | none | Order, a real number. | Finite. |
  | `x` | `float` | none | Argument. | Finite; the region of the note. |

- **Result:** A pair `(J, Y)` of `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `nu` or `x` is not finite or is outside the region. Pass a value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The region is not answered (the reason is "not supported"), or the result has no finite value here. Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.bessel_jy_nu(0.5, 2.0))
  ```

  ```text
  (0.5130161365618278, 0.2347857104062485)
  ```

- **Method:** see the note `docs/expansion/bessel-real-order-rs.md`. Both values come from one calculation.

### `bessel_ik_nu`

- **In plain words:** Gives `I` and `K` of real order in one call. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** `def bessel_ik_nu(nu: float, x: float) -> tuple[float, float])`. The f32 form is `bessel_ik_nu_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `nu` | `float` | none | Order, a real number. | Finite. |
  | `x` | `float` | none | Argument. | Finite; the region of the note. |

- **Result:** A pair `(I, K)` of `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `nu` or `x` is not finite or is outside the region. Pass a value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The region is not answered (the reason is "not supported"), or the result has no finite value here. Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.bessel_ik_nu(0.5, 2.0))
  ```

  ```text
  (2.0462368630890553, 0.1199377719680614)
  ```

- **Method:** see the note `docs/expansion/bessel-real-order-rs.md`. Both values come from one calculation.

### `bessel_j_zero`

- **In plain words:** Gives the k-th positive zero of the Bessel function J of order `n`. Use it for the vibration modes of a round membrane.

- **Call:** `def bessel_j_zero(n: int, k: int) -> float)`. The f32 form is `bessel_j_zero_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `float` | none | Order, a whole number. | 0 to 100. |
  | `k` | `float` | none | Index of the zero, counted from 1. | 1 to 1000. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n` or `k` is outside the limits. Pass a value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The region is not answered (the reason is "not supported"), or the result has no finite value here. Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.bessel_j_zero(0, 1))
  ```

  ```text
  2.404825557695773
  ```

- **Method:** see the note `docs/expansion/bessel-zeros-rs.md`. A zero is a constant: there is no measured form.

### `bessel_y_zero`

- **In plain words:** Gives the k-th positive zero of the Bessel function Y of order `n`.

- **Call:** `def bessel_y_zero(n: int, k: int) -> float)`. The f32 form is `bessel_y_zero_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `float` | none | Order, a whole number. | 0 to 100. |
  | `k` | `float` | none | Index of the zero, counted from 1. | 1 to 1000. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n` or `k` is outside the limits. Pass a value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The region is not answered (the reason is "not supported"), or the result has no finite value here. Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.bessel_y_zero(0, 1))
  ```

  ```text
  0.8935769662791675
  ```

- **Method:** see the note `docs/expansion/bessel-zeros-rs.md`. A zero is a constant: there is no measured form.

### `bessel_j_prime_zero`

- **In plain words:** Gives the k-th positive zero of the derivative of J of order `n`. Use it for the cut-off of the TE modes of a round waveguide.

- **Call:** `def bessel_j_prime_zero(n: int, k: int) -> float)`. The f32 form is `bessel_j_prime_zero_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `float` | none | Order, a whole number. | 0 to 100. |
  | `k` | `float` | none | Index of the zero, counted from 1. | 1 to 1000. |

- **Result:** `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n` or `k` is outside the limits. Pass a value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The region is not answered (the reason is "not supported"), or the result has no finite value here. Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.bessel_j_prime_zero(0, 1))
  ```

  ```text
  3.8317059702075125
  ```

- **Method:** see the note `docs/expansion/bessel-zeros-rs.md`. A zero is a constant: there is no measured form.

### `bessel_j_zeros`

- **In plain words:** Fills a slice with the first zeros of J of order `n`, in one pass.

- **Call:** `def bessel_j_zeros(n: int, count: int) -> list[float])`. The f32 form is `bessel_j_zeros_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | `float` | none | Order, a whole number. | 0 to 100. |
  | `count` | `float` | none | How many zeros to give. | 0 to 1000. |

- **Result:** A `list` of `float`, no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `n` or `count` is outside the limits. Pass a value inside the limits of the inputs table.
  - `NoValueError` (also `ArithmeticError`): The region is not answered (the reason is "not supported"), or the result has no finite value here. Change the input.
- **Example:**

  ```python
  import pyrmathspecial as special

  print(special.bessel_j_zeros(0, 3))
  ```

  ```text
  [2.404825557695773, 5.5200781102863115, 8.653727912911013]
  ```

- **Method:** see the note `docs/expansion/bessel-zeros-rs.md`. The list equals `bessel_j_zero(n, 1)` to `bessel_j_zero(n, count)`.


Not in this language: `hyp1f1_u`, `hyperu_u`, `bessel_jn`, `bessel_j0`, `bessel_j1`, `bessel_yn`, `bessel_y0`, `bessel_y1`, `bessel_in`, `bessel_i0`, `bessel_i1`, `bessel_ine`, `bessel_i0e`, `bessel_i1e`, `bessel_kn`, `bessel_k0`, `bessel_k1`, `bessel_kne`, `bessel_k0e`, `bessel_k1e`, `spherical_bessel_j`, `spherical_bessel_y`, `bessel_j_fill`, `bessel_y_fill`, `bessel_i_fill`, `bessel_ie_fill`, `bessel_k_fill`, `bessel_ke_fill`, `bessel_j_nu_u`, `bessel_y_nu_u`, `bessel_i_nu_u`, `bessel_k_nu_u`, `bessel_i_nu_scaled_u`, `bessel_k_nu_scaled_u`, `airy_ai`, `airy_aip`, `airy_bi`, `airy_bip`, `airy_aie`, `airy_aipe`, `airy_bie`, `airy_bipe`, `airy`, `airy_scaled`, `airy_ai_zeros`, `airy_aip_zeros`, `airy_bi_zeros`, `airy_bip_zeros`, `lambert_w0`, `lambert_wm1`, `wright_omega`, `lambert_w0_prime`, `lambert_wm1_prime`, `wright_omega_prime`, `lambert_w0_branch`, `lambert_wm1_branch`, `lambert_w0_prime_branch`, `lambert_wm1_prime_branch`, `lambert_w0_u`, `lambert_wm1_u`, `wright_omega_u`, `faddeeva_w`, `erf_complex`, `erfc_complex`, `erfi_complex`, `voigt_profile`, `voigt_profile_dx`, `voigt_profile_dsigma`, `voigt_profile_dgamma`, `voigt_profile_u`, `zeta_complex`, `hurwitz_zeta_complex`, `riemann_siegel_theta`, `hardy_z`, `gram_point`, `zeta_zero`, `stieltjes_gamma`, `dirichlet_l`.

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

Keep the same function name and choose the input type. Python `float` inputs use
64-bit arithmetic. Integer inputs and `fractions.Fraction` inputs use the ratio
form. These forms check that conversion to a float loses no value. An integer
such as `2**53 + 1` raises an error instead of being rounded. A ratio numerator
and denominator must each fit a signed 64-bit integer; the denominator must be
positive. `Fraction` itself refuses a zero denominator. A float beside an exact
input selects the plain form, with the exact input checked before conversion.
Booleans are refused.

```python
from fractions import Fraction
import pyrmathspecial as special

print(special.gamma(5.0))
print(special.gamma(5))
print(special.gamma(Fraction(5, 1)))
```

```text
24.0
24.0
24.0
```

If all real inputs are `numpy.float32`, the same name selects 32-bit arithmetic.
The package does not load NumPy unless you import it. The existing names ending
in `_f32` also select this form and return Python floats. A finite input above
the range of this form raises `OverflowError`.

```python
import numpy as np
import pyrmathspecial as special

print(special.gamma(np.float32(5)))
print(special.gamma_f32(5.0))
```

```text
24.0
24.0
```

All ratio forms in the current list are rounded forms: their results are floats,
or pairs of floats where the original function returns a pair. A mathematical
exact-result form returns `fractions.Fraction`; none is listed for the current
Python functions. The plain `gamma_ratio(a, b)` stays the quotient of two gamma
values; the ratio form of `gamma` is called `gamma_as_ratio` at the boundary and
is selected here by passing an integer or `Fraction`, without a new public name. The quotient `gamma_ratio` has no separate ratio
row in the shared list, so its exact inputs use checked conversion to its plain
form; its existing 32-bit form remains available.

Measured inputs keep their existing handling. Lists and buffers keep
their existing plain and `_f32` entry points. They have no ratio form because the
current boundary cannot carry a list of ratios without extra library storage.
In particular, `logsumexp`, `logsumexp_weighted`, `bessel_j_zeros`, and the
integer-only `bessel_j_zero`, `bessel_y_zero`, `bessel_j_prime_zero` keep those
forms. The bulk operations `call_batch` and `call_batch_stats` accept columns
rather than scalar ratios.

The following functions in the shared list have no plain export in this package,
so they also have no added number forms:

`airy_ai`, `airy_aip`, `airy_bi`, `airy_bip`, `airy_aie`, `airy_aipe`, `airy_bie`, `airy_bipe`, `airy`, `airy_scaled`, `airy_ai_zeros`, `airy_aip_zeros`, `airy_bi_zeros`, `airy_bip_zeros`, `bessel_jn`, `bessel_j0`, `bessel_j1`, `bessel_yn`, `bessel_y0`, `bessel_y1`, `bessel_in`, `bessel_ine`, `bessel_i0`, `bessel_i1`, `bessel_i0e`, `bessel_i1e`, `bessel_kn`, `bessel_kne`, `bessel_k0`, `bessel_k1`, `bessel_k0e`, `bessel_k1e`, `spherical_bessel_j`, `spherical_bessel_y`, `bessel_j_fill`, `bessel_y_fill`, `bessel_i_fill`, `bessel_ie_fill`, `bessel_k_fill`, `bessel_ke_fill`, `status_code`, `function_info`, `function_id`, `call_batch`, `call_batch_stats`, `erfi`, `faddeeva_w`, `erf_complex`, `erfc_complex`, `erfi_complex`, `voigt_profile`, `voigt_profile_dx`, `voigt_profile_dsigma`, `voigt_profile_dgamma`, `lambert_w0`, `lambert_wm1`, `lambert_w0_branch`, `lambert_wm1_branch`, `lambert_w0_prime`, `lambert_wm1_prime`, `lambert_w0_prime_branch`, `lambert_wm1_prime_branch`, `wright_omega`, `wright_omega_prime`, `zeta_complex`, `hurwitz_zeta_complex`, `riemann_siegel_theta`, `hardy_z`, `gram_point`, `zeta_zero`, `stieltjes_gamma`, `dirichlet_l`.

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

Newest first. The [full changelog](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.d/_frame.md) has all notes.

- **0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- `pyrmathspecial` has the functions in the list above, each in f64 and f32, with error classes and type stubs. Wheels contain compiled code and need no dependency.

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
