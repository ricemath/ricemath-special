# ricemath.special, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb)

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `single` and `double`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
Each function checks its inputs. When an input is not valid, the function gives an error and not a wrong number.
The MATLAB and Octave package `ricemath.special` calls the Rust C library through one MEX gateway (a compiled file that MATLAB and Octave can call). It has 44 functions that work element by element on arrays.

This package is in this repository only. It is in no package registry: no File Exchange upload and no public Octave package. You build it from a checkout.

## Install

You need Rust, Python 3 and a C compiler. For Octave, you need Octave 8.0.0 or later with `mkoctfile`. The commands below are the Linux commands that the gate uses. On another platform, use the native Rust library and the linker arguments of that platform. A prebuilt gateway works only for the Octave version, operating system and architecture that built it.

### Octave

From the repository root, build the C library and the gateway:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-special-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_special_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_special_mex.mex
```

Start Octave in the repository root. Then add the paths (this is the import line):

```octave
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
```

You can also install an Octave package from a local archive:

```octave
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_special_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-special');
ricemath.special.gamma(4.5)
```

`build_pkg(out_dir, mex_file)` puts everything under `out_dir`, which must be outside the repository. It returns `ricemath-special-0.1.1.tar.gz` there. The archive holds the helper source, the generated namespace, the MEX gateway, a DESCRIPTION file, an INDEX file and both licence files. Python 3 and a POSIX shell with `tar` are needed to build the archive. Use `pkg unload ricemath-special` and `pkg uninstall -local ricemath-special` to remove the package.

### MATLAB

Build the C static library as above. On Linux, run this in MATLAB in the repository root:

```octave
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_special_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_special_mex');
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
```

MATLAB uses the namespace directories directly. The Octave binary package is for Octave only. The gate does not run MATLAB, because no MATLAB licence is available there.

### Differences between MATLAB and Octave

- Octave 8.0.0 or later builds the gateway with `mkoctfile --mex`. MATLAB builds it with `mex -R2017b`.
- Only Octave has the package form (`pkg install`). MATLAB uses `addpath`.
- The tests and the examples of this page run in Octave. The calls are the same text in MATLAB.

## Quick start

This program gets five results and one error. Run it after you add the paths. It prints 12 significant digits. The source is in [matlab/examples/example.m](https://github.com/ricemath/ricemath-special/blob/main/matlab/examples/example.m).

```matlab
% Typical calls through the ricemath.special C library bindings.
% Copyright (c) 2026 Kevin J. Rice
fprintf('gamma(4.5) = %.12g\n', ricemath.special.gamma(4.5));
fprintf('erf(0.5) = %.12g\n', ricemath.special.erf(0.5));
fprintf('gamma_p(2.5, 1.5) = %.12g\n', ricemath.special.gamma_p(2.5, 1.5));
fprintf('beta_inc(2.5, 3.5, 0.4) = %.12g\n', ricemath.special.beta_inc(2.5, 3.5, 0.4));
fprintf('gamma(single(4.5)) = %.12g\n', ricemath.special.gamma(single(4.5)));
[y, err] = ricemath.special.gamma(NaN);
fprintf('gamma(NaN): empty = %d, status = %d, field = %s\n', ...
        isempty(y), err.status, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
gamma(4.5) = 11.6317283966
erf(0.5) = 0.520499877813
gamma_p(2.5, 1.5) = 0.300014164121
beta_inc(2.5, 3.5, 0.4) = 0.486904191526
gamma(single(4.5)) = 11.6317281723
gamma(NaN): empty = 1, status = 257, field = x
```

This program shows an error and how to catch it:

<!-- run example -->
```matlab
try
    ricemath.special.gamma(NaN);
catch caught
    disp(caught.identifier);
end
```

```text
ricemath:special:invalid_input
```

## Functions

Every function has the form `y = ricemath.special.name(...)` or `[y, err] = ricemath.special.name(...)`. All values have no unit. Calls work element by element on real numeric or logical arrays. The names below link to the sections.

| Function | MATLAB / Octave call | Arguments |
|---|---|---|
| [`beta`](#beta) | `ricemath.special.beta(a, b)` | `a, b` |
| [`beta_inc`](#beta_inc) | `ricemath.special.beta_inc(a, b, x)` | `a, b, x` |
| [`beta_inc_c`](#beta_inc_c) | `ricemath.special.beta_inc_c(a, b, x)` | `a, b, x` |
| [`beta_inc_inv`](#beta_inc_inv) | `ricemath.special.beta_inc_inv(a, b, p)` | `a, b, p` |
| [`binomial`](#binomial) | `ricemath.special.binomial(n, k)` | `n, k` |
| [`binomial_cdf`](#binomial_cdf) | `ricemath.special.binomial_cdf(k, n, p)` | `k, n, p` |
| [`dawson`](#dawson) | `ricemath.special.dawson(x)` | `x` |
| [`digamma`](#digamma) | `ricemath.special.digamma(x)` | `x` |
| [`dilog`](#dilog) | `ricemath.special.dilog(x)` | `x` |
| [`dirichlet_eta`](#dirichlet_eta) | `ricemath.special.dirichlet_eta(s)` | `s` |
| [`erf`](#erf) | `ricemath.special.erf(x)` | `x` |
| [`erf_inv`](#erf_inv) | `ricemath.special.erf_inv(p)` | `p` |
| [`erfc`](#erfc) | `ricemath.special.erfc(x)` | `x` |
| [`erfc_inv`](#erfc_inv) | `ricemath.special.erfc_inv(q)` | `q` |
| [`erfcx`](#erfcx) | `ricemath.special.erfcx(x)` | `x` |
| [`erfi`](#erfi) | `ricemath.special.erfi(x)` | `x` |
| [`expint_e1`](#expint_e1) | `ricemath.special.expint_e1(x)` | `x` |
| [`expint_en`](#expint_en) | `ricemath.special.expint_en(n, x)` | `n, x` |
| [`f_cdf`](#f_cdf) | `ricemath.special.f_cdf(d1, d2, x)` | `d1, d2, x` |
| [`f_sf`](#f_sf) | `ricemath.special.f_sf(d1, d2, x)` | `d1, d2, x` |
| [`gamma`](#gamma) | `ricemath.special.gamma(x)` | `x` |
| [`gamma_p`](#gamma_p) | `ricemath.special.gamma_p(a, x)` | `a, x` |
| [`gamma_p_inv`](#gamma_p_inv) | `ricemath.special.gamma_p_inv(a, p)` | `a, p` |
| [`gamma_q`](#gamma_q) | `ricemath.special.gamma_q(a, x)` | `a, x` |
| [`gamma_q_inv`](#gamma_q_inv) | `ricemath.special.gamma_q_inv(a, q)` | `a, q` |
| [`gamma_ratio`](#gamma_ratio) | `ricemath.special.gamma_ratio(a, b)` | `a, b` |
| [`gamma_sign`](#gamma_sign) | `ricemath.special.gamma_sign(x)` | `x` |
| [`hurwitz_zeta`](#hurwitz_zeta) | `ricemath.special.hurwitz_zeta(s, q)` | `s, q` |
| [`ln_beta`](#ln_beta) | `ricemath.special.ln_beta(a, b)` | `a, b` |
| [`ln_binomial`](#ln_binomial) | `ricemath.special.ln_binomial(n, k)` | `n, k` |
| [`ln_erfc`](#ln_erfc) | `ricemath.special.ln_erfc(x)` | `x` |
| [`ln_gamma`](#ln_gamma) | `ricemath.special.ln_gamma(x)` | `x` |
| [`ln_normal_cdf`](#ln_normal_cdf) | `ricemath.special.ln_normal_cdf(x)` | `x` |
| [`ln_normal_quantile`](#ln_normal_quantile) | `ricemath.special.ln_normal_quantile(ln_p)` | `ln_p` |
| [`ln_pochhammer`](#ln_pochhammer) | `ricemath.special.ln_pochhammer(x, n)` | `x, n` |
| [`normal_cdf`](#normal_cdf) | `ricemath.special.normal_cdf(x)` | `x` |
| [`normal_quantile`](#normal_quantile) | `ricemath.special.normal_quantile(p)` | `p` |
| [`normal_quantile_upper`](#normal_quantile_upper) | `ricemath.special.normal_quantile_upper(q)` | `q` |
| [`pochhammer`](#pochhammer) | `ricemath.special.pochhammer(x, n)` | `x, n` |
| [`polygamma`](#polygamma) | `ricemath.special.polygamma(n, x)` | `n, x` |
| [`student_t_cdf`](#student_t_cdf) | `ricemath.special.student_t_cdf(df, t)` | `df, t` |
| [`trigamma`](#trigamma) | `ricemath.special.trigamma(x)` | `x` |
| [`zeta`](#zeta) | `ricemath.special.zeta(s)` | `s` |
| [`zetac`](#zetac) | `ricemath.special.zetac(s)` | `s` |
| [`version`](#version) | `ricemath.special.version()` | none |

**Inputs.** Real numeric or logical arrays. Scalars broadcast; all other sizes must agree. Sparse inputs become full. The result `y` has the input shape. It is `double`. If any argument is `single`, real arguments are rounded to `single`, the calculation uses the single-precision C function, and `y` is `single`. The integer orders `n` of `polygamma` and `expint_en` must be whole values from 0 to 4294967295, and the smaller limits of each function still apply.

### `beta`

- **In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.
- **Call:** `y = ricemath.special.beta(a, b)` or `[y, err] = ricemath.special.beta(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real `double`, `single` or logical; any array size | none | shape | Must be finite and greater than 0. |
  | `b` | real `double`, `single` or logical; any array size | none | shape | Must be finite and greater than 0. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b). The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `a` or `b` is not finite or not above 0. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: The result is larger than the biggest number of the type. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.beta(2.5, 3.5));
```

```text
0.0368155389093
```

- **Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### `beta_inc`

- **In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.
- **Call:** `y = ricemath.special.beta_inc(a, b, x)` or `[y, err] = ricemath.special.beta_inc(a, b, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real `double`, `single` or logical; any array size | none | shape | Must be finite and greater than 0. |
  | `b` | real `double`, `single` or logical; any array size | none | shape | Must be finite and greater than 0. |
  | `x` | real `double`, `single` or logical; any array size | none | upper limit | Must be finite and from 0 to 1. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `a`, `b` or `x` is not valid. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_convergence`: The continued fraction does not converge. Use less extreme inputs.
  - `ricemath:special:no_value`: The result is not finite. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.beta_inc(2.5, 3.5, 0.4));
```

```text
0.486904191526
```

- **Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### `beta_inc_c`

- **In plain words:** Gives the chance that a beta-distributed random value is more than `x`. It is 1 minus beta_inc, kept exact when that chance is small.
- **Call:** `y = ricemath.special.beta_inc_c(a, b, x)` or `[y, err] = ricemath.special.beta_inc_c(a, b, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real `double`, `single` or logical; any array size | none | shape | Finite and greater than 0. |
  | `b` | real `double`, `single` or logical; any array size | none | shape | Finite and greater than 0. |
  | `x` | real `double`, `single` or logical; any array size | none | upper limit | Finite, from 0 to 1. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. A value from 0 to 1. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `a`, `b` or `x` is not valid. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_convergence`: The continued fraction does not converge. Use less extreme inputs.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.beta_inc_c(2.5, 3.5, 0.4));
```

```text
0.513095808474
```

- **Method:** The same continued fraction as beta_inc, for the upper tail.

### `beta_inc_inv`

- **In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.
- **Call:** `y = ricemath.special.beta_inc_inv(a, b, p)` or `[y, err] = ricemath.special.beta_inc_inv(a, b, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real `double`, `single` or logical; any array size | none | shape | Must be finite and greater than 0. |
  | `b` | real `double`, `single` or logical; any array size | none | shape | Must be finite and greater than 0. |
  | `p` | real `double`, `single` or logical; any array size | none | a chance | Must be finite and from 0 to 1. Do not use percent. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `a`, `b` or `p` is not valid. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_convergence`: The solver does not converge. Use less extreme inputs.
  - `ricemath:special:no_value`: A step has no finite value. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.beta_inc_inv(2.5, 3.5, 0.5));
```

```text
0.406844940893
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails. --- **[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library. Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option. <!-- user-page -->

### `binomial`

- **In plain words:** Gives the binomial coefficient: the number of ways to choose `k` items from `n` items. Real `n` and `k` are allowed.
- **Call:** `y = ricemath.special.binomial(n, k)` or `[y, err] = ricemath.special.binomial(n, k)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real `double`, `single` or logical; any array size | none | real number | Finite and greater than -1. n - k must be greater than -1. |
  | `k` | real `double`, `single` or logical; any array size | none | real number | Finite and greater than -1. n - k must be greater than -1. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The binomial coefficient. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `n` or `k` is not valid. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: The result is too large for the type. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.binomial(10, 3));
```

```text
120
```

- **Method:** The gamma function: gamma(n + 1) / (gamma(k + 1) gamma(n - k + 1)).

### `binomial_cdf`

- **In plain words:** Gives the chance of `k` successes or fewer in `n` tries, when each try succeeds with the chance `p`.
- **Call:** `y = ricemath.special.binomial_cdf(k, n, p)` or `[y, err] = ricemath.special.binomial_cdf(k, n, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | real `double`, `single` or logical; any array size | none | success count | Finite and a whole number. |
  | `n` | real `double`, `single` or logical; any array size | none | number of tries | Finite, a whole number, 0 or more. |
  | `p` | real `double`, `single` or logical; any array size | none | chance of success | Finite, from 0 to 1. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. A value from 0 to 1. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `k`, `n` or `p` is not valid. Use an input inside the limits in the Inputs table.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.binomial_cdf(3, 10, 0.5));
```

```text
0.171875
```

- **Method:** The incomplete beta function, beta_inc.

### `dawson`

- **In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.
- **Call:** `y = ricemath.special.dawson(x)` or `[y, err] = ricemath.special.dawson(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | a real number | Must be finite. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.dawson(1));
```

```text
0.538079506913
```

- **Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### `digamma`

- **In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.
- **Call:** `y = ricemath.special.digamma(x)` or `[y, err] = ricemath.special.digamma(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | a real number | Must be finite. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of digamma at `x`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: `x` is 0 or a negative whole number. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.digamma(1));
```

```text
-0.577215664902
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `dilog`

- **In plain words:** Gives the dilogarithm: the sum of x^k / k^2 for k = 1, 2, 3 and so on, continued to all `x` up to 1.
- **Call:** `y = ricemath.special.dilog(x)` or `[y, err] = ricemath.special.dilog(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | real number | Finite and 1 or less. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of the dilogarithm at `x`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not valid. Use an input inside the limits in the Inputs table.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.dilog(0.5));
```

```text
0.582240526465
```

- **Method:** A series, with identities that move `x` into the range where the series works.

### `dirichlet_eta`

- **In plain words:** Gives the Dirichlet eta function: the sum of (-1)^(k+1) / k^s for k = 1, 2, 3 and so on. It is the alternating form of zeta.
- **Call:** `y = ricemath.special.dirichlet_eta(s)` or `[y, err] = ricemath.special.dirichlet_eta(s)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | real `double`, `single` or logical; any array size | none | real exponent | Finite. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of eta at `s`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `s` is not valid. Use an input inside the limits in the Inputs table.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.dirichlet_eta(2));
```

```text
0.822467033424
```

- **Method:** The relation eta(s) = (1 - 2^(1 - s)) zeta(s).

### `erf`

- **In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.
- **Call:** `y = ricemath.special.erf(x)` or `[y, err] = ricemath.special.erf(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | a real number | Must be finite. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. A value from -1 to 1. It is 0 at `x = 0`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_convergence`: The continued fraction does not converge; this is rare. Use less extreme inputs.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.erf(0.5));
```

```text
0.520499877813
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erf_inv`

- **In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.
- **Call:** `y = ricemath.special.erf_inv(p)` or `[y, err] = ricemath.special.erf_inv(p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | real `double`, `single` or logical; any array size | none | a value of the error function | Must be finite and from -1 to 1. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The `x` with `erf(x) = p`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `p` is not finite or is outside -1 to 1. Use an input inside the limits in the Inputs table.
  - `p` is exactly -1 or 1 (no value, because the answer is infinite).
  - `ricemath:special:no_convergence`: The solver does not stop within 100 steps. Use less extreme inputs.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.erf_inv(0.5));
```

```text
0.476936276204
```

- **Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### `erfc`

- **In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.
- **Call:** `y = ricemath.special.erfc(x)` or `[y, err] = ricemath.special.erfc(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | a real number | Must be finite. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. A value from 0 to 2. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_convergence`: The continued fraction does not converge; this is rare. Use less extreme inputs.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.erfc(1.5));
```

```text
0.0338948535247
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfc_inv`

- **In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.
- **Call:** `y = ricemath.special.erfc_inv(q)` or `[y, err] = ricemath.special.erfc_inv(q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | real `double`, `single` or logical; any array size | none | a value of the complementary error function | Must be finite and from 0 to 2. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The `x` with `erfc(x) = q`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `q` is not finite or is outside 0 to 2. Use an input inside the limits in the Inputs table.
  - `q` is exactly 0 or 2 (no value, because the answer is infinite).
  - `ricemath:special:no_convergence`: The solver does not stop within 100 steps. Use less extreme inputs.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.erfc_inv(0.5));
```

```text
0.476936276204
```

- **Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### `erfcx`

- **In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.
- **Call:** `y = ricemath.special.erfcx(x)` or `[y, err] = ricemath.special.erfcx(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | a real number | Must be finite. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. A positive value. It is 1 at `x = 0`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: The result is larger than the biggest number of the type, for a very negative `x`. Move the input away from the pole or the end point, or use a smaller input.
  - `ricemath:special:no_convergence`: The continued fraction does not converge. Use less extreme inputs.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.erfcx(10));
```

```text
0.0561409927438
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfi`

- **In plain words:** Gives the imaginary error function. It is the error function with an imaginary input, divided by i. It grows very fast for large positive `x`.
- **Call:** `y = ricemath.special.erfi(x)` or `[y, err] = ricemath.special.erfi(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | real number | Finite. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of erfi at `x`. It has the sign of `x`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: The result is too large for the type. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.erfi(0.5));
```

```text
0.614952094697
```

- **Method:** erfi(x) is 2 / sqrt(pi) times the integral of exp(t^2) from 0 to x.

### `expint_e1`

- **In plain words:** Gives the exponential integral E1. It is the integral of exp(-t) / t for t from `x` to infinity.
- **Call:** `y = ricemath.special.expint_e1(x)` or `[y, err] = ricemath.special.expint_e1(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | real number | Finite and 0 or more. Zero is a pole. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of E1 at `x`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not valid. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: `x` is 0. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.expint_e1(1.5));
```

```text
0.100019582407
```

- **Method:** The integral that defines the function, with a series and a continued fraction.

### `expint_en`

- **In plain words:** Gives the exponential integral of whole order `n`. It is the integral of exp(-x t) / t^n for t from 1 to infinity.
- **Call:** `y = ricemath.special.expint_en(n, x)` or `[y, err] = ricemath.special.expint_en(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | whole number, `double` or `single` | none | order | A whole number from 0 to 1000. |
  | `x` | real `double`, `single` or logical; any array size | none | real number | Finite and 0 or more. Zero is a pole when n is 0 or 1. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of the exponential integral. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `n` or `x` is not valid. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: `x` is 0 and `n` is 0 or 1. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.expint_en(2, 1.5));
```

```text
0.0731007865385
```

- **Method:** The integral that defines the function, with a series and a continued fraction.

### `f_cdf`

- **In plain words:** Gives the chance that an F random value is at most `x`. Use it for the p-value of an F test (a test that compares two spreads).
- **Call:** `y = ricemath.special.f_cdf(d1, d2, x)` or `[y, err] = ricemath.special.f_cdf(d1, d2, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | real `double`, `single` or logical; any array size | none | numerator degrees of freedom | Finite and greater than 0. |
  | `d2` | real `double`, `single` or logical; any array size | none | denominator degrees of freedom | Finite and greater than 0. |
  | `x` | real `double`, `single` or logical; any array size | none | test value | Finite and 0 or more. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. A value from 0 to 1. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `d1`, `d2` or `x` is not valid. Use an input inside the limits in the Inputs table.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.f_cdf(4, 10, 2.5));
```

```text
0.890625
```

- **Method:** The incomplete beta function, beta_inc, with the shapes d1 / 2 and d2 / 2.

### `f_sf`

- **In plain words:** Gives the chance that an F random value is more than `x`. Use it when you need the small upper tail, for example a p-value.
- **Call:** `y = ricemath.special.f_sf(d1, d2, x)` or `[y, err] = ricemath.special.f_sf(d1, d2, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | real `double`, `single` or logical; any array size | none | numerator degrees of freedom | Finite and greater than 0. |
  | `d2` | real `double`, `single` or logical; any array size | none | denominator degrees of freedom | Finite and greater than 0. |
  | `x` | real `double`, `single` or logical; any array size | none | test value | Finite and 0 or more. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. A value from 0 to 1. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `d1`, `d2` or `x` is not valid. Use an input inside the limits in the Inputs table.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.f_sf(4, 10, 2.5));
```

```text
0.109375
```

- **Method:** The upper tail of the incomplete beta function, beta_inc_c.

### `gamma`

- **In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.
- **Call:** `y = ricemath.special.gamma(x)` or `[y, err] = ricemath.special.gamma(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | a real number | Must be finite (not NaN and not infinite). |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of gamma at `x`. It is negative for some negative `x`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: `x` is 0 or a negative whole number. Move the input away from the pole or the end point, or use a smaller input.
  - `ricemath:special:no_value`: The result is larger than the biggest number of the type; for `f64` this starts at about `x = 171.62`. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma(4.5));
```

```text
11.6317283966
```

- **Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### `gamma_p`

- **In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.
- **Call:** `y = ricemath.special.gamma_p(a, x)` or `[y, err] = ricemath.special.gamma_p(a, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real `double`, `single` or logical; any array size | none | shape | Must be finite and greater than 0. |
  | `x` | real `double`, `single` or logical; any array size | none | upper limit | Must be finite and at least 0. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. A value from 0 to 1 (the regularized lower incomplete gamma function). The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `a` is not finite or not above 0. Use an input inside the limits in the Inputs table.
  - `ricemath:special:invalid_input`: `x` is not finite or is negative. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_convergence`: A series or fraction does not converge. Use less extreme inputs.
  - `ricemath:special:no_value`: The tail is not finite. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_p(2.5, 1.5));
```

```text
0.300014164121
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_p_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.
- **Call:** `y = ricemath.special.gamma_p_inv(a, p)` or `[y, err] = ricemath.special.gamma_p_inv(a, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real `double`, `single` or logical; any array size | none | shape | Must be finite and greater than 0. |
  | `p` | real `double`, `single` or logical; any array size | none | a chance | Must be finite and from 0 to 1. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `a` or `p` is not valid. Use an input inside the limits in the Inputs table.
  - `p` is exactly 1 (no value, because the answer is infinite).
  - `ricemath:special:no_convergence`: The solver does not converge. Use less extreme inputs.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_p_inv(2.5, 0.3));
```

```text
1.49995406638
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_q`

- **In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.
- **Call:** `y = ricemath.special.gamma_q(a, x)` or `[y, err] = ricemath.special.gamma_q(a, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real `double`, `single` or logical; any array size | none | shape | Must be finite and greater than 0. |
  | `x` | real `double`, `single` or logical; any array size | none | lower limit | Must be finite and at least 0. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. A value from 0 to 1. It is `1 - gamma_p(a, x)`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `a` is not finite or not above 0. Use an input inside the limits in the Inputs table.
  - `ricemath:special:invalid_input`: `x` is not finite or is negative. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_convergence`: A series or fraction does not converge. Use less extreme inputs.
  - `ricemath:special:no_value`: The tail is not finite. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_q(2.5, 1.5));
```

```text
0.699985835879
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_q_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.
- **Call:** `y = ricemath.special.gamma_q_inv(a, q)` or `[y, err] = ricemath.special.gamma_q_inv(a, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real `double`, `single` or logical; any array size | none | shape | Must be finite and greater than 0. |
  | `q` | real `double`, `single` or logical; any array size | none | a chance | Must be finite and from 0 to 1. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `a` or `q` is not valid. Use an input inside the limits in the Inputs table.
  - `q` is exactly 0 (no value, because the answer is infinite).
  - `ricemath:special:no_convergence`: The solver does not converge. Use less extreme inputs.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_q_inv(2.5, 0.99));
```

```text
0.277149038364
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_ratio`

- **In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.
- **Call:** `y = ricemath.special.gamma_ratio(a, b)` or `[y, err] = ricemath.special.gamma_ratio(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real `double`, `single` or logical; any array size | none | no unit | Must be finite and greater than 0. |
  | `b` | real `double`, `single` or logical; any array size | none | no unit | Must be finite and greater than 0. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of gamma(a) / gamma(b). The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `a` or `b` is not finite or not above 0. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: The result is larger than the biggest number of the type. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_ratio(10.5, 10));
```

```text
3.12301143339
```

- **Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### `gamma_sign`

- **In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.
- **Call:** `y = ricemath.special.gamma_sign(x)` or `[y, err] = ricemath.special.gamma_sign(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | a real number | Must be finite. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. `1` if gamma(x) is positive, `-1` if it is negative. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: `x` is 0 or a negative whole number. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_sign(-2.5));
```

```text
-1
```

- **Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### `hurwitz_zeta`

- **In plain words:** Gives the Hurwitz zeta function: the sum of 1 / (q + k)^s for k = 0, 1, 2 and so on.
- **Call:** `y = ricemath.special.hurwitz_zeta(s, q)` or `[y, err] = ricemath.special.hurwitz_zeta(s, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | real `double`, `single` or logical; any array size | none | exponent | Finite and greater than 1. |
  | `q` | real `double`, `single` or logical; any array size | none | shift | Finite and greater than 0. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of the sum. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `s` or `q` is not valid. Use an input inside the limits in the Inputs table.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.hurwitz_zeta(2, 1.5));
```

```text
0.934802200545
```

- **Method:** A sum of terms, with a correction for the rest of the sum.

### `ln_beta`

- **In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.
- **Call:** `y = ricemath.special.ln_beta(a, b)` or `[y, err] = ricemath.special.ln_beta(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | real `double`, `single` or logical; any array size | none | shape | Must be finite and greater than 0. |
  | `b` | real `double`, `single` or logical; any array size | none | shape | Must be finite and greater than 0. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of ln(beta(a, b)). The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `a` or `b` is not finite or not above 0. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: The result is not finite in the type. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_beta(100, 200));
```

```text
-192.134192275
```

- **Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### `ln_binomial`

- **In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too large to store.
- **Call:** `y = ricemath.special.ln_binomial(n, k)` or `[y, err] = ricemath.special.ln_binomial(n, k)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | real `double`, `single` or logical; any array size | none | real number | Finite and greater than -1. n - k must be greater than -1. |
  | `k` | real `double`, `single` or logical; any array size | none | real number | Finite and greater than -1. n - k must be greater than -1. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of ln of the binomial coefficient. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `n` or `k` is not valid. Use an input inside the limits in the Inputs table.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_binomial(100, 40));
```

```text
64.7905624171
```

- **Method:** The log-gamma function: ln_gamma(n + 1) - ln_gamma(k + 1) - ln_gamma(n - k + 1).

### `ln_erfc`

- **In plain words:** Gives the natural logarithm of erfc. Use it when erfc is too small to store.
- **Call:** `y = ricemath.special.ln_erfc(x)` or `[y, err] = ricemath.special.ln_erfc(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | real number | Finite. Positive infinity gives no value. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of ln(erfc(x)). The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: The result has no finite value. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_erfc(5));
```

```text
-27.2008895455
```

- **Method:** The logarithm of the complementary error function, kept exact for large `x`.

### `ln_gamma`

- **In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.
- **Call:** `y = ricemath.special.ln_gamma(x)` or `[y, err] = ricemath.special.ln_gamma(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | a real number | Must be finite. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: `x` is 0 or a negative whole number. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_gamma(1000));
```

```text
5905.22042321
```

- **Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### `ln_normal_cdf`

- **In plain words:** Gives the natural logarithm of the standard normal chance below `x`. Use it when that chance is too small to store.
- **Call:** `y = ricemath.special.ln_normal_cdf(x)` or `[y, err] = ricemath.special.ln_normal_cdf(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | real number, in units of the spread | Finite. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of ln(normal_cdf(x)). It is 0 or less. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_normal_cdf(-10));
```

```text
-53.2312851505
```

- **Method:** The logarithm of normal_cdf, kept exact for very negative `x`.

### `ln_normal_quantile`

- **In plain words:** Answers this question: which `x` gives a normal chance with the natural logarithm `ln_p`? Use it when the chance is too small to store.
- **Call:** `y = ricemath.special.ln_normal_quantile(ln_p)` or `[y, err] = ricemath.special.ln_normal_quantile(ln_p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ln_p` | real `double`, `single` or logical; any array size | none | natural logarithm of a chance | Finite and 0 or less. Zero gives no value. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The `x` with `ln(normal_cdf(x)) = ln_p`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `ln_p` is not valid. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: `ln_p` is 0. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_normal_quantile(-2));
```

```text
-1.1015196285
```

- **Method:** The inverse of ln_normal_cdf.

### `ln_pochhammer`

- **In plain words:** Gives the natural logarithm of the rising factorial. Use it when the rising factorial is too large to store.
- **Call:** `y = ricemath.special.ln_pochhammer(x, n)` or `[y, err] = ricemath.special.ln_pochhammer(x, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | start value | Finite and greater than 0. |
  | `n` | real `double`, `single` or logical; any array size | none | number of steps | Finite and 0 or more. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of ln of pochhammer(x, n). The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` or `n` is not valid. Use an input inside the limits in the Inputs table.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_pochhammer(2.5, 10));
```

```text
18.4496646415
```

- **Method:** The log-gamma function: ln_gamma(x + n) - ln_gamma(x).

### `normal_cdf`

- **In plain words:** Gives the chance that a standard normal random value is at most `x`. A standard normal value has mean 0 and spread 1.
- **Call:** `y = ricemath.special.normal_cdf(x)` or `[y, err] = ricemath.special.normal_cdf(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | real number, in units of the spread | Finite. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. A value from 0 to 1. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.normal_cdf(1.5));
```

```text
0.933192798731
```

- **Method:** normal_cdf(x) is erfc(-x / sqrt(2)) / 2.

### `normal_quantile`

- **In plain words:** Answers this question: which `x` gives `normal_cdf(x) = p`? Use it to find a limit for a given chance.
- **Call:** `y = ricemath.special.normal_quantile(p)` or `[y, err] = ricemath.special.normal_quantile(p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | real `double`, `single` or logical; any array size | none | chance | Finite, from 0 to 1. The ends 0 and 1 give no value. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The `x` with `normal_cdf(x) = p`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `p` is not valid. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: `p` is 0 or 1. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.normal_quantile(0.975));
```

```text
1.95996398454
```

- **Method:** The inverse of normal_cdf.

### `normal_quantile_upper`

- **In plain words:** Answers this question: which `x` leaves the chance `q` above it? Use it when you know the upper tail chance.
- **Call:** `y = ricemath.special.normal_quantile_upper(q)` or `[y, err] = ricemath.special.normal_quantile_upper(q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | real `double`, `single` or logical; any array size | none | upper tail chance | Finite, from 0 to 1. The ends 0 and 1 give no value. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The `x` with `1 - normal_cdf(x) = q`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `q` is not valid. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: `q` is 0 or 1. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.normal_quantile_upper(0.025));
```

```text
1.95996398454
```

- **Method:** The inverse of the upper tail of the normal distribution.

### `pochhammer`

- **In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.
- **Call:** `y = ricemath.special.pochhammer(x, n)` or `[y, err] = ricemath.special.pochhammer(x, n)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | start of the product | Must be finite and greater than 0. |
  | `n` | real `double`, `single` or logical; any array size | none | count of factors | Must be finite and at least 0. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of gamma(x + n) / gamma(x). The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite or not above 0. Use an input inside the limits in the Inputs table.
  - `ricemath:special:invalid_input`: `n` is not finite or below 0. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: The result is larger than the biggest number of the type. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.pochhammer(2.5, 4));
```

```text
216.5625
```

- **Method:** It uses the gamma ratio method.

### `polygamma`

- **In plain words:** Gives the derivative of digamma of order `n`. Order 0 is digamma and order 1 is trigamma.
- **Call:** `y = ricemath.special.polygamma(n, x)` or `[y, err] = ricemath.special.polygamma(n, x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | whole number, `double` or `single` | none | order | A whole number from 0 to 64. |
  | `x` | real `double`, `single` or logical; any array size | none | real number | Finite. Must be greater than 0 when n is 2 or more. Poles give no value. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of the polygamma function. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `n` or `x` is not valid. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: `x` is a pole. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.polygamma(2, 3.5));
```

```text
-0.108204051642
```

- **Method:** The Hurwitz zeta function: the n-th derivative is (-1)^(n+1) n! times hurwitz_zeta(n + 1, x).

### `student_t_cdf`

- **In plain words:** Gives the chance that a Student t random value is at most `t`. Use it for the p-value of a t test.
- **Call:** `y = ricemath.special.student_t_cdf(df, t)` or `[y, err] = ricemath.special.student_t_cdf(df, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `df` | real `double`, `single` or logical; any array size | none | degrees of freedom | Finite and greater than 0. |
  | `t` | real `double`, `single` or logical; any array size | none | test value | Finite. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. A value from 0 to 1. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `df` or `t` is not valid. Use an input inside the limits in the Inputs table.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.student_t_cdf(5, 2));
```

```text
0.949030260585
```

- **Method:** The incomplete beta function, beta_inc, with the shapes df / 2 and 1 / 2.

### `trigamma`

- **In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.
- **Call:** `y = ricemath.special.trigamma(x)` or `[y, err] = ricemath.special.trigamma(x)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | real `double`, `single` or logical; any array size | none | a real number | Must be finite. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of trigamma at `x`. It is positive for `x > 0`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `x` is not finite. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: `x` is 0 or a negative whole number. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.trigamma(1));
```

```text
1.64493406685
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `zeta`

- **In plain words:** Gives the Riemann zeta function: the sum of 1 / k^s for k = 1, 2, 3 and so on, continued to all real `s`.
- **Call:** `y = ricemath.special.zeta(s)` or `[y, err] = ricemath.special.zeta(s)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | real `double`, `single` or logical; any array size | none | real exponent | Finite. The value 1 is a pole and gives no value. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of zeta at `s`. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `s` is not finite. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: `s` is 1. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.zeta(2));
```

```text
1.64493406685
```

- **Method:** A sum of terms and a reflection formula for negative `s`.

### `zetac`

- **In plain words:** Gives zeta(s) - 1. Use it when `s` is large and zeta(s) is very close to 1.
- **Call:** `y = ricemath.special.zetac(s)` or `[y, err] = ricemath.special.zetac(s)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | real `double`, `single` or logical; any array size | none | real exponent | Finite. The value 1 is a pole and gives no value. |

- **Result:** `y`, `double` (`single` when an input is `single`), same size as the inputs, no unit. The value of zeta(s) - 1. The second output `err` is empty on success.
- **Errors:**
  - `ricemath:special:invalid_input`: `s` is not finite. Use an input inside the limits in the Inputs table.
  - `ricemath:special:no_value`: `s` is 1. Move the input away from the pole or the end point, or use a smaller input.
  - In an array call, the first error discards the whole result.
- **Example:**

<!-- run example -->
```matlab
fprintf('%.12g\n', ricemath.special.zetac(10));
```

```text
0.000994575127818
```

- **Method:** The same method as zeta, with the 1 taken out of the sum.

### `version`

- **In plain words:** Gives the version of the library as text.
- **Call:** `ricemath.special.version()`
- **Inputs:** none.
- **Result:** a character vector.
- **Errors:** none.
- **Example:** `ricemath.special.version()` gives the version text of the build.
- **Method:** It reads the version of the C library.

## Errors

Every function accepts one or two outputs. In the one-output form, an error throws. In the two-output form, `y` is empty and `err` is a struct. The two-output form does not throw for a library error.

| Field of `err` | Meaning |
|---|---|
| `status` | The full C return code, with the argument position when there is one. |
| `kind_name` | The kind of error, such as `invalid_input`, `no_value` or `no_convergence`. |
| `field` | The name of the argument, empty if none. |
| `reason` | The explanation of the library. |
| `message` | The text that the thrown error also has. |

Thrown identifiers: `ricemath:special:invalid_input`, `ricemath:special:no_value`, `ricemath:special:no_convergence`, `ricemath:special:null_pointer`, `ricemath:special:panic` and `ricemath:special:unknown_error`. A wrong shape, type or number of arguments throws `ricemath:special:usage`. Usage errors and invalid unsigned integer conversions throw even with two outputs.

To catch an error, use `try` and `catch` and read `caught.identifier`, as in the Quick start. Or use the two-output form and test `isempty(err)`.

## Number types

- `double` input gives `double` output. The library uses the 64-bit C function.
- If any argument is `single`, the library rounds the real arguments to `single`, uses the 32-bit C function, and returns `single`.
- Logical input is read as numbers. Sparse input becomes full.
- The orders `n` of `polygamma` and `expint_en` are whole numbers from 0 to 4294967295.

## Accuracy

The results have the same bits as the results of the Rust library, because the gateway calls the same C functions. The tests replay every reference row, in `double` and `single`, and compare the bits of the results, the error codes and the messages.

The reference rows come from mpmath at 60 or more digits, other identities and scipy.special. They cover the 21 root functions of the library with 7,196 rows: 4,057 in `double` and 3,139 in `single`. The report gives, for each function, the largest error divided by `eps * scale`, where `scale` includes the sensitivity of the input. The largest value is 6.312 in `double` (`beta`) and 18.44 in `single` (`beta_inc_inv`). These are results at the tested inputs, not a guarantee over the whole domain. See the [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json).

## Release notes

Newest first. The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.md).

- **Unreleased:** plain-language pages for each function and a page for each language.
- **0.1.1 (2026-12-08):** the MATLAB and Octave package has 44 functions for `double` and `single`, the error struct, and the package build for Octave. It is in this repository only, not in a package registry.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-special/issues).

## Technical notes

### C exports

| C exports (double / single) | MATLAB / Octave call |
|---|---|
| `rm_special_beta` / `rm_special_beta_f32` | `ricemath.special.beta(a, b)` |
| `rm_special_beta_inc` / `rm_special_beta_inc_f32` | `ricemath.special.beta_inc(a, b, x)` |
| `rm_special_beta_inc_c` / `rm_special_beta_inc_c_f32` | `ricemath.special.beta_inc_c(a, b, x)` |
| `rm_special_beta_inc_inv` / `rm_special_beta_inc_inv_f32` | `ricemath.special.beta_inc_inv(a, b, p)` |
| `rm_special_binomial` / `rm_special_binomial_f32` | `ricemath.special.binomial(n, k)` |
| `rm_special_binomial_cdf` / `rm_special_binomial_cdf_f32` | `ricemath.special.binomial_cdf(k, n, p)` |
| `rm_special_dawson` / `rm_special_dawson_f32` | `ricemath.special.dawson(x)` |
| `rm_special_digamma` / `rm_special_digamma_f32` | `ricemath.special.digamma(x)` |
| `rm_special_dilog` / `rm_special_dilog_f32` | `ricemath.special.dilog(x)` |
| `rm_special_dirichlet_eta` / `rm_special_dirichlet_eta_f32` | `ricemath.special.dirichlet_eta(s)` |
| `rm_special_erf` / `rm_special_erf_f32` | `ricemath.special.erf(x)` |
| `rm_special_erf_inv` / `rm_special_erf_inv_f32` | `ricemath.special.erf_inv(p)` |
| `rm_special_erfc` / `rm_special_erfc_f32` | `ricemath.special.erfc(x)` |
| `rm_special_erfc_inv` / `rm_special_erfc_inv_f32` | `ricemath.special.erfc_inv(q)` |
| `rm_special_erfcx` / `rm_special_erfcx_f32` | `ricemath.special.erfcx(x)` |
| `rm_special_erfi` / `rm_special_erfi_f32` | `ricemath.special.erfi(x)` |
| `rm_special_expint_e1` / `rm_special_expint_e1_f32` | `ricemath.special.expint_e1(x)` |
| `rm_special_expint_en` / `rm_special_expint_en_f32` | `ricemath.special.expint_en(n, x)` |
| `rm_special_f_cdf` / `rm_special_f_cdf_f32` | `ricemath.special.f_cdf(d1, d2, x)` |
| `rm_special_f_sf` / `rm_special_f_sf_f32` | `ricemath.special.f_sf(d1, d2, x)` |
| `rm_special_gamma` / `rm_special_gamma_f32` | `ricemath.special.gamma(x)` |
| `rm_special_gamma_p` / `rm_special_gamma_p_f32` | `ricemath.special.gamma_p(a, x)` |
| `rm_special_gamma_p_inv` / `rm_special_gamma_p_inv_f32` | `ricemath.special.gamma_p_inv(a, p)` |
| `rm_special_gamma_q` / `rm_special_gamma_q_f32` | `ricemath.special.gamma_q(a, x)` |
| `rm_special_gamma_q_inv` / `rm_special_gamma_q_inv_f32` | `ricemath.special.gamma_q_inv(a, q)` |
| `rm_special_gamma_ratio` / `rm_special_gamma_ratio_f32` | `ricemath.special.gamma_ratio(a, b)` |
| `rm_special_gamma_sign` / `rm_special_gamma_sign_f32` | `ricemath.special.gamma_sign(x)` |
| `rm_special_hurwitz_zeta` / `rm_special_hurwitz_zeta_f32` | `ricemath.special.hurwitz_zeta(s, q)` |
| `rm_special_ln_beta` / `rm_special_ln_beta_f32` | `ricemath.special.ln_beta(a, b)` |
| `rm_special_ln_binomial` / `rm_special_ln_binomial_f32` | `ricemath.special.ln_binomial(n, k)` |
| `rm_special_ln_erfc` / `rm_special_ln_erfc_f32` | `ricemath.special.ln_erfc(x)` |
| `rm_special_ln_gamma` / `rm_special_ln_gamma_f32` | `ricemath.special.ln_gamma(x)` |
| `rm_special_ln_normal_cdf` / `rm_special_ln_normal_cdf_f32` | `ricemath.special.ln_normal_cdf(x)` |
| `rm_special_ln_normal_quantile` / `rm_special_ln_normal_quantile_f32` | `ricemath.special.ln_normal_quantile(ln_p)` |
| `rm_special_ln_pochhammer` / `rm_special_ln_pochhammer_f32` | `ricemath.special.ln_pochhammer(x, n)` |
| `rm_special_normal_cdf` / `rm_special_normal_cdf_f32` | `ricemath.special.normal_cdf(x)` |
| `rm_special_normal_quantile` / `rm_special_normal_quantile_f32` | `ricemath.special.normal_quantile(p)` |
| `rm_special_normal_quantile_upper` / `rm_special_normal_quantile_upper_f32` | `ricemath.special.normal_quantile_upper(q)` |
| `rm_special_pochhammer` / `rm_special_pochhammer_f32` | `ricemath.special.pochhammer(x, n)` |
| `rm_special_polygamma` / `rm_special_polygamma_f32` | `ricemath.special.polygamma(n, x)` |
| `rm_special_student_t_cdf` / `rm_special_student_t_cdf_f32` | `ricemath.special.student_t_cdf(df, t)` |
| `rm_special_trigamma` / `rm_special_trigamma_f32` | `ricemath.special.trigamma(x)` |
| `rm_special_zeta` / `rm_special_zeta_f32` | `ricemath.special.zeta(s)` |
| `rm_special_zetac` / `rm_special_zetac_f32` | `ricemath.special.zetac(s)` |
| `rm_special_version` | `ricemath.special.version()` |

`rm_special_error_kind` and `rm_special_error_kind_name` are C utilities used inside the gateway. The public error form shows the status and the kind name.

### Bits

The gateway calls the same C exports as the other bindings. Double results keep the Rust f64 bits. Single results keep the Rust f32 bits, with the sign of zero. Tests replay all reference records of the Rust producer in both precisions. This proves equality at those inputs. It is not an accuracy proof over the whole domain. See the [accuracy discussion](https://github.com/ricemath/ricemath-special/blob/main/README.md#accuracy-and-validation).

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Its MATLAB steps check the generated files with `python3 -I tools/matlab/gen_mex.py --check`, run `mh_style matlab`, `mh_lint matlab` and `mh_metric --ci matlab` when installed, and lint the gateway C with strict GCC warnings, clang-tidy and cppcheck when available. The gate builds the MEX gateway, makes the Rust results and runs every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-special-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_SPECIAL_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` checks the Quick start program against `matlab/examples/example.m`. It runs every example of this page that has the marker `<!-- run example -->` and compares its output with the text block after it. It checks that every function name from `--list` has a section. A changed output line reports its document line number. `test_pkg.m` builds, installs, loads, calls and uninstalls the package with temporary registries; `onCleanup` removes the temporary directories. The Octave tests run in under one minute. MATLAB lint exceptions need a reason and use only `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. Running `checkcode` is an owner step (D54).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
