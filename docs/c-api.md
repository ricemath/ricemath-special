# ricemath-special, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb)

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.


## Install

Build from a checkout. There is no C package in a registry. Use Rust 1.85 or later and a C99 compiler.
The header also works in C++. The same header serves static and shared builds.

```sh
cargo build --release -p ricemath-special-capi
```

This makes `target/release/libricemath_special_capi.a` (static) and the shared library in `target/release/`.

### Compile and link on Linux

Static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_special_capi.a -ldl -lpthread -lm
```

Shared library (set `LD_LIBRARY_PATH` to run the program):

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_special_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

Include `#include "ricemath_special.h"` in each program.
On Linux, the shared file ends in `.so`; macOS uses `.dylib` and Windows uses `.dll`.
The link commands above are for Linux. Use the native linker options on other platforms.

## Quick start

Save a program as `prog.c`. Build and run it with the commands above.
Check the status before reading the output.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    int32_t code = rm_special_gamma(4.5, &out, NULL);
    if (code != 0) return 1;
    printf("%.17g\n", out);
    return 0;
}
```

```text
11.63172839656745
```

This program reads an error detail that it owns:

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    rm_special_error_detail detail;
    int32_t code = rm_special_gamma(-3, &out, &detail);
    printf("%s %d\n", rm_special_error_kind_name(code), (int)code);
    printf("%s\n", detail.reason);
    return 0;
}
```

```text
no_value 2
the argument is a pole of the function
```

## Functions

Every function below has a double and a single precision declaration.
All mathematical inputs and results have no unit. A chance is a fraction, not a percent.
The caller owns `out` and `detail`; the library keeps neither pointer.
A null `out` gives `null_pointer`. A null `detail` is allowed.
Non-null pointers must be aligned and writable. Their storage must not overlap.
Each call in progress needs separate storage.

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

| Function | Meaning |
|---|---|
| [rm_special_gamma](#gamma-rm_special_gamma) | The value of gamma at `x`. It is negative for some negative `x`. |
| [rm_special_ln_gamma](#ln_gamma-rm_special_ln_gamma) | The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign. |
| [rm_special_gamma_sign](#gamma_sign-rm_special_gamma_sign) | `1` if gamma(x) is positive, `-1` if it is negative. |
| [rm_special_digamma](#digamma-rm_special_digamma) | The value of digamma at `x`. |
| [rm_special_trigamma](#trigamma-rm_special_trigamma) | The value of trigamma at `x`. It is positive for `x > 0`. |
| [rm_special_beta](#beta-rm_special_beta) | The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b). |
| [rm_special_ln_beta](#ln_beta-rm_special_ln_beta) | The value of ln(beta(a, b)). |
| [rm_special_gamma_ratio](#gamma_ratio-rm_special_gamma_ratio) | The value of gamma(a) / gamma(b). |
| [rm_special_pochhammer](#pochhammer-rm_special_pochhammer) | The value of gamma(x + n) / gamma(x). |
| [rm_special_erf](#erf-rm_special_erf) | A value from -1 to 1. It is 0 at `x = 0`. |
| [rm_special_erfc](#erfc-rm_special_erfc) | A value from 0 to 2. |
| [rm_special_erfcx](#erfcx-rm_special_erfcx) | A positive value. It is 1 at `x = 0`. |
| [rm_special_dawson](#dawson-rm_special_dawson) | The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`. |
| [rm_special_erf_inv](#erf_inv-rm_special_erf_inv) | The `x` with `erf(x) = p`. |
| [rm_special_erfc_inv](#erfc_inv-rm_special_erfc_inv) | The `x` with `erfc(x) = q`. |
| [rm_special_gamma_p](#gamma_p-rm_special_gamma_p) | A value from 0 to 1 (the regularized lower incomplete gamma function). |
| [rm_special_gamma_q](#gamma_q-rm_special_gamma_q) | A value from 0 to 1. It is `1 - gamma_p(a, x)`. |
| [rm_special_gamma_p_inv](#gamma_p_inv-rm_special_gamma_p_inv) | The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0. |
| [rm_special_gamma_q_inv](#gamma_q_inv-rm_special_gamma_q_inv) | The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1. |
| [rm_special_beta_inc](#beta_inc-rm_special_beta_inc) | A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`. |
| [rm_special_beta_inc_inv](#beta_inc_inv-rm_special_beta_inc_inv) | The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`. |
| [rm_special_erfi](#erfi-rm_special_erfi) | The value of 2 exp(x²) dawson(x) / sqrt(pi). |
| [rm_special_ln_erfc](#ln_erfc-rm_special_ln_erfc) | The natural logarithm of erfc(x). |
| [rm_special_normal_cdf](#normal_cdf-rm_special_normal_cdf) | A chance from 0 to 1. |
| [rm_special_ln_normal_cdf](#ln_normal_cdf-rm_special_ln_normal_cdf) | The natural logarithm of the lower normal tail. |
| [rm_special_normal_quantile](#normal_quantile-rm_special_normal_quantile) | The x with normal_cdf(x) = p. |
| [rm_special_normal_quantile_upper](#normal_quantile_upper-rm_special_normal_quantile_upper) | The x with 1 - normal_cdf(x) = q. |
| [rm_special_ln_normal_quantile](#ln_normal_quantile-rm_special_ln_normal_quantile) | The x with ln_normal_cdf(x) = ln_p. |
| [rm_special_binomial](#binomial-rm_special_binomial) | The value of gamma(n + 1) / (gamma(k + 1) gamma(n - k + 1)). |
| [rm_special_ln_binomial](#ln_binomial-rm_special_ln_binomial) | The natural logarithm of the binomial coefficient. |
| [rm_special_ln_pochhammer](#ln_pochhammer-rm_special_ln_pochhammer) | The natural logarithm of gamma(x + n) / gamma(x). |
| [rm_special_beta_inc_c](#beta_inc_c-rm_special_beta_inc_c) | A chance from 0 to 1; the complement of beta_inc(a, b, x). |
| [rm_special_student_t_cdf](#student_t_cdf-rm_special_student_t_cdf) | A chance from 0 to 1. |
| [rm_special_f_cdf](#f_cdf-rm_special_f_cdf) | A chance from 0 to 1. |
| [rm_special_f_sf](#f_sf-rm_special_f_sf) | A chance from 0 to 1. |
| [rm_special_binomial_cdf](#binomial_cdf-rm_special_binomial_cdf) | A chance from 0 to 1; zero below k = 0 and one at or above k = n. |
| [rm_special_expint_en](#expint_en-rm_special_expint_en) | The integral from 1 to infinity of exp(-x t) / t^n. |
| [rm_special_expint_e1](#expint_e1-rm_special_expint_e1) | The integral from x to infinity of exp(-t) / t. |
| [rm_special_polygamma](#polygamma-rm_special_polygamma) | The order n derivative of digamma at x. |
| [rm_special_hurwitz_zeta](#hurwitz_zeta-rm_special_hurwitz_zeta) | The sum of (q + k)^(-s) for whole k from 0 to infinity. |
| [rm_special_zeta](#zeta-rm_special_zeta) | The real Riemann zeta value at s. |
| [rm_special_zetac](#zetac-rm_special_zetac) | The value of zeta(s) - 1. |
| [rm_special_dilog](#dilog-rm_special_dilog) | The real value of Li_2(x). |
| [rm_special_dirichlet_eta](#dirichlet_eta-rm_special_dirichlet_eta) | The value of (1 - 2^(1-s)) zeta(s), with ln(2) at s = 1. |
| [rm_special_error_kind](#error_kind-rm_special_error_kind) | error kind |
| [rm_special_error_kind_name](#error_kind_name-rm_special_error_kind_name) | error kind name |
| [rm_special_version](#version-rm_special_version) | version |

### gamma (`rm_special_gamma`)

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

**Call:**

```c
int32_t rm_special_gamma(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_gamma_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | a real number | finite (not NaN and not infinite) |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The value of gamma at `x`. It is negative for some negative `x`. Failure leaves `*out` unchanged.

**Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for double precision this starts at about `x = 171.62`. Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_gamma(4.5, &out, NULL) != 0) return 1;
    if (rm_special_gamma_f32(4.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
11.63172839656745
11.6317282
```

**Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### ln_gamma (`rm_special_ln_gamma`)

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

**Call:**

```c
int32_t rm_special_ln_gamma(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_ln_gamma_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | a real number | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign. Failure leaves `*out` unchanged.

**Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_ln_gamma(100, &out, NULL) != 0) return 1;
    if (rm_special_ln_gamma_f32(100, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
359.1342053695754
359.134216
```

**Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### gamma_sign (`rm_special_gamma_sign`)

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

**Call:**

```c
int32_t rm_special_gamma_sign(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_gamma_sign_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | a real number | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. `1` if gamma(x) is positive, `-1` if it is negative. Failure leaves `*out` unchanged.

**Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_gamma_sign(-0.5, &out, NULL) != 0) return 1;
    if (rm_special_gamma_sign_f32(-0.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
-1
-1
```

**Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### digamma (`rm_special_digamma`)

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

**Call:**

```c
int32_t rm_special_digamma(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_digamma_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | a real number | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The value of digamma at `x`. Failure leaves `*out` unchanged.

**Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_digamma(2.5, &out, NULL) != 0) return 1;
    if (rm_special_digamma_f32(2.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.70315664064524341
0.703156829
```

**Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### trigamma (`rm_special_trigamma`)

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

**Call:**

```c
int32_t rm_special_trigamma(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_trigamma_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | a real number | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The value of trigamma at `x`. It is positive for `x > 0`. Failure leaves `*out` unchanged.

**Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_trigamma(2.5, &out, NULL) != 0) return 1;
    if (rm_special_trigamma_f32(2.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.49035775610023485
0.490357786
```

**Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### beta (`rm_special_beta`)

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

**Call:**

```c
int32_t rm_special_beta(double a, double b, double *out, rm_special_error_detail *detail);
int32_t rm_special_beta_f32(float a, float b, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` (`float` in `_f32`) | none | shape | finite and greater than 0 |
| `b` | `double` (`float` in `_f32`) | none | shape | finite and greater than 0 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b). Failure leaves `*out` unchanged.

**Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_beta(2.5, 3.5, &out, NULL) != 0) return 1;
    if (rm_special_beta_f32(2.5, 3.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.036815538909255388
0.0368155353
```

**Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### ln_beta (`rm_special_ln_beta`)

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

**Call:**

```c
int32_t rm_special_ln_beta(double a, double b, double *out, rm_special_error_detail *detail);
int32_t rm_special_ln_beta_f32(float a, float b, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` (`float` in `_f32`) | none | shape | finite and greater than 0 |
| `b` | `double` (`float` in `_f32`) | none | shape | finite and greater than 0 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The value of ln(beta(a, b)). Failure leaves `*out` unchanged.

**Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_ln_beta(2.5, 3.5, &out, NULL) != 0) return 1;
    if (rm_special_ln_beta_f32(2.5, 3.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
-3.3018352699620528
-3.3018353
```

**Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### gamma_ratio (`rm_special_gamma_ratio`)

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

**Call:**

```c
int32_t rm_special_gamma_ratio(double a, double b, double *out, rm_special_error_detail *detail);
int32_t rm_special_gamma_ratio_f32(float a, float b, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` (`float` in `_f32`) | none | real input | finite and greater than 0 |
| `b` | `double` (`float` in `_f32`) | none | real input | finite and greater than 0 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The value of gamma(a) / gamma(b). Failure leaves `*out` unchanged.

**Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_gamma_ratio(101, 100, &out, NULL) != 0) return 1;
    if (rm_special_gamma_ratio_f32(101, 100, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
99.999999999999986
99.9999542
```

**Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### pochhammer (`rm_special_pochhammer`)

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

**Call:**

```c
int32_t rm_special_pochhammer(double x, double n, double *out, rm_special_error_detail *detail);
int32_t rm_special_pochhammer_f32(float x, float n, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | start of the product | finite and greater than 0 |
| `n` | `double` (`float` in `_f32`) | none | count of factors | finite and at least 0 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The value of gamma(x + n) / gamma(x). Failure leaves `*out` unchanged.

**Errors:** `x` is not finite or not above 0 (invalid input). `n` is not finite or below 0 (invalid input). The result is larger than the biggest number of the type (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_pochhammer(2.5, 3, &out, NULL) != 0) return 1;
    if (rm_special_pochhammer_f32(2.5, 3, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
39.374999999999979
39.3750267
```

**Method:** It uses the gamma ratio method.

### erf (`rm_special_erf`)

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

**Call:**

```c
int32_t rm_special_erf(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_erf_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | a real number | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. A value from -1 to 1. It is 0 at `x = 0`. Failure leaves `*out` unchanged.

**Errors:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_erf(0.5, &out, NULL) != 0) return 1;
    if (rm_special_erf_f32(0.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.52049987781304652
0.520499885
```

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### erfc (`rm_special_erfc`)

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

**Call:**

```c
int32_t rm_special_erfc(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_erfc_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | a real number | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. A value from 0 to 2. Failure leaves `*out` unchanged.

**Errors:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_erfc(0.5, &out, NULL) != 0) return 1;
    if (rm_special_erfc_f32(0.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.47950012218695348
0.479500115
```

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### erfcx (`rm_special_erfcx`)

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

**Call:**

```c
int32_t rm_special_erfcx(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_erfcx_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | a real number | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. A positive value. It is 1 at `x = 0`. Failure leaves `*out` unchanged.

**Errors:** `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_erfcx(8, &out, NULL) != 0) return 1;
    if (rm_special_erfcx_f32(8, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.069985166200880952
0.0699851736
```

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### dawson (`rm_special_dawson`)

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

**Call:**

```c
int32_t rm_special_dawson(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_dawson_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | a real number | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`. Failure leaves `*out` unchanged.

**Errors:** `x` is not finite (invalid input). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_dawson(0.5, &out, NULL) != 0) return 1;
    if (rm_special_dawson_f32(0.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.42443638350202229
0.42443642
```

**Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### erf_inv (`rm_special_erf_inv`)

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

**Call:**

```c
int32_t rm_special_erf_inv(double p, double *out, rm_special_error_detail *detail);
int32_t rm_special_erf_inv_f32(float p, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` (`float` in `_f32`) | none | a value of the error function | finite and from -1 to 1 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The `x` with `erf(x) = p`. Failure leaves `*out` unchanged.

**Errors:** `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_erf_inv(0.9, &out, NULL) != 0) return 1;
    if (rm_special_erf_inv_f32(0.9, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
1.1630871536766736
1.16308689
```

**Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### erfc_inv (`rm_special_erfc_inv`)

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

**Call:**

```c
int32_t rm_special_erfc_inv(double q, double *out, rm_special_error_detail *detail);
int32_t rm_special_erfc_inv_f32(float q, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` (`float` in `_f32`) | none | a value of the complementary error function | finite and from 0 to 2 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The `x` with `erfc(x) = q`. Failure leaves `*out` unchanged.

**Errors:** `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_erfc_inv(0.05, &out, NULL) != 0) return 1;
    if (rm_special_erfc_inv_f32(0.05, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
1.3859038243496782
1.38590395
```

**Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### gamma_p (`rm_special_gamma_p`)

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

**Call:**

```c
int32_t rm_special_gamma_p(double a, double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_gamma_p_f32(float a, float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` (`float` in `_f32`) | none | shape | finite and greater than 0 |
| `x` | `double` (`float` in `_f32`) | none | upper limit | finite and at least 0; negative zero is invalid |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. A value from 0 to 1 (the regularized lower incomplete gamma function). Failure leaves `*out` unchanged.

**Errors:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_gamma_p(2.5, 1.5, &out, NULL) != 0) return 1;
    if (rm_special_gamma_p_f32(2.5, 1.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.30001416412137244
0.300014108
```

**Method:** A power series for small `x` and a continued fraction for large `x`.

### gamma_q (`rm_special_gamma_q`)

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

**Call:**

```c
int32_t rm_special_gamma_q(double a, double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_gamma_q_f32(float a, float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` (`float` in `_f32`) | none | shape | finite and greater than 0 |
| `x` | `double` (`float` in `_f32`) | none | lower limit | finite and at least 0; negative zero is invalid |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. A value from 0 to 1. It is `1 - gamma_p(a, x)`. Failure leaves `*out` unchanged.

**Errors:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_gamma_q(2.5, 1.5, &out, NULL) != 0) return 1;
    if (rm_special_gamma_q_f32(2.5, 1.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.6999858358786275
0.699985862
```

**Method:** A power series for small `x` and a continued fraction for large `x`.

### gamma_p_inv (`rm_special_gamma_p_inv`)

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

**Call:**

```c
int32_t rm_special_gamma_p_inv(double a, double p, double *out, rm_special_error_detail *detail);
int32_t rm_special_gamma_p_inv_f32(float a, float p, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` (`float` in `_f32`) | none | shape | finite and greater than 0 |
| `p` | `double` (`float` in `_f32`) | none | a chance | finite and from 0 to 1 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0. Failure leaves `*out` unchanged.

**Errors:** `a` or `p` is not valid (invalid input). `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge (no convergence). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_gamma_p_inv(2.5, 0.95, &out, NULL) != 0) return 1;
    if (rm_special_gamma_p_inv_f32(2.5, 0.95, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
5.5352488467581749
5.53524876
```

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

### gamma_q_inv (`rm_special_gamma_q_inv`)

**In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

**Call:**

```c
int32_t rm_special_gamma_q_inv(double a, double q, double *out, rm_special_error_detail *detail);
int32_t rm_special_gamma_q_inv_f32(float a, float q, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` (`float` in `_f32`) | none | shape | finite and greater than 0 |
| `q` | `double` (`float` in `_f32`) | none | a chance | finite and from 0 to 1 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1. Failure leaves `*out` unchanged.

**Errors:** `a` or `q` is not valid (invalid input). `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge (no convergence). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_gamma_q_inv(2.5, 0.05, &out, NULL) != 0) return 1;
    if (rm_special_gamma_q_inv_f32(2.5, 0.05, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
5.5352488467581766
5.53524876
```

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

### beta_inc (`rm_special_beta_inc`)

**In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

**Call:**

```c
int32_t rm_special_beta_inc(double a, double b, double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_beta_inc_f32(float a, float b, float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` (`float` in `_f32`) | none | shape | finite and greater than 0 |
| `b` | `double` (`float` in `_f32`) | none | shape | finite and greater than 0 |
| `x` | `double` (`float` in `_f32`) | none | upper limit | finite and from 0 to 1 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`. Failure leaves `*out` unchanged.

**Errors:** `a`, `b` or `x` is not valid (invalid input). The continued fraction does not converge (no convergence). The result is not finite (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_beta_inc(2.5, 3.5, 0.4, &out, NULL) != 0) return 1;
    if (rm_special_beta_inc_f32(2.5, 3.5, 0.4, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.48690419152611697
0.486904502
```

**Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### beta_inc_inv (`rm_special_beta_inc_inv`)

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

**Call:**

```c
int32_t rm_special_beta_inc_inv(double a, double b, double p, double *out, rm_special_error_detail *detail);
int32_t rm_special_beta_inc_inv_f32(float a, float b, float p, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` (`float` in `_f32`) | none | shape | finite and greater than 0 |
| `b` | `double` (`float` in `_f32`) | none | shape | finite and greater than 0 |
| `p` | `double` (`float` in `_f32`) | none | a chance | finite and from 0 to 1. Do not use percent |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`. Failure leaves `*out` unchanged.

**Errors:** `a`, `b` or `p` is not valid (invalid input). The solver does not converge (no convergence). A step has no finite value (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_beta_inc_inv(2.5, 3.5, 0.95, &out, NULL) != 0) return 1;
    if (rm_special_beta_inc_inv_f32(2.5, 3.5, 0.95, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.73936629132080278
0.739366293
```

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

### erfi (`rm_special_erfi`)

**In plain words:** Gives the imaginary error function for a real input. Use it for growth integrals and in wave models.

**Call:**

```c
int32_t rm_special_erfi(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_erfi_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | real input | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The value of 2 exp(x²) dawson(x) / sqrt(pi). Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_erfi(0.5, &out, NULL) != 0) return 1;
    if (rm_special_erfi_f32(0.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.61495209469651102
0.614952147
```

**Method:** A scaled Dawson integral.

### ln_erfc (`rm_special_ln_erfc`)

**In plain words:** Gives the natural logarithm of the complementary error function. Use it when the upper tail is too small to store.

**Call:**

```c
int32_t rm_special_ln_erfc(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_ln_erfc_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | real input | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The natural logarithm of erfc(x). Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). The series, fraction or solver reaches its step limit (no convergence). Positive infinity gives no value. Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_ln_erfc(40, &out, NULL) != 0) return 1;
    if (rm_special_ln_erfc_f32(40, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
-1604.2615566532736
-1604.2616
```

**Method:** The logarithm of the scaled complementary error function, minus x².

### normal_cdf (`rm_special_normal_cdf`)

**In plain words:** Gives the chance that a standard normal random value is at most `x`. A standard normal value has mean 0 and variance 1.

**Call:**

```c
int32_t rm_special_normal_cdf(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_normal_cdf_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | real input | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. A chance from 0 to 1. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_normal_cdf(1.96, &out, NULL) != 0) return 1;
    if (rm_special_normal_cdf_f32(1.96, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.97500210485177963
0.97500211
```

**Method:** The complementary error function at -x / sqrt(2), divided by 2.

### ln_normal_cdf (`rm_special_ln_normal_cdf`)

**In plain words:** Gives the natural logarithm of the chance that a standard normal random value is at most `x`. Use it for very small lower tails.

**Call:**

```c
int32_t rm_special_ln_normal_cdf(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_ln_normal_cdf_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | real input | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The natural logarithm of the lower normal tail. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). The series, fraction or solver reaches its step limit (no convergence). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_ln_normal_cdf(-40, &out, NULL) != 0) return 1;
    if (rm_special_ln_normal_cdf_f32(-40, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
-804.60844201375357
-804.608459
```

**Method:** The log complementary error function at -x / sqrt(2), minus ln(2).

### normal_quantile (`rm_special_normal_quantile`)

**In plain words:** Gives the standard normal limit with lower tail chance `p`. Use it to turn a chance into a distance from the mean.

**Call:**

```c
int32_t rm_special_normal_quantile(double p, double *out, rm_special_error_detail *detail);
int32_t rm_special_normal_quantile_f32(float p, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` (`float` in `_f32`) | none | tail chance | finite, 0 < p < 1 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The x with normal_cdf(x) = p. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). p = 0 or 1 gives an infinite limit (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_normal_quantile(0.975, &out, NULL) != 0) return 1;
    if (rm_special_normal_quantile_f32(0.975, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
1.9599639845400538
1.95996451
```

**Method:** The inverse error functions with a scale change.

### normal_quantile_upper (`rm_special_normal_quantile_upper`)

**In plain words:** Gives the standard normal limit with upper tail chance `q`. Use it to keep a small upper tail accurate.

**Call:**

```c
int32_t rm_special_normal_quantile_upper(double q, double *out, rm_special_error_detail *detail);
int32_t rm_special_normal_quantile_upper_f32(float q, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` (`float` in `_f32`) | none | tail chance | finite, 0 < q < 1 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The x with 1 - normal_cdf(x) = q. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). q = 0 or 1 gives an infinite limit (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_normal_quantile_upper(0.025, &out, NULL) != 0) return 1;
    if (rm_special_normal_quantile_upper_f32(0.025, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
1.9599639845400547
1.95996416
```

**Method:** Symmetry of the lower normal quantile.

### ln_normal_quantile (`rm_special_ln_normal_quantile`)

**In plain words:** Gives a standard normal limit from the natural logarithm of its lower tail chance. Use it when the chance itself is too small to store.

**Call:**

```c
int32_t rm_special_ln_normal_quantile(double ln_p, double *out, rm_special_error_detail *detail);
int32_t rm_special_ln_normal_quantile_f32(float ln_p, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ln_p` | `double` (`float` in `_f32`) | none | natural logarithm of the lower tail chance | finite and < 0 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The x with ln_normal_cdf(x) = ln_p. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). ln_p = 0 gives an infinite limit (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_ln_normal_quantile(-1000, &out, NULL) != 0) return 1;
    if (rm_special_ln_normal_quantile_f32(-1000, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
-44.615747731969407
-44.6157455
```

**Method:** An inverse error function or a bracketed Newton solver in the log tail.

### binomial (`rm_special_binomial`)

**In plain words:** Gives the binomial coefficient. For whole numbers, it counts the ways to choose `k` items from `n` items. It also accepts real numbers in its domain.

**Call:**

```c
int32_t rm_special_binomial(double n, double k, double *out, rm_special_error_detail *detail);
int32_t rm_special_binomial_f32(float n, float k, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` (`float` in `_f32`) | none | total | finite; n > -1, k > -1, n - k > -1 |
| `k` | `double` (`float` in `_f32`) | none | selected count | finite; n > -1, k > -1, n - k > -1 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The value of gamma(n + 1) / (gamma(k + 1) gamma(n - k + 1)). Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_binomial(20, 6, &out, NULL) != 0) return 1;
    if (rm_special_binomial_f32(20, 6, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
38760
38760
```

**Method:** The reciprocal of (n + 1) beta(n - k + 1, k + 1).

### ln_binomial (`rm_special_ln_binomial`)

**In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store.

**Call:**

```c
int32_t rm_special_ln_binomial(double n, double k, double *out, rm_special_error_detail *detail);
int32_t rm_special_ln_binomial_f32(float n, float k, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` (`float` in `_f32`) | none | total | finite; n > -1, k > -1, n - k > -1 |
| `k` | `double` (`float` in `_f32`) | none | selected count | finite; n > -1, k > -1, n - k > -1 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The natural logarithm of the binomial coefficient. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_ln_binomial(1000, 500, &out, NULL) != 0) return 1;
    if (rm_special_ln_binomial_f32(1000, 500, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
689.46726156785098
689.467224
```

**Method:** A log-beta formula.

### ln_pochhammer (`rm_special_ln_pochhammer`)

**In plain words:** Gives the natural logarithm of the rising product. Use it when the product is too big to store. The count may be real.

**Call:**

```c
int32_t rm_special_ln_pochhammer(double x, double n, double *out, rm_special_error_detail *detail);
int32_t rm_special_ln_pochhammer_f32(float x, float n, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | start of the product | finite and > 0 |
| `n` | `double` (`float` in `_f32`) | none | real count of factors | finite and >= 0 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The natural logarithm of gamma(x + n) / gamma(x). Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_ln_pochhammer(100, 20, &out, NULL) != 0) return 1;
    if (rm_special_ln_pochhammer_f32(100, 20, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
93.890690868920714
93.890686
```

**Method:** A recurrence and a difference of log-gamma values.

### beta_inc_c (`rm_special_beta_inc_c`)

**In plain words:** Gives the chance that a beta-distributed random value is more than `x`. Use it to keep a small upper tail accurate.

**Call:**

```c
int32_t rm_special_beta_inc_c(double a, double b, double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_beta_inc_c_f32(float a, float b, float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` (`float` in `_f32`) | none | shape | finite and > 0 |
| `b` | `double` (`float` in `_f32`) | none | shape | finite and > 0 |
| `x` | `double` (`float` in `_f32`) | none | lower limit | finite, 0 <= x <= 1 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. A chance from 0 to 1; the complement of beta_inc(a, b, x). Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_beta_inc_c(2.5, 3.5, 0.9, &out, NULL) != 0) return 1;
    if (rm_special_beta_inc_c_f32(2.5, 3.5, 0.9, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.0021737728427270761
0.00217377557
```

**Method:** The incomplete beta continued fraction with the shapes swapped.

### student_t_cdf (`rm_special_student_t_cdf`)

**In plain words:** Gives the chance that a Student t random value is at most `t`. Use it in tests for a mean when the variance is estimated.

**Call:**

```c
int32_t rm_special_student_t_cdf(double df, double t, double *out, rm_special_error_detail *detail);
int32_t rm_special_student_t_cdf_f32(float df, float t, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `df` | `double` (`float` in `_f32`) | none | degrees of freedom (shape count) | finite and > 0 |
| `t` | `double` (`float` in `_f32`) | none | standardized test value | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. A chance from 0 to 1. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_student_t_cdf(10, 2, &out, NULL) != 0) return 1;
    if (rm_special_student_t_cdf_f32(10, 2, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.96330598261462985
0.96330595
```

**Method:** The regularized incomplete beta function.

### f_cdf (`rm_special_f_cdf`)

**In plain words:** Gives the chance that an F random value is at most `x`. Use it in tests that compare variances.

**Call:**

```c
int32_t rm_special_f_cdf(double d1, double d2, double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_f_cdf_f32(float d1, float d2, float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `double` (`float` in `_f32`) | none | numerator degrees of freedom | finite and > 0 |
| `d2` | `double` (`float` in `_f32`) | none | denominator degrees of freedom | finite and > 0 |
| `x` | `double` (`float` in `_f32`) | none | ratio of scaled variances | finite and >= 0 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. A chance from 0 to 1. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_f_cdf(5, 10, 2, &out, NULL) != 0) return 1;
    if (rm_special_f_cdf_f32(5, 10, 2, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.83580504910026132
0.835804999
```

**Method:** The regularized incomplete beta function with a scaled coordinate.

### f_sf (`rm_special_f_sf`)

**In plain words:** Gives the chance that an F random value is more than `x`. Use it for a small upper tail in a variance test.

**Call:**

```c
int32_t rm_special_f_sf(double d1, double d2, double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_f_sf_f32(float d1, float d2, float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `double` (`float` in `_f32`) | none | numerator degrees of freedom | finite and > 0 |
| `d2` | `double` (`float` in `_f32`) | none | denominator degrees of freedom | finite and > 0 |
| `x` | `double` (`float` in `_f32`) | none | ratio of scaled variances | finite and >= 0 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. A chance from 0 to 1. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_f_sf(5, 10, 2, &out, NULL) != 0) return 1;
    if (rm_special_f_sf_f32(5, 10, 2, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.16419495089973865
0.164195001
```

**Method:** The complementary incomplete beta function with a scaled coordinate.

### binomial_cdf (`rm_special_binomial_cdf`)

**In plain words:** Gives the chance of at most `k` successes in `n` independent trials. Each trial has success chance `p`.

**Call:**

```c
int32_t rm_special_binomial_cdf(double k, double n, double p, double *out, rm_special_error_detail *detail);
int32_t rm_special_binomial_cdf_f32(float k, float n, float p, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` (`float` in `_f32`) | none | maximum success count | finite whole number; tails outside 0..n are allowed |
| `n` | `double` (`float` in `_f32`) | none | trial count | finite whole number >= 0 |
| `p` | `double` (`float` in `_f32`) | none | success chance, not percent | finite, 0 <= p <= 1 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. A chance from 0 to 1; zero below k = 0 and one at or above k = n. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_binomial_cdf(3, 10, 0.2, &out, NULL) != 0) return 1;
    if (rm_special_binomial_cdf_f32(3, 10, 0.2, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.87912611839999955
0.879126132
```

**Method:** The complementary incomplete beta function.

### expint_en (`rm_special_expint_en`)

**In plain words:** Gives the exponential integral of whole order `n`. Use it for models of transport and decay.

**Call:**

```c
int32_t rm_special_expint_en(uint32_t n, double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_expint_en_f32(uint32_t n, float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | none | integral order | whole number, 0 <= n <= 1000 |
| `x` | `double` (`float` in `_f32`) | none | decay input | finite and >= 0 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The integral from 1 to infinity of exp(-x t) / t^n. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). The series, fraction or solver reaches its step limit (no convergence). x = 0 with n <= 1 is a pole (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_expint_en(3, 2, &out, NULL) != 0) return 1;
    if (rm_special_expint_en_f32(3, 2, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.03013337979781586
0.0301333796
```

**Method:** A power series for x <= 1 and a continued fraction otherwise.

### expint_e1 (`rm_special_expint_e1`)

**In plain words:** Gives the exponential integral of order 1. Use it for decay integrals with a factor of 1 / t.

**Call:**

```c
int32_t rm_special_expint_e1(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_expint_e1_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | decay input | finite and > 0 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The integral from x to infinity of exp(-t) / t. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). x = 0 is a pole (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_expint_e1(2, &out, NULL) != 0) return 1;
    if (rm_special_expint_e1_f32(2, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.048900510708061048
0.0489004888
```

**Method:** The order-one case of expint_en.

### polygamma (`rm_special_polygamma`)

**In plain words:** Gives a derivative of digamma. The whole order `n` selects the derivative; order 0 gives digamma and order 1 gives trigamma.

**Call:**

```c
int32_t rm_special_polygamma(uint32_t n, double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_polygamma_f32(uint32_t n, float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | none | derivative order | whole number, 0 <= n <= 64 |
| `x` | `double` (`float` in `_f32`) | none | evaluation point | finite; x > 0 for n >= 2; poles at nonpositive whole x |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The order n derivative of digamma at x. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Nonpositive whole x is a pole (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_polygamma(2, 1.5, &out, NULL) != 0) return 1;
    if (rm_special_polygamma_f32(2, 1.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
-0.82879664423431998
-0.828796804
```

**Method:** A recurrence and an asymptotic series, with digamma and trigamma for orders 0 and 1.

### hurwitz_zeta (`rm_special_hurwitz_zeta`)

**In plain words:** Gives a sum of reciprocal powers starting at `q`. Use it for power sums with a shifted starting point.

**Call:**

```c
int32_t rm_special_hurwitz_zeta(double s, double q, double *out, rm_special_error_detail *detail);
int32_t rm_special_hurwitz_zeta_f32(float s, float q, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` (`float` in `_f32`) | none | power | finite and > 1 |
| `q` | `double` (`float` in `_f32`) | none | starting point | finite and > 0 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The sum of (q + k)^(-s) for whole k from 0 to infinity. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_hurwitz_zeta(2, 1.5, &out, NULL) != 0) return 1;
    if (rm_special_hurwitz_zeta_f32(2, 1.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.93480220054467911
0.934802234
```

**Method:** Euler-Maclaurin summation, which corrects a finite sum with a tail estimate.

### zeta (`rm_special_zeta`)

**In plain words:** Gives the Riemann zeta function. For `s` above 1, it sums 1 / n^s over the positive whole numbers. It extends this formula to other real inputs except 1.

**Call:**

```c
int32_t rm_special_zeta(double s, double *out, rm_special_error_detail *detail);
int32_t rm_special_zeta_f32(float s, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` (`float` in `_f32`) | none | real input | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The real Riemann zeta value at s. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). s = 1 is a pole (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_zeta(2, &out, NULL) != 0) return 1;
    if (rm_special_zeta_f32(2, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
1.6449340668482264
1.64493406
```

**Method:** Euler-Maclaurin summation and a reflection formula for negative s.

### zetac (`rm_special_zetac`)

**In plain words:** Gives the Riemann zeta function minus 1. Use it to keep a small tail accurate when zeta itself rounds to 1.

**Call:**

```c
int32_t rm_special_zetac(double s, double *out, rm_special_error_detail *detail);
int32_t rm_special_zetac_f32(float s, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` (`float` in `_f32`) | none | real input | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The value of zeta(s) - 1. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). s = 1 is a pole (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_zetac(20, &out, NULL) != 0) return 1;
    if (rm_special_zetac_f32(20, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
9.53962033872796e-07
9.53962058e-07
```

**Method:** A power sum starting at 2, with zeta continuation for smaller s.

### dilog (`rm_special_dilog`)

**In plain words:** Gives the real dilogarithm. It is the integral of -ln(1 - t) / t from 0 to `x`. Use it in integral formulas.

**Call:**

```c
int32_t rm_special_dilog(double x, double *out, rm_special_error_detail *detail);
int32_t rm_special_dilog_f32(float x, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` (`float` in `_f32`) | none | integration limit | finite and <= 1 |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The real value of Li_2(x). Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_dilog(0.5, &out, NULL) != 0) return 1;
    if (rm_special_dilog_f32(0.5, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.58224052646501245
0.582240522
```

**Method:** Functional equations and a power series for small arguments.

### dirichlet_eta (`rm_special_dirichlet_eta`)

**In plain words:** Gives the alternating version of the zeta power sum. It extends the alternating sum to all finite real inputs.

**Call:**

```c
int32_t rm_special_dirichlet_eta(double s, double *out, rm_special_error_detail *detail);
int32_t rm_special_dirichlet_eta_f32(float s, float *out, rm_special_error_detail *detail);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` (`float` in `_f32`) | none | real input | finite |
| `out` | `double *` (`float *` in `_f32`) | none | caller-owned result storage | writable, aligned, non-null |
| `detail` | `rm_special_error_detail *` | none | caller-owned error storage | null allowed; otherwise writable and aligned; no overlap |

**Result:** `int32_t` status, no unit. Zero means success; then `*out` holds a `double` (or `float`), no unit. The value of (1 - 2^(1-s)) zeta(s), with ln(2) at s = 1. Failure leaves `*out` unchanged.

**Errors:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Correct invalid inputs to the table limits. Avoid poles or infinite endpoints; use a logarithmic form for overflow. Try less extreme inputs for no convergence. Null output gives kind 4; supply result storage. Panic gives kind 5 in the default build. See [Errors](#errors) to decode the status and detail.

**Example:** Prints double precision, then single precision.

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    double out;
    float small;
    if (rm_special_dirichlet_eta(1, &out, NULL) != 0) return 1;
    if (rm_special_dirichlet_eta_f32(1, &small, NULL) != 0) return 1;
    printf("%.17g\n%.9g\n", out, (double)small);
    return 0;
}
```

```text
0.69314718055994529
0.693147182
```

**Method:** A scaled zeta value with a limit at s = 1.

### error_kind (`rm_special_error_kind`)

**In plain words:** Gets the error kind from a status code.

**Call:**

```c
int32_t rm_special_error_kind(int32_t code);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | status code | any int32_t value |

**Result:** `int32_t`, no unit; the low eight bits of the code.

**Errors:** None. No detail pointer is required.

**Example:**

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    printf("%d\n", (int)rm_special_error_kind(513));
    return 0;
}
```

```text
1
```

**Method:** Decode the low eight bits of the status code.

### error_kind_name (`rm_special_error_kind_name`)

**In plain words:** Gets a short name for an error kind.

**Call:**

```c
const char *rm_special_error_kind_name(int32_t code);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | status code | any int32_t value |

**Result:** `const char *`, no unit; a static zero-terminated name. An unknown kind gives `unknown`. Do not free the string.

**Errors:** None. No detail pointer is required.

**Example:**

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    printf("%s\n", rm_special_error_kind_name(513));
    return 0;
}
```

```text
invalid_input
```

**Method:** Decode the low eight bits of the status code.

### version (`rm_special_version`)

**In plain words:** Gets the core library version.

**Call:**

```c
const char *rm_special_version(void);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| none | none | none | no inputs | none |

**Result:** `const char *`, no unit; a static zero-terminated version string. Do not free the string.

**Errors:** None. No detail pointer is required.

**Example:**

```c
#include <stdio.h>
#include "ricemath_special.h"

int main(void) {
    printf("%s\n", rm_special_version());
    return 0;
}
```

```text
0.1.1
```

**Method:** Read the constant version string.

## Errors

A function returns 0 on success. Otherwise the code is `kind + 256 * (position + 1)`, where position 0 is
the first argument; the code is the kind alone when no argument is named.

| Kind | Name |
|---|---|
| 0 | ok |
| 1 | invalid_input |
| 2 | no_value |
| 3 | no_convergence |
| 4 | null_pointer |
| 5 | panic |
| 6 | unknown_error |

`rm_special_error_kind(code)` gives the kind. `rm_special_error_kind_name(code)` gives a static name
(`unknown` for another kind). `rm_special_version()` gives a static version string. Do not free these strings.

### Storage and threads

- Output rule: `*out` is written only when the code is 0.
- Null rule: a null `out` gives kind 4 with the position of `out`. A null `detail` is allowed.
- Panic rule: kind 5 is possible only with the feature `std` (the default). The `no_std` library does not unwind.
- Thread rule: there is no state. Calls may run on any thread at the same time, with separate `out` and
  `detail` storage for each call in progress.

### Error detail

`rm_special_error_detail` has size 208. The offsets are: `code` 0, `set` 4, `expected` 8, `found` 16,
`index` 24, `expected_value` 32, `found_value` 40, `field` 48, `reason` 80. The struct is written on every
outcome and is all zero on success. A null `detail` is allowed; otherwise provide aligned, writable
storage for one struct per call in progress, with no overlap with another argument. The bits
`RM_SPECIAL_DETAIL_EXPECTED` (1), `RM_SPECIAL_DETAIL_FOUND` (2), `RM_SPECIAL_DETAIL_INDEX` (4),
`RM_SPECIAL_DETAIL_EXPECTED_VALUE` (8) and `RM_SPECIAL_DETAIL_FOUND_VALUE` (16) tell which number fields
hold a value. This crate leaves `set` and the number fields at 0, because its errors hold no numbers. `field` is the core argument
name (the code gives the C argument) and `reason` is the core text, cut at a character boundary.

Kind 1 means invalid input: correct the named input to the section limits.
Kind 2 means no finite value: avoid the pole or infinite endpoint, or use a log function for overflow.
Kind 3 means no convergence: the calculation reached its step limit; try less extreme inputs.
Kind 4 means null output: supply writable result storage.
Kind 5 means a caught panic; report the input as a library issue.
Kind 6 is reserved for an unknown error; report the status and detail.
`detail.code` repeats the status. `detail.field` and `detail.reason` are zero-terminated text.
The five numeric fields are `expected`, `found`, `index`, `expected_value` and `found_value`.
`set` and these five fields stay zero. They do not hold error numbers in this library.

## Number types

`double` supplies 64-bit binary floating point; `float` supplies 32-bit binary floating point.
Each `_f32` function calculates in single precision. Orders remain `uint32_t` in both forms.
All values have no unit. Numeric inputs must be finite, except that positive infinity to `rm_special_ln_erfc` gives no value.
Results too small to store can round to zero. Use log functions or direct upper tails to keep small chances.

## Accuracy

The mathematical results were compared with mpmath at 60 decimal digits or more.
They were also checked against SciPy and mathematical identities.
The original 21 functions have a largest double precision error of 6.312 times `epsilon * scale`.
The largest single precision error is 18.44 times `epsilon * scale`, for the inverse incomplete beta.
`epsilon` is the spacing from 1 to the next number: 2^-52 for double precision and 2^-23 for single precision.
`scale` includes the result size and how much input rounding can change the result.
These are measured errors over tested inputs, not a bound for every possible input.
The report covers those 21 functions; it does not give a maximum for the 23 additional functions.
See the [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json).
The binding tests compare result bits with the native Rust calculation in both precisions.

## Release notes

### Unreleased

- Plain-language function sections and runnable examples.

### 0.1.1 (2026-12-08)

- Static and shared C libraries with a header.
- Double and single precision calls, with error details owned by the caller.

See the full [changelog](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.md).

## Help

Report problems on the [issues page](https://github.com/ricemath/ricemath-special/issues).

## Technical notes

The thin C layer has no formula of its own, keeps no state and does not allocate.
The header is generated by `python3 -I tools/gen_capi.py`; the gate checks it.

### no_std static library for a microcontroller

```sh
cargo rustc --release -p ricemath-special-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

This library holds a panic handler. Link one Rust static library only.

### Existing example program

The program is `capi/examples/example.c`. The gate builds it with the static and with the shared library and
compares each output with the block below.

<!-- expected output of capi/examples/example.c -->
```text
gamma(4.5) = 11.63172839656745
ln_gamma(100) = 359.1342053695754
erf(0.5) = 0.52049987781304652
erf_inv(erf(0.5)) = 0.5
gamma_p(2.5, 1.5) = 0.30001416412137244
beta_inc(2.5, 3.5, 0.4) = 0.48690419152611697
gamma_f32(4.5) = 11.6317282
gamma(-3): code 2, kind 2, position 0, name no_value
gamma_p(2.5, NaN): code 513, kind 1, position 2, name invalid_input
detail field x
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
