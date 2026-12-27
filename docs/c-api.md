# C library (`capi/`)

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.
The library needs no other package. It allocates no memory and it works without the standard library.

The crate `capi/` (`ricemath-special-capi`) gives these functions to C, in `f64` (`double`) and `f32` (`float`). It is a thin layer over the Rust crate: it has no formula of its own, each result has the bits of the Rust result, it keeps no state and it does not allocate. The header `capi/include/ricemath_special.h` also works in C++.

## Install

The C library is in no package registry. To build it from a checkout, you need git and a Rust toolchain.

```sh
git clone https://github.com/ricemath/ricemath-special.git
cd ricemath-special
cargo build --release -p ricemath-special-capi
```

This makes `target/release/libricemath_special_capi.a` (static) and the shared library in `target/release/`. The header needs C99 or later. The commands below are for Linux.

Static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_special_capi.a -ldl -lpthread -lm
```

Shared library (set `LD_LIBRARY_PATH` to run the program):

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_special_capi -lm
LD_LIBRARY_PATH=target/release ./a.out
```

In the program, include the header:

```c
#include "ricemath_special.h"
```

## Prebuilt archives

Get the archives from [GitHub Releases](https://github.com/ricemath/ricemath-special/releases).
Each release has the archives in the table below. Use the normal archive unless you have a reason to use another one.

| Archive | Target | System | Archive type |
|---|---|---|---|
| Normal (recommended) | `x86_64-unknown-linux-gnu` | Linux, x86-64, glibc | `.tar.gz` |
| Normal | `aarch64-unknown-linux-gnu` | Linux, ARM64, glibc | `.tar.gz` |
| Normal | `x86_64-apple-darwin` | macOS, Intel | `.tar.gz` |
| Normal | `aarch64-apple-darwin` | macOS, Apple silicon | `.tar.gz` |
| Normal | `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | `.zip` |
| Normal | `aarch64-pc-windows-msvc` | Windows, ARM64, MSVC | `.zip` |
| Level x86-64-v3 | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | x86-64 processor with AVX2 | `.tar.gz`, `.zip` |
| Level x86-64-v4 | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | x86-64 processor with AVX-512 | `.tar.gz`, `.zip` |

The normal archives run on every processor of their target.
A level archive is built for a fixed processor level and has fused multiply-add turned off, so its results have the same bits as the normal archive.
Its name is `ricemath-special-capi-<version>-<target>-<level>`.
A program stops on a processor below the level of its archive.
To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`.
The end of its output lists `x86-64-v3` and `x86-64-v4` as `supported, searched`.
If the release text says `built and not run` for an archive, the build machine had no such processor and the archive was not run.

The archive name is `ricemath-special-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-special-capi-<version>-<target>.zip`.
Each archive has one folder with the same name, without the archive suffix.
The folder has the C99 header in `include/` and the libraries in `lib/`.
It also has `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
Linux and macOS include shared and static libraries.
Windows includes the DLL and its `.dll.lib` import library.
It also includes the static `.lib` library when the build produces it.
The Linux builds use Ubuntu 24.04 and need a compatible glibc system.
The macOS builds set the minimum macOS version to 11.0.

Download `SHA256SUMS.txt` and the archives to the same folder.
Run this command in that folder before you extract an archive:

```sh
sha256sum -c SHA256SUMS.txt
```

Each line must show `OK`.
The checksums detect a changed or incomplete download.
Extract the archive for your target.
Use its `include/` and `lib/` paths in your compiler and linker commands.
Set the library search path for your system when you use a shared library.

The C archive workflow builds on `v*` and `c-v*` tag pushes.
The tag version must match both Cargo manifests.
A manual workflow run builds artifacts for inspection.
Only a tag push can attach archives and checksums to a GitHub Release.

## Quick start

### Get a result

```c
#include "ricemath_special.h"
#include <stdio.h>

int main(void)
{
    double v;
    int32_t code = rm_special_gamma(4.5, &v, NULL);
    if (code == 0) {
        printf("%.17g\n", v);
    }
    return 0;
}
```

Output:

```text
11.63172839656745
```

### Show an error

```c
#include "ricemath_special.h"
#include <stdio.h>

int main(void)
{
    double v;
    rm_special_error_detail detail;
    int32_t code = rm_special_gamma_p(-1.0, 1.0, &v, &detail);
    if (code != 0) {
        printf("code %d, kind %s, field %s\n", (int)code,
               rm_special_error_kind_name(code), detail.field);
    }
    return 0;
}
```

Output:

```text
code 257, kind invalid_input, field a
```

### Larger program

The program is `capi/examples/example.c`. It is built with the static and with the shared library. Each
output is the same as the block below.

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

## Functions

The C function for the function `f` is `rm_special_f` for `f64` and `rm_special_f_f32` for `f32`. Each section below is named `f`. The arguments are the numeric arguments, then `out`, then `detail`.

- `out` is a pointer to the result. It must not be null. The caller owns the memory. The function writes `*out` only when it returns 0.
- `detail` is a pointer to a `rm_special_error_detail`. It may be null. The caller owns the memory.
- Every numeric argument must be finite. The functions return an `int32_t` code (see Errors).
- Each example below sits inside `main`, after `#include "ricemath_special.h"` and `#include <stdio.h>`. It prints the `f64` result with `%.17g` and the `f32` result with `%.9g`.

| Function | In plain words (short) |
|---|---|
| [`gamma`](#gamma) | Gives the gamma function. |
| [`ln_gamma`](#ln_gamma) | Gives the natural logarithm of the absolute value of gamma. |
| [`gamma_sign`](#gamma_sign) | Tells you if gamma is positive or negative at a point. |
| [`digamma`](#digamma) | Gives the rate of change of ln(gamma) at a point. |
| [`trigamma`](#trigamma) | Gives the rate of change of digamma at a point. |
| [`beta`](#beta) | Gives the beta function. |
| [`ln_beta`](#ln_beta) | Gives the natural logarithm of the beta function. |
| [`gamma_ratio`](#gamma_ratio) | Gives gamma(a) divided by gamma(b) without storing the two big numbers. |
| [`pochhammer`](#pochhammer) | Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. |
| [`erf`](#erf) | Gives the error function. |
| [`erfc`](#erfc) | Gives 1 minus the error function. |
| [`erfcx`](#erfcx) | Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. |
| [`dawson`](#dawson) | Gives Dawson's integral. |
| [`erf_inv`](#erf_inv) | Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean. |
| [`erfc_inv`](#erfc_inv) | Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy. |
| [`gamma_p`](#gamma_p) | Gives the chance that a gamma-distributed random value is at most `x`. |
| [`gamma_q`](#gamma_q) | Gives the chance that a gamma-distributed random value is more than `x`. |
| [`gamma_p_inv`](#gamma_p_inv) | Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance. |
| [`gamma_q_inv`](#gamma_q_inv) | Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit. |
| [`beta_inc`](#beta_inc) | Gives the chance that a beta-distributed random value is at most `x`. |
| [`beta_inc_inv`](#beta_inc_inv) | Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance. |
| [`erfi`](#erfi) | Gives the imaginary error function, erfi(x) = -i erf(ix). |
| [`ln_erfc`](#ln_erfc) | Gives the natural logarithm of erfc(x). |
| [`normal_cdf`](#normal_cdf) | Gives the chance that a standard normal random value is at most `x`. |
| [`ln_normal_cdf`](#ln_normal_cdf) | Gives the natural logarithm of normal_cdf(x). |
| [`normal_quantile`](#normal_quantile) | Gives the `x` for which normal_cdf(x) is `p`. |
| [`normal_quantile_upper`](#normal_quantile_upper) | Gives the `x` for which the upper tail of the standard normal curve is `q`. |
| [`ln_normal_quantile`](#ln_normal_quantile) | Gives the `x` for which ln(normal_cdf(x)) is `ln_p`. |
| [`binomial`](#binomial) | Gives the binomial coefficient: the number of ways to choose `k` items from `n`. |
| [`ln_binomial`](#ln_binomial) | Gives the natural logarithm of the binomial coefficient. |
| [`ln_pochhammer`](#ln_pochhammer) | Gives the natural logarithm of pochhammer(x, n). |
| [`beta_inc_c`](#beta_inc_c) | Gives 1 minus the regularized incomplete beta function, with full accuracy for small results. |
| [`student_t_cdf`](#student_t_cdf) | Gives the lower-tail chance of Student's t distribution with `df` degrees of freedom. |
| [`f_cdf`](#f_cdf) | Gives the lower-tail chance of the F distribution with `d1` and `d2` degrees of freedom. |
| [`f_sf`](#f_sf) | Gives the upper-tail chance of the F distribution with `d1` and `d2` degrees of freedom. |
| [`binomial_cdf`](#binomial_cdf) | Gives the chance of `k` successes or fewer in `n` tries, when each try succeeds with chance `p`. |
| [`expint_en`](#expint_en) | Gives the exponential integral E_n(x), the integral of exp(-x t) / t^n for t from 1 to infinity. |
| [`expint_e1`](#expint_e1) | Gives the exponential integral E_1(x). |
| [`polygamma`](#polygamma) | Gives the n-th derivative of the digamma function. |
| [`hurwitz_zeta`](#hurwitz_zeta) | Gives the Hurwitz zeta function, the sum of (k + q)^-s for k from 0 up. |
| [`zeta`](#zeta) | Gives the Riemann zeta function. |
| [`zetac`](#zetac) | Gives zeta(s) - 1, with full accuracy when zeta(s) is close to 1. |
| [`dilog`](#dilog) | Gives the dilogarithm Li2(x), the sum of x^k / k^2 for k from 1 up. |
| [`dirichlet_eta`](#dirichlet_eta) | Gives the Dirichlet eta function, eta(s) = (1 - 2^(1-s)) zeta(s). |
| [`chi2_cdf`](#chi2_cdf) | Gives the chance that a chi-square random value with `k` degrees of freedom is at most `x`. |
| [`chi2_sf`](#chi2_sf) | Gives the chance that a chi-square random value with `k` degrees of freedom is more than `x`. |
| [`chi_square_quantile`](#chi_square_quantile) | Answers this question: which `x` gives `chi2_cdf(x, k) = p`?. |
| [`chi_square_quantile_upper`](#chi_square_quantile_upper) | Answers this question: which `x` gives `chi2_sf(x, k) = q`? Use it for a critical value from a small upper-tail chance. |
| [`gamma_dist_cdf`](#gamma_dist_cdf) | Gives the chance that a gamma-distributed random value with the given `shape` and `scale` is at most `x`. |
| [`gamma_dist_sf`](#gamma_dist_sf) | Gives the chance that a gamma-distributed random value with the given `shape` and `scale` is more than `x`. |
| [`gamma_dist_quantile`](#gamma_dist_quantile) | Answers this question: which `x` gives a gamma lower-tail chance of `p`?. |
| [`poisson_cdf`](#poisson_cdf) | Gives the chance of `k` events or fewer when the mean is `mean`. |
| [`poisson_sf`](#poisson_sf) | Gives the chance of more than `k` events when the mean is `mean`. |
| [`student_t_sf`](#student_t_sf) | Gives the upper-tail chance of Student's t distribution with `df` degrees of freedom: the chance of a value above `t`. |
| [`student_t_ppf`](#student_t_ppf) | Answers this question: which `t` has a lower-tail chance of `p` in Student's t distribution?. |
| [`student_t_two_sided_quantile`](#student_t_two_sided_quantile) | Gives the critical value `t` such that a chance of `confidence` lies between `-t` and `t`. |
| [`f_quantile`](#f_quantile) | Answers this question: which `x` gives `f_cdf(x, d1, d2) = p`?. |
| [`f_quantile_upper`](#f_quantile_upper) | Answers this question: which `x` gives `f_sf(x, d1, d2) = q`? Use it for a critical value. |
| [`binomial_sf`](#binomial_sf) | Gives the chance of more than `k` successes in `n` tries when each try succeeds with chance `p`. |
| [`neg_binomial_cdf`](#neg_binomial_cdf) | Gives the chance of `k` failures or fewer before the `r`-th success, when each try succeeds with chance `p`. |

### `gamma`

- **In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

- **Call:** 

  ```c
  int32_t rm_special_gamma(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_gamma_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | A real number | It must be finite (not NaN and not infinite). |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of gamma at `x`. It is negative for some negative `x`.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`. The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_gamma(4.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_gamma_f32(4.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  11.63172839656745
  11.6317282
  ```

- **Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### `ln_gamma`

- **In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

- **Call:** 

  ```c
  int32_t rm_special_ln_gamma(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_ln_gamma_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | A real number | It must be finite. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_ln_gamma(100.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_ln_gamma_f32(100.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  359.1342053695754
  359.134216
  ```

- **Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### `gamma_sign`

- **In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

- **Call:** 

  ```c
  int32_t rm_special_gamma_sign(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_gamma_sign_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | A real number | It must be finite. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. `1` if gamma(x) is positive, `-1` if it is negative.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_gamma_sign(-2.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_gamma_sign_f32(-2.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  -1
  -1
  ```

- **Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### `digamma`

- **In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

- **Call:** 

  ```c
  int32_t rm_special_digamma(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_digamma_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | A real number | It must be finite. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of digamma at `x`.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_digamma(1.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_digamma_f32(1.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  -0.57721566490153231
  -0.57721591
  ```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `trigamma`

- **In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

- **Call:** 

  ```c
  int32_t rm_special_trigamma(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_trigamma_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | A real number | It must be finite. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of trigamma at `x`. It is positive for `x > 0`.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_trigamma(1.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_trigamma_f32(1.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  1.6449340668482264
  1.64493406
  ```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `beta`

- **In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

- **Call:** 

  ```c
  int32_t rm_special_beta(double a, double b, double *out, rm_special_error_detail *detail);
  int32_t rm_special_beta_f32(float a, float b, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` (`float` in `_f32`) | none | Shape | It must be finite and greater than 0. |
  | `b` | `double` (`float` in `_f32`) | none | Shape | It must be finite and greater than 0. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).
- **Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_beta(2.5, 3.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_beta_f32(2.5f, 3.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.036815538909255388
  0.0368155353
  ```

- **Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### `ln_beta`

- **In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

- **Call:** 

  ```c
  int32_t rm_special_ln_beta(double a, double b, double *out, rm_special_error_detail *detail);
  int32_t rm_special_ln_beta_f32(float a, float b, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` (`float` in `_f32`) | none | Shape | It must be finite and greater than 0. |
  | `b` | `double` (`float` in `_f32`) | none | Shape | It must be finite and greater than 0. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of ln(beta(a, b)).
- **Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_ln_beta(2.5, 3.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_ln_beta_f32(2.5f, 3.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  -3.3018352699620528
  -3.3018353
  ```

- **Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### `gamma_ratio`

- **In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

- **Call:** 

  ```c
  int32_t rm_special_gamma_ratio(double a, double b, double *out, rm_special_error_detail *detail);
  int32_t rm_special_gamma_ratio_f32(float a, float b, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` (`float` in `_f32`) | none | No unit. It must be finite and greater than 0. | It must be finite and greater than 0. |
  | `b` | `double` (`float` in `_f32`) | none | No unit. It must be finite and greater than 0. | It must be finite and greater than 0. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of gamma(a) / gamma(b).
- **Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_gamma_ratio(5.0, 3.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_gamma_ratio_f32(5.0f, 3.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  12
  12
  ```

- **Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### `pochhammer`

- **In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

- **Call:** 

  ```c
  int32_t rm_special_pochhammer(double x, double n, double *out, rm_special_error_detail *detail);
  int32_t rm_special_pochhammer_f32(float x, float n, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | Start of the product | It must be finite and greater than 0. |
  | `n` | `double` (`float` in `_f32`) | none | Count of factors | It must be finite and at least 0. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of gamma(x + n) / gamma(x).
- **Errors:** `x` is not finite or not above 0 (invalid input). `n` is not finite or below 0 (invalid input). The result is larger than the biggest number of the type (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_pochhammer(3.0, 4.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_pochhammer_f32(3.0f, 4.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  360.00000000000068
  360.000153
  ```

- **Method:** It uses the gamma ratio method.

### `erf`

- **In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

- **Call:** 

  ```c
  int32_t rm_special_erf(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_erf_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | A real number | It must be finite. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from -1 to 1. It is 0 at `x = 0`.
- **Errors:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_erf(0.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_erf_f32(0.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.52049987781304652
  0.520499885
  ```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfc`

- **In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

- **Call:** 

  ```c
  int32_t rm_special_erfc(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_erfc_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | A real number | It must be finite. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 2.
- **Errors:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_erfc(2.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_erfc_f32(2.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.0046777349810472628
  0.00467773573
  ```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfcx`

- **In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

- **Call:** 

  ```c
  int32_t rm_special_erfcx(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_erfcx_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | A real number | It must be finite. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A positive value. It is 1 at `x = 0`.
- **Errors:** `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_erfcx(3.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_erfcx_f32(3.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.17900115118138998
  0.179001108
  ```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `dawson`

- **In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

- **Call:** 

  ```c
  int32_t rm_special_dawson(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_dawson_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | A real number | It must be finite. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.
- **Errors:** `x` is not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_dawson(1.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_dawson_f32(1.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.53807950691276829
  0.5380795
  ```

- **Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### `erf_inv`

- **In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

- **Call:** 

  ```c
  int32_t rm_special_erf_inv(double p, double *out, rm_special_error_detail *detail);
  int32_t rm_special_erf_inv_f32(float p, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` (`float` in `_f32`) | none | A value of the error function | It must be finite and from -1 to 1. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The `x` with `erf(x) = p`.
- **Errors:** `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_erf_inv(0.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_erf_inv_f32(0.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.47693627620446988
  0.476936251
  ```

- **Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### `erfc_inv`

- **In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

- **Call:** 

  ```c
  int32_t rm_special_erfc_inv(double q, double *out, rm_special_error_detail *detail);
  int32_t rm_special_erfc_inv_f32(float q, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `double` (`float` in `_f32`) | none | A value of the complementary error function | It must be finite and from 0 to 2. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The `x` with `erfc(x) = q`.
- **Errors:** `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_erfc_inv(0.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_erfc_inv_f32(0.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.47693627620446988
  0.476936251
  ```

- **Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### `gamma_p`

- **In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

- **Call:** 

  ```c
  int32_t rm_special_gamma_p(double a, double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_gamma_p_f32(float a, float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` (`float` in `_f32`) | none | Shape | It must be finite and greater than 0. |
  | `x` | `double` (`float` in `_f32`) | none | Upper limit | It must be finite and at least 0. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1 (the regularized lower incomplete gamma function).
- **Errors:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_gamma_p(2.5, 1.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_gamma_p_f32(2.5f, 1.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.30001416412137244
  0.300014108
  ```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_q`

- **In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

- **Call:** 

  ```c
  int32_t rm_special_gamma_q(double a, double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_gamma_q_f32(float a, float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` (`float` in `_f32`) | none | Shape | It must be finite and greater than 0. |
  | `x` | `double` (`float` in `_f32`) | none | Lower limit | It must be finite and at least 0. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1. It is `1 - gamma_p(a, x)`.
- **Errors:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_gamma_q(2.5, 1.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_gamma_q_f32(2.5f, 1.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.6999858358786275
  0.699985862
  ```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_p_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

- **Call:** 

  ```c
  int32_t rm_special_gamma_p_inv(double a, double p, double *out, rm_special_error_detail *detail);
  int32_t rm_special_gamma_p_inv_f32(float a, float p, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` (`float` in `_f32`) | none | Shape | It must be finite and greater than 0. |
  | `p` | `double` (`float` in `_f32`) | none | A chance | It must be finite and from 0 to 1. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.
- **Errors:** `a` or `p` is not valid (invalid input). `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge (no convergence). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_gamma_p_inv(2.5, 0.3, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_gamma_p_inv_f32(2.5f, 0.3f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  1.4999540663799529
  1.4999541
  ```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_q_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

- **Call:** 

  ```c
  int32_t rm_special_gamma_q_inv(double a, double q, double *out, rm_special_error_detail *detail);
  int32_t rm_special_gamma_q_inv_f32(float a, float q, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` (`float` in `_f32`) | none | Shape | It must be finite and greater than 0. |
  | `q` | `double` (`float` in `_f32`) | none | A chance | It must be finite and from 0 to 1. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.
- **Errors:** `a` or `q` is not valid (invalid input). `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge (no convergence). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_gamma_q_inv(2.5, 0.7, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_gamma_q_inv_f32(2.5f, 0.7f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  1.4999540663799533
  1.4999541
  ```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `beta_inc`

- **In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

- **Call:** 

  ```c
  int32_t rm_special_beta_inc(double a, double b, double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_beta_inc_f32(float a, float b, float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` (`float` in `_f32`) | none | Shape | It must be finite and greater than 0. |
  | `b` | `double` (`float` in `_f32`) | none | Shape | It must be finite and greater than 0. |
  | `x` | `double` (`float` in `_f32`) | none | Upper limit | It must be finite and from 0 to 1. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.
- **Errors:** `a`, `b` or `x` is not valid (invalid input). The continued fraction does not converge (no convergence). The result is not finite (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_beta_inc(2.5, 3.5, 0.4, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_beta_inc_f32(2.5f, 3.5f, 0.4f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.48690419152611697
  0.486904502
  ```

- **Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### `beta_inc_inv`

- **In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

- **Call:** 

  ```c
  int32_t rm_special_beta_inc_inv(double a, double b, double p, double *out, rm_special_error_detail *detail);
  int32_t rm_special_beta_inc_inv_f32(float a, float b, float p, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` (`float` in `_f32`) | none | Shape | It must be finite and greater than 0. |
  | `b` | `double` (`float` in `_f32`) | none | Shape | It must be finite and greater than 0. |
  | `p` | `double` (`float` in `_f32`) | none | A chance | It must be finite and from 0 to 1. Do not use percent. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.
- **Errors:** `a`, `b` or `p` is not valid (invalid input). The solver does not converge (no convergence). A step has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_beta_inc_inv(2.5, 3.5, 0.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_beta_inc_inv_f32(2.5f, 3.5f, 0.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.40684494089319395
  0.406844854
  ```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `erfi`

- **In plain words:** Gives the imaginary error function, erfi(x) = -i erf(ix).

- **Call:** 

  ```c
  int32_t rm_special_erfi(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_erfi_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | Argument of the function. | finite |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of erfi at `x`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_erfi(0.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_erfi_f32(0.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.61495209469651102
  0.614952147
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `ln_erfc`

- **In plain words:** Gives the natural logarithm of erfc(x). Use it when erfc(x) is too small to store.

- **Call:** 

  ```c
  int32_t rm_special_ln_erfc(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_ln_erfc_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | Argument of the function. | finite |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of ln(erfc(x)).
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_ln_erfc(2.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_ln_erfc_f32(2.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  -5.3649412646166379
  -5.36494112
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `normal_cdf`

- **In plain words:** Gives the chance that a standard normal random value is at most `x`.

- **Call:** 

  ```c
  int32_t rm_special_normal_cdf(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_normal_cdf_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | Argument of the function. | finite |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_normal_cdf(1.96, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_normal_cdf_f32(1.96f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.97500210485177963
  0.97500211
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `ln_normal_cdf`

- **In plain words:** Gives the natural logarithm of normal_cdf(x). Use it for the far lower tail.

- **Call:** 

  ```c
  int32_t rm_special_ln_normal_cdf(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_ln_normal_cdf_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | Argument of the function. | finite |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of ln(normal_cdf(x)), at most 0.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_ln_normal_cdf(-5.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_ln_normal_cdf_f32(-5.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  -15.064998393988724
  -15.0649986
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `normal_quantile`

- **In plain words:** Gives the `x` for which normal_cdf(x) is `p`. It is the inverse of normal_cdf.

- **Call:** 

  ```c
  int32_t rm_special_normal_quantile(double p, double *out, rm_special_error_detail *detail);
  int32_t rm_special_normal_quantile_f32(float p, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, from 0 to 1; 0 and 1 give no value |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value `x` with normal_cdf(x) = `p`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_normal_quantile(0.975, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_normal_quantile_f32(0.975f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  1.9599639845400538
  1.95996451
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `normal_quantile_upper`

- **In plain words:** Gives the `x` for which the upper tail of the standard normal curve is `q`.

- **Call:** 

  ```c
  int32_t rm_special_normal_quantile_upper(double q, double *out, rm_special_error_detail *detail);
  int32_t rm_special_normal_quantile_upper_f32(float q, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, from 0 to 1; 0 and 1 give no value |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value `x` with 1 - normal_cdf(x) = `q`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_normal_quantile_upper(0.025, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_normal_quantile_upper_f32(0.025f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  1.9599639845400547
  1.95996416
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `ln_normal_quantile`

- **In plain words:** Gives the `x` for which ln(normal_cdf(x)) is `ln_p`. Use it for chances too small to store.

- **Call:** 

  ```c
  int32_t rm_special_ln_normal_quantile(double ln_p, double *out, rm_special_error_detail *detail);
  int32_t rm_special_ln_normal_quantile_f32(float ln_p, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ln_p` | `double` (`float` in `_f32`) | none | Argument of the function. | finite and not above 0; 0 gives no value |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value `x` with ln(normal_cdf(x)) = `ln_p`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_ln_normal_quantile(-1.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_ln_normal_quantile_f32(-1.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  -0.33747496376420244
  -0.337474883
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `binomial`

- **In plain words:** Gives the binomial coefficient: the number of ways to choose `k` items from `n`. It works for real `n` and `k`.

- **Call:** 

  ```c
  int32_t rm_special_binomial(double n, double k, double *out, rm_special_error_detail *detail);
  int32_t rm_special_binomial_f32(float n, float k, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above -1 |
  | `k` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above -1; n - k above -1 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value gamma(n + 1) / (gamma(k + 1) gamma(n - k + 1)).
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_binomial(10.0, 3.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_binomial_f32(10.0f, 3.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  120
  120
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `ln_binomial`

- **In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store.

- **Call:** 

  ```c
  int32_t rm_special_ln_binomial(double n, double k, double *out, rm_special_error_detail *detail);
  int32_t rm_special_ln_binomial_f32(float n, float k, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above -1 |
  | `k` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above -1; n - k above -1 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of ln(binomial(n, k)).
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_ln_binomial(10.0, 3.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_ln_binomial_f32(10.0f, 3.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  4.7874917427820458
  4.7874918
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `ln_pochhammer`

- **In plain words:** Gives the natural logarithm of pochhammer(x, n).

- **Call:** 

  ```c
  int32_t rm_special_ln_pochhammer(double x, double n, double *out, rm_special_error_detail *detail);
  int32_t rm_special_ln_pochhammer_f32(float x, float n, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above 0 |
  | `n` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, at least 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of ln(gamma(x + n) / gamma(x)).
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_ln_pochhammer(3.0, 4.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_ln_pochhammer_f32(3.0f, 4.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  5.8861040314501576
  5.88610506
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `beta_inc_c`

- **In plain words:** Gives 1 minus the regularized incomplete beta function, with full accuracy for small results.

- **Call:** 

  ```c
  int32_t rm_special_beta_inc_c(double a, double b, double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_beta_inc_c_f32(float a, float b, float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above 0 |
  | `b` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above 0 |
  | `x` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, from 0 to 1 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1: 1 - beta_inc(a, b, x).
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_beta_inc_c(2.5, 3.5, 0.4, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_beta_inc_c_f32(2.5f, 3.5f, 0.4f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.51309580847388303
  0.513095498
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `student_t_cdf`

- **In plain words:** Gives the lower-tail chance of Student's t distribution with `df` degrees of freedom.

- **Call:** 

  ```c
  int32_t rm_special_student_t_cdf(double df, double t, double *out, rm_special_error_detail *detail);
  int32_t rm_special_student_t_cdf_f32(float df, float t, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `df` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above 0 |
  | `t` | `double` (`float` in `_f32`) | none | Argument of the function. | finite |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_student_t_cdf(5.0, 2.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_student_t_cdf_f32(5.0f, 2.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.94903026058507078
  0.949030221
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `f_cdf`

- **In plain words:** Gives the lower-tail chance of the F distribution with `d1` and `d2` degrees of freedom.

- **Call:** 

  ```c
  int32_t rm_special_f_cdf(double d1, double d2, double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_f_cdf_f32(float d1, float d2, float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above 0 |
  | `d2` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above 0 |
  | `x` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, at least 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_f_cdf(3.0, 5.0, 2.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_f_cdf_f32(3.0f, 5.0f, 2.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.76737608199992136
  0.767376065
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `f_sf`

- **In plain words:** Gives the upper-tail chance of the F distribution with `d1` and `d2` degrees of freedom.

- **Call:** 

  ```c
  int32_t rm_special_f_sf(double d1, double d2, double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_f_sf_f32(float d1, float d2, float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above 0 |
  | `d2` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above 0 |
  | `x` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, at least 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_f_sf(3.0, 5.0, 2.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_f_sf_f32(3.0f, 5.0f, 2.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.23262391800007862
  0.232623905
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `binomial_cdf`

- **In plain words:** Gives the chance of `k` successes or fewer in `n` tries, when each try succeeds with chance `p`. A `k` outside 0 to `n` is allowed.

- **Call:** 

  ```c
  int32_t rm_special_binomial_cdf(double k, double n, double p, double *out, rm_special_error_detail *detail);
  int32_t rm_special_binomial_cdf_f32(float k, float n, float p, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `double` (`float` in `_f32`) | none | Argument of the function. | a whole number |
  | `n` | `double` (`float` in `_f32`) | none | Argument of the function. | a whole number, at least 0 |
  | `p` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, from 0 to 1 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_binomial_cdf(3.0, 10.0, 0.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_binomial_cdf_f32(3.0f, 10.0f, 0.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.17187500000000056
  0.17187506
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `expint_en`

- **In plain words:** Gives the exponential integral E_n(x), the integral of exp(-x t) / t^n for t from 1 to infinity.

- **Call:** 

  ```c
  int32_t rm_special_expint_en(uint32_t n, double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_expint_en_f32(uint32_t n, float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | none | Argument of the function. | a whole number, at most 1000 |
  | `x` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, at least 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of E_n(x). It is no value at `x = 0` for `n` of 0 or 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_expint_en(2, 1.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_expint_en_f32(2, 1.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.073100786538481066
  0.0731008202
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `expint_e1`

- **In plain words:** Gives the exponential integral E_1(x).

- **Call:** 

  ```c
  int32_t rm_special_expint_e1(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_expint_e1_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, at least 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of E_1(x). It is no value at `x = 0`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_expint_e1(1.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_expint_e1_f32(1.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.21938393439552051
  0.219383955
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `polygamma`

- **In plain words:** Gives the n-th derivative of the digamma function. `n = 0` is digamma and `n = 1` is trigamma.

- **Call:** 

  ```c
  int32_t rm_special_polygamma(uint32_t n, double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_polygamma_f32(uint32_t n, float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | none | Argument of the function. | a whole number, at most 64 |
  | `x` | `double` (`float` in `_f32`) | none | Argument of the function. | finite; above 0 when n is 2 or more |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of the n-th polygamma function at `x`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_polygamma(2, 1.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_polygamma_f32(2, 1.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  -0.82879664423431998
  -0.828796804
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `hurwitz_zeta`

- **In plain words:** Gives the Hurwitz zeta function, the sum of (k + q)^-s for k from 0 up.

- **Call:** 

  ```c
  int32_t rm_special_hurwitz_zeta(double s, double q, double *out, rm_special_error_detail *detail);
  int32_t rm_special_hurwitz_zeta_f32(float s, float q, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above 1 |
  | `q` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, above 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of the sum.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_hurwitz_zeta(2.0, 1.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_hurwitz_zeta_f32(2.0f, 1.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.93480220054467911
  0.934802234
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `zeta`

- **In plain words:** Gives the Riemann zeta function.

- **Call:** 

  ```c
  int32_t rm_special_zeta(double s, double *out, rm_special_error_detail *detail);
  int32_t rm_special_zeta_f32(float s, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `double` (`float` in `_f32`) | none | Argument of the function. | finite; 1 gives no value |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of zeta at `s`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_zeta(2.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_zeta_f32(2.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  1.6449340668482264
  1.64493406
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `zetac`

- **In plain words:** Gives zeta(s) - 1, with full accuracy when zeta(s) is close to 1.

- **Call:** 

  ```c
  int32_t rm_special_zetac(double s, double *out, rm_special_error_detail *detail);
  int32_t rm_special_zetac_f32(float s, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `double` (`float` in `_f32`) | none | Argument of the function. | finite; 1 gives no value |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of zeta(s) - 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_zetac(2.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_zetac_f32(2.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.64493406684822652
  0.644934118
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `dilog`

- **In plain words:** Gives the dilogarithm Li2(x), the sum of x^k / k^2 for k from 1 up.

- **Call:** 

  ```c
  int32_t rm_special_dilog(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_dilog_f32(float x, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` (`float` in `_f32`) | none | Argument of the function. | finite, at most 1 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of Li2(x).
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_dilog(0.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_dilog_f32(0.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.58224052646501245
  0.582240522
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `dirichlet_eta`

- **In plain words:** Gives the Dirichlet eta function, eta(s) = (1 - 2^(1-s)) zeta(s).

- **Call:** 

  ```c
  int32_t rm_special_dirichlet_eta(double s, double *out, rm_special_error_detail *detail);
  int32_t rm_special_dirichlet_eta_f32(float s, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `double` (`float` in `_f32`) | none | Argument of the function. | finite |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. The value of eta at `s`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_dirichlet_eta(2.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_dirichlet_eta_f32(2.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.8224670334241132
  0.822467029
  ```

- **Method:** The library calculates the function as the Result line defines it.

### Lambert W, Faddeeva and Voigt

- **In plain words:** These exports give the Lambert W function, the Wright omega function, the Faddeeva function with the complex error functions, and the Voigt line profile. Each has a `double` form and an `_f32` form. The meaning of each function is in the [function reference](https://ricemath.com/functions).
- **Call:**

  ```c
  int32_t rm_special_lambert_w0(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_lambert_wm1(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_wright_omega(double x, double *out, rm_special_error_detail *detail);
  int32_t rm_special_faddeeva_w(double re, double im, double *out, rm_special_error_detail *detail);
  int32_t rm_special_voigt_profile(double x, double sigma, double gamma, double *out, rm_special_error_detail *detail);
  ```

  The same pattern holds for `lambert_w0_prime`, `lambert_wm1_prime`, `wright_omega_prime`, the four `_branch` forms (the argument is `p`, the distance from -1/e), `erf_complex`, `erfc_complex`, `erfi_complex`, `voigt_profile_dx`, `voigt_profile_dsigma` and `voigt_profile_dgamma`.
- **Inputs:** Real arguments, no unit. `x` must be at least -1/e for `lambert_w0`, and from -1/e up to but not including 0 for `lambert_wm1`. `sigma` and `gamma` must not be negative, and not both 0.
- **Result:** The return value is the `int32_t` code. A real function writes one number to `*out`. The four complex functions (`faddeeva_w`, `erf_complex`, `erfc_complex`, `erfi_complex`) take `re` and `im` and write two numbers: `out[0]` is the real part and `out[1]` is the imaginary part, so `out` must hold two values.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value, for example `faddeeva_w(0, -30)`). The function returns a non-zero code and leaves `out` unchanged.
- **Not in this release:** The measured (`_u` and `_propagate`) forms of these functions are not exported from C yet.
- **Example:**

  ```c
  double v, z[2];
  int32_t code = rm_special_lambert_w0(1.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_faddeeva_w(1.0, 0.5, z, NULL);
  if (code == 0) printf("%.17g %.17g\n", z[0], z[1]);
  code = rm_special_voigt_profile(0.0, 1.0, 0.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  ```

  Output:

  ```text
  0.56714329040978384
  0.35490033286757794 0.34287171913110065
  0.27895547038929447
  ```


### `chi2_cdf`

- **In plain words:** Gives the chance that a chi-square random value with `k` degrees of freedom is at most `x`.

- **Call:** 

  ```c
  int32_t rm_special_chi2_cdf(double x, double k, double *out, rm_special_error_detail *detail);
  int32_t rm_special_chi2_cdf_f32(float x, float k, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double (`float` in `_f32`)` | none | The point. | finite, at least 0 |
  | `k` | `double (`float` in `_f32`)` | none | Degrees of freedom. | finite, above 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_chi2_cdf(3.0, 4.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_chi2_cdf_f32(3.0f, 4.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.4421745996289253
  0.442174613
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `chi2_sf`

- **In plain words:** Gives the chance that a chi-square random value with `k` degrees of freedom is more than `x`. Use it for a p-value.

- **Call:** 

  ```c
  int32_t rm_special_chi2_sf(double x, double k, double *out, rm_special_error_detail *detail);
  int32_t rm_special_chi2_sf_f32(float x, float k, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double (`float` in `_f32`)` | none | The point. | finite, at least 0 |
  | `k` | `double (`float` in `_f32`)` | none | Degrees of freedom. | finite, above 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_chi2_sf(3.0, 4.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_chi2_sf_f32(3.0f, 4.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.55782540037107475
  0.557825387
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `chi_square_quantile`

- **In plain words:** Answers this question: which `x` gives `chi2_cdf(x, k) = p`?

- **Call:** 

  ```c
  int32_t rm_special_chi_square_quantile(double p, double k, double *out, rm_special_error_detail *detail);
  int32_t rm_special_chi_square_quantile_f32(float p, float k, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double (`float` in `_f32`)` | none | Lower-tail chance. | finite, from 0 to 1 |
  | `k` | `double (`float` in `_f32`)` | none | Degrees of freedom. | finite, above 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value of 0 or more.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_chi_square_quantile(0.5, 4.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_chi_square_quantile_f32(0.5f, 4.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  3.356693980033322
  3.35669398
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `chi_square_quantile_upper`

- **In plain words:** Answers this question: which `x` gives `chi2_sf(x, k) = q`? Use it for a critical value from a small upper-tail chance.

- **Call:** 

  ```c
  int32_t rm_special_chi_square_quantile_upper(double q, double k, double *out, rm_special_error_detail *detail);
  int32_t rm_special_chi_square_quantile_upper_f32(float q, float k, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `double (`float` in `_f32`)` | none | Upper-tail chance. | finite, from 0 to 1 |
  | `k` | `double (`float` in `_f32`)` | none | Degrees of freedom. | finite, above 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value of 0 or more.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_chi_square_quantile_upper(0.05, 4.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_chi_square_quantile_upper_f32(0.05f, 4.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  9.4877290367811558
  9.48772907
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `gamma_dist_cdf`

- **In plain words:** Gives the chance that a gamma-distributed random value with the given `shape` and `scale` is at most `x`.

- **Call:** 

  ```c
  int32_t rm_special_gamma_dist_cdf(double x, double shape, double scale, double *out, rm_special_error_detail *detail);
  int32_t rm_special_gamma_dist_cdf_f32(float x, float shape, float scale, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double (`float` in `_f32`)` | none | The point, in the unit of `scale`. | finite, at least 0 |
  | `shape` | `double (`float` in `_f32`)` | none | Shape. | finite, above 0 |
  | `scale` | `double (`float` in `_f32`)` | none | Scale, in the unit of `x`. | finite, above 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_gamma_dist_cdf(3.0, 2.0, 1.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_gamma_dist_cdf_f32(3.0f, 2.0f, 1.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.59399415029016178
  0.5939942
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `gamma_dist_sf`

- **In plain words:** Gives the chance that a gamma-distributed random value with the given `shape` and `scale` is more than `x`.

- **Call:** 

  ```c
  int32_t rm_special_gamma_dist_sf(double x, double shape, double scale, double *out, rm_special_error_detail *detail);
  int32_t rm_special_gamma_dist_sf_f32(float x, float shape, float scale, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double (`float` in `_f32`)` | none | The point, in the unit of `scale`. | finite, at least 0 |
  | `shape` | `double (`float` in `_f32`)` | none | Shape. | finite, above 0 |
  | `scale` | `double (`float` in `_f32`)` | none | Scale, in the unit of `x`. | finite, above 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_gamma_dist_sf(3.0, 2.0, 1.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_gamma_dist_sf_f32(3.0f, 2.0f, 1.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.40600584970983822
  0.4060058
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `gamma_dist_quantile`

- **In plain words:** Answers this question: which `x` gives a gamma lower-tail chance of `p`?

- **Call:** 

  ```c
  int32_t rm_special_gamma_dist_quantile(double p, double shape, double scale, double *out, rm_special_error_detail *detail);
  int32_t rm_special_gamma_dist_quantile_f32(float p, float shape, float scale, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double (`float` in `_f32`)` | none | Lower-tail chance. | finite, from 0 to 1 |
  | `shape` | `double (`float` in `_f32`)` | none | Shape. | finite, above 0 |
  | `scale` | `double (`float` in `_f32`)` | none | Scale; the result has this unit. | finite, above 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value of 0 or more, in the unit of `scale`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_gamma_dist_quantile(0.5, 2.0, 1.5, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_gamma_dist_quantile_f32(0.5f, 2.0f, 1.5f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  2.5175204850249915
  2.51752043
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `poisson_cdf`

- **In plain words:** Gives the chance of `k` events or fewer when the mean is `mean`.

- **Call:** 

  ```c
  int32_t rm_special_poisson_cdf(double k, double mean, double *out, rm_special_error_detail *detail);
  int32_t rm_special_poisson_cdf_f32(float k, float mean, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `double (`float` in `_f32`)` | none | Event count. | a whole number, at least 0 |
  | `mean` | `double (`float` in `_f32`)` | none | Mean count. | finite, at least 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_poisson_cdf(2.0, 3.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_poisson_cdf_f32(2.0f, 3.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.42319008112684375
  0.423190117
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `poisson_sf`

- **In plain words:** Gives the chance of more than `k` events when the mean is `mean`.

- **Call:** 

  ```c
  int32_t rm_special_poisson_sf(double k, double mean, double *out, rm_special_error_detail *detail);
  int32_t rm_special_poisson_sf_f32(float k, float mean, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `double (`float` in `_f32`)` | none | Event count. | a whole number, at least 0 |
  | `mean` | `double (`float` in `_f32`)` | none | Mean count. | finite, at least 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_poisson_sf(2.0, 3.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_poisson_sf_f32(2.0f, 3.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.57680991887315625
  0.576809883
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `student_t_sf`

- **In plain words:** Gives the upper-tail chance of Student's t distribution with `df` degrees of freedom: the chance of a value above `t`.

- **Call:** 

  ```c
  int32_t rm_special_student_t_sf(double t, double df, double *out, rm_special_error_detail *detail);
  int32_t rm_special_student_t_sf_f32(float t, float df, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double (`float` in `_f32`)` | none | The point. | finite |
  | `df` | `double (`float` in `_f32`)` | none | Degrees of freedom. | finite, above 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_student_t_sf(2.0, 5.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_student_t_sf_f32(2.0f, 5.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.050969739414929181
  0.0509697646
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `student_t_ppf`

- **In plain words:** Answers this question: which `t` has a lower-tail chance of `p` in Student's t distribution?

- **Call:** 

  ```c
  int32_t rm_special_student_t_ppf(double p, double df, double *out, rm_special_error_detail *detail);
  int32_t rm_special_student_t_ppf_f32(float p, float df, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double (`float` in `_f32`)` | none | Lower-tail chance. | finite, from 0 to 1; 0 and 1 give no value |
  | `df` | `double (`float` in `_f32`)` | none | Degrees of freedom. | finite, above 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A real number.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_student_t_ppf(0.975, 5.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_student_t_ppf_f32(0.975f, 5.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  2.5705818356363141
  2.57058263
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `student_t_two_sided_quantile`

- **In plain words:** Gives the critical value `t` such that a chance of `confidence` lies between `-t` and `t`.

- **Call:** 

  ```c
  int32_t rm_special_student_t_two_sided_quantile(double confidence, double df, double *out, rm_special_error_detail *detail);
  int32_t rm_special_student_t_two_sided_quantile_f32(float confidence, float df, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `confidence` | `double (`float` in `_f32`)` | none | Two-sided chance. | finite, from 0 to 1 |
  | `df` | `double (`float` in `_f32`)` | none | Degrees of freedom. | finite, above 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value of 0 or more.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_student_t_two_sided_quantile(0.95, 5.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_student_t_two_sided_quantile_f32(0.95f, 5.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  2.5705818356363141
  2.57058263
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `f_quantile`

- **In plain words:** Answers this question: which `x` gives `f_cdf(x, d1, d2) = p`?

- **Call:** 

  ```c
  int32_t rm_special_f_quantile(double p, double d1, double d2, double *out, rm_special_error_detail *detail);
  int32_t rm_special_f_quantile_f32(float p, float d1, float d2, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double (`float` in `_f32`)` | none | Lower-tail chance. | finite, from 0 to 1 |
  | `d1` | `double (`float` in `_f32`)` | none | Numerator degrees of freedom. | finite, above 0 |
  | `d2` | `double (`float` in `_f32`)` | none | Denominator degrees of freedom. | finite, above 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value of 0 or more.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_f_quantile(0.95, 3.0, 5.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_f_quantile_f32(0.95f, 3.0f, 5.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  5.4094513180564912
  5.40945101
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `f_quantile_upper`

- **In plain words:** Answers this question: which `x` gives `f_sf(x, d1, d2) = q`? Use it for a critical value.

- **Call:** 

  ```c
  int32_t rm_special_f_quantile_upper(double q, double d1, double d2, double *out, rm_special_error_detail *detail);
  int32_t rm_special_f_quantile_upper_f32(float q, float d1, float d2, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `double (`float` in `_f32`)` | none | Upper-tail chance. | finite, from 0 to 1 |
  | `d1` | `double (`float` in `_f32`)` | none | Numerator degrees of freedom. | finite, above 0 |
  | `d2` | `double (`float` in `_f32`)` | none | Denominator degrees of freedom. | finite, above 0 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value of 0 or more.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_f_quantile_upper(0.05, 3.0, 5.0, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_f_quantile_upper_f32(0.05f, 3.0f, 5.0f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  5.4094513180564912
  5.40944767
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `binomial_sf`

- **In plain words:** Gives the chance of more than `k` successes in `n` tries when each try succeeds with chance `p`.

- **Call:** 

  ```c
  int32_t rm_special_binomial_sf(double k, double n, double p, double *out, rm_special_error_detail *detail);
  int32_t rm_special_binomial_sf_f32(float k, float n, float p, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `double (`float` in `_f32`)` | none | Success count. | a whole number |
  | `n` | `double (`float` in `_f32`)` | none | Number of tries. | a whole number, at least 0 |
  | `p` | `double (`float` in `_f32`)` | none | Chance of one success. | finite, from 0 to 1 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_binomial_sf(2.0, 10.0, 0.3, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_binomial_sf_f32(2.0f, 10.0f, 0.3f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.61721721360000126
  0.617216945
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### `neg_binomial_cdf`

- **In plain words:** Gives the chance of `k` failures or fewer before the `r`-th success, when each try succeeds with chance `p`.

- **Call:** 

  ```c
  int32_t rm_special_neg_binomial_cdf(double k, double r, double p, double *out, rm_special_error_detail *detail);
  int32_t rm_special_neg_binomial_cdf_f32(float k, float r, float p, float *out, rm_special_error_detail *detail);
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `double (`float` in `_f32`)` | none | Failure count. | a whole number, at least 0 |
  | `r` | `double (`float` in `_f32`)` | none | Success count to wait for. | finite, above 0 |
  | `p` | `double (`float` in `_f32`)` | none | Chance of one success. | finite, from 0 to 1 |

- **Result:** The return value is the `int32_t` code. The number goes to `*out`, of type `double` (`float` in `_f32`), no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. Correct the argument that the code names. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double v;
  float f;
  int32_t code = rm_special_neg_binomial_cdf(3.0, 2.0, 0.4, &v, NULL);
  if (code == 0) printf("%.17g\n", v);
  code = rm_special_neg_binomial_cdf_f32(3.0f, 2.0f, 0.4f, &f, NULL);
  if (code == 0) printf("%.9g\n", f);
  ```

  Output:

  ```text
  0.66303999999999996
  0.663039982
  ```

- **Method:** The library calculates the function with the incomplete gamma and incomplete beta functions.

### Spreadsheet names

This table maps spreadsheet names to the functions of this library, with the argument order of each. Call the function that the table names. The page does not claim equal results.

| Spreadsheet name | Call | Notes |
|---|---|---|
| `CHISQ.DIST(x, k, TRUE)` | `chi2_cdf(x, k)` | |
| `CHISQ.DIST.RT(x, k)` | `chi2_sf(x, k)` | |
| `CHISQ.INV(p, k)` | `chi_square_quantile(p, k)` | |
| `CHISQ.INV.RT(q, k)` | `chi_square_quantile_upper(q, k)` | |
| `T.DIST(t, df, TRUE)` | `student_t_cdf(df, t)` | The argument order differs. |
| `T.DIST.2T(t, df)` | `2 * student_t_sf(t, df)` | For `t` at least 0. |
| `T.INV(p, df)` | `student_t_ppf(p, df)` | |
| `T.INV.2T(a, df)` | `student_t_two_sided_quantile(1 - a, df)` | |
| `F.DIST(x, d1, d2, TRUE)` | `f_cdf(d1, d2, x)` | The argument order differs. |
| `F.DIST.RT(x, d1, d2)` | `f_sf(d1, d2, x)` | The argument order differs. |
| `F.INV(p, d1, d2)` | `f_quantile(p, d1, d2)` | |
| `F.INV.RT(q, d1, d2)` | `f_quantile_upper(q, d1, d2)` | |
| `GAMMA.DIST(x, shape, scale, TRUE)` | `gamma_dist_cdf(x, shape, scale)` | |
| `GAMMA.INV(p, shape, scale)` | `gamma_dist_quantile(p, shape, scale)` | |
| `POISSON.DIST(k, mean, TRUE)` | `poisson_cdf(k, mean)` | |
| `BETA.DIST(x, a, b, TRUE)` | `beta_inc(a, b, x)` | The argument order differs. |
| `BETA.INV(p, a, b)` | `beta_inc_inv(a, b, p)` | The argument order differs. |
| `BINOM.DIST(k, n, p, TRUE)` | `binomial_cdf(k, n, p)` | |
| `NEGBINOM.DIST(k, r, p, TRUE)` | `neg_binomial_cdf(k, r, p)` | |

## Bulk calls

`rm_special_call_batch(function, rows, n_inputs, inputs, n_outputs, outputs, row_status)` runs one
function of the bulk table for `rows` rows in `f64`. `inputs` is an array of `n_inputs` pointers and
`outputs` an array of one pointer; each points to `rows` values. `row_status` has `rows` entries.
A bad row gets NaN and a status that is not 0; each value has the bits of the plain call. An error in
the call itself (an unknown id, a wrong column count: code 1; a null pointer: code 4) is found before any
value is written. `rm_special_function_id(name, &id)` gives the id of a name (0 and `*id` written), or
code 1 for an unknown name and nothing written. `rm_special_function_count`, `rm_special_function_arity`
and `rm_special_function_name` describe the table.

### Statistics of a bulk call

`rm_special_call_batch_stats(function, rows, first_row, n_inputs, inputs, output, row_status, stats)` is a second function for the same table. It runs the same rows with the same result bits, and it can also fill statistics of the results. `output` and `row_status` may be NULL: with a NULL `output` only the statistics are wanted and no result is stored. `stats` is NULL (no statistics) or points to an `rm_special_bulk_stats`. The first field of that structure is its own size: set `stats.size = sizeof(rm_special_bulk_stats)`. A size that the library does not support returns code 1 (the bad-argument code of the library), writes nothing and does not read past that first field, so the structure can grow in a later version.

A pointer in the structure is NULL when its part is not wanted:

- `summary`: count, failed rows, mean, standard deviation, and the smallest and largest value with their row. Set it with `rm_special_summary_init` and read it with `rm_special_summary_values_get`.
- `limits` (at most 16): the rows below and at or above each limit.
- `bin_counts` with `hist_low`, `hist_high` and `n_bins` (at most 256): a histogram with `hist_below` and `hist_above` for the rows outside it. Start all counts at 0.
- `groups` with `group_ids`: one summary for each group; `group_ids[r]` is the group of row `r` of the whole file.

`first_row` is the number of the first row of this call in the whole file. Call again for the next chunk with the next `first_row` and the same structure: the statistics continue, and the rows of the smallest and largest values are rows of the whole file. To join the statistics of two parts (for example two threads, each with its own structure) call `rm_special_bulk_stats_merge(into, other)` for a whole structure or `rm_special_summary_merge(into, other)` for one summary. A merge with parts that do not fit (other limits, other edges) returns 1 and changes nothing.

The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row (a status that is not 0, or a result that is not finite) is counted and left out of the other statistics. A percentile from the histogram is a range between two bin edges, not one number. The calculation is the one of the Rust function `call_batch_stats`; its sources are in the "Statistics of a bulk call" part of [docs/pages/functions.md](pages/functions.md). The present calls are unchanged.

See the [bulk data guide](guide/bulk-data.md) for examples (one column, a constant input, failed rows, chunks, threads) and [benchmarks](benchmarks.md#bulk-calls).

## Errors

A function returns 0 on success. Otherwise the code is `kind + 256 * (position + 1)`, where position 0 is
the first argument; the code is the kind alone when no argument is named.

| Kind | Name | Meaning |
|---|---|---|
| 0 | ok | The call worked. |
| 1 | invalid_input | An argument is NaN, infinite or outside its limits. Change it. |
| 2 | no_value | The function has no finite value there (a pole, an end point or an overflow). |
| 3 | no_convergence | An iteration stopped before it converged. This is rare. |
| 4 | null_pointer | `out` is null. |
| 5 | panic | An internal fault. It is possible only with the feature `std` (the default). |
| 6 | unknown_error | Any other error. |

- `rm_special_error_kind(code)` gives the kind.
- `rm_special_error_kind_name(code)` gives a static name (`unknown` for another kind).
- `rm_special_version()` gives a static version string.
- Do not free these strings.

To read the error detail, pass a `rm_special_error_detail` as `detail`. The function writes the whole struct on every call, and it is all zero on success. `field` is the name of the argument (a text of at most 31 characters) and `reason` is a short text. `code` repeats the return value. The number fields (`set`, `expected`, `found`, `index`, `expected_value`, `found_value`) stay 0 in this library. Give each call in progress its own aligned, writable storage for `detail`, with no overlap with another argument.

## Number types

- Arguments and results are `double` for the plain name and `float` for the `_f32` name.
- The orders `n` of `expint_en` and `polygamma` are `uint32_t` in both forms. The other whole-number arguments, such as `n` and `k` of `binomial`, are `double` or `float`.
- Codes are `int32_t`.
- All values are dimensionless.
- There is no state. Calls may run on any thread at the same time, with separate `out` and `detail` storage for each call in progress.

## Accuracy

The library was compared with mpmath, a Python package that calculates with 60 or more digits. The 21 first functions were checked on 7,196 test rows, for `f64` and `f32`.
The error of a row is measured in units of `eps * scale`. `eps` is the smallest relative step of the type. `scale` includes how much the function changes with its input.
The largest error for `f64` is 6.3 units (`beta`). The largest error for `f32` is 18.4 units (`beta_inc_inv`).
These results are for the tested points. They do not promise the same error over the whole domain.
The 23 added functions have their own tests, but this page gives no largest error for them.

## Release notes

Newest first. [The full CHANGELOG.md](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.md) has all notes.

- Unreleased: this page, with a section for each function.
- The C library `capi/` has a header, static and shared libraries, every function in `f64` and `f32`, and caller-owned error details. Results match the Rust results bit for bit.

## Numbers with an uncertainty

The sections above describe the plain header `ricemath_special.h`. This section is for the optional header `ricemath_special_uncertain.h`. The C release archive holds both headers in `include/`. A program that includes only the plain header needs no uncertainty type. The optional header includes the plain header, which stays unchanged. Use it when an input is a measurement with a standard deviation and you want the standard deviation of the result.

The header adds the types `rm_measured` (`value`, `std_dev`) and `rm_measured_out` (`value`, `std_dev`, `note`), and the `_f32` forms. Each type is in its own include guard.

### Plain call and measured call side by side

For every function in the scope of `docs/uncertainty-scope.md` the header declares `rm_special_<name>_u` and `rm_special_<name>_u_f32`. Each real parameter becomes an `rm_measured` value, in the plain order. An integer order `n` stays `uint32_t`. The result is one `rm_measured_out *out`, and the error detail stays last. For `binomial_cdf`, `k` and `n` are counts: their `std_dev` must be 0. The `value` of the measured result has the same bits as the plain result.

```c
/* Plain */
double y;
int32_t s = rm_special_gamma(4.5, &y, NULL);

/* Measured */
rm_measured_out r;
rm_measured x = {4.5, 0.1};
int32_t t = rm_special_gamma_u(x, &r, NULL);

/* Plain, two arguments, then measured */
double b;
int32_t s2 = rm_special_beta(2.5, 3.5, &b, NULL);
rm_measured a2 = {2.5, 0.1}, b2 = {3.5, 0.2};
int32_t t2 = rm_special_beta_u(a2, b2, &r, NULL);
```

The file `capi/examples/uncertain_note.c` is a complete program with both forms.

### Errors and notes

A negative, infinite or NaN `std_dev` gives kind 1 at the position of that input with the detail field `std_dev`. On an error the function does not write `out`.

**Check `note` even when the status is 0.** A note of 0 means nothing to report. Otherwise the note is `kind + 256 * (input position + 1)`:

- Kind 1, `near_limit`: an input is within 2 standard deviations of a limit. The value and the deviation are still valid, but the linear estimate is less sure.
- Kind 2, `unavailable`: this output has no usable value, for example when one of several outputs jumps. Do not show it as a measurement.

`rm_special_note_text(note)` returns a static text for either kind. Do not free it.

```c
rm_measured_out r;
rm_measured p = {0.999, 0.01};
if (rm_special_erf_inv_u(p, &r, NULL) == 0) {
    if ((r.note & 255) == RM_SPECIAL_NOTE_UNAVAILABLE) {
        puts(rm_special_note_text(r.note));      /* no value to use */
    } else {
        printf("%g +- %g\n", r.value, r.std_dev);
        if (r.note != 0)
            puts(rm_special_note_text(r.note));  /* near_limit */
    }
}
```

### Lower-level form: propagation

For each function of the plain header except `gamma_sign` there is also `rm_special_<name>_propagate` (and `_propagate_f32`). It takes an array of measured inputs in the plain order, an optional row-major correlation matrix (`NULL` means independent inputs), one output, an optional gradient array and an optional error detail. New error kinds: 7 invalid correlation and 8 unavailable output. Outputs are written only on status 0.

```c
rm_measured in[2] = {{2.5, 0.1}, {3.5, 0.2}};
double corr[4] = {1.0, 0.5, 0.5, 1.0};
double grad[2];
rm_measured_out r;
int32_t s = rm_special_beta_propagate(in, corr, &r, grad, NULL);
```

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-special/issues).

## Technical notes

The header is generated by `python3 -I tools/gen_capi.py` and the gate checks it. The library is not published. Each of the 44 functions has the `_f32` form.

### no_std static library for a microcontroller

```sh
cargo rustc --release -p ricemath-special-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

This library holds a panic handler. Link one Rust static library only. The `no_std` library does not unwind, so kind 5 does not occur.

### Layout of rm_special_error_detail

The struct has size 208. The offsets are: `code` 0, `set` 4, `expected` 8, `found` 16, `index` 24, `expected_value` 32, `found_value` 40, `field` 48, `reason` 80. The bits `RM_SPECIAL_DETAIL_EXPECTED` (1), `RM_SPECIAL_DETAIL_FOUND` (2), `RM_SPECIAL_DETAIL_INDEX` (4), `RM_SPECIAL_DETAIL_EXPECTED_VALUE` (8) and `RM_SPECIAL_DETAIL_FOUND_VALUE` (16) tell which number fields hold a value. `field` is the core argument name (the code gives the C argument) and `reason` is the core text, cut at a character boundary.

### Tests

The test `capi/tests/page_examples.rs` compiles each C example block of this page and compares its output with the text block after it.

## Bessel functions of real order and positive zeros

Call `rm_special_bessel_j_nu(nu, x, &value, &detail)` for J of real order.
Use `bessel_y_nu`, `bessel_i_nu` or `bessel_k_nu` after the same `rm_special_` prefix
for Y, I or K. Inputs and results have no units. The real order `nu` is between
-200 and 200; `x` is between 0 and 100000. J and Y can refuse a point outside
their supported accuracy region. The error detail then says `not supported`.
The scaled calls `rm_special_bessel_i_nu_scaled` and `rm_special_bessel_k_nu_scaled`
return `exp(-x) I_nu(x)` and `exp(x) K_nu(x)` to help avoid overflow.
`rm_special_bessel_jy_nu` and `rm_special_bessel_ik_nu` write both values to separate
output pointers. Both outputs remain unchanged on an error.

Call `rm_special_bessel_j_zero(n, k, &value, &detail)` for the k-th positive zero
of J of whole-number order n. `rm_special_bessel_y_zero` gives a Y zero and
`rm_special_bessel_j_prime_zero` gives a zero of the derivative of J.
The unsigned order is at most 100; the unsigned index is from 1 through 1000.
The zero of J_0' at x = 0 is excluded. `rm_special_bessel_j_zeros(n, out, len, &detail)`
fills a caller-owned array with the first `len` positive zeros of J; at most 1000
values are allowed. A non-null empty buffer is allowed. Zeros have no unit.

Each call also has a `_f32` form with float inputs and outputs; integer inputs
keep their types. Invalid inputs return a nonzero status. Unsupported zero indices
return invalid input with `not supported` in the detail. A null output returns a
null-pointer status before other checks. A null detail pointer is allowed.

For uncertainty in x, the six scalar real-order functions also have `_u` and
`_u_f32` forms in `ricemath_special_uncertain.h`. Pass `rm_measured` values for
nu and x, or `rm_measured_f32` for single precision. The deviation of nu must
be zero: uncertainty in order is not supported. The result has the plain value,
its standard deviation and a note. Negative or non-finite deviations are errors.
An unavailable slope is an error with a message. There are no pair, zero or
`_propagate` uncertainty calls for this family.

This example prints plain values first, then values with their deviations.

```c
#include "ricemath_special.h"
#include "ricemath_special_uncertain.h"
#include <stdio.h>
int main(void) {
    rm_special_error_detail detail;
    double value, second, zeros[2];
    if (rm_special_bessel_j_nu(0.0, 1.0, &value, &detail)) return 1;
    printf("%.10g\n", value);
    if (rm_special_bessel_y_nu(0.0, 1.0, &value, &detail)) return 1;
    printf("%.10g\n", value);
    if (rm_special_bessel_i_nu(0.0, 1.0, &value, &detail)) return 1;
    printf("%.10g\n", value);
    if (rm_special_bessel_k_nu(0.0, 1.0, &value, &detail)) return 1;
    printf("%.10g\n", value);
    if (rm_special_bessel_i_nu_scaled(0.0, 1.0, &value, &detail)) return 1;
    printf("%.10g\n", value);
    if (rm_special_bessel_k_nu_scaled(0.0, 1.0, &value, &detail)) return 1;
    printf("%.10g\n", value);
    if (rm_special_bessel_jy_nu(0.0, 1.0, &value, &second, &detail)) return 1;
    printf("%.10g %.10g\n", value, second);
    if (rm_special_bessel_ik_nu(0.0, 1.0, &value, &second, &detail)) return 1;
    printf("%.10g %.10g\n", value, second);
    if (rm_special_bessel_j_zero(0, 1, &value, &detail)) return 1;
    printf("%.10g\n", value);
    if (rm_special_bessel_y_zero(0, 1, &value, &detail)) return 1;
    printf("%.10g\n", value);
    if (rm_special_bessel_j_prime_zero(0, 1, &value, &detail)) return 1;
    printf("%.10g\n", value);
    if (rm_special_bessel_j_zeros(0, zeros, 2, &detail)) return 1;
    printf("%.10g %.10g\n", zeros[0], zeros[1]);
    rm_measured nu = {0.0, 0.0}, x = {1.0, 0.01};
    rm_measured_out measured;
    if (rm_special_bessel_j_nu_u(nu, x, &measured, &detail)) return 1;
    printf("%.10g %.10g\n", measured.value, measured.std_dev);
    if (rm_special_bessel_y_nu_u(nu, x, &measured, &detail)) return 1;
    printf("%.10g %.10g\n", measured.value, measured.std_dev);
    if (rm_special_bessel_i_nu_u(nu, x, &measured, &detail)) return 1;
    printf("%.10g %.10g\n", measured.value, measured.std_dev);
    if (rm_special_bessel_k_nu_u(nu, x, &measured, &detail)) return 1;
    printf("%.10g %.10g\n", measured.value, measured.std_dev);
    if (rm_special_bessel_i_nu_scaled_u(nu, x, &measured, &detail)) return 1;
    printf("%.10g %.10g\n", measured.value, measured.std_dev);
    if (rm_special_bessel_k_nu_scaled_u(nu, x, &measured, &detail)) return 1;
    printf("%.10g %.10g\n", measured.value, measured.std_dev);
    return 0;
}
```

```text
0.7651976866
0.08825696422
1.266065878
0.4210244382
0.4657596076
1.14446308
0.7651976866 0.08825696422
1.266065878 0.4210244382
2.404825558
0.8935769663
3.83170597
2.404825558 5.52007811
0.7651976866 0.004400505857
0.08825696422 0.007812128213
1.266065878 0.00565159104
0.4210244382 0.006019072302
0.4657596076 0.002578491922
1.14446308 0.004916904065
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

<<<<<<< HEAD
## Bessel functions of real order and zeros

Call `rm_special_bessel_j_nu(nu, x, &value, &detail)` for `J_nu(x)`.
Include `ricemath_special_bessel.h` for this extension. The functions use the same
library, status codes and caller-owned error detail as the other C calls.
All arguments and results are dimensionless. Add `_f32` to a name for `float`.

The single-result calls are `bessel_j_nu`, `bessel_y_nu`, `bessel_i_nu`,
`bessel_k_nu`, `bessel_i_nu_scaled` and `bessel_k_nu_scaled`, each with the
`rm_special_` prefix. The scaled results are `exp(-x) I_nu(x)` and
`exp(x) K_nu(x)`. They take real order `nu` and argument `x`.
`bessel_jy_nu` and `bessel_ik_nu` write values through `out_a` and `out_b`, in the order of
the letters in their names.

The real-order calls accept `|nu| <= 200` and `0 <= x <= 100000`.
Some J and Y points are not supported. A nonzero status and the text in
`detail.reason` explain a refusal. Outputs stay unchanged on an error.
At zero, supported limits can be infinite. A finite result outside the
floating-point range is an error.

`bessel_j_zero(n, k, out, detail)`, `bessel_y_zero` and
`bessel_j_prime_zero` give the k-th positive zero of J, Y and the derivative
of J. Order `n` and index `k` are unsigned 32-bit integers: `n <= 100` and
`1 <= k <= 1000`. The zero at the origin is excluded.
`bessel_j_zeros(n, out, len, detail)` fills the first `len` zeros of J, with
`len <= 1000`. A zero-length buffer still needs a nonnull pointer.

The six single-result real-order calls also have `_u` and `_u_f32` forms.
Order `nu` is an `rm_measured` or `rm_measured_f32` with zero deviation;
`x` is a measured value of the same precision.
The output is an `rm_measured_out` of the same precision. These calls propagate
only the deviation of x. Negative or nonfinite deviations are errors.
The slope needs `-199 <= nu <= 200`, positive x, and supported adjacent orders.
Check status before using the result, then inspect its `note` field.

=======
>>>>>>> 0356db24b13373358c17de4c48119e77ad5cd615
The complete example is `capi/examples/bessel.c`:

```c
#include "ricemath_special.h"
double value;
rm_special_error_detail detail;
int32_t status = rm_special_bessel_j_nu(0.0, 0.0, &value, &detail);
```

<!-- expected output of capi/examples/bessel.c -->
```text
J0(0) = 1
```
