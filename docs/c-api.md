# C library (`capi/`)

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.
The library needs no other package. It allocates no memory and it works without the standard library.

The crate `capi/` (`ricemath-special-capi`) gives these functions to C, in `f64` (`double`) and `f32` (`float`). It is a thin layer over the Rust crate: it has no formula of its own, each result has the bits of the Rust result, it keeps no state and it does not allocate. The header `capi/include/ricemath_special.h` also works in C++.

## Install

Build the C library from the source. You need git and a Rust toolchain.

```sh
git clone https://github.com/ricemath/ricemath-special.git
cd ricemath-special
cargo build --release -p ricemath-special-capi
```

This makes `target/release/libricemath_special_capi.a` (static) and the shared library in `target/release/`. The shared library records its own short name (`libricemath_special_capi.so` on Linux, `@rpath/libricemath_special_capi.dylib` on macOS), so a program finds it through an rpath or a standard folder, not the build folder. The header needs C99 or later. The commands below are for Linux.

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
- Every numeric argument must be finite. The functions return an `int32_t` code (see Errors). The exception is `ln_erfc(+infinity)`: it reports `NoValue` (an infinite logarithmic limit), as specified in `spec/erfi_normal.yaml`.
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
| [`hyp1f1`](#hyp1f1) | Gives Kummer's function M(a, b, x), the sum of the series (a)(a+1)... x^s / ((b)(b+1)... s!). |
| [`hyp1f1_regularized`](#hyp1f1_regularized) | Gives M(a, b, x) divided by gamma(b). Unlike [hyp1f1](#hyp1f1) it has a finite value also when `b` is 0, -1, -2, ... |
| [`ln_hyp1f1`](#ln_hyp1f1) | Gives the natural logarithm of the absolute value of M(a, b, x), and the sign of M. |
| [`hyperu`](#hyperu) | Gives Tricomi's function U(a, b, x), the second solution of Kummer's equation, which decays like x^(-a) for large x. |
| [`hyp1f1_u`](#hyp1f1_u) | Gives M(a, b, x) and its first-order standard deviation for an uncertain `x`. |
| [`hyperu_u`](#hyperu_u) | Gives U(a, b, x) and its first-order standard deviation for an uncertain `x`. |
| [`hyp1f1_f32`](#hyp1f1_f32) | Gives M(a, b, x) for `f32` input, calculated in `f64` and rounded once. |
| [`hyp1f1_regularized_f32`](#hyp1f1_regularized_f32) | Gives M(a, b, x) / gamma(b) for `f32` input. |
| [`ln_hyp1f1_f32`](#ln_hyp1f1_f32) | Gives (ln|M|, sign) for `f32` input. |
| [`hyperu_f32`](#hyperu_f32) | Gives U(a, b, x) for `f32` input. |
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
| [`expint_ei`](#expint_ei) | Gives the exponential integral `Ei(x)` for a real `x`. For negative `x` it is minus the function `E1` of `-x`. |
| [`expint_ein`](#expint_ein) | Gives the entire function `Ein(x)`, the integral of `(1 - e^-t) / t` from 0 to `x`, for every real `x`. |
| [`expint_ei_scaled`](#expint_ei_scaled) | Gives `e^-x Ei(x)`. Use it for large `x`, where `Ei(x)` itself does not fit in the type. |
| [`log_integral`](#log_integral) | Gives the logarithmic integral `li(x)`, the integral of `1 / ln t` from 0 to `x`. It estimates the number of primes up to `x`. |
| [`log_integral_offset`](#log_integral_offset) | Gives `li(x) - li(2)` for `x` of at least 2. Use it as the estimate of the number of primes up to `x`. |
| [`bessel_jn`](#bessel_jn) | Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. |
| [`bessel_j0`](#bessel_j0) | Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 0 form of [bessel_jn](#bessel_jn) (no `n` argument). |
| [`bessel_j1`](#bessel_j1) | Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 1 form of [bessel_jn](#bessel_jn) (no `n` argument). |
| [`bessel_yn`](#bessel_yn) | Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. |
| [`bessel_y0`](#bessel_y0) | Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 0 form of [bessel_yn](#bessel_yn) (no `n` argument). |
| [`bessel_y1`](#bessel_y1) | Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 1 form of [bessel_yn](#bessel_yn) (no `n` argument). |
| [`bessel_in`](#bessel_in) | Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. |
| [`bessel_i0`](#bessel_i0) | Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 0 form of [bessel_in](#bessel_in) (no `n` argument). |
| [`bessel_i1`](#bessel_i1) | Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 1 form of [bessel_in](#bessel_in) (no `n` argument). |
| [`bessel_ine`](#bessel_ine) | Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. |
| [`bessel_i0e`](#bessel_i0e) | Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 0 form of [bessel_ine](#bessel_ine) (no `n` argument). |
| [`bessel_i1e`](#bessel_i1e) | Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 1 form of [bessel_ine](#bessel_ine) (no `n` argument). |
| [`bessel_kn`](#bessel_kn) | Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. |
| [`bessel_k0`](#bessel_k0) | Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 0 form of [bessel_kn](#bessel_kn) (no `n` argument). |
| [`bessel_k1`](#bessel_k1) | Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 1 form of [bessel_kn](#bessel_kn) (no `n` argument). |
| [`bessel_kne`](#bessel_kne) | Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. |
| [`bessel_k0e`](#bessel_k0e) | Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 0 form of [bessel_kne](#bessel_kne) (no `n` argument). |
| [`bessel_k1e`](#bessel_k1e) | Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 1 form of [bessel_kne](#bessel_kne) (no `n` argument). |
| [`spherical_bessel_j`](#spherical_bessel_j) | Gives the spherical Bessel function j of integer order `n`. Use it for waves in three dimensions and for scattering. |
| [`spherical_bessel_y`](#spherical_bessel_y) | Gives the spherical Bessel function y of integer order `n`; the second solution, which grows at 0. |
| [`bessel_j_fill`](#bessel_j_fill) | Fills a caller-owned slice `out` with J of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order. |
| [`bessel_y_fill`](#bessel_y_fill) | Fills a caller-owned slice `out` with Y of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order. |
| [`bessel_i_fill`](#bessel_i_fill) | Fills a caller-owned slice `out` with I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order. |
| [`bessel_ie_fill`](#bessel_ie_fill) | Fills a caller-owned slice `out` with the scaled I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order. |
| [`bessel_k_fill`](#bessel_k_fill) | Fills a caller-owned slice `out` with K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order. |
| [`bessel_ke_fill`](#bessel_ke_fill) | Fills a caller-owned slice `out` with the scaled K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order. |
| [`bessel_j_nu_u`](#bessel_j_nu_u) | Gives J of real order with a standard uncertainty in `x`. The order has no uncertainty. |
| [`bessel_y_nu_u`](#bessel_y_nu_u) | Gives Y of real order with a standard uncertainty in `x`. The order has no uncertainty. |
| [`bessel_i_nu_u`](#bessel_i_nu_u) | Gives I of real order with a standard uncertainty in `x`. The order has no uncertainty. |
| [`bessel_k_nu_u`](#bessel_k_nu_u) | Gives K of real order with a standard uncertainty in `x`. The order has no uncertainty. |
| [`bessel_i_nu_scaled_u`](#bessel_i_nu_scaled_u) | Gives e^-x I of real order with a standard uncertainty in `x`. The order has no uncertainty. |
| [`bessel_k_nu_scaled_u`](#bessel_k_nu_scaled_u) | Gives e^x K of real order with a standard uncertainty in `x`. The order has no uncertainty. |
| [`airy_ai`](#airy_ai) | Gives the Airy function `Ai(x)`, the solution that goes to 0 for large positive `x`. |
| [`airy_aip`](#airy_aip) | Gives the derivative `Ai'(x)` of the Airy function `Ai`. |
| [`airy_bi`](#airy_bi) | Gives the Airy function `Bi(x)`, the solution that grows for large positive `x`. |
| [`airy_bip`](#airy_bip) | Gives the derivative `Bi'(x)` of the Airy function `Bi`. |
| [`airy_aie`](#airy_aie) | Gives `exp(2/3 x^(3/2)) Ai(x)`, the scaled `Ai`, so that it does not underflow. |
| [`airy_aipe`](#airy_aipe) | Gives `exp(2/3 x^(3/2)) Ai'(x)`, the scaled derivative of `Ai`. |
| [`airy_bie`](#airy_bie) | Gives `exp(-2/3 x^(3/2)) Bi(x)`, the scaled `Bi`, so that it does not overflow. |
| [`airy_bipe`](#airy_bipe) | Gives `exp(-2/3 x^(3/2)) Bi'(x)`, the scaled derivative of `Bi`. |
| [`airy`](#airy) | Gives `Ai(x)`, `Ai'(x)`, `Bi(x)` and `Bi'(x)` in one call. |
| [`airy_scaled`](#airy_scaled) | Gives the four scaled values `(exp(z) Ai, exp(z) Ai', exp(-z) Bi, exp(-z) Bi')`, `z = 2/3 x^(3/2)`, in one call. |
| [`airy_ai_zeros`](#airy_ai_zeros) | Fills a slice with the first zeros of `Ai`, from the nearest to 0 downward. All are negative. |
| [`airy_aip_zeros`](#airy_aip_zeros) | Fills a slice with the first zeros of `Ai'`, from the nearest to 0 downward. All are negative. |
| [`airy_bi_zeros`](#airy_bi_zeros) | Fills a slice with the first zeros of `Bi`, from the nearest to 0 downward. All are negative. |
| [`airy_bip_zeros`](#airy_bip_zeros) | Fills a slice with the first zeros of `Bi'`, from the nearest to 0 downward. All are negative. |
| [`lambert_w0`](#lambert_w0) | Gives the Lambert W function of branch 0: the solution `w >= -1` of `w exp(w) = x`. |
| [`lambert_wm1`](#lambert_wm1) | Gives the Lambert W function of branch -1: the solution `w <= -1` of `w exp(w) = x`. |
| [`wright_omega`](#wright_omega) | Gives the Wright omega function `omega(x) = W0(exp(x))`, with no overflow of `exp(x)`. |
| [`lambert_w0_prime`](#lambert_w0_prime) | Gives the slope `W0'(x) = 1 / (exp(W) (1 + W))` of branch 0. |
| [`lambert_wm1_prime`](#lambert_wm1_prime) | Gives the slope `W-1'(x) = 1 / (exp(W) (1 + W))` of branch -1. |
| [`wright_omega_prime`](#wright_omega_prime) | Gives the slope `omega'(x) = omega / (1 + omega)` of the Wright omega function. |
| [`lambert_w0_branch`](#lambert_w0_branch) | Gives `W0(p - 1/e)` for the distance `p` from the branch point `-1/e`: all digits are kept for very small `p`. |
| [`lambert_wm1_branch`](#lambert_wm1_branch) | Gives `W-1(p - 1/e)` for the distance `p` from the branch point `-1/e`. |
| [`lambert_w0_prime_branch`](#lambert_w0_prime_branch) | Gives the slope of branch 0 at `x = p - 1/e`. |
| [`lambert_wm1_prime_branch`](#lambert_wm1_prime_branch) | Gives the slope of branch -1 at `x = p - 1/e`. |
| [`lambert_w0_u`](#lambert_w0_u) | Gives `W0(x)` for a measured `x` (a value and a standard deviation) with the standard deviation of the result. |
| [`lambert_wm1_u`](#lambert_wm1_u) | Gives `W-1(x)` for a measured `x` with the standard deviation of the result. |
| [`wright_omega_u`](#wright_omega_u) | Gives `omega(x)` for a measured `x` with the standard deviation of the result. |
| [`faddeeva_w`](#faddeeva_w) | Gives the Faddeeva function `w(z) = exp(-z^2) erfc(-i z)` for a complex `z = re + i im`. |
| [`erf_complex`](#erf_complex) | Gives the error function `erf(z)` for a complex `z`. |
| [`erfc_complex`](#erfc_complex) | Gives the complementary error function `erfc(z) = 1 - erf(z)` for a complex `z`. |
| [`erfi_complex`](#erfi_complex) | Gives the imaginary error function `erfi(z) = -i erf(i z)` for a complex `z`. |
| [`voigt_profile`](#voigt_profile) | Gives the Voigt line profile `V(x; sigma, gamma)`: a Gaussian of standard deviation `sigma` convolved with a Lorentz profile of half width `gamma`, with area 1. |
| [`voigt_profile_dx`](#voigt_profile_dx) | Gives the derivative of the Voigt profile with respect to `x`. |
| [`voigt_profile_dsigma`](#voigt_profile_dsigma) | Gives the derivative of the Voigt profile with respect to `sigma`. |
| [`voigt_profile_dgamma`](#voigt_profile_dgamma) | Gives the derivative of the Voigt profile with respect to `gamma`. |
| [`voigt_profile_u`](#voigt_profile_u) | Gives the Voigt profile for measured inputs, with its standard deviation. |
| [`hyp2f1`](#hyp2f1) | Gives the Gauss hypergeometric function `F(a, b; c; x)`. |
| [`hyp2f1_regularized`](#hyp2f1_regularized) | Gives the regularized Gauss hypergeometric function `F(a, b; c; x) / Gamma(c)`. |
| [`bessel_j_zero`](#bessel_j_zero) | Gives the k-th positive zero of the Bessel function J of order `n`. Use it for the vibration modes of a round membrane. |
| [`bessel_y_zero`](#bessel_y_zero) | Gives the k-th positive zero of the Bessel function Y of order `n`. |
| [`bessel_j_prime_zero`](#bessel_j_prime_zero) | Gives the k-th positive zero of the derivative of J of order `n`. Use it for the cut-off of the TE modes of a round waveguide. |
| [`bessel_j_zeros`](#bessel_j_zeros) | Fills a slice with the first zeros of J of order `n`, in one pass. |
| [`bessel_i_nu`](#bessel_i_nu) | Gives the modified Bessel function I of real order `nu`. Use it for the Matern covariance and the von Mises-Fisher distribution. |
| [`bessel_j_nu`](#bessel_j_nu) | Gives the Bessel function J of real order `nu`. Use it for heat conduction in wedges and Airy-type solutions. |
| [`bessel_y_nu`](#bessel_y_nu) | Gives the Bessel function Y of real order `nu`; it gives `-infinity` at `x = 0` for `nu >= 0`. |
| [`bessel_jy_nu`](#bessel_jy_nu) | Gives J and Y of real order `nu` in one call. |
| [`bessel_k_nu`](#bessel_k_nu) | Gives the modified Bessel function K of real order `nu`; it gives `+infinity` at `x = 0`. Use it for the Matern covariance and the von Mises-Fisher distribution. |
| [`bessel_i_nu_scaled`](#bessel_i_nu_scaled) | Gives `exp(-x)` times [bessel_i_nu](#bessel_i_nu); it does not overflow for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution. |
| [`bessel_k_nu_scaled`](#bessel_k_nu_scaled) | Gives `exp(x)` times [bessel_k_nu](#bessel_k_nu); it does not fall to 0 for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution. |
| [`bessel_ik_nu`](#bessel_ik_nu) | Gives `I` and `K` of real order in one call. Use it for the Matern covariance and the von Mises-Fisher distribution. |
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
| [`polylog`](#polylog) | Gives the polylogarithm `Li_s(x)` of real order `s` for real `x` up to 1. |
| [`fermi_dirac`](#fermi_dirac) | Gives the Fermi-Dirac integral `F_s(x)` of order `s`: the integral of `t^s / (e^(t-x) + 1)` from 0 to infinity, divided by `Gamma(s+1)`. |
| [`fermi_dirac_minus_half`](#fermi_dirac_minus_half) | Gives the Fermi-Dirac integral of order -1/2, with the factor `1/Gamma(1/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas. |
| [`fermi_dirac_half`](#fermi_dirac_half) | Gives the Fermi-Dirac integral of order 1/2, with the factor `1/Gamma(3/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas. |
| [`fermi_dirac_three_halves`](#fermi_dirac_three_halves) | Gives the Fermi-Dirac integral of order 3/2, with the factor `1/Gamma(5/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas. |
| [`bose_einstein`](#bose_einstein) | Gives the Bose-Einstein integral `G_s(x)` of order `s`: the integral of `t^s / (e^(t-x) - 1)` from 0 to infinity, divided by `Gamma(s+1)`. |
| [`fresnel_c`](#fresnel_c) | Gives the Fresnel cosine integral C(x), the integral of cos(pi t squared / 2) from 0 to x. Use it for diffraction, antenna work and transition curves (clothoids) of roads and rails. |
| [`fresnel_s`](#fresnel_s) | Gives the Fresnel sine integral S(x), the integral of sin(pi t squared / 2) from 0 to x. Use it with `fresnel_c` for diffraction and clothoid curves. |
| [`fresnel`](#fresnel) | Gives the pair (S(x), C(x)) of the two Fresnel integrals in one call. |
| [`fresnel_f`](#fresnel_f) | Gives the Fresnel auxiliary function f(x). It is smooth, and `fresnel_c` and `fresnel_s` for large `x` are made from it. |
| [`fresnel_g`](#fresnel_g) | Gives the Fresnel auxiliary function g(x), the companion of `fresnel_f`. |
| [`sin_integral`](#sin_integral) | Gives the sine integral Si(x), the integral of sin(t)/t from 0 to x. Use it in signal processing (the Gibbs effect) and in diffraction. |
| [`sin_integral_si`](#sin_integral_si) | Gives si(x), which is Si(x) minus pi/2, without the loss of digits that the subtraction has for large `x`. |
| [`cos_integral`](#cos_integral) | Gives the cosine integral Ci(x) for positive `x`. Use it in signal processing and in the study of oscillating integrals. |
| [`cos_integral_cin`](#cos_integral_cin) | Gives the entire cosine integral Cin(x), the integral of (1 - cos t)/t from 0 to x. It is defined for all `x`, also at 0 and below. |
| [`sinh_integral`](#sinh_integral) | Gives the hyperbolic sine integral Shi(x), the integral of sinh(t)/t from 0 to x. |
| [`cosh_integral`](#cosh_integral) | Gives the hyperbolic cosine integral Chi(x) for positive `x`. |
| [`sin_cos_integral`](#sin_cos_integral) | Gives the pair (Si(x), Ci(x)) in one call, for positive `x`. |
| [`trig_integral_f`](#trig_integral_f) | Gives the auxiliary function f(x) = Ci(x) sin x - si(x) cos x for positive `x`. It is smooth, and it is the base of the large-`x` values of Si and Ci. |
| [`trig_integral_g`](#trig_integral_g) | Gives the auxiliary function g(x) = -Ci(x) cos x - si(x) sin x for positive `x`, the companion of `trig_integral_f`. |
| [`zeta_complex`](#zeta_complex) | Gives the Riemann zeta function `zeta(s)` for a complex `s = re + i im`. |
| [`hurwitz_zeta_complex`](#hurwitz_zeta_complex) | Gives the Hurwitz zeta function `zeta(s, a)` for a complex `s` and a real `a > 0`. |
| [`riemann_siegel_theta`](#riemann_siegel_theta) | Gives the phase `theta(t)` that turns `zeta(1/2 + i t)` into a real number. |
| [`hardy_z`](#hardy_z) | Gives the real function `Z(t) = exp(i theta(t)) zeta(1/2 + i t)`, which is zero where zeta has a zero on the critical line. |
| [`gram_point`](#gram_point) | Gives the Gram point `g_n`, where `theta(t) = n pi`. |
| [`zeta_zero`](#zeta_zero) | Gives the height `t` of the `n`-th zero of zeta on the line `Re s = 1/2`. |
| [`stieltjes_gamma`](#stieltjes_gamma) | Gives the Stieltjes constant `gamma_k`, a coefficient of the series of zeta at its pole `s = 1`. |
| [`dirichlet_l`](#dirichlet_l) | Gives the Dirichlet L-function `L(s, chi)` of a character `chi` for a complex `s`. |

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

### `hyp1f1`

- **In plain words:** Gives Kummer's function M(a, b, x), the sum of the series (a)(a+1)... x^s / ((b)(b+1)... s!).

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  1
  f
  1
  (
  d
  o
  u
  b
  l
  e
   
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  b
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  1
  f
  1
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  a
  ,
   
  f
  l
  o
  a
  t
   
  b
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` | none | a real number, no unit, with absolute value at most 50. | a real number, no unit, with absolute value at most 50. |
  | `b` | `double` | none | a real number, no unit, with absolute value from 0.001 to 100, and not within 1e-9 of 0, -1, -2, . | a real number, no unit, with absolute value from 0.001 to 100, and not within 1e-9 of 0, -1, -2, ... |
  | `x` | `double` | none | a real number, no unit, with absolute value at most 700. | a real number, no unit, with absolute value at most 700. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). M(a, b, x), no unit. The relative error is at most 1e-13 where the result is not within 1e-3 relative of a zero (the worst error measured is in the note `docs/expansion/kummer-hypergeometric-rs.md`).
- **Errors:** an input is not finite or is outside its range, or `b` is at a pole (invalid input for `a`, `b` or `x`). The series would lose too many digits (no value, reason "not supported"; the table of the sub-regions is in the note: about a at most -25 with x from 5 to 400, and a at least 20 with x from -400 to -5). The result is larger than the biggest `f64` (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_hyp1f1(1.0, 2.0, 0.5, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  1.297442541
  ```

- **Method:** The series, summed in double-double arithmetic (two `f64` per number). For negative `x` also Kummer's transformation M(a, b, x) = e^x M(b - a, b, -x); the sum that loses fewer digits is used.

### `hyp1f1_regularized`

- **In plain words:** Gives M(a, b, x) divided by gamma(b). Unlike [hyp1f1](#hyp1f1) it has a finite value also when `b` is 0, -1, -2, ...

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  1
  f
  1
  _
  r
  e
  g
  u
  l
  a
  r
  i
  z
  e
  d
  (
  d
  o
  u
  b
  l
  e
   
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  b
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  1
  f
  1
  _
  r
  e
  g
  u
  l
  a
  r
  i
  z
  e
  d
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  a
  ,
   
  f
  l
  o
  a
  t
   
  b
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` | none | a real number, no unit, with absolute value at most 50. | a real number, no unit, with absolute value at most 50. |
  | `b` | `double` | none | a real number, no unit, with absolute value at most 100. Whole numbers at or below 0 are allowed. | a real number, no unit, with absolute value at most 100. |
  | `x` | `double` | none | a real number, no unit, with absolute value at most 700. | a real number, no unit, with absolute value at most 700. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). M(a, b, x) / gamma(b), no unit. The relative error is at most 1e-13.
- **Errors:** an input is not finite or is outside its range (invalid input), the series loses too many digits (no value, "not supported"), or the result is larger than the biggest `f64` (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** As [hyp1f1](#hyp1f1), with a product in place of 1/(b)(b+1)... so that no term divides by zero at a pole of gamma.

### `ln_hyp1f1`

- **In plain words:** Gives the natural logarithm of the absolute value of M(a, b, x), and the sign of M.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  l
  n
   
  |
  M
  |
  ,
   
  s
  i
  g
  n
   
  o
  f
   
  M
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  n
  _
  h
  y
  p
  1
  f
  1
  (
  d
  o
  u
  b
  l
  e
   
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  b
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  n
  _
  h
  y
  p
  1
  f
  1
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  a
  ,
   
  f
  l
  o
  a
  t
   
  b
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` | see Meaning | A number of the call. | See Meaning. |
  | `b` | `double` | see Meaning | A number of the call. | See Meaning. |
  | `x` | `double` | see Meaning | A number of the call. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). A pair: ln|M| and the sign (1.0, -1.0, or 0.0 when M is 0 and ln|M| is minus infinity). The absolute error of ln|M| is at most 1e-13 times the larger of 1 and |ln|M||.
- **Errors:** As [hyp1f1](#hyp1f1), but there is no overflow error. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The same scaled sum as [hyp1f1](#hyp1f1); the logarithm is taken before the scale factor is applied.

### `hyperu`

- **In plain words:** Gives Tricomi's function U(a, b, x), the second solution of Kummer's equation, which decays like x^(-a) for large x.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  e
  r
  u
  (
  d
  o
  u
  b
  l
  e
   
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  b
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  e
  r
  u
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  a
  ,
   
  f
  l
  o
  a
  t
   
  b
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` | none | a real number, no unit, with absolute value at most 30. | a real number, no unit, with absolute value at most 30. |
  | `b` | `double` | none | a real number, no unit, with absolute value at most 30. | a real number, no unit, with absolute value at most 30. |
  | `x` | `double` | none | a real number, no unit, with 0 < x <= 700. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). U(a, b, x), no unit. The relative error is at most 1e-13 where the result is not within 1e-3 relative of a zero (the worst error measured is in the note `docs/expansion/kummer-hypergeometric-rs.md`).
- **Errors:** an input is not finite or is outside its range, or `x` is 0 or negative (invalid input for `a`, `b` or `x`). The two-term form loses more than a factor 50 (no value, reason "not supported"): `b` a whole number (when `a` and `a - b + 1` are not whole numbers <= 0), `b` near a whole number, and `x` from about 1 up (the table of a, b, x ranges is in the note). An honest smaller region is kept instead of a wrong digit. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** DLMF 13.2.7 (U(-m, b, x) is a polynomial), 13.2.40 (U(a, b, x) = x^(1-b) U(a - b + 1, 2 - b, x)) and 13.2.42 (a sum of two M terms with gamma factors), in double-double arithmetic.

### `hyp1f1_u`

- **In plain words:** Gives M(a, b, x) and its first-order standard deviation for an uncertain `x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  1
  f
  1
  _
  u
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  a
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  b
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  1
  f
  1
  _
  u
  _
  f
  3
  2
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  a
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  b
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
  _
  f
  3
  2
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `rm_measured` | see Meaning | A number of the call. | See Meaning. |
  | `b` | `rm_measured` | see Meaning | A number of the call. | See Meaning. |
  | `x` | `rm_measured` | see Meaning | A number of the call. | See Meaning. |
  | `out` | `rm_measured_out *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of [hyp1f1](#hyp1f1) and |(a/b) M(a + 1, b + 1, x)| times the standard deviation. The value has the bits of the plain call; the deviation agrees with the reference to 1e-12 relative.
- **Errors:** an input of the plain call is invalid (error as [hyp1f1](#hyp1f1)), the standard deviation is negative or not finite, or M(a + 1, b + 1, x) is outside the region or not supported (error "not supported", for example a = 50). No uncertainty is made up. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The plain function in `f64` (see [hyp1f1](#hyp1f1) and [hyperu](#hyperu)); the derivative is the term-by-term derivative of DLMF 13.2.2 for M and dU/dx = -a U(a + 1, b + 1, x) for U, both confirmed at 20 points or more by `tools/oracle/gen_kummer_forms.py`.

### `hyperu_u`

- **In plain words:** Gives U(a, b, x) and its first-order standard deviation for an uncertain `x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  e
  r
  u
  _
  u
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  a
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  b
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  e
  r
  u
  _
  u
  _
  f
  3
  2
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  a
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  b
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
  _
  f
  3
  2
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `rm_measured` | see Meaning | A number of the call. | See Meaning. |
  | `b` | `rm_measured` | see Meaning | A number of the call. | See Meaning. |
  | `x` | `rm_measured` | see Meaning | A number of the call. | See Meaning. |
  | `out` | `rm_measured_out *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of [hyperu](#hyperu) and |a U(a + 1, b + 1, x)| times the standard deviation, to 1e-11 relative.
- **Errors:** an input of the plain call is invalid, the standard deviation is negative or not finite, or U(a + 1, b + 1, x) is outside the region (a or b above 29) or "not supported" (it is for most a > 0 with x > 0.01). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The plain function in `f64` (see [hyp1f1](#hyp1f1) and [hyperu](#hyperu)); the derivative is the term-by-term derivative of DLMF 13.2.2 for M and dU/dx = -a U(a + 1, b + 1, x) for U, both confirmed at 20 points or more by `tools/oracle/gen_kummer_forms.py`.

### `hyp1f1_f32`

- **In plain words:** Gives M(a, b, x) for `f32` input, calculated in `f64` and rounded once.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  1
  f
  1
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  a
  ,
   
  f
  l
  o
  a
  t
   
  b
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `float` | see Meaning | A number of the call. | See Meaning. |
  | `b` | `float` | see Meaning | A number of the call. | See Meaning. |
  | `x` | `float` | see Meaning | A number of the call. | See Meaning. |
  | `out` | `float *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). M as `f32`, relative error at most 1e-6 where the result is not within 1e-3 relative of a zero.
- **Errors:** as [hyp1f1](#hyp1f1), and the result is above the largest `f32` (no value, reason "overflow"). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The plain function in `f64` (see [hyp1f1](#hyp1f1) and [hyperu](#hyperu)); the derivative is the term-by-term derivative of DLMF 13.2.2 for M and dU/dx = -a U(a + 1, b + 1, x) for U, both confirmed at 20 points or more by `tools/oracle/gen_kummer_forms.py`.

### `hyp1f1_regularized_f32`

- **In plain words:** Gives M(a, b, x) / gamma(b) for `f32` input.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  1
  f
  1
  _
  r
  e
  g
  u
  l
  a
  r
  i
  z
  e
  d
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  a
  ,
   
  f
  l
  o
  a
  t
   
  b
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `float` | see Meaning | A number of the call. | See Meaning. |
  | `b` | `float` | see Meaning | A number of the call. | See Meaning. |
  | `x` | `float` | see Meaning | A number of the call. | See Meaning. |
  | `out` | `float *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The regularized M as `f32`, relative error at most 1e-6 away from zeros.
- **Errors:** as [hyp1f1_regularized](#hyp1f1_regularized), and overflow of `f32`. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The plain function in `f64` (see [hyp1f1](#hyp1f1) and [hyperu](#hyperu)); the derivative is the term-by-term derivative of DLMF 13.2.2 for M and dU/dx = -a U(a + 1, b + 1, x) for U, both confirmed at 20 points or more by `tools/oracle/gen_kummer_forms.py`.

### `ln_hyp1f1_f32`

- **In plain words:** Gives (ln|M|, sign) for `f32` input.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  n
  _
  h
  y
  p
  1
  f
  1
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  a
  ,
   
  f
  l
  o
  a
  t
   
  b
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `float` | see Meaning | A number of the call. | See Meaning. |
  | `b` | `float` | see Meaning | A number of the call. | See Meaning. |
  | `x` | `float` | see Meaning | A number of the call. | See Meaning. |
  | `out` | `float *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). Absolute error at most 1e-6 times max(1, |ln|M||).
- **Errors:** as [ln_hyp1f1](#ln_hyp1f1). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The plain function in `f64` (see [hyp1f1](#hyp1f1) and [hyperu](#hyperu)); the derivative is the term-by-term derivative of DLMF 13.2.2 for M and dU/dx = -a U(a + 1, b + 1, x) for U, both confirmed at 20 points or more by `tools/oracle/gen_kummer_forms.py`.

### `hyperu_f32`

- **In plain words:** Gives U(a, b, x) for `f32` input.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  e
  r
  u
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  a
  ,
   
  f
  l
  o
  a
  t
   
  b
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `float` | see Meaning | A number of the call. | See Meaning. |
  | `b` | `float` | see Meaning | A number of the call. | See Meaning. |
  | `x` | `float` | see Meaning | A number of the call. | See Meaning. |
  | `out` | `float *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). U as `f32`, relative error at most 1e-6 away from zeros.
- **Errors:** as [hyperu](#hyperu), and overflow of `f32`. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The plain function in `f64` (see [hyp1f1](#hyp1f1) and [hyperu](#hyperu)); the derivative is the term-by-term derivative of DLMF 13.2.2 for M and dU/dx = -a U(a + 1, b + 1, x) for U, both confirmed at 20 points or more by `tools/oracle/gen_kummer_forms.py`.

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

### `expint_ei`

- **In plain words:** Gives the exponential integral `Ei(x)` for a real `x`. For negative `x` it is minus the function `E1` of `-x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  x
  p
  i
  n
  t
  _
  e
  i
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  x
  p
  i
  n
  t
  _
  e
  i
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite. `x = 0` gives minus infinity. | a real number, no unit, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `Ei(x)`, no unit. It is 0 at `x = 0.3725074107813666`.
- **Errors:** `x` is not finite (invalid input). `x` is above about 709.7 and the result does not fit in the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_expint_ei(1.0, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  1.895117816
  ```

- **Method:** A power series for `x` up to 40, a Taylor step from the zero of `Ei` for `x` between 0.25 and 0.5, an asymptotic series above 40, and `-E1(-x)` for negative `x`.

### `expint_ein`

- **In plain words:** Gives the entire function `Ein(x)`, the integral of `(1 - e^-t) / t` from 0 to `x`, for every real `x`.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  e
  x
  p
  o
  n
  e
  n
  t
  i
  a
  l
   
  i
  n
  t
  e
  g
  r
  a
  l
   
  E
  i
   
  a
  n
  d
   
  l
  o
  g
  a
  r
  i
  t
  h
  m
  i
  c
   
  i
  n
  t
  e
  g
  r
  a
  l
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  x
  p
  i
  n
  t
  _
  e
  i
  n
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  x
  p
  i
  n
  t
  _
  e
  i
  n
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite. | a real number, no unit, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `Ein(x)`, no unit. `Ein(0)` is 0.
- **Errors:** `x` is not finite (invalid input). `x` is below about -710 and the result does not fit in the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The alternating series for `x` up to 2, `E1(x) + ln x + gamma` above 2, and a series or the asymptotic form of `Ei` for negative `x`.

### `expint_ei_scaled`

- **In plain words:** Gives `e^-x Ei(x)`. Use it for large `x`, where `Ei(x)` itself does not fit in the type.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  x
  p
  i
  n
  t
  _
  e
  i
  _
  s
  c
  a
  l
  e
  d
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  x
  p
  i
  n
  t
  _
  e
  i
  _
  s
  c
  a
  l
  e
  d
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite. `x = 0` gives minus infinity. | a real number, no unit, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `e^-x Ei(x)`, no unit. For large `|x|` it is close to `1/x`.
- **Errors:** `x` is not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The asymptotic series above 40, `Ei(x)` times `e^-x` for 0 to 40, and a continued fraction for negative `x`.

### `log_integral`

- **In plain words:** Gives the logarithmic integral `li(x)`, the integral of `1 / ln t` from 0 to `x`. It estimates the number of primes up to `x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  o
  g
  _
  i
  n
  t
  e
  g
  r
  a
  l
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  o
  g
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite, at least 0. `x = 1` gives minus infinity. | a real number, no unit, finite, at least 0. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `li(x) = Ei(ln x)`, no unit. `li(0)` is 0. The zero of `li` is at `1.4513692348833811`.
- **Errors:** `x` is not finite or is negative (invalid input). The result does not fit in the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** `Ei(ln x)`; for `x` above 1.7 the form `x e^-t Ei(t)` with `t = ln x`, so that the rounding of `ln x` does not grow; a Taylor step near the zero.

### `log_integral_offset`

- **In plain words:** Gives `li(x) - li(2)` for `x` of at least 2. Use it as the estimate of the number of primes up to `x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  o
  g
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  o
  f
  f
  s
  e
  t
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  o
  g
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  o
  f
  f
  s
  e
  t
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite, at least 2. | a real number, no unit, finite, at least 2. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of the integral of `1 / ln t` from 2 to `x`, no unit. `x = 2` gives 0.
- **Errors:** `x` is below 2 or not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A Taylor step at `ln 2` for `x` up to 2.6, so that the subtraction does not lose digits, and `li(x) - li(2)` above.

### `bessel_jn`

- **In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  n
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  n
  _
  f
  3
  2
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int32_t` | see Meaning | the order, a whole number with `-100000 <= n <= 100000`. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, finite. | a real number, no unit, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.
- **Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_bessel_jn(2, 1.5, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  0.2320876721
  ```

- **Method:** A power series for `|x| <= 25`, the Hankel asymptotic series for large `x`, and a recurrence in the stable direction for large orders.

### `bessel_j0`

- **In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 0 form of [bessel_jn](#bessel_jn) (no `n` argument).

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  0
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  0
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. See [bessel_jn](#bessel_jn) for the limits. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.
- **Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for `|x| <= 25`, the Hankel asymptotic series for large `x`, and a recurrence in the stable direction for large orders.

### `bessel_j1`

- **In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 1 form of [bessel_jn](#bessel_jn) (no `n` argument).

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  1
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  1
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. See [bessel_jn](#bessel_jn) for the limits. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.
- **Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for `|x| <= 25`, the Hankel asymptotic series for large `x`, and a recurrence in the stable direction for large orders.

### `bessel_yn`

- **In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  n
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  n
  _
  f
  3
  2
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int32_t` | see Meaning | the order, a whole number. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, greater than 0. | a real number, no unit, greater than 0. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of Y.
- **Errors:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The logarithmic series for `x <= 25`, the Hankel series for large `x`, and the forward recurrence for the order.

### `bessel_y0`

- **In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 0 form of [bessel_yn](#bessel_yn) (no `n` argument).

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  0
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  0
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. See [bessel_yn](#bessel_yn) for the limits. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of Y.
- **Errors:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The logarithmic series for `x <= 25`, the Hankel series for large `x`, and the forward recurrence for the order.

### `bessel_y1`

- **In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 1 form of [bessel_yn](#bessel_yn) (no `n` argument).

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  1
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  1
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. See [bessel_yn](#bessel_yn) for the limits. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of Y.
- **Errors:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The logarithmic series for `x <= 25`, the Hankel series for large `x`, and the forward recurrence for the order.

### `bessel_in`

- **In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  n
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  n
  _
  f
  3
  2
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int32_t` | see Meaning | the order, a whole number. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, finite. | a real number, no unit, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.
- **Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for `|x| <= 25`, the asymptotic series for large `x`, and the backward recurrence for large orders.

### `bessel_i0`

- **In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 0 form of [bessel_in](#bessel_in) (no `n` argument).

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  0
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  0
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. See [bessel_in](#bessel_in) for the limits. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.
- **Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for `|x| <= 25`, the asymptotic series for large `x`, and the backward recurrence for large orders.

### `bessel_i1`

- **In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 1 form of [bessel_in](#bessel_in) (no `n` argument).

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  1
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  1
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. See [bessel_in](#bessel_in) for the limits. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.
- **Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for `|x| <= 25`, the asymptotic series for large `x`, and the backward recurrence for large orders.

### `bessel_ine`

- **In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  n
  e
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  n
  e
  _
  f
  3
  2
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int32_t` | see Meaning | the order, a whole number. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, finite. | a real number, no unit, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The scaled value of I.
- **Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The same methods as [bessel_in](#bessel_in), without the final factor.

### `bessel_i0e`

- **In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 0 form of [bessel_ine](#bessel_ine) (no `n` argument).

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  0
  e
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  0
  e
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. See [bessel_ine](#bessel_ine) for the limits. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The scaled value of I.
- **Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The same methods as [bessel_in](#bessel_in), without the final factor.

### `bessel_i1e`

- **In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 1 form of [bessel_ine](#bessel_ine) (no `n` argument).

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  1
  e
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  1
  e
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. See [bessel_ine](#bessel_ine) for the limits. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The scaled value of I.
- **Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The same methods as [bessel_in](#bessel_in), without the final factor.

### `bessel_kn`

- **In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  n
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  n
  _
  f
  3
  2
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int32_t` | see Meaning | the order, a whole number. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, greater than 0. | a real number, no unit, greater than 0. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.
- **Errors:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The trapezoid rule on the integral of exp(-x cosh t) cosh(n t) for the orders 0 and 1, then the forward recurrence.

### `bessel_k0`

- **In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 0 form of [bessel_kn](#bessel_kn) (no `n` argument).

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  0
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  0
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. See [bessel_kn](#bessel_kn) for the limits. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.
- **Errors:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The trapezoid rule on the integral of exp(-x cosh t) cosh(n t) for the orders 0 and 1, then the forward recurrence.

### `bessel_k1`

- **In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 1 form of [bessel_kn](#bessel_kn) (no `n` argument).

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  1
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  1
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. See [bessel_kn](#bessel_kn) for the limits. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.
- **Errors:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The trapezoid rule on the integral of exp(-x cosh t) cosh(n t) for the orders 0 and 1, then the forward recurrence.

### `bessel_kne`

- **In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  n
  e
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  n
  e
  _
  f
  3
  2
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int32_t` | see Meaning | the order, a whole number. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, greater than 0. | a real number, no unit, greater than 0. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The scaled value of K.
- **Errors:** As [bessel_kn](#bessel_kn), but it does not fall to 0. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The same methods as [bessel_kn](#bessel_kn), without the final factor.

### `bessel_k0e`

- **In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 0 form of [bessel_kne](#bessel_kne) (no `n` argument).

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  0
  e
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  0
  e
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. See [bessel_kne](#bessel_kne) for the limits. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The scaled value of K.
- **Errors:** As [bessel_kn](#bessel_kn), but it does not fall to 0. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The same methods as [bessel_kn](#bessel_kn), without the final factor.

### `bessel_k1e`

- **In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 1 form of [bessel_kne](#bessel_kne) (no `n` argument).

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  1
  e
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  1
  e
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. See [bessel_kne](#bessel_kne) for the limits. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The scaled value of K.
- **Errors:** As [bessel_kn](#bessel_kn), but it does not fall to 0. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The same methods as [bessel_kn](#bessel_kn), without the final factor.

### `spherical_bessel_j`

- **In plain words:** Gives the spherical Bessel function j of integer order `n`. Use it for waves in three dimensions and for scattering.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  p
  h
  e
  r
  i
  c
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  p
  h
  e
  r
  i
  c
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  _
  f
  3
  2
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | see Meaning | the order, a whole number from 0 to 100000. | the order, a whole number from 0 to 100000. |
  | `x` | `double` | none | a real number, no unit, finite. | a real number, no unit, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of j. `j(n, -x) = (-1)^n j(n, x)`.
- **Errors:** `x` is not finite or `n` is above 100000 (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_spherical_bessel_j(2, 1.5, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  0.1273492837
  ```

- **Method:** Closed forms with sine and cosine for the orders 0 and 1, a power series for `|x| <= 2`, then a recurrence in the stable direction.

### `spherical_bessel_y`

- **In plain words:** Gives the spherical Bessel function y of integer order `n`; the second solution, which grows at 0.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  p
  h
  e
  r
  i
  c
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  p
  h
  e
  r
  i
  c
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  _
  f
  3
  2
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | see Meaning | the order, a whole number from 0 to 100000. | the order, a whole number from 0 to 100000. |
  | `x` | `double` | none | a real number, no unit, greater than 0. | a real number, no unit, greater than 0. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of y.
- **Errors:** `x` is negative or not finite, or `n` is above 100000 (invalid input). `x` is 0 or the result is too large (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Closed forms for the orders 0 and 1, then the forward recurrence.

### `bessel_j_fill`

- **In plain words:** Fills a caller-owned slice `out` with J of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  _
  f
  i
  l
  l
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  _
  f
  i
  l
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit (for the K forms it must be greater than 0). | a real number, no unit (for the K forms it must be greater than 0). |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `len` | `uint64_t` | see Meaning | A number of the call. | See Meaning. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). `out[k]` holds the value of order `k`, the same as [bessel_jn](#bessel_jn) with `n = k`. The recurrence runs in the stable direction (stable direction: backward for large orders).
- **Errors:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[4];
  int32_t code = rm_special_bessel_j_fill(1.0, out, 4, NULL);
  if (code == 0) for (int i = 0; i < 4; i++) printf("%.10g\n", out[i]);
  ```

  Output:

  ```text
  0.7651976866
  0.4400505857
  0.1149034849
  0.01956335398
  ```

- **Method:** Series or asymptotic series for the start values, then the recurrence.

### `bessel_y_fill`

- **In plain words:** Fills a caller-owned slice `out` with Y of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  _
  f
  i
  l
  l
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  _
  f
  i
  l
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit (for the K forms it must be greater than 0). | a real number, no unit (for the K forms it must be greater than 0). |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `len` | `uint64_t` | see Meaning | A number of the call. | See Meaning. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). `out[k]` holds the value of order `k`, the same as [bessel_yn](#bessel_yn) with `n = k`. The recurrence runs in the stable direction (forward).
- **Errors:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Series or asymptotic series for the start values, then the recurrence.

### `bessel_i_fill`

- **In plain words:** Fills a caller-owned slice `out` with I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  _
  f
  i
  l
  l
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  _
  f
  i
  l
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit (for the K forms it must be greater than 0). | a real number, no unit (for the K forms it must be greater than 0). |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `len` | `uint64_t` | see Meaning | A number of the call. | See Meaning. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). `out[k]` holds the value of order `k`, the same as [bessel_in](#bessel_in) with `n = k`. The recurrence runs in the stable direction (backward).
- **Errors:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Series or asymptotic series for the start values, then the recurrence.

### `bessel_ie_fill`

- **In plain words:** Fills a caller-owned slice `out` with the scaled I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  e
  _
  f
  i
  l
  l
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  e
  _
  f
  i
  l
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit (for the K forms it must be greater than 0). | a real number, no unit (for the K forms it must be greater than 0). |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `len` | `uint64_t` | see Meaning | A number of the call. | See Meaning. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). `out[k]` holds the value of order `k`, the same as [bessel_ine](#bessel_ine) with `n = k`. The recurrence runs in the stable direction (backward).
- **Errors:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Series or asymptotic series for the start values, then the recurrence.

### `bessel_k_fill`

- **In plain words:** Fills a caller-owned slice `out` with K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  _
  f
  i
  l
  l
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  _
  f
  i
  l
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit (for the K forms it must be greater than 0). | a real number, no unit (for the K forms it must be greater than 0). |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `len` | `uint64_t` | see Meaning | A number of the call. | See Meaning. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). `out[k]` holds the value of order `k`, the same as [bessel_kn](#bessel_kn) with `n = k`. The recurrence runs in the stable direction (forward).
- **Errors:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Series or asymptotic series for the start values, then the recurrence.

### `bessel_ke_fill`

- **In plain words:** Fills a caller-owned slice `out` with the scaled K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  e
  _
  f
  i
  l
  l
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  e
  _
  f
  i
  l
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit (for the K forms it must be greater than 0). | a real number, no unit (for the K forms it must be greater than 0). |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `len` | `uint64_t` | see Meaning | A number of the call. | See Meaning. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). `out[k]` holds the value of order `k`, the same as [bessel_kne](#bessel_kne) with `n = k`. The recurrence runs in the stable direction (forward).
- **Errors:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Series or asymptotic series for the start values, then the recurrence.

### `bessel_j_nu_u`

- **In plain words:** Gives J of real order with a standard uncertainty in `x`. The order has no uncertainty.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  _
  n
  u
  _
  u
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  n
  u
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  _
  n
  u
  _
  u
  _
  f
  3
  2
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  n
  u
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
  _
  f
  3
  2
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `rm_measured` | see Meaning | exact order, `-199 <= nu <= 200`. | See Meaning. |
  | `x` | `rm_measured` | see Meaning | a `Measured` number, `0 < x <= 1e5`. | See Meaning. |
  | `out` | `rm_measured_out *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). the value of `bessel_j_nu` and `|slope| * std_dev`; the slope is from a recurrence (derived and confirmed with mpmath).
- **Errors:** the plain call fails (invalid input), `std_dev` is invalid, or the slope needs `x = 0` or an order below -200 (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

### `bessel_y_nu_u`

- **In plain words:** Gives Y of real order with a standard uncertainty in `x`. The order has no uncertainty.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  _
  n
  u
  _
  u
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  n
  u
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  _
  n
  u
  _
  u
  _
  f
  3
  2
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  n
  u
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
  _
  f
  3
  2
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `rm_measured` | see Meaning | exact order, `-199 <= nu <= 200`. | See Meaning. |
  | `x` | `rm_measured` | see Meaning | a `Measured` number, `0 < x <= 1e5`. | See Meaning. |
  | `out` | `rm_measured_out *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). the value of `bessel_y_nu` and `|slope| * std_dev`; the slope is from a recurrence (derived and confirmed with mpmath).
- **Errors:** the plain call fails (invalid input), `std_dev` is invalid, or the slope needs `x = 0` or an order below -200 (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

### `bessel_i_nu_u`

- **In plain words:** Gives I of real order with a standard uncertainty in `x`. The order has no uncertainty.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  _
  n
  u
  _
  u
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  n
  u
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  _
  n
  u
  _
  u
  _
  f
  3
  2
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  n
  u
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
  _
  f
  3
  2
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `rm_measured` | see Meaning | exact order, `-199 <= nu <= 200`. | See Meaning. |
  | `x` | `rm_measured` | see Meaning | a `Measured` number, `0 < x <= 1e5`. | See Meaning. |
  | `out` | `rm_measured_out *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). the value of `bessel_i_nu` and `|slope| * std_dev`; the slope is from a recurrence (derived and confirmed with mpmath).
- **Errors:** the plain call fails (invalid input), `std_dev` is invalid, or the slope needs `x = 0` or an order below -200 (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

### `bessel_k_nu_u`

- **In plain words:** Gives K of real order with a standard uncertainty in `x`. The order has no uncertainty.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  _
  n
  u
  _
  u
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  n
  u
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  _
  n
  u
  _
  u
  _
  f
  3
  2
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  n
  u
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
  _
  f
  3
  2
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `rm_measured` | see Meaning | exact order, `-199 <= nu <= 200`. | See Meaning. |
  | `x` | `rm_measured` | see Meaning | a `Measured` number, `0 < x <= 1e5`. | See Meaning. |
  | `out` | `rm_measured_out *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). the value of `bessel_k_nu` and `|slope| * std_dev`; the slope is from a recurrence (derived and confirmed with mpmath).
- **Errors:** the plain call fails (invalid input), `std_dev` is invalid, or the slope needs `x = 0` or an order below -200 (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

### `bessel_i_nu_scaled_u`

- **In plain words:** Gives e^-x I of real order with a standard uncertainty in `x`. The order has no uncertainty.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  _
  n
  u
  _
  s
  c
  a
  l
  e
  d
  _
  u
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  n
  u
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  _
  n
  u
  _
  s
  c
  a
  l
  e
  d
  _
  u
  _
  f
  3
  2
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  n
  u
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
  _
  f
  3
  2
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `rm_measured` | see Meaning | exact order, `-199 <= nu <= 200`. | See Meaning. |
  | `x` | `rm_measured` | see Meaning | a `Measured` number, `0 < x <= 1e5`. | See Meaning. |
  | `out` | `rm_measured_out *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). the value of `bessel_i_nu_scaled` and `|slope| * std_dev`; the slope is from a recurrence (derived and confirmed with mpmath).
- **Errors:** the plain call fails (invalid input), `std_dev` is invalid, or the slope needs `x = 0` or an order below -200 (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

### `bessel_k_nu_scaled_u`

- **In plain words:** Gives e^x K of real order with a standard uncertainty in `x`. The order has no uncertainty.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  _
  n
  u
  _
  s
  c
  a
  l
  e
  d
  _
  u
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  n
  u
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  _
  n
  u
  _
  s
  c
  a
  l
  e
  d
  _
  u
  _
  f
  3
  2
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  n
  u
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
  _
  f
  3
  2
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `rm_measured` | see Meaning | exact order, `-199 <= nu <= 200`. | See Meaning. |
  | `x` | `rm_measured` | see Meaning | a `Measured` number, `0 < x <= 1e5`. | See Meaning. |
  | `out` | `rm_measured_out *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). the value of `bessel_k_nu_scaled` and `|slope| * std_dev`; the slope is from a recurrence (derived and confirmed with mpmath).
- **Errors:** the plain call fails (invalid input), `std_dev` is invalid, or the slope needs `x = 0` or an order below -200 (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

### `airy_ai`

- **In plain words:** Gives the Airy function `Ai(x)`, the solution that goes to 0 for large positive `x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  a
  i
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  a
  i
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite. | a real number, no unit, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `Ai(x)`. It underflows to 0 above about `x = 105`; use [airy_aie](#airy_aie) there.
- **Errors:** `x` is not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_airy_ai(1.0, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  0.1352924163
  ```

- **Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

### `airy_aip`

- **In plain words:** Gives the derivative `Ai'(x)` of the Airy function `Ai`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  a
  i
  p
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  a
  i
  p
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite. | a real number, no unit, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `Ai'(x)`.
- **Errors:** `x` is not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

### `airy_bi`

- **In plain words:** Gives the Airy function `Bi(x)`, the solution that grows for large positive `x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  b
  i
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  b
  i
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite. | a real number, no unit, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `Bi(x)`.
- **Errors:** `x` is not finite (invalid input), or `Bi` does not fit in the type (above about `x = 104` for `f64`; no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

### `airy_bip`

- **In plain words:** Gives the derivative `Bi'(x)` of the Airy function `Bi`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  b
  i
  p
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  b
  i
  p
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite. | a real number, no unit, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `Bi'(x)`.
- **Errors:** `x` is not finite (invalid input), or the result does not fit in the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

### `airy_aie`

- **In plain words:** Gives `exp(2/3 x^(3/2)) Ai(x)`, the scaled `Ai`, so that it does not underflow.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  a
  i
  e
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  a
  i
  e
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, 0 or greater, finite. | a real number, no unit, 0 or greater, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The scaled value; it is near `1 / (2 sqrt(pi) x^(1/4))` for large `x`.
- **Errors:** `x` is negative or not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

### `airy_aipe`

- **In plain words:** Gives `exp(2/3 x^(3/2)) Ai'(x)`, the scaled derivative of `Ai`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  a
  i
  p
  e
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  a
  i
  p
  e
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, 0 or greater, finite. | a real number, no unit, 0 or greater, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The scaled value.
- **Errors:** `x` is negative or not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

### `airy_bie`

- **In plain words:** Gives `exp(-2/3 x^(3/2)) Bi(x)`, the scaled `Bi`, so that it does not overflow.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  b
  i
  e
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  b
  i
  e
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, 0 or greater, finite. | a real number, no unit, 0 or greater, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The scaled value; it is near `1 / (sqrt(pi) x^(1/4))` for large `x`.
- **Errors:** `x` is negative or not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

### `airy_bipe`

- **In plain words:** Gives `exp(-2/3 x^(3/2)) Bi'(x)`, the scaled derivative of `Bi`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  b
  i
  p
  e
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  b
  i
  p
  e
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, 0 or greater, finite. | a real number, no unit, 0 or greater, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The scaled value.
- **Errors:** `x` is negative or not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

### `airy`

- **In plain words:** Gives `Ai(x)`, `Ai'(x)`, `Bi(x)` and `Bi'(x)` in one call.

- **Call:** 

  ```c
  [
  "
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  f
  o
  u
  r
   
  v
  a
  l
  u
  e
  s
  :
   
  A
  i
  ,
   
  A
  i
  '
  ,
   
  B
  i
  ,
   
  B
  i
  '
   
  *
  /
  "
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  "
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  f
  o
  u
  r
   
  v
  a
  l
  u
  e
  s
  :
   
  A
  i
  ,
   
  A
  i
  '
  ,
   
  B
  i
  ,
   
  B
  i
  '
   
  *
  /
  "
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite. | a real number, no unit, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). A tuple `(Ai, Ai', Bi, Bi')`.
- **Errors:** `x` is not finite (invalid input), or `Bi` or `Bi'` does not fit in the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[4];
  int32_t code = rm_special_airy(1.0, out, NULL);
  if (code == 0) for (int i = 0; i < 4; i++) printf("%.10g\n", out[i]);
  ```

  Output:

  ```text
  0.1352924163
  -0.1591474413
  1.207423595
  0.9324359334
  ```

- **Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

### `airy_scaled`

- **In plain words:** Gives the four scaled values `(exp(z) Ai, exp(z) Ai', exp(-z) Bi, exp(-z) Bi')`, `z = 2/3 x^(3/2)`, in one call.

- **Call:** 

  ```c
  [
  "
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  f
  o
  u
  r
   
  v
  a
  l
  u
  e
  s
  :
   
  A
  i
  ,
   
  A
  i
  '
  ,
   
  B
  i
  ,
   
  B
  i
  '
   
  *
  /
  "
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  s
  c
  a
  l
  e
  d
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  "
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  f
  o
  u
  r
   
  v
  a
  l
  u
  e
  s
  :
   
  A
  i
  ,
   
  A
  i
  '
  ,
   
  B
  i
  ,
   
  B
  i
  '
   
  *
  /
  "
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  s
  c
  a
  l
  e
  d
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, 0 or greater, finite. | a real number, no unit, 0 or greater, finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). A tuple of the four scaled values.
- **Errors:** `x` is negative or not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

### `airy_ai_zeros`

- **In plain words:** Fills a slice with the first zeros of `Ai`, from the nearest to 0 downward. All are negative.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  a
  i
  _
  z
  e
  r
  o
  s
  (
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  a
  i
  _
  z
  e
  r
  o
  s
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `len` | `uint64_t` | see Meaning | A number of the call. | See Meaning. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The slice holds the zeros in order.
- **Errors:** `out` is longer than 100000 (invalid input), or a refinement does not converge. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[4];
  int32_t code = rm_special_airy_ai_zeros(out, 4, NULL);
  if (code == 0) for (int i = 0; i < 4; i++) printf("%.10g\n", out[i]);
  ```

  Output:

  ```text
  -2.33810741
  -4.087949444
  -5.520559828
  -6.78670809
  ```

- **Method:** A first guess from the leading term of the oscillating series, then Newton's method.

### `airy_aip_zeros`

- **In plain words:** Fills a slice with the first zeros of `Ai'`, from the nearest to 0 downward. All are negative.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  a
  i
  p
  _
  z
  e
  r
  o
  s
  (
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  a
  i
  p
  _
  z
  e
  r
  o
  s
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `len` | `uint64_t` | see Meaning | A number of the call. | See Meaning. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The slice holds the zeros in order.
- **Errors:** `out` is longer than 100000 (invalid input), or a refinement does not converge. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A first guess from the leading term of the oscillating series, then Newton's method.

### `airy_bi_zeros`

- **In plain words:** Fills a slice with the first zeros of `Bi`, from the nearest to 0 downward. All are negative.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  b
  i
  _
  z
  e
  r
  o
  s
  (
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  b
  i
  _
  z
  e
  r
  o
  s
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `len` | `uint64_t` | see Meaning | A number of the call. | See Meaning. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The slice holds the zeros in order.
- **Errors:** `out` is longer than 100000 (invalid input), or a refinement does not converge. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A first guess from the leading term of the oscillating series, then Newton's method.

### `airy_bip_zeros`

- **In plain words:** Fills a slice with the first zeros of `Bi'`, from the nearest to 0 downward. All are negative.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  b
  i
  p
  _
  z
  e
  r
  o
  s
  (
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  a
  i
  r
  y
  _
  b
  i
  p
  _
  z
  e
  r
  o
  s
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `len` | `uint64_t` | see Meaning | A number of the call. | See Meaning. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The slice holds the zeros in order.
- **Errors:** `out` is longer than 100000 (invalid input), or a refinement does not converge. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A first guess from the leading term of the oscillating series, then Newton's method.

### `lambert_w0`

- **In plain words:** Gives the Lambert W function of branch 0: the solution `w >= -1` of `w exp(w) = x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  0
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  0
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite, at least `-1/e` (about -0.3679). | a real number, no unit, finite, at least `-1/e` (about -0.3679) |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `W0(x)`, no unit. `W0(0) = 0` and `W0(e) = 1`.
- **Errors:** `x` is not finite, or `x < -1/e` (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_lambert_w0(1.0, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  0.5671432904
  ```

- **Method:** Halley's method on `w exp(w) = x`, or on `w + ln w = ln x` for `x > 3`; near `x = -1/e` a series in `u = 1 + W`.

### `lambert_wm1`

- **In plain words:** Gives the Lambert W function of branch -1: the solution `w <= -1` of `w exp(w) = x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  m
  1
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  m
  1
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite, from `-1/e` up to but not including 0. | a real number, no unit, finite, from `-1/e` up to but not including 0 |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `W-1(x)`, no unit. It falls from -1 at `x = -1/e` to minus infinity at `x = 0`.
- **Errors:** `x` is not finite, below `-1/e` or above 0 (invalid input). `x` is 0 (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Halley's method on `w + ln(-w) = ln(-x)`; near `x = -1/e` a series in `u = 1 + W`.

### `wright_omega`

- **In plain words:** Gives the Wright omega function `omega(x) = W0(exp(x))`, with no overflow of `exp(x)`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  w
  r
  i
  g
  h
  t
  _
  o
  m
  e
  g
  a
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  w
  r
  i
  g
  h
  t
  _
  o
  m
  e
  g
  a
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite. | a real number, no unit, finite |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The positive value `omega(x)`. It solves `omega + ln omega = x`. It is 0 for `x` below about -745.
- **Errors:** `x` is not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Halley's method on `w + ln w = x` for `x > 1`; else Newton's method on `w = exp(x - w)` with a double-double `x - w`.

### `lambert_w0_prime`

- **In plain words:** Gives the slope `W0'(x) = 1 / (exp(W) (1 + W))` of branch 0.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  0
  _
  p
  r
  i
  m
  e
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  0
  _
  p
  r
  i
  m
  e
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite, at least `-1/e`. | a real number, no unit, finite, at least `-1/e` |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The slope, no unit. It is 1 at `x = 0`.
- **Errors:** `x` is not finite or below `-1/e` (invalid input). `x` is `-1/e` (no value: the slope is infinite). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The same solver as [lambert_w0](#lambert_w0); near `-1/e` the slope is formed from `u = 1 + W`, not from the rounded `W`.

### `lambert_wm1_prime`

- **In plain words:** Gives the slope `W-1'(x) = 1 / (exp(W) (1 + W))` of branch -1.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  m
  1
  _
  p
  r
  i
  m
  e
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  m
  1
  _
  p
  r
  i
  m
  e
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite, from `-1/e` up to but not including 0. | a real number, no unit, finite, from `-1/e` up to but not including 0 |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The slope, no unit. It is negative.
- **Errors:** `x` is not finite, below `-1/e` or above 0 (invalid input). `x` is `-1/e` or 0, or the slope is larger than the biggest number of the type (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The same solver as [lambert_wm1](#lambert_wm1).

### `wright_omega_prime`

- **In plain words:** Gives the slope `omega'(x) = omega / (1 + omega)` of the Wright omega function.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  w
  r
  i
  g
  h
  t
  _
  o
  m
  e
  g
  a
  _
  p
  r
  i
  m
  e
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  w
  r
  i
  g
  h
  t
  _
  o
  m
  e
  g
  a
  _
  p
  r
  i
  m
  e
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite. | a real number, no unit, finite |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The slope, between 0 and 1.
- **Errors:** `x` is not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Computed from [wright_omega](#wright_omega).

### `lambert_w0_branch`

- **In plain words:** Gives `W0(p - 1/e)` for the distance `p` from the branch point `-1/e`: all digits are kept for very small `p`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  0
  _
  b
  r
  a
  n
  c
  h
  (
  d
  o
  u
  b
  l
  e
   
  p
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  0
  _
  b
  r
  a
  n
  c
  h
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  p
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` | none | a real number, no unit, finite, at least 0. It is `x + 1/e`. | a real number, no unit, finite, at least 0. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `W0(p - 1/e)`. At `p = 0` it is -1.
- **Errors:** `p` is not finite or negative (invalid input, named `p`). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A series in `u = 1 + W` for `p < 0.3`, else [lambert_w0](#lambert_w0).

### `lambert_wm1_branch`

- **In plain words:** Gives `W-1(p - 1/e)` for the distance `p` from the branch point `-1/e`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  m
  1
  _
  b
  r
  a
  n
  c
  h
  (
  d
  o
  u
  b
  l
  e
   
  p
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  m
  1
  _
  b
  r
  a
  n
  c
  h
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  p
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` | none | a real number, no unit, finite, from 0 up to `1/e` (that is `x <= 0`). | a real number, no unit, finite, from 0 up to `1/e` (that is `x <= 0`) |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `W-1(p - 1/e)`. At `p = 0` it is -1.
- **Errors:** `p` is not finite, negative or above `1/e` (invalid input, named `p`). `p = 1/e` is the pole at `x = 0` (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A series in `u = 1 + W` for `p < 0.1`, else [lambert_wm1](#lambert_wm1).

### `lambert_w0_prime_branch`

- **In plain words:** Gives the slope of branch 0 at `x = p - 1/e`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  0
  _
  p
  r
  i
  m
  e
  _
  b
  r
  a
  n
  c
  h
  (
  d
  o
  u
  b
  l
  e
   
  p
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  0
  _
  p
  r
  i
  m
  e
  _
  b
  r
  a
  n
  c
  h
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  p
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` | none | a real number, no unit, finite, at least 0. | a real number, no unit, finite, at least 0 |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The slope, no unit.
- **Errors:** `p` is not finite or negative (invalid input). `p` is 0 (no value: the slope is infinite). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** From `u = 1 + W`: `1 / (exp(W) u)`.

### `lambert_wm1_prime_branch`

- **In plain words:** Gives the slope of branch -1 at `x = p - 1/e`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  m
  1
  _
  p
  r
  i
  m
  e
  _
  b
  r
  a
  n
  c
  h
  (
  d
  o
  u
  b
  l
  e
   
  p
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  m
  1
  _
  p
  r
  i
  m
  e
  _
  b
  r
  a
  n
  c
  h
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  p
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` | none | a real number, no unit, finite, from 0 up to `1/e`. | a real number, no unit, finite, from 0 up to `1/e` |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The slope, no unit. It is negative.
- **Errors:** `p` is not finite, negative or above `1/e` (invalid input). `p` is 0 or `1/e`, or the slope overflows (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** From `u = 1 + W`: `1 / (exp(W) u)`.

### `lambert_w0_u`

- **In plain words:** Gives `W0(x)` for a measured `x` (a value and a standard deviation) with the standard deviation of the result.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  0
  _
  u
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  0
  _
  u
  _
  f
  3
  2
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
  _
  f
  3
  2
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `rm_measured` | see Meaning | a measured real number (value and standard deviation), the value at least `-1/e`. | a measured real number (value and standard deviation), the value at least `-1/e` |
  | `out` | `rm_measured_out *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The same value as [lambert_w0](#lambert_w0) and the standard deviation `|W0'(x)| * std_dev`.
- **Errors:** The plain errors of `lambert_w0`. The slope is infinite at `-1/e` (unavailable). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** First-order propagation with the exact slope.

### `lambert_wm1_u`

- **In plain words:** Gives `W-1(x)` for a measured `x` with the standard deviation of the result.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  m
  1
  _
  u
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  l
  a
  m
  b
  e
  r
  t
  _
  w
  m
  1
  _
  u
  _
  f
  3
  2
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
  _
  f
  3
  2
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `rm_measured` | see Meaning | a measured real number, the value in `[-1/e, 0)`. | See Meaning. |
  | `out` | `rm_measured_out *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The same value as [lambert_wm1](#lambert_wm1) and the standard deviation `|W-1'(x)| * std_dev`.
- **Errors:** The plain errors of `lambert_wm1`. The slope is infinite at `-1/e` (unavailable). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** First-order propagation with the exact slope.

### `wright_omega_u`

- **In plain words:** Gives `omega(x)` for a measured `x` with the standard deviation of the result.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  w
  r
  i
  g
  h
  t
  _
  o
  m
  e
  g
  a
  _
  u
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  w
  r
  i
  g
  h
  t
  _
  o
  m
  e
  g
  a
  _
  u
  _
  f
  3
  2
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
  _
  f
  3
  2
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `rm_measured` | see Meaning | a measured real number, finite. | a measured real number, finite |
  | `out` | `rm_measured_out *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The same value as [wright_omega](#wright_omega) and the standard deviation `omega / (1 + omega) * std_dev`.
- **Errors:** The plain errors of `wright_omega`. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** First-order propagation with the exact slope.

### `faddeeva_w`

- **In plain words:** Gives the Faddeeva function `w(z) = exp(-z^2) erfc(-i z)` for a complex `z = re + i im`.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  a
  d
  d
  e
  e
  v
  a
  _
  w
  (
  d
  o
  u
  b
  l
  e
   
  r
  e
  ,
   
  d
  o
  u
  b
  l
  e
   
  i
  m
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  a
  d
  d
  e
  e
  v
  a
  _
  w
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  r
  e
  ,
   
  f
  l
  o
  a
  t
   
  i
  m
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` | none | the real and imaginary part of `z`, no unit, finite. | the real and imaginary part of `z`, no unit, finite |
  | `im` | `double` | none | the real and imaginary part of `z`, no unit, finite. | the real and imaginary part of `z`, no unit, finite |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The pair `(Re w, Im w)`, no unit. `w(0) = 1`, and `w(-conj(z)) = conj(w(z))`.
- **Errors:** `re` or `im` is not finite (invalid input), or `exp(-z^2)` is above the largest finite value (no value; about `im^2 - re^2 > 709`). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[2];
  int32_t code = rm_special_faddeeva_w(0.5, 0.5, out, NULL);
  if (code == 0) for (int i = 0; i < 2; i++) printf("%.10g\n", out[i]);
  ```

  Output:

  ```text
  0.5331567079
  0.2304882314
  ```

- **Method:** For `im > 0` the trapezoidal rule with step 0.3 and the pole correction near the real axis; the Laplace continued fraction for `im >= 1` and `|z| >= 5`; `w(z) = 2 exp(-z^2) - w(-z)` for `im < 0`; `exp(-x^2) + 2 i dawson(x) / sqrt(pi)` on the real axis.

### `erf_complex`

- **In plain words:** Gives the error function `erf(z)` for a complex `z`.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  f
  _
  c
  o
  m
  p
  l
  e
  x
  (
  d
  o
  u
  b
  l
  e
   
  r
  e
  ,
   
  d
  o
  u
  b
  l
  e
   
  i
  m
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  f
  _
  c
  o
  m
  p
  l
  e
  x
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  r
  e
  ,
   
  f
  l
  o
  a
  t
   
  i
  m
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` | none | the real and imaginary part of `z`, no unit, finite. | the real and imaginary part of `z`, no unit, finite |
  | `im` | `double` | none | the real and imaginary part of `z`, no unit, finite. | the real and imaginary part of `z`, no unit, finite |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The pair `(Re, Im)`, no unit. `erf(-z) = -erf(z)`.
- **Errors:** `re` or `im` is not finite (invalid input), or `exp(-z^2)` is above the largest finite value (no value; about `im^2 - re^2 > 709`). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The Maclaurin series for `|z| < 1`, else `1 - exp(-z^2) w(i z)` for `re >= 0` and the odd symmetry for `re < 0`.

### `erfc_complex`

- **In plain words:** Gives the complementary error function `erfc(z) = 1 - erf(z)` for a complex `z`.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  f
  c
  _
  c
  o
  m
  p
  l
  e
  x
  (
  d
  o
  u
  b
  l
  e
   
  r
  e
  ,
   
  d
  o
  u
  b
  l
  e
   
  i
  m
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  f
  c
  _
  c
  o
  m
  p
  l
  e
  x
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  r
  e
  ,
   
  f
  l
  o
  a
  t
   
  i
  m
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` | none | the real and imaginary part of `z`, no unit, finite. | the real and imaginary part of `z`, no unit, finite |
  | `im` | `double` | none | the real and imaginary part of `z`, no unit, finite. | the real and imaginary part of `z`, no unit, finite |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The pair `(Re, Im)`, no unit.
- **Errors:** `re` or `im` is not finite (invalid input), or `exp(-z^2)` is above the largest finite value (no value; about `im^2 - re^2 > 709`). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** `exp(-z^2) w(i z)` for `re >= 0` and `|z| >= 1`, which keeps the relative accuracy where `erfc` is small; `2 - erfc(-z)` for `re < 0`.

### `erfi_complex`

- **In plain words:** Gives the imaginary error function `erfi(z) = -i erf(i z)` for a complex `z`.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  f
  i
  _
  c
  o
  m
  p
  l
  e
  x
  (
  d
  o
  u
  b
  l
  e
   
  r
  e
  ,
   
  d
  o
  u
  b
  l
  e
   
  i
  m
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  f
  i
  _
  c
  o
  m
  p
  l
  e
  x
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  r
  e
  ,
   
  f
  l
  o
  a
  t
   
  i
  m
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` | none | the real and imaginary part of `z`, no unit, finite. | the real and imaginary part of `z`, no unit, finite |
  | `im` | `double` | none | the real and imaginary part of `z`, no unit, finite. | the real and imaginary part of `z`, no unit, finite |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The pair `(Re, Im)`, no unit. `erfi(-z) = -erfi(z)`.
- **Errors:** `re` or `im` is not finite (invalid input), or `exp(-z^2)` is above the largest finite value (no value; about `im^2 - re^2 > 709`). The overflow rule is the one of `erf(i z)`. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** `-i erf(i z)` with the method of [erf_complex](#erf_complex).

### `voigt_profile`

- **In plain words:** Gives the Voigt line profile `V(x; sigma, gamma)`: a Gaussian of standard deviation `sigma` convolved with a Lorentz profile of half width `gamma`, with area 1.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  v
  o
  i
  g
  t
  _
  p
  r
  o
  f
  i
  l
  e
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  s
  i
  g
  m
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  g
  a
  m
  m
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  v
  o
  i
  g
  t
  _
  p
  r
  o
  f
  i
  l
  e
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  s
  i
  g
  m
  a
  ,
   
  f
  l
  o
  a
  t
   
  g
  a
  m
  m
  a
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | see Meaning | the distance from the line centre, finite. | the distance from the line centre, finite |
  | `sigma` | `double` | see Meaning | the Gaussian standard deviation, at least 0, finite. | the Gaussian standard deviation, at least 0, finite |
  | `gamma` | `double` | see Meaning | the Lorentz half width at half maximum, at least 0, finite. | the Lorentz half width at half maximum, at least 0, finite |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `V` in the inverse of the unit of `x`. At `sigma = 0` it is `gamma / (pi (x^2 + gamma^2))`; at `gamma = 0` it is the Gaussian density.
- **Errors:** `x` is not finite, or `sigma` or `gamma` is negative or not finite (invalid input), or `sigma` and `gamma` are both 0 (no value: a delta function). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_voigt_profile(0.5, 1.0, 0.5, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  0.2563640941
  ```

- **Method:** `V = Re w((x + i gamma) / (sigma sqrt 2)) / (sigma sqrt(2 pi))` with [faddeeva_w](#faddeeva_w); the Lorentz formula for `sigma = 0` and for `|z| >= 1e9`.

### `voigt_profile_dx`

- **In plain words:** Gives the derivative of the Voigt profile with respect to `x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  v
  o
  i
  g
  t
  _
  p
  r
  o
  f
  i
  l
  e
  _
  d
  x
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  s
  i
  g
  m
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  g
  a
  m
  m
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  v
  o
  i
  g
  t
  _
  p
  r
  o
  f
  i
  l
  e
  _
  d
  x
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  s
  i
  g
  m
  a
  ,
   
  f
  l
  o
  a
  t
   
  g
  a
  m
  m
  a
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | see Meaning | the distance from the line centre, finite. | the distance from the line centre, finite |
  | `sigma` | `double` | see Meaning | the Gaussian standard deviation, at least 0, finite. | the Gaussian standard deviation, at least 0, finite |
  | `gamma` | `double` | see Meaning | the Lorentz half width at half maximum, at least 0, finite. | the Lorentz half width at half maximum, at least 0, finite |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The derivative, in the unit of `V` divided by the unit of `x`. At `sigma = 0` the profile is even in `sigma`, so its derivative in `sigma` is 0; at `gamma = 0` the derivative in `gamma` is one-sided.
- **Errors:** `x` is not finite, or `sigma` or `gamma` is negative or not finite (invalid input), or `sigma` and `gamma` are both 0 (no value: a delta function). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** From `w'(z) = -2 z w(z) + 2 i / sqrt(pi)`; far from the origin the derivative of the continued fraction, or of the asymptotic series near the real axis, so that no digits cancel.

### `voigt_profile_dsigma`

- **In plain words:** Gives the derivative of the Voigt profile with respect to `sigma`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  v
  o
  i
  g
  t
  _
  p
  r
  o
  f
  i
  l
  e
  _
  d
  s
  i
  g
  m
  a
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  s
  i
  g
  m
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  g
  a
  m
  m
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  v
  o
  i
  g
  t
  _
  p
  r
  o
  f
  i
  l
  e
  _
  d
  s
  i
  g
  m
  a
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  s
  i
  g
  m
  a
  ,
   
  f
  l
  o
  a
  t
   
  g
  a
  m
  m
  a
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | see Meaning | the distance from the line centre, finite. | the distance from the line centre, finite |
  | `sigma` | `double` | see Meaning | the Gaussian standard deviation, at least 0, finite. | the Gaussian standard deviation, at least 0, finite |
  | `gamma` | `double` | see Meaning | the Lorentz half width at half maximum, at least 0, finite. | the Lorentz half width at half maximum, at least 0, finite |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The derivative, in the unit of `V` divided by the unit of `sigma`. At `sigma = 0` the profile is even in `sigma`, so its derivative in `sigma` is 0; at `gamma = 0` the derivative in `gamma` is one-sided.
- **Errors:** `x` is not finite, or `sigma` or `gamma` is negative or not finite (invalid input), or `sigma` and `gamma` are both 0 (no value: a delta function). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** From `w'(z) = -2 z w(z) + 2 i / sqrt(pi)`; far from the origin the derivative of the continued fraction, or of the asymptotic series near the real axis, so that no digits cancel.

### `voigt_profile_dgamma`

- **In plain words:** Gives the derivative of the Voigt profile with respect to `gamma`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  v
  o
  i
  g
  t
  _
  p
  r
  o
  f
  i
  l
  e
  _
  d
  g
  a
  m
  m
  a
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  s
  i
  g
  m
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  g
  a
  m
  m
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  v
  o
  i
  g
  t
  _
  p
  r
  o
  f
  i
  l
  e
  _
  d
  g
  a
  m
  m
  a
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  s
  i
  g
  m
  a
  ,
   
  f
  l
  o
  a
  t
   
  g
  a
  m
  m
  a
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | see Meaning | the distance from the line centre, finite. | the distance from the line centre, finite |
  | `sigma` | `double` | see Meaning | the Gaussian standard deviation, at least 0, finite. | the Gaussian standard deviation, at least 0, finite |
  | `gamma` | `double` | see Meaning | the Lorentz half width at half maximum, at least 0, finite. | the Lorentz half width at half maximum, at least 0, finite |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The derivative, in the unit of `V` divided by the unit of `gamma`. At `sigma = 0` the profile is even in `sigma`, so its derivative in `sigma` is 0; at `gamma = 0` the derivative in `gamma` is one-sided.
- **Errors:** `x` is not finite, or `sigma` or `gamma` is negative or not finite (invalid input), or `sigma` and `gamma` are both 0 (no value: a delta function). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** From `w'(z) = -2 z w(z) + 2 i / sqrt(pi)`; far from the origin the derivative of the continued fraction, or of the asymptotic series near the real axis, so that no digits cancel.

### `voigt_profile_u`

- **In plain words:** Gives the Voigt profile for measured inputs, with its standard deviation.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  v
  o
  i
  g
  t
  _
  p
  r
  o
  f
  i
  l
  e
  _
  u
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  s
  i
  g
  m
  a
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
   
  g
  a
  m
  m
  a
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  v
  o
  i
  g
  t
  _
  p
  r
  o
  f
  i
  l
  e
  _
  u
  _
  f
  3
  2
  (
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  x
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  s
  i
  g
  m
  a
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  f
  3
  2
   
  g
  a
  m
  m
  a
  ,
   
  r
  m
  _
  m
  e
  a
  s
  u
  r
  e
  d
  _
  o
  u
  t
  _
  f
  3
  2
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `rm_measured` | see Meaning | measured numbers (a value and a standard deviation), not correlated. | measured numbers (a value and a standard deviation), not correlated |
  | `sigma` | `rm_measured` | see Meaning | measured numbers (a value and a standard deviation), not correlated. | measured numbers (a value and a standard deviation), not correlated |
  | `gamma` | `rm_measured` | see Meaning | measured numbers (a value and a standard deviation), not correlated. | measured numbers (a value and a standard deviation), not correlated |
  | `out` | `rm_measured_out *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value of [voigt_profile](#voigt_profile) and a standard deviation from the three derivatives.
- **Errors:** As [voigt_profile](#voigt_profile), a bad standard deviation, or a slope that is not finite. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** First-order propagation with the derivatives of the profile. The other new functions have no `_u` form: the complex-valued ones have no real standard deviation in this crate.

### `hyp2f1`

- **In plain words:** Gives the Gauss hypergeometric function `F(a, b; c; x)`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  2
  f
  1
  (
  d
  o
  u
  b
  l
  e
   
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  b
  ,
   
  d
  o
  u
  b
  l
  e
   
  c
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  2
  f
  1
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  a
  ,
   
  f
  l
  o
  a
  t
   
  b
  ,
   
  f
  l
  o
  a
  t
   
  c
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` | none | real numbers, no unit, finite; `c` is not within 1e-9 of `0, -1, -2, ...`. | real numbers, no unit, finite; `c` is not within 1e-9 of `0, -1, -2, ...` |
  | `b` | `double` | none | real numbers, no unit, finite; `c` is not within 1e-9 of `0, -1, -2, ...`. | real numbers, no unit, finite; `c` is not within 1e-9 of `0, -1, -2, ...` |
  | `c` | `double` | none | real numbers, no unit, finite; `c` is not within 1e-9 of `0, -1, -2, ...`. | real numbers, no unit, finite; `c` is not within 1e-9 of `0, -1, -2, ...` |
  | `x` | `double` | none | real numbers, no unit, finite; `c` is not within 1e-9 of `0, -1, -2, ...`. | real numbers, no unit, finite; `c` is not within 1e-9 of `0, -1, -2, ...` |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `F(a, b; c; x)`, no unit. `F(a, b; c; 0) = 1`.
- **Errors:** an argument is not finite, or `c` is within 1e-9 of `0, -1, -2, ...` (invalid input); or no method gives the tolerance, for example for `x` above 0.9 or below -1, when `c - a - b` is a whole number and the direct series is too slow (the limit form is not done), or for large `a` and `b` of opposite sign near `x = 0.9` (no value, "not supported"). When `a` or `b` is a whole number `<= 0`, the sum is finite and is done for every `x`. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_hyp2f1(1.0, 2.0, 3.0, 0.5, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  1.545177444
  ```

- **Method:** The series, with the terms made by their ratio and summed in double-double arithmetic. For `-1 <= x < 0` the transformation `x -> x/(x - 1)` is used, and for `0.3 <= x <= 0.9` the transformation with `1 - x` (two terms with gamma functions); both were confirmed with the generator, source not read. The method with the smallest bound of lost digits is taken; a bound above 1e-15 (direct) or 2e-14 (transformation) gives "not supported".

### `hyp2f1_regularized`

- **In plain words:** Gives the regularized Gauss hypergeometric function `F(a, b; c; x) / Gamma(c)`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  2
  f
  1
  _
  r
  e
  g
  u
  l
  a
  r
  i
  z
  e
  d
  (
  d
  o
  u
  b
  l
  e
   
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  b
  ,
   
  d
  o
  u
  b
  l
  e
   
  c
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  y
  p
  2
  f
  1
  _
  r
  e
  g
  u
  l
  a
  r
  i
  z
  e
  d
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  a
  ,
   
  f
  l
  o
  a
  t
   
  b
  ,
   
  f
  l
  o
  a
  t
   
  c
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` | see Meaning | as for [hyp2f1](#hyp2f1). | See Meaning. |
  | `b` | `double` | see Meaning | as for [hyp2f1](#hyp2f1). | See Meaning. |
  | `c` | `double` | see Meaning | as for [hyp2f1](#hyp2f1). | See Meaning. |
  | `x` | `double` | see Meaning | as for [hyp2f1](#hyp2f1). | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `F(a, b; c; x) / Gamma(c)`, no unit.
- **Errors:** as [hyp2f1](#hyp2f1); in this stage `c` at `0, -1, -2, ...` is also an invalid input, and `Gamma(c)` with no finite value gives "not supported". The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** [hyp2f1](#hyp2f1) divided by [gamma](#gamma) of `c`.

### `bessel_j_zero`

- **In plain words:** Gives the k-th positive zero of the Bessel function J of order `n`. Use it for the vibration modes of a round membrane.

- **Call:** 

  ```c
  [
  "
  /
  *
   
  z
  e
  r
  o
  s
   
  o
  f
   
  J
  _
  n
  ,
   
  Y
  _
  n
   
  a
  n
  d
   
  J
  _
  n
  '
   
  (
  n
   
  <
  =
   
  1
  0
  0
  ,
   
  1
   
  <
  =
   
  k
   
  <
  =
   
  1
  0
  0
  0
  ,
   
  e
  l
  s
  e
   
  n
  o
  t
   
  s
  u
  p
  p
  o
  r
  t
  e
  d
  )
   
  *
  /
  "
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  _
  z
  e
  r
  o
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  u
  i
  n
  t
  3
  2
  _
  t
   
  k
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  _
  z
  e
  r
  o
  _
  f
  3
  2
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  u
  i
  n
  t
  3
  2
  _
  t
   
  k
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | see Meaning | the order, a whole number from 0 to 100. | the order, a whole number from 0 to 100. |
  | `k` | `uint32_t` | see Meaning | the index of the zero, from 1 to 1000. | the index of the zero, from 1 to 1000. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). A real number, no unit (the zero, as the argument `x` of the Bessel function).
- **Errors:** `n` is above 100, `k` is 0 or above 1000 (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_bessel_j_zero(0, 1, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  2.404825558
  ```

- **Method:** The first zero comes from a table; the next zeros are bracketed by the sign change of the function and refined by Newton steps kept inside the bracket. See `docs/expansion/bessel-zeros-rs.md`.

### `bessel_y_zero`

- **In plain words:** Gives the k-th positive zero of the Bessel function Y of order `n`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  _
  z
  e
  r
  o
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  u
  i
  n
  t
  3
  2
  _
  t
   
  k
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  _
  z
  e
  r
  o
  _
  f
  3
  2
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  u
  i
  n
  t
  3
  2
  _
  t
   
  k
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | see Meaning | the order, a whole number from 0 to 100. | the order, a whole number from 0 to 100. |
  | `k` | `uint32_t` | see Meaning | the index of the zero, from 1 to 1000. | the index of the zero, from 1 to 1000. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). A real number, no unit (the zero, as the argument `x` of the Bessel function).
- **Errors:** `n` is above 100, `k` is 0 or above 1000 (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The first zero comes from a table; the next zeros are bracketed by the sign change of the function and refined by Newton steps kept inside the bracket. See `docs/expansion/bessel-zeros-rs.md`.

### `bessel_j_prime_zero`

- **In plain words:** Gives the k-th positive zero of the derivative of J of order `n`. Use it for the cut-off of the TE modes of a round waveguide.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  _
  p
  r
  i
  m
  e
  _
  z
  e
  r
  o
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  u
  i
  n
  t
  3
  2
  _
  t
   
  k
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  _
  p
  r
  i
  m
  e
  _
  z
  e
  r
  o
  _
  f
  3
  2
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  u
  i
  n
  t
  3
  2
  _
  t
   
  k
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | see Meaning | the order, a whole number from 0 to 100. | the order, a whole number from 0 to 100. |
  | `k` | `uint32_t` | see Meaning | the index of the zero, from 1 to 1000. | the index of the zero, from 1 to 1000. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). A real number, no unit (the zero, as the argument `x` of the Bessel function).
- **Errors:** `n` is above 100, `k` is 0 or above 1000 (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The first zero comes from a table; the next zeros are bracketed by the sign change of the function and refined by Newton steps kept inside the bracket. See `docs/expansion/bessel-zeros-rs.md`.

### `bessel_j_zeros`

- **In plain words:** Fills a slice with the first zeros of J of order `n`, in one pass.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  _
  z
  e
  r
  o
  s
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  _
  z
  e
  r
  o
  s
  _
  f
  3
  2
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  u
  i
  n
  t
  6
  4
  _
  t
   
  l
  e
  n
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | see Meaning | the order, a whole number from 0 to 100. | the order, a whole number from 0 to 100. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `len` | `uint64_t` | see Meaning | A number of the call. | See Meaning. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). Nothing; the slice `out` holds the first zeros in rising order.
- **Errors:** `n` is above 100, `k` is 0 or above 1000, or `out` has more than 1000 places (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[4];
  int32_t code = rm_special_bessel_j_zeros(0, out, 4, NULL);
  if (code == 0) for (int i = 0; i < 4; i++) printf("%.10g\n", out[i]);
  ```

  Output:

  ```text
  2.404825558
  5.52007811
  8.653727913
  11.79153444
  ```

- **Method:** The first zero comes from a table; the next zeros are bracketed by the sign change of the function and refined by Newton steps kept inside the bracket. See `docs/expansion/bessel-zeros-rs.md`.

### `bessel_i_nu`

- **In plain words:** Gives the modified Bessel function I of real order `nu`. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  _
  n
  u
  (
  d
  o
  u
  b
  l
  e
   
  n
  u
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  _
  n
  u
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  n
  u
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `double` | none | the order, a real number, no unit, `/nu/ <= 200`. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, from 0 to 100000. | a real number, no unit, from 0 to 100000. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). I_nu(x); for the pair, a tuple of two numbers.
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Trapezoid rule for K and the recurrence in the order; series or continued fraction with the Wronskian for I. See `docs/expansion/bessel-real-order-rs.md`.

### `bessel_j_nu`

- **In plain words:** Gives the Bessel function J of real order `nu`. Use it for heat conduction in wedges and Airy-type solutions.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  B
  e
  s
  s
  e
  l
   
  f
  u
  n
  c
  t
  i
  o
  n
  s
   
  o
  f
   
  r
  e
  a
  l
   
  o
  r
  d
  e
  r
  ;
   
  n
  u
   
  a
  n
  d
   
  x
   
  a
  r
  e
   
  d
  i
  m
  e
  n
  s
  i
  o
  n
  l
  e
  s
  s
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  _
  n
  u
  (
  d
  o
  u
  b
  l
  e
   
  n
  u
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  _
  n
  u
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  n
  u
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `double` | none | the order, a real number, no unit, `/nu/ <= 200`. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, from 0 to 100000. | a real number, no unit, from 0 to 100000. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). J_nu(x). At `x = 0`: 1 for `nu = 0`, 0 for `nu > 0`.
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported". The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_bessel_j_nu(0.5, 1.0, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  0.6713967071
  ```

- **Method:** Whole `nu`: the integer functions. Other `nu`: the power series of J (DLMF 10.2.2) and, for Y, the formula DLMF 10.2.3. See `docs/expansion/bessel-real-order-rs.md`.

### `bessel_y_nu`

- **In plain words:** Gives the Bessel function Y of real order `nu`; it gives `-infinity` at `x = 0` for `nu >= 0`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  _
  n
  u
  (
  d
  o
  u
  b
  l
  e
   
  n
  u
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  y
  _
  n
  u
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  n
  u
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `double` | none | the order, a real number, no unit, `/nu/ <= 200`. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, from 0 to 100000. | a real number, no unit, from 0 to 100000. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). Y_nu(x).
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported". The result outside the range of `f64` (small `x`, large `nu`) is an error, as for `bessel_yn`. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Whole `nu`: the integer functions. Other `nu`: the power series of J (DLMF 10.2.2) and, for Y, the formula DLMF 10.2.3. See `docs/expansion/bessel-real-order-rs.md`.

### `bessel_jy_nu`

- **In plain words:** Gives J and Y of real order `nu` in one call.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  o
  u
  t
  _
  a
   
  a
  n
  d
   
  o
  u
  t
  _
  b
   
  r
  e
  c
  e
  i
  v
  e
   
  t
  h
  e
   
  p
  a
  i
  r
   
  (
  J
  _
  n
  u
  ,
   
  Y
  _
  n
  u
  )
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  y
  _
  n
  u
  (
  d
  o
  u
  b
  l
  e
   
  n
  u
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  _
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  _
  b
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  /
  *
   
  o
  u
  t
  _
  a
   
  a
  n
  d
   
  o
  u
  t
  _
  b
   
  r
  e
  c
  e
  i
  v
  e
   
  t
  h
  e
   
  p
  a
  i
  r
   
  (
  J
  _
  n
  u
  ,
   
  Y
  _
  n
  u
  )
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  j
  y
  _
  n
  u
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  n
  u
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  _
  a
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  _
  b
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `double` | none | the order, a real number, no unit, `/nu/ <= 200`. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, from 0 to 100000. | a real number, no unit, from 0 to 100000. |
  | `out_a` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `out_b` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The pair `(J_nu(x), Y_nu(x))`.
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported". The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out_a, out_b;
  int32_t code = rm_special_bessel_jy_nu(0.5, 1.0, &out_a, &out_b, NULL);
  if (code == 0) printf("%.10g\n", out_a);
  if (code == 0) printf("%.10g\n", out_b);
  ```

  Output:

  ```text
  0.6713967071
  -0.431098868
  ```

- **Method:** Whole `nu`: the integer functions. Other `nu`: the power series of J (DLMF 10.2.2) and, for Y, the formula DLMF 10.2.3. See `docs/expansion/bessel-real-order-rs.md`.

### `bessel_k_nu`

- **In plain words:** Gives the modified Bessel function K of real order `nu`; it gives `+infinity` at `x = 0`. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  _
  n
  u
  (
  d
  o
  u
  b
  l
  e
   
  n
  u
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  _
  n
  u
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  n
  u
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `double` | none | the order, a real number, no unit, `/nu/ <= 200`. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, from 0 to 100000. | a real number, no unit, from 0 to 100000. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). K_nu(x); for the pair, a tuple of two numbers.
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Trapezoid rule for K and the recurrence in the order; series or continued fraction with the Wronskian for I. See `docs/expansion/bessel-real-order-rs.md`.

### `bessel_i_nu_scaled`

- **In plain words:** Gives `exp(-x)` times [bessel_i_nu](#bessel_i_nu); it does not overflow for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  _
  n
  u
  _
  s
  c
  a
  l
  e
  d
  (
  d
  o
  u
  b
  l
  e
   
  n
  u
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  _
  n
  u
  _
  s
  c
  a
  l
  e
  d
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  n
  u
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `double` | none | the order, a real number, no unit, `/nu/ <= 200`. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, from 0 to 100000. | a real number, no unit, from 0 to 100000. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). exp(-x) I_nu(x); for the pair, a tuple of two numbers.
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Trapezoid rule for K and the recurrence in the order; series or continued fraction with the Wronskian for I. See `docs/expansion/bessel-real-order-rs.md`.

### `bessel_k_nu_scaled`

- **In plain words:** Gives `exp(x)` times [bessel_k_nu](#bessel_k_nu); it does not fall to 0 for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  _
  n
  u
  _
  s
  c
  a
  l
  e
  d
  (
  d
  o
  u
  b
  l
  e
   
  n
  u
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  k
  _
  n
  u
  _
  s
  c
  a
  l
  e
  d
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  n
  u
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `double` | none | the order, a real number, no unit, `/nu/ <= 200`. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, from 0 to 100000. | a real number, no unit, from 0 to 100000. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). exp(x) K_nu(x); for the pair, a tuple of two numbers.
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Trapezoid rule for K and the recurrence in the order; series or continued fraction with the Wronskian for I. See `docs/expansion/bessel-real-order-rs.md`.

### `bessel_ik_nu`

- **In plain words:** Gives `I` and `K` of real order in one call. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  o
  u
  t
  _
  a
   
  a
  n
  d
   
  o
  u
  t
  _
  b
   
  r
  e
  c
  e
  i
  v
  e
   
  t
  h
  e
   
  p
  a
  i
  r
   
  (
  I
  _
  n
  u
  ,
   
  K
  _
  n
  u
  )
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  k
  _
  n
  u
  (
  d
  o
  u
  b
  l
  e
   
  n
  u
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  _
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  _
  b
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  /
  *
   
  o
  u
  t
  _
  a
   
  a
  n
  d
   
  o
  u
  t
  _
  b
   
  r
  e
  c
  e
  i
  v
  e
   
  t
  h
  e
   
  p
  a
  i
  r
   
  (
  I
  _
  n
  u
  ,
   
  K
  _
  n
  u
  )
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  e
  s
  s
  e
  l
  _
  i
  k
  _
  n
  u
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  n
  u
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  _
  a
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  _
  b
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `nu` | `double` | none | the order, a real number, no unit, `/nu/ <= 200`. | See Meaning. |
  | `x` | `double` | none | a real number, no unit, from 0 to 100000. | a real number, no unit, from 0 to 100000. |
  | `out_a` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `out_b` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). (I_nu(x), K_nu(x)); for the pair, a tuple of two numbers.
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Trapezoid rule for K and the recurrence in the order; series or continued fraction with the Wronskian for I. See `docs/expansion/bessel-real-order-rs.md`.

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
- **Measured forms:** `lambert_w0`, `lambert_wm1`, `wright_omega` and `voigt_profile` have `_u` and `_u_f32` calls in the optional uncertainty header (see "Numbers with an uncertainty"). They have no `_propagate` call. The other functions of this group (`faddeeva_w`, the complex error functions, the `_prime`, `_branch` and `voigt_profile_d*` forms) have no measured form in C.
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

- **In plain words:** Chance that a chi-square value with `k` degrees of freedom is at most `x`.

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

- **In plain words:** Chance that a chi-square value is above `x`: the p-value of a chi-square test.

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

- **In plain words:** The `x` where the chi-square chance of at most `x` is `p`.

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

- **In plain words:** The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value.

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

- **In plain words:** Chance that a gamma value is at most `x`.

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

- **In plain words:** Chance that a gamma value is above `x`.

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

- **In plain words:** The `x` where the gamma chance of at most `x` is `p`.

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

- **In plain words:** Chance of at most `k` events when `mean` events are expected.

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

- **In plain words:** Chance of more than `k` events when `mean` events are expected.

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

- **In plain words:** Chance that a Student t value is above `t`.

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

- **In plain words:** The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text).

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

- **In plain words:** Critical value of a two-sided Student t interval.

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

- **In plain words:** The `x` where the F chance of at most `x` is `p`.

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

- **In plain words:** The `x` where the F chance of more than `x` is `q` (an F critical value).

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

- **In plain words:** Chance of more than `k` successes in `n` trials.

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

- **In plain words:** Chance of at most `k` failures before the `r`-th success.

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

### `polylog`

- **In plain words:** Gives the polylogarithm `Li_s(x)` of real order `s` for real `x` up to 1.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  p
  o
  l
  y
  l
  o
  g
  (
  d
  o
  u
  b
  l
  e
   
  s
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  p
  o
  l
  y
  l
  o
  g
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  s
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `double` | none | the order, a real number, no unit, finite (guaranteed from -10 to 30). | the order, a real number, no unit, finite (guaranteed from -10 to 30) |
  | `x` | `double` | none | a real number, no unit, finite, at most 1 (at 1 the order must be above 1). | a real number, no unit, finite, at most 1 (at 1 the order must be above 1) |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `Li_s(x)`, no unit. `Li_s(1)` is `zeta(s)`.
- **Errors:** `s` or `x` is not finite, `x > 1` (the value is complex), or `x = 1` with `s <= 1` (invalid input). The text "not supported" (no value) means that no method reaches 1e-13 there: non-whole `s < 0` with `x < -1`, and non-whole `s` within 0.01 of a whole number for `1/2 < x < 1`. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_polylog(2.0, 0.5, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  0.5822405265
  ```

- **Method:** Series for `|x| <= 1/2`; closed forms for whole `s <= 1`; `dilog` for `s = 2`; an expansion in `ln x` with `zeta` for `1/2 < x < 1`; the Fermi-Dirac integral for `x < -1/2`.

### `fermi_dirac`

- **In plain words:** Gives the Fermi-Dirac integral `F_s(x)` of order `s`: the integral of `t^s / (e^(t-x) + 1)` from 0 to infinity, divided by `Gamma(s+1)`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  e
  r
  m
  i
  _
  d
  i
  r
  a
  c
  (
  d
  o
  u
  b
  l
  e
   
  s
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  e
  r
  m
  i
  _
  d
  i
  r
  a
  c
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  s
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `double` | none | the order, a real number, no unit, above -1 (guaranteed up to 30). | See Meaning. |
  | `x` | `double` | none | a real number, no unit, finite: the chemical potential in units of `kT` (guaranteed from -700 to 100000). | a real number, no unit, finite: the chemical potential in units of `kT` (guaranteed from -700 to 100000) |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `F_s(x)`, no unit. For `x` far below 0 it is `e^x`; for large `x` it is about `x^(s+1) / Gamma(s+2)`.
- **Errors:** `s` or `x` is not finite, or `s <= -1` (invalid input). The result is above the largest number (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Series for `x <= -ln 2`; otherwise a fixed tanh-sinh quadrature of the integral, split at the knee `t = x`.

### `fermi_dirac_minus_half`

- **In plain words:** Gives the Fermi-Dirac integral of order -1/2, with the factor `1/Gamma(1/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  e
  r
  m
  i
  _
  d
  i
  r
  a
  c
  _
  m
  i
  n
  u
  s
  _
  h
  a
  l
  f
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  e
  r
  m
  i
  _
  d
  i
  r
  a
  c
  _
  m
  i
  n
  u
  s
  _
  h
  a
  l
  f
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite (guaranteed from -700 to 100000). | a real number, no unit, finite (guaranteed from -700 to 100000) |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `F_(-1/2)(x)`, no unit.
- **Errors:** `x` is not finite (invalid input). The result is above the largest number (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The same as [fermi_dirac](#fermi_dirac) with the fixed order.

### `fermi_dirac_half`

- **In plain words:** Gives the Fermi-Dirac integral of order 1/2, with the factor `1/Gamma(3/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  e
  r
  m
  i
  _
  d
  i
  r
  a
  c
  _
  h
  a
  l
  f
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  e
  r
  m
  i
  _
  d
  i
  r
  a
  c
  _
  h
  a
  l
  f
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite (guaranteed from -700 to 100000). | a real number, no unit, finite (guaranteed from -700 to 100000) |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `F_(1/2)(x)`, no unit.
- **Errors:** `x` is not finite (invalid input). The result is above the largest number (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The same as [fermi_dirac](#fermi_dirac) with the fixed order.

### `fermi_dirac_three_halves`

- **In plain words:** Gives the Fermi-Dirac integral of order 3/2, with the factor `1/Gamma(5/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  e
  r
  m
  i
  _
  d
  i
  r
  a
  c
  _
  t
  h
  r
  e
  e
  _
  h
  a
  l
  v
  e
  s
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  e
  r
  m
  i
  _
  d
  i
  r
  a
  c
  _
  t
  h
  r
  e
  e
  _
  h
  a
  l
  v
  e
  s
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit, finite (guaranteed from -700 to 100000). | a real number, no unit, finite (guaranteed from -700 to 100000) |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `F_(3/2)(x)`, no unit.
- **Errors:** `x` is not finite (invalid input). The result is above the largest number (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The same as [fermi_dirac](#fermi_dirac) with the fixed order.

### `bose_einstein`

- **In plain words:** Gives the Bose-Einstein integral `G_s(x)` of order `s`: the integral of `t^s / (e^(t-x) - 1)` from 0 to infinity, divided by `Gamma(s+1)`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  o
  s
  e
  _
  e
  i
  n
  s
  t
  e
  i
  n
  (
  d
  o
  u
  b
  l
  e
   
  s
  ,
   
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  b
  o
  s
  e
  _
  e
  i
  n
  s
  t
  e
  i
  n
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  s
  ,
   
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `double` | none | the order, a real number, no unit, above -1 (above 0 when `x = 0`). | See Meaning. |
  | `x` | `double` | none | a real number, no unit, at most 0. | a real number, no unit, at most 0 |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The value `G_s(x)`, no unit. `G_s(0)` is `zeta(s+1)`.
- **Errors:** `s` or `x` is not finite, `s <= -1`, `x > 0`, or `x = 0` with `s <= 0` (invalid input). The text "not supported" (no value) means a non-whole `s + 1` within 0.01 of a whole number for `-ln 2 < x < 0`. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** Series for `x <= -ln 2`; otherwise the expansion in `x` with `zeta` and `Gamma`.

### `fresnel_c`

- **In plain words:** Gives the Fresnel cosine integral C(x), the integral of cos(pi t squared / 2) from 0 to x. Use it for diffraction, antenna work and transition curves (clothoids) of roads and rails.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  F
  r
  e
  s
  n
  e
  l
   
  i
  n
  t
  e
  g
  r
  a
  l
  s
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  r
  e
  s
  n
  e
  l
  _
  c
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  r
  e
  s
  n
  e
  l
  _
  c
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite. | It must be finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). It is odd, and it goes to 1/2 for large `x`.
- **Errors:** `x` is not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_fresnel_c(1.0, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  0.7798934004
  ```

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `fresnel_s`

- **In plain words:** Gives the Fresnel sine integral S(x), the integral of sin(pi t squared / 2) from 0 to x. Use it with `fresnel_c` for diffraction and clothoid curves.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  r
  e
  s
  n
  e
  l
  _
  s
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  r
  e
  s
  n
  e
  l
  _
  s
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite. | It must be finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). It is odd, and it goes to 1/2 for large `x`.
- **Errors:** `x` is not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `fresnel`

- **In plain words:** Gives the pair (S(x), C(x)) of the two Fresnel integrals in one call.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  o
  u
  t
  _
  a
   
  a
  n
  d
   
  o
  u
  t
  _
  b
   
  r
  e
  c
  e
  i
  v
  e
   
  t
  h
  e
   
  p
  a
  i
  r
   
  (
  S
  ,
   
  C
  )
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  r
  e
  s
  n
  e
  l
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  _
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  _
  b
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  /
  *
   
  o
  u
  t
  _
  a
   
  a
  n
  d
   
  o
  u
  t
  _
  b
   
  r
  e
  c
  e
  i
  v
  e
   
  t
  h
  e
   
  p
  a
  i
  r
   
  (
  S
  ,
   
  C
  )
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  r
  e
  s
  n
  e
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  _
  a
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  _
  b
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite. | It must be finite. |
  | `out_a` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `out_b` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The pair `(S, C)`, both odd in `x`.
- **Errors:** `x` is not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out_a, out_b;
  int32_t code = rm_special_fresnel(1.0, &out_a, &out_b, NULL);
  if (code == 0) printf("%.10g\n", out_a);
  if (code == 0) printf("%.10g\n", out_b);
  ```

  Output:

  ```text
  0.4382591474
  0.7798934004
  ```

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `fresnel_f`

- **In plain words:** Gives the Fresnel auxiliary function f(x). It is smooth, and `fresnel_c` and `fresnel_s` for large `x` are made from it.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  r
  e
  s
  n
  e
  l
  _
  f
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  r
  e
  s
  n
  e
  l
  _
  f
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite and 0 or more. | It must be finite and 0 or more. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). f(x) for `x` of 0 or more. `f(0)` is 1/2, and `f(x)` goes to 1/(pi x) for large `x`.
- **Errors:** `x` is negative or not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `fresnel_g`

- **In plain words:** Gives the Fresnel auxiliary function g(x), the companion of `fresnel_f`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  r
  e
  s
  n
  e
  l
  _
  g
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  f
  r
  e
  s
  n
  e
  l
  _
  g
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite and 0 or more. | It must be finite and 0 or more. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). g(x) for `x` of 0 or more. `g(0)` is 1/2, and `g(x)` goes to 1/(pi squared x cubed) for large `x`.
- **Errors:** `x` is negative or not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `sin_integral`

- **In plain words:** Gives the sine integral Si(x), the integral of sin(t)/t from 0 to x. Use it in signal processing (the Gibbs effect) and in diffraction.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  s
  i
  n
  e
   
  a
  n
  d
   
  c
  o
  s
  i
  n
  e
   
  i
  n
  t
  e
  g
  r
  a
  l
  s
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  i
  n
  _
  i
  n
  t
  e
  g
  r
  a
  l
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  i
  n
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite. | It must be finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). Si(x). It is odd, and it goes to pi/2 for large `x`.
- **Errors:** `x` is not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `sin_integral_si`

- **In plain words:** Gives si(x), which is Si(x) minus pi/2, without the loss of digits that the subtraction has for large `x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  i
  n
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  s
  i
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  i
  n
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  s
  i
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite. | It must be finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). si(x) = Si(x) - pi/2. For negative `x`, si(-x) = -si(x) - pi.
- **Errors:** `x` is not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `cos_integral`

- **In plain words:** Gives the cosine integral Ci(x) for positive `x`. Use it in signal processing and in the study of oscillating integrals.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  c
  o
  s
  _
  i
  n
  t
  e
  g
  r
  a
  l
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  c
  o
  s
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite and greater than 0. | It must be finite and greater than 0. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). Ci(x), which goes to 0 for large `x` and is 0 near 0.6165. Near a zero the error is absolute, below 2e-16.
- **Errors:** `x` is not finite, or it is 0 or negative (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `cos_integral_cin`

- **In plain words:** Gives the entire cosine integral Cin(x), the integral of (1 - cos t)/t from 0 to x. It is defined for all `x`, also at 0 and below.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  c
  o
  s
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  c
  i
  n
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  c
  o
  s
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  c
  i
  n
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite. | It must be finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). Cin(x). It is even, and Cin(x) = ln|x| + gamma - Ci(|x|).
- **Errors:** `x` is not finite (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `sinh_integral`

- **In plain words:** Gives the hyperbolic sine integral Shi(x), the integral of sinh(t)/t from 0 to x.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  i
  n
  h
  _
  i
  n
  t
  e
  g
  r
  a
  l
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  i
  n
  h
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite. | It must be finite. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). Shi(x). It is odd, and it grows like exp(x)/(2x).
- **Errors:** `x` is not finite (invalid input), or the result is above the largest finite number (no value, for `|x|` above about 713). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `cosh_integral`

- **In plain words:** Gives the hyperbolic cosine integral Chi(x) for positive `x`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  c
  o
  s
  h
  _
  i
  n
  t
  e
  g
  r
  a
  l
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  c
  o
  s
  h
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite and greater than 0. | It must be finite and greater than 0. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). Chi(x) = gamma + ln x + the integral of (cosh t - 1)/t from 0 to x. It is 0 near 0.5238, where the error is absolute, below 2e-16.
- **Errors:** `x` is not finite, or it is 0 or negative (invalid input), or the result is above the largest finite number (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `sin_cos_integral`

- **In plain words:** Gives the pair (Si(x), Ci(x)) in one call, for positive `x`.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  o
  u
  t
  _
  a
   
  a
  n
  d
   
  o
  u
  t
  _
  b
   
  r
  e
  c
  e
  i
  v
  e
   
  t
  h
  e
   
  p
  a
  i
  r
   
  (
  S
  i
  ,
   
  C
  i
  )
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  i
  n
  _
  c
  o
  s
  _
  i
  n
  t
  e
  g
  r
  a
  l
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  _
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  _
  b
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  /
  *
   
  o
  u
  t
  _
  a
   
  a
  n
  d
   
  o
  u
  t
  _
  b
   
  r
  e
  c
  e
  i
  v
  e
   
  t
  h
  e
   
  p
  a
  i
  r
   
  (
  S
  i
  ,
   
  C
  i
  )
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  i
  n
  _
  c
  o
  s
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  _
  a
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  _
  b
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite and greater than 0. | It must be finite and greater than 0. |
  | `out_a` | `double *` | as in Result | The place for the result. | It must not be null. |
  | `out_b` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The pair `(Si, Ci)`.
- **Errors:** `x` is not finite, or it is 0 or negative (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `trig_integral_f`

- **In plain words:** Gives the auxiliary function f(x) = Ci(x) sin x - si(x) cos x for positive `x`. It is smooth, and it is the base of the large-`x` values of Si and Ci.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  t
  r
  i
  g
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  f
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  t
  r
  i
  g
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  f
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite and greater than 0. | It must be finite and greater than 0. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). f(x), which goes to 1/x for large `x`.
- **Errors:** `x` is not finite, or it is 0 or negative (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `trig_integral_g`

- **In plain words:** Gives the auxiliary function g(x) = -Ci(x) cos x - si(x) sin x for positive `x`, the companion of `trig_integral_f`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  t
  r
  i
  g
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  g
  (
  d
  o
  u
  b
  l
  e
   
  x
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  t
  r
  i
  g
  _
  i
  n
  t
  e
  g
  r
  a
  l
  _
  g
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  x
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double` | none | a real number, no unit. It must be finite and greater than 0. | It must be finite and greater than 0. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). g(x), which goes to 1/x squared for large `x`.
- **Errors:** `x` is not finite, or it is 0 or negative (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

### `zeta_complex`

- **In plain words:** Gives the Riemann zeta function `zeta(s)` for a complex `s = re + i im`.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  z
  e
  t
  a
  _
  c
  o
  m
  p
  l
  e
  x
  (
  d
  o
  u
  b
  l
  e
   
  r
  e
  ,
   
  d
  o
  u
  b
  l
  e
   
  i
  m
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  z
  e
  t
  a
  _
  c
  o
  m
  p
  l
  e
  x
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  r
  e
  ,
   
  f
  l
  o
  a
  t
   
  i
  m
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` | none | the real and imaginary part of `s`, no unit, `/re/ <= 200`, `/im/ <= 10000`. | See Meaning. |
  | `im` | `double` | none | the real and imaginary part of `s`, no unit, `/re/ <= 200`, `/im/ <= 10000`. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The pair `(Re zeta, Im zeta)`, no unit. The negative even integers give exactly `(0, 0)`.
- **Errors:** an input is not finite or outside the range (invalid input), `s = 1` (no value, the pole), or the result is above the largest finite value (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[2];
  int32_t code = rm_special_zeta_complex(0.5, 14.0, out, NULL);
  if (code == 0) for (int i = 0; i < 2; i++) printf("%.10g\n", out[i]);
  ```

  Output:

  ```text
  0.02224114261
  -0.1032581233
  ```

- **Method:** The Euler-Maclaurin sum for `re >= 0`; the functional equation, computed with logarithms so that sine and Gamma do not overflow, for `re < 0`.

### `hurwitz_zeta_complex`

- **In plain words:** Gives the Hurwitz zeta function `zeta(s, a)` for a complex `s` and a real `a > 0`.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  u
  r
  w
  i
  t
  z
  _
  z
  e
  t
  a
  _
  c
  o
  m
  p
  l
  e
  x
  (
  d
  o
  u
  b
  l
  e
   
  r
  e
  ,
   
  d
  o
  u
  b
  l
  e
   
  i
  m
  ,
   
  d
  o
  u
  b
  l
  e
   
  a
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  /
  *
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  u
  r
  w
  i
  t
  z
  _
  z
  e
  t
  a
  _
  c
  o
  m
  p
  l
  e
  x
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  r
  e
  ,
   
  f
  l
  o
  a
  t
   
  i
  m
  ,
   
  f
  l
  o
  a
  t
   
  a
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` | none | the real and imaginary part of `s`, no unit, `0 <= re <= 200`, `/im/ <= 10000`. | See Meaning. |
  | `im` | `double` | none | the real and imaginary part of `s`, no unit, `0 <= re <= 200`, `/im/ <= 10000`. | See Meaning. |
  | `a` | `double` | none | the shift, no unit, `0 < a <= 1000`. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The pair `(Re, Im)`, no unit.
- **Errors:** an input is not finite or outside the range (invalid input), or `s = 1` (no value). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[2];
  int32_t code = rm_special_hurwitz_zeta_complex(2.0, 1.0, 1.0, out, NULL);
  if (code == 0) for (int i = 0; i < 2; i++) printf("%.10g\n", out[i]);
  ```

  Output:

  ```text
  1.150355703
  -0.4375308659
  ```

- **Method:** The Euler-Maclaurin sum with 14 correction terms.

### `riemann_siegel_theta`

- **In plain words:** Gives the phase `theta(t)` that turns `zeta(1/2 + i t)` into a real number.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  r
  i
  e
  m
  a
  n
  n
  _
  s
  i
  e
  g
  e
  l
  _
  t
  h
  e
  t
  a
  (
  d
  o
  u
  b
  l
  e
   
  t
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  r
  i
  e
  m
  a
  n
  n
  _
  s
  i
  e
  g
  e
  l
  _
  t
  h
  e
  t
  a
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  t
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` | none | height on the critical line, no unit, `/t/ <= 1000000`. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). `theta(t)` in radians. It is odd in `t`.
- **Errors:** `t` is not finite or `|t| > 10^6` (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_riemann_siegel_theta(10.0, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  -3.067074396
  ```

- **Method:** `Im ln Gamma(1/4 + i t/2) - (t/2) ln pi`; for `|t| >= 50` the asymptotic series.

### `hardy_z`

- **In plain words:** Gives the real function `Z(t) = exp(i theta(t)) zeta(1/2 + i t)`, which is zero where zeta has a zero on the critical line.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  a
  r
  d
  y
  _
  z
  (
  d
  o
  u
  b
  l
  e
   
  t
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  h
  a
  r
  d
  y
  _
  z
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  t
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `double` | none | height on the critical line, no unit, `/t/ <= 1000000`. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). `Z(t)`, no unit. It is real and even.
- **Errors:** `t` is not finite or `|t| > 10^6` (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:** Call it in the form of the call line above. The example of the nearest earlier function of the same group shows the form.

- **Method:** The Euler-Maclaurin sum below `t = 10000`; the Riemann-Siegel sum with three correction terms from there on.

### `gram_point`

- **In plain words:** Gives the Gram point `g_n`, where `theta(t) = n pi`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  g
  r
  a
  m
  _
  p
  o
  i
  n
  t
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  g
  r
  a
  m
  _
  p
  o
  i
  n
  t
  _
  f
  3
  2
  (
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `int32_t` | none | the index, no unit, `-1 <= n <= 10001`. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The height `g_n`, no unit. `g_0` is 17.8456.
- **Errors:** `n` is outside the range (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_gram_point(0, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  17.84559954
  ```

- **Method:** A safeguarded Newton iteration on `theta`.

### `zeta_zero`

- **In plain words:** Gives the height `t` of the `n`-th zero of zeta on the line `Re s = 1/2`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  z
  e
  t
  a
  _
  z
  e
  r
  o
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  z
  e
  t
  a
  _
  z
  e
  r
  o
  _
  f
  3
  2
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `uint32_t` | none | the number of the zero, no unit, `1 <= n <= 10000`. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The height `t` of the zero `1/2 + i t`. `zeta_zero(1)` is 14.134725141734694.
- **Errors:** `n` is 0 or above 10000 (invalid input), or the count of sign changes of `Z` in the Gram block does not agree with `n` (no convergence). It never returns a wrong index. The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_zeta_zero(1, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  14.13472514
  ```

- **Method:** The zero is bracketed by good Gram points; a block with fewer sign changes than expected is scanned again with smaller steps; the zero is refined on `Z`.

### `stieltjes_gamma`

- **In plain words:** Gives the Stieltjes constant `gamma_k`, a coefficient of the series of zeta at its pole `s = 1`.

- **Call:** 

  ```c
  [
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  t
  i
  e
  l
  t
  j
  e
  s
  _
  g
  a
  m
  m
  a
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  k
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  s
  t
  i
  e
  l
  t
  j
  e
  s
  _
  g
  a
  m
  m
  a
  _
  f
  3
  2
  (
  u
  i
  n
  t
  3
  2
  _
  t
   
  k
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `uint32_t` | none | the index, no unit, `0 <= k <= 20`. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). `gamma_k`, no unit. `gamma_0` is 0.5772156649015329.
- **Errors:** `k > 20` (invalid input). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[1];
  int32_t code = rm_special_stieltjes_gamma(1, out, NULL);
  if (code == 0) printf("%.10g\n", out[0]);
  ```

  Output:

  ```text
  -0.07281584548
  ```

- **Method:** A table that the generator in `tools/oracle` makes with mpmath.

### `dirichlet_l`

- **In plain words:** Gives the Dirichlet L-function `L(s, chi)` of a character `chi` for a complex `s`.

- **Call:** 

  ```c
  [
  '
  /
  *
   
  D
  i
  r
  i
  c
  h
  l
  e
  t
   
  L
  -
  f
  u
  n
  c
  t
  i
  o
  n
  ;
   
  t
  h
  e
   
  c
  h
  a
  r
  a
  c
  t
  e
  r
   
  h
  a
  s
   
  t
  h
  e
   
  C
  o
  n
  r
  e
  y
   
  l
  a
  b
  e
  l
   
  q
  ,
   
  n
  ;
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  d
  i
  r
  i
  c
  h
  l
  e
  t
  _
  l
  (
  d
  o
  u
  b
  l
  e
   
  r
  e
  ,
   
  d
  o
  u
  b
  l
  e
   
  i
  m
  ,
   
  u
  i
  n
  t
  3
  2
  _
  t
   
  q
  ,
   
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  d
  o
  u
  b
  l
  e
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ,
   
  '
  /
  *
   
  D
  i
  r
  i
  c
  h
  l
  e
  t
   
  L
  -
  f
  u
  n
  c
  t
  i
  o
  n
  ;
   
  t
  h
  e
   
  c
  h
  a
  r
  a
  c
  t
  e
  r
   
  h
  a
  s
   
  t
  h
  e
   
  C
  o
  n
  r
  e
  y
   
  l
  a
  b
  e
  l
   
  q
  ,
   
  n
  ;
   
  o
  u
  t
   
  p
  o
  i
  n
  t
  s
   
  t
  o
   
  t
  w
  o
   
  v
  a
  l
  u
  e
  s
  :
   
  t
  h
  e
   
  r
  e
  a
  l
   
  a
  n
  d
   
  t
  h
  e
   
  i
  m
  a
  g
  i
  n
  a
  r
  y
   
  p
  a
  r
  t
   
  *
  /
  '
  ,
   
  '
  i
  n
  t
  3
  2
  _
  t
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  d
  i
  r
  i
  c
  h
  l
  e
  t
  _
  l
  _
  f
  3
  2
  (
  f
  l
  o
  a
  t
   
  r
  e
  ,
   
  f
  l
  o
  a
  t
   
  i
  m
  ,
   
  u
  i
  n
  t
  3
  2
  _
  t
   
  q
  ,
   
  u
  i
  n
  t
  3
  2
  _
  t
   
  n
  ,
   
  f
  l
  o
  a
  t
   
  *
  o
  u
  t
  ,
   
  r
  m
  _
  s
  p
  e
  c
  i
  a
  l
  _
  e
  r
  r
  o
  r
  _
  d
  e
  t
  a
  i
  l
   
  *
  d
  e
  t
  a
  i
  l
  )
  ;
  '
  ]
  ```
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `re` | `double` | none | the real and imaginary part of `s`, no unit, `0 <= re <= 100`, `/im/ <= 1000`. | See Meaning. |
  | `im` | `double` | none | the real and imaginary part of `s`, no unit, `0 <= re <= 100`, `/im/ <= 1000`. | See Meaning. |
  | `q` | `uint32_t` | see Meaning | A number of the call. | See Meaning. |
  | `n` | `uint32_t` | see Meaning | A number of the call. | See Meaning. |
  | `out` | `double *` | as in Result | The place for the result. | It must not be null. |

- **Result:** The return value is the `int32_t` code. The number goes to `*out` (see the call for its type). The pair `(Re L, Im L)`, no unit. `L(2, chi_4)` is Catalan's constant 0.915965594177219; `L(1, chi_4)` is `pi/4`.
- **Errors:** an input is not finite or outside the range (invalid input), or `s = 1` for the principal character (no value, the pole). The function returns a non-zero code and leaves `*out` unchanged. A null `out` gives kind 4 (`null_pointer`).
- **Example:**

  ```c
  double out[2];
  int32_t code = rm_special_dirichlet_l(2.0, 0.0, 3, 1, out, NULL);
  if (code == 0) for (int i = 0; i < 2; i++) printf("%.10g\n", out[i]);
  ```

  Output:

  ```text
  1.462163615
  0
  ```

- **Method:** `q^-s Sum chi(a) zeta(s, a/q)`; at `s = 1` for a character that is not principal `-(1/q) Sum chi(a) digamma(a/q)`. The character has the methods `value`, `is_principal`, `is_even`, `order` and `conductor`.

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

Newest first. [The full CHANGELOG.md](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.d/_frame.md) has all notes.

- This page has a section for each function.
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

### Newer functions with measured calls

These functions have `rm_special_<name>_u` and `_u_f32`, and also `rm_special_<name>_propagate` and `_propagate_f32`: `cos_integral`, `cosh_integral`, `sin_integral`, `sinh_integral`, `expint_ei`, `expint_ei_scaled`, `expint_ein`, `log_integral`, `log_integral_offset`, `fresnel_c`, `fresnel_s`, `expit`, `logit`, `exprel`, `log1pexp`, `sinc`, `xlogy`, `bose_einstein`, `fermi_dirac` and `polylog`.

These functions have `_u` and `_u_f32` only, because the slope is given for `x` alone: `bessel_i_nu`, `bessel_i_nu_scaled`, `bessel_j_nu`, `bessel_k_nu`, `bessel_k_nu_scaled`, `bessel_y_nu`, `hyp1f1`, `hyperu`, `lambert_w0`, `lambert_wm1`, `voigt_profile` and `wright_omega`. A function of the plain header that is not named in this section or in the scope file has no measured call.

### Lower-level form: propagation

For each function that has a `_u` call there is also `rm_special_<name>_propagate` (and `_propagate_f32`), except the twelve functions that take uncertainty in `x` only: `hyp1f1`, `hyperu`, `lambert_w0`, `lambert_wm1`, `wright_omega`, `voigt_profile` and the six real-order Bessel functions below. These twelve have `_u` calls and no `_propagate` call. `gamma_sign` has neither. It takes an array of measured inputs in the plain order, an optional row-major correlation matrix (`NULL` means independent inputs), one output, an optional gradient array and an optional error detail. New error kinds: 7 invalid correlation and 8 unavailable output. Outputs are written only on status 0.

```c
rm_measured in[2] = {{2.5, 0.1}, {3.5, 0.2}};
double corr[4] = {1.0, 0.5, 0.5, 1.0};
double grad[2];
rm_measured_out r;
int32_t s = rm_special_beta_propagate(in, corr, &r, grad, NULL);
```

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-special/issues).

Rust measured forms outside this C interface:

- `logsumexp_u`: not exported, the C form comes with its own task.
- `logsumexp_weighted_u`: not exported, the C form comes with its own task.
- `trig_integral_g_u`: not exported, the C form comes with its own task.
- `zeta_complex_u`: not exported, the C form comes with its own task.
- `hurwitz_zeta_complex_u`: not exported, the C form comes with its own task.
- `dirichlet_l_u`: not exported, the C form comes with its own task.

The complex Rust forms return two marginal uncertainties; the scalar C
uncertainty ABI cannot hold that pair.

The Rust `logsumexp_u` and `logsumexp_weighted_u` forms take variable-length
measured inputs and caller-owned scratch slices. The C uncertainty ABI accepts
a fixed number of scalar measured parameters. The weighted Rust form also
returns an exact sign separately from the uncertain logarithm; the scalar C
uncertainty ABI has no separate exact sign output.

## Technical notes

The header is generated by `python3 -I tools/gen_capi.py` and the gate checks it. Each function that takes plain numbers has the `_f32` form.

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

## Number types

Use the plain name for `double`, the `_f32` ending for `float`, `_i64` for
`int64_t`, and `_ratio` for `rm_ratio { int64_t num; int64_t den; }` inputs.
An `int32_t` fits in `_i64` without loss. C silently converts `int64_t` to
`double`, even above 2^53, so `_i64` checks that conversion before the calculation.
An integer that double cannot hold exactly gives an input error. A ratio is
reduced first, accepts either denominator sign, and is rounded once to double;
a denominator of zero gives an input error. An integer written as a ratio gets
the same check. The indexed ratio results are currently rounded doubles, with
the same output layout as the plain function; no indexed C result is an exact ratio.
A result outside the range of float gives an error in the `_f32` form.

The ratio form of `gamma` is `rm_special_gamma_as_ratio`; the existing
`rm_special_gamma_ratio(a, b)` still computes Gamma(a)/Gamma(b).

For example, each call below returns status 0 and writes 24 to its output:

```c
float single;
double integer, ratio;
rm_special_gamma_f32(5.0f, &single, NULL);               /* single = 24 */
rm_special_gamma_i64(INT64_C(5), &integer, NULL);         /* integer = 24 */
rm_special_gamma_as_ratio((rm_ratio){5, 1}, &ratio, NULL); /* ratio = 24 */
```

The following forms are absent from the current binding. These reasons also
appear in [the generated exception list](c-number-form-exceptions.md).

| Function | Reason |
| --- | --- |
| `airy_ai_zeros` | ratio and i64: no real number |
| `airy_aip_zeros` | ratio and i64: no real number |
| `airy_bi_zeros` | ratio and i64: no real number |
| `airy_bip_zeros` | ratio and i64: no real number |
| `bessel_j_fill` | ratio and i64: uncertain: to do; ratio and integer: the tool test code for a native f32 function with an output slice does not compile |
| `bessel_y_fill` | ratio and i64: uncertain: to do; ratio and integer: the tool test code for a native f32 function with an output slice does not compile |
| `bessel_i_fill` | ratio and i64: uncertain: to do; ratio and integer: the tool test code for a native f32 function with an output slice does not compile |
| `bessel_ie_fill` | ratio and i64: uncertain: to do; ratio and integer: the tool test code for a native f32 function with an output slice does not compile |
| `bessel_k_fill` | ratio and i64: uncertain: to do; ratio and integer: the tool test code for a native f32 function with an output slice does not compile |
| `bessel_ke_fill` | ratio and i64: uncertain: to do; ratio and integer: the tool test code for a native f32 function with an output slice does not compile |
| `bessel_j_zero` | ratio and i64: no real parameter |
| `bessel_y_zero` | ratio and i64: no real parameter |
| `bessel_j_prime_zero` | ratio and i64: no real parameter |
| `bessel_j_zeros` | ratio and i64: no real number |
| `status_code` | the present C binding has no plain export |
| `function_info` | the present C binding has no plain export |
| `function_id` | ratio and i64: no real number |
| `call_batch` | ratio and i64: slices of values, no single real number; the f32 form is call_batch_f32 and call_batch_stats_f32; ratio and integer: slices have no exact number |
| `call_batch_stats` | ratio and i64: slices of values, no single real number; the f32 form is call_batch_f32 and call_batch_stats_f32; ratio and integer: slices have no exact number |
| `logsumexp` | ratio and i64: converting input lists or structures requires storage that this binding does not allocate |
| `logsumexp_weighted` | ratio and i64: converting input lists or structures requires storage that this binding does not allocate |
| `gram_point` | ratio and i64: no real parameter |
| `zeta_zero` | ratio and i64: no real parameter |
| `stieltjes_gamma` | ratio and i64: no real parameter |
| `dirichlet_l` | ratio and i64: generated form cannot name the DirichletCharacter parameter; uncertain: to do |
