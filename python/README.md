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

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS, Windows (CPython 3.11 and later) | wheel `cp311-abi3` | on PyPI |
| Other platforms with a Rust compiler (for example FreeBSD, riscv64, ppc64le) | source package (`.tar.gz`) | not on PyPI yet |
| Free-threaded Python 3.14t | wheel built with the `free-threaded` feature | built by the workflow, not on PyPI yet |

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
