# C library (`capi/`)

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/REA <<cut 1431 chars by kit>>

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.
The library needs no other package. It allocates no memory and it works without the standard library.

The crate `capi/` (`ricemath-special-capi`) gives these functions to C, in `f64` (`double`) and `f32` (`float`). It is a thin layer over the Rust crate: it has no formula of its own, each result has the bits of the Rust result, it keeps no  <<cut 95 chars by kit>>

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
| [`chi_square_quantile_upper`](#chi_square_quantile_upper) | Answers this question: which `x` gives `chi2_sf(x, k) = q`? Use it for a critical value from a s
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 109138 bytes)
