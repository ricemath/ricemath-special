# Math::RiceMath::Special, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

`Math::RiceMath::Special` is the Perl module of `ricemath-special`. It has 153 functions. Each has a `f64` form and a `f32` form.

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.
The library needs no other package. It allocates no memory and it works without the standard library.

## Install

Install the C library before you install the Perl module. Download a prebuilt library from [the release page](https://github.com/ricemath/ricemath-special/releases). Set `RICEMATH_SPECIAL_LIB` to its file path. You can also install the C library on your system and let the loader find it.

Install the Perl module from CPAN with [cpanm](https://metacpan.org/pod/Math::RiceMath::Special):

```sh
cpanm Math::RiceMath::Special
```

If the registry does not have this version, build it from the source:

You can also build the shared library and module from a repository checkout:

```sh
git clone https://github.com/ricemath/ricemath-special.git
cd ricemath-special
cargo build --release -p ricemath-special-capi
perl -Iperl/lib perl/examples/example.pl
```

- Perl 5.20 or later is needed. The module needs FFI::Platypus 2.00 or later.
- A Rust toolchain (`cargo`) builds the shared library. After that, the module needs no C compiler.
- It runs on each platform where `cargo` builds the library and FFI::Platypus works.
- By default the module loads the library from `target/release/`. To choose another file, set `RICEMATH_SPECIAL_LIB` before you load the module.
- Import the names that you need:

```perl
use Math::RiceMath::Special qw(erf gamma);
```

## Quick start

The first program gets results. It ends with an error. The text after it is its output.


```perl
#!/usr/bin/perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::Special qw(erf gamma beta_inc student_t_cdf zeta erf_inv);

# Five typical calls of different functions, with fixed output.
printf "erf(0.5) = %.10f\n",            erf(0.5);
printf "gamma(5) = %.10f\n",            gamma(5);
printf "beta_inc(2, 3, 0.4) = %.10f\n", beta_inc( 2, 3, 0.4 );
printf "student_t_cdf(1, 1) = %.10f\n", student_t_cdf( 1, 1 );
printf "zeta(2) = %.10f\n",             zeta(2);

# An input outside the domain throws an object that tells the reason.
my $ok  = eval { erf_inv(2); 1 };
my $err = $@;
if ( !$ok && ref $err && $err->isa('Math::RiceMath::Special::Error::InvalidInput') ) {
    say 'caught: ',    ref $err;
    say 'kind_name: ', $err->kind_name;
}
```

<!-- expected output of perl/examples/example.pl -->

```text
erf(0.5) = 0.5204998778
gamma(5) = 24.0000000000
beta_inc(2, 3, 0.4) = 0.5248000000
student_t_cdf(1, 1) = 0.7500000000
zeta(2) = 1.6449340668
caught: Math::RiceMath::Special::Error::InvalidInput
kind_name: invalid_input
```

## Functions

Each function takes plain numbers and returns one number. Each function has a `f64` form (the name) and a `f32` form (the name with the suffix `_f32`). A call with a wrong number of arguments throws `InvalidInput`.

| Function | f32 form |
|---|---|
| [`beta`](#beta) | `beta_f32` |
| [`ln_beta`](#ln_beta) | `ln_beta_f32` |
| [`beta_inc_inv`](#beta_inc_inv) | `beta_inc_inv_f32` |
| [`chi2_cdf`](#chi2_cdf) | `chi2_cdf_f32` |
| [`chi2_sf`](#chi2_sf) | `chi2_sf_f32` |
| [`chi_square_quantile`](#chi_square_quantile) | `chi_square_quantile_f32` |
| [`chi_square_quantile_upper`](#chi_square_quantile_upper) | `chi_square_quantile_upper_f32` |
| [`poisson_cdf`](#poisson_cdf) | `poisson_cdf_f32` |
| [`poisson_sf`](#poisson_sf) | `poisson_sf_f32` |
| [`student_t_sf`](#student_t_sf) | `student_t_sf_f32` |
| [`student_t_ppf`](#student_t_ppf) | `student_t_ppf_f32` |
| [`student_t_two_sided_quantile`](#student_t_two_sided_quantile) | `student_t_two_sided_quantile_f32` |
| [`gamma_dist_cdf`](#gamma_dist_cdf) | `gamma_dist_cdf_f32` |
| [`gamma_dist_sf`](#gamma_dist_sf) | `gamma_dist_sf_f32` |
| [`gamma_dist_quantile`](#gamma_dist_quantile) | `gamma_dist_quantile_f32` |
| [`f_quantile`](#f_quantile) | `f_quantile_f32` |
| [`f_quantile_upper`](#f_quantile_upper) | `f_quantile_upper_f32` |
| [`binomial_sf`](#binomial_sf) | `binomial_sf_f32` |
| [`neg_binomial_cdf`](#neg_binomial_cdf) | `neg_binomial_cdf_f32` |
| [`erf`](#erf) | `erf_f32` |
| [`erfc`](#erfc) | `erfc_f32` |
| [`erf_inv`](#erf_inv) | `erf_inv_f32` |
| [`erfc_inv`](#erfc_inv) | `erfc_inv_f32` |
| [`normal_quantile`](#normal_quantile) | `normal_quantile_f32` |
| [`normal_quantile_upper`](#normal_quantile_upper) | `normal_quantile_upper_f32` |
| [`ln_normal_quantile`](#ln_normal_quantile) | `ln_normal_quantile_f32` |
| [`erfcx`](#erfcx) | `erfcx_f32` |
| [`dawson`](#dawson) | `dawson_f32` |
| [`erfi`](#erfi) | `erfi_f32` |
| [`ln_erfc`](#ln_erfc) | `ln_erfc_f32` |
| [`normal_cdf`](#normal_cdf) | `normal_cdf_f32` |
| [`ln_normal_cdf`](#ln_normal_cdf) | `ln_normal_cdf_f32` |
| [`gamma`](#gamma) | `gamma_f32` |
| [`ln_gamma`](#ln_gamma) | `ln_gamma_f32` |
| [`gamma_sign`](#gamma_sign) | `gamma_sign_f32` |
| [`gamma_p_inv`](#gamma_p_inv) | `gamma_p_inv_f32` |
| [`gamma_q_inv`](#gamma_q_inv) | `gamma_q_inv_f32` |
| [`gamma_ratio`](#gamma_ratio) | `gamma_ratio_f32` |
| [`pochhammer`](#pochhammer) | `pochhammer_f32` |
| [`binomial`](#binomial) | `binomial_f32` |
| [`ln_binomial`](#ln_binomial) | `ln_binomial_f32` |
| [`ln_pochhammer`](#ln_pochhammer) | `ln_pochhammer_f32` |
| [`beta_inc`](#beta_inc) | `beta_inc_f32` |
| [`beta_inc_c`](#beta_inc_c) | `beta_inc_c_f32` |
| [`student_t_cdf`](#student_t_cdf) | `student_t_cdf_f32` |
| [`f_cdf`](#f_cdf) | `f_cdf_f32` |
| [`f_sf`](#f_sf) | `f_sf_f32` |
| [`binomial_cdf`](#binomial_cdf) | `binomial_cdf_f32` |
| [`expint_en`](#expint_en) | `expint_en_f32` |
| [`expint_e1`](#expint_e1) | `expint_e1_f32` |
| [`gamma_p`](#gamma_p) | `gamma_p_f32` |
| [`gamma_q`](#gamma_q) | `gamma_q_f32` |
| [`digamma`](#digamma) | `digamma_f32` |
| [`trigamma`](#trigamma) | `trigamma_f32` |
| [`polygamma`](#polygamma) | `polygamma_f32` |
| [`hurwitz_zeta`](#hurwitz_zeta) | `hurwitz_zeta_f32` |
| [`zeta`](#zeta) | `zeta_f32` |
| [`zetac`](#zetac) | `zetac_f32` |
| [`dilog`](#dilog) | `dilog_f32` |
| [`dirichlet_eta`](#dirichlet_eta) | `dirichlet_eta_f32` |
| [`struve_h0`](#struve-functions) | `struve_h0_f32` |
| [`struve_h1`](#struve-functions) | `struve_h1_f32` |
| [`struve_l0`](#struve-functions) | `struve_l0_f32` |
| [`struve_l1`](#struve-functions) | `struve_l1_f32` |
| [`airy_ai`](#airy-functions) | `airy_ai_f32` |
| [`airy_aip`](#airy-functions) | `airy_aip_f32` |
| [`airy_bi`](#airy-functions) | `airy_bi_f32` |
| [`airy_bip`](#airy-functions) | `airy_bip_f32` |
| [`airy_aie`](#airy-functions) | `airy_aie_f32` |
| [`airy_aipe`](#airy-functions) | `airy_aipe_f32` |
| [`airy_bie`](#airy-functions) | `airy_bie_f32` |
| [`airy_bipe`](#airy-functions) | `airy_bipe_f32` |
| [`airy`](#airy-functions-as-a-list) | `airy_f32` |
| [`airy_scaled`](#airy-functions-as-a-list) | `airy_scaled_f32` |
| [`airy_ai_zeros`](#airy-zeros) | `airy_ai_zeros_f32` |
| [`airy_aip_zeros`](#airy-zeros) | `airy_aip_zeros_f32` |
| [`airy_bi_zeros`](#airy-zeros) | `airy_bi_zeros_f32` |
| [`airy_bip_zeros`](#airy-zeros) | `airy_bip_zeros_f32` |
| [`bessel_j0`](#bessel-functions-of-order-0-and-1) | `bessel_j0_f32` |
| [`bessel_j1`](#bessel-functions-of-order-0-and-1) | `bessel_j1_f32` |
| [`bessel_y0`](#bessel-functions-of-order-0-and-1) | `bessel_y0_f32` |
| [`bessel_y1`](#bessel-functions-of-order-0-and-1) | `bessel_y1_f32` |
| [`bessel_i0`](#bessel-functions-of-order-0-and-1) | `bessel_i0_f32` |
| [`bessel_i1`](#bessel-functions-of-order-0-and-1) | `bessel_i1_f32` |
| [`bessel_i0e`](#bessel-functions-of-order-0-and-1) | `bessel_i0e_f32` |
| [`bessel_i1e`](#bessel-functions-of-order-0-and-1) | `bessel_i1e_f32` |
| [`bessel_k0`](#bessel-functions-of-order-0-and-1) | `bessel_k0_f32` |
| [`bessel_k1`](#bessel-functions-of-order-0-and-1) | `bessel_k1_f32` |
| [`bessel_k0e`](#bessel-functions-of-order-0-and-1) | `bessel_k0e_f32` |
| [`bessel_k1e`](#bessel-functions-of-order-0-and-1) | `bessel_k1e_f32` |
| [`bessel_j_fill`](#bessel-fill-functions) | `bessel_j_fill_f32` |
| [`bessel_y_fill`](#bessel-fill-functions) | `bessel_y_fill_f32` |
| [`bessel_i_fill`](#bessel-fill-functions) | `bessel_i_fill_f32` |
| [`bessel_ie_fill`](#bessel-fill-functions) | `bessel_ie_fill_f32` |
| [`bessel_k_fill`](#bessel-fill-functions) | `bessel_k_fill_f32` |
| [`bessel_ke_fill`](#bessel-fill-functions) | `bessel_ke_fill_f32` |
| [`spherical_bessel_j`](#spherical-bessel-functions) | `spherical_bessel_j_f32` |
| [`spherical_bessel_y`](#spherical-bessel-functions) | `spherical_bessel_y_f32` |
| [`hyp1f1`](#hyp1f1) | `hyp1f1_f32` |
| [`hyp1f1_regularized`](#hyp1f1_regularized) | `hyp1f1_regularized_f32` |
| [`hyperu`](#hyperu) | `hyperu_f32` |
| [`hyp2f1`](#hyp2f1) | `hyp2f1_f32` |
| [`hyp2f1_regularized`](#hyp2f1_regularized) | `hyp2f1_regularized_f32` |
| [`polylog`](#polylog) | `polylog_f32` |
| [`fermi_dirac`](#fermi_dirac) | `fermi_dirac_f32` |
| [`fermi_dirac_minus_half`](#fermi_dirac_minus_half) | `fermi_dirac_minus_half_f32` |
| [`fermi_dirac_half`](#fermi_dirac_half) | `fermi_dirac_half_f32` |
| [`fermi_dirac_three_halves`](#fermi_dirac_three_halves) | `fermi_dirac_three_halves_f32` |
| [`bose_einstein`](#bose_einstein) | `bose_einstein_f32` |

### `beta`

- **In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

- **Call:** `my $result = beta($a, $b);`, after `use Math::RiceMath::Special qw(beta);`. Call `beta_f32($a, $b)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | no unit | Shape | It must be finite and greater than 0. |
| `b` | number | no unit | Shape | It must be finite and greater than 0. |

- **Result:** One number. It has no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `a` or `b` is not finite or not above 0. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The result is larger than the biggest number of the type. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(beta);
printf "%.10g\n", beta(2, 3);
```

```text
0.08333333333
```

- **Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### `ln_beta`

- **In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

- **Call:** `my $result = ln_beta($a, $b);`, after `use Math::RiceMath::Special qw(ln_beta);`. Call `ln_beta_f32($a, $b)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | no unit | Shape | It must be finite and greater than 0. |
| `b` | number | no unit | Shape | It must be finite and greater than 0. |

- **Result:** One number. It has no unit. The value of ln(beta(a, b)).
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `a` or `b` is not finite or not above 0. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The result is not finite in the type. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(ln_beta);
printf "%.10g\n", ln_beta(2, 3);
```

```text
-2.48490665
```

- **Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### `beta_inc_inv`

- **In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

- **Call:** `my $result = beta_inc_inv($a, $b, $p);`, after `use Math::RiceMath::Special qw(beta_inc_inv);`. Call `beta_inc_inv_f32($a, $b, $p)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | no unit | Shape | It must be finite and greater than 0. |
| `b` | number | no unit | Shape | It must be finite and greater than 0. |
| `p` | number | no unit | A chance | It must be finite and from 0 to 1. Do not use percent. |

- **Result:** One number. It has no unit. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `a`, `b` or `p` is not valid. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: The solver does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::NoValue`: A step has no finite value. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(beta_inc_inv);
printf "%.10g\n", beta_inc_inv(2, 3, 0.5248);
```

```text
0.4
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `erf`

- **In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

- **Call:** `my $result = erf($x);`, after `use Math::RiceMath::Special qw(erf);`. Call `erf_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | A real number | It must be finite. |

- **Result:** One number. It has no unit. A value from -1 to 1. It is 0 at `x = 0`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(erf);
printf "%.10g\n", erf(0.5);
```

```text
0.5204998778
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfc`

- **In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

- **Call:** `my $result = erfc($x);`, after `use Math::RiceMath::Special qw(erfc);`. Call `erfc_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | A real number | It must be finite. |

- **Result:** One number. It has no unit. A value from 0 to 2.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(erfc);
printf "%.10g\n", erfc(0.5);
```

```text
0.4795001222
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erf_inv`

- **In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

- **Call:** `my $result = erf_inv($p);`, after `use Math::RiceMath::Special qw(erf_inv);`. Call `erf_inv_f32($p)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | no unit | A value of the error function | It must be finite and from -1 to 1. |

- **Result:** One number. It has no unit. The `x` with `erf(x) = p`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `p` is not finite or is outside -1 to 1. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(erf_inv);
printf "%.10g\n", erf_inv(0.5);
```

```text
0.4769362762
```

- **Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### `erfc_inv`

- **In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

- **Call:** `my $result = erfc_inv($q);`, after `use Math::RiceMath::Special qw(erfc_inv);`. Call `erfc_inv_f32($q)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number | no unit | A value of the complementary error function | It must be finite and from 0 to 2. |

- **Result:** One number. It has no unit. The `x` with `erfc(x) = q`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `q` is not finite or is outside 0 to 2. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(erfc_inv);
printf "%.10g\n", erfc_inv(0.5);
```

```text
0.4769362762
```

- **Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### `normal_quantile`

- **In plain words:** Gives the value `x` where the standard normal curve has a lower tail of `p`. Use it to turn a chance into a z-score.

- **Call:** `my $result = normal_quantile($p);`, after `use Math::RiceMath::Special qw(normal_quantile);`. Call `normal_quantile_f32($p)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | no unit | A chance | It must be finite and from 0 to 1. |

- **Result:** One number. It has no unit. The `x` with Phi(x) = p. Phi is the standard normal distribution function.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `p` is not finite or is outside 0 to 1. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: `p` is 0 or 1 (the answer is infinite). Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::NoConvergence`: The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(normal_quantile);
printf "%.10g\n", normal_quantile(0.975);
```

```text
1.959963985
```

- **Method:** The inverse of the error function, scaled by the square root of 2.

### `normal_quantile_upper`

- **In plain words:** Gives the value `x` where the standard normal curve has an upper tail of `q`. Use it for one-sided limits from a small chance.

- **Call:** `my $result = normal_quantile_upper($q);`, after `use Math::RiceMath::Special qw(normal_quantile_upper);`. Call `normal_quantile_upper_f32($q)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number | no unit | An upper-tail chance | It must be finite and from 0 to 1. |

- **Result:** One number. It has no unit. The `x` with 1 - Phi(x) = q.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `q` is not finite or is outside 0 to 1. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: `q` is 0 or 1. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::NoConvergence`: The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(normal_quantile_upper);
printf "%.10g\n", normal_quantile_upper(0.025);
```

```text
1.959963985
```

- **Method:** The inverse of the complementary error function, scaled by the square root of 2.

### `ln_normal_quantile`

- **In plain words:** Gives the value `x` where the natural logarithm of the lower tail of the standard normal curve is `ln_p`. Use it when the chance is too small to store.

- **Call:** `my $result = ln_normal_quantile($ln_p);`, after `use Math::RiceMath::Special qw(ln_normal_quantile);`. Call `ln_normal_quantile_f32($ln_p)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ln_p` | number | no unit | The natural logarithm of a chance | It must be finite and not positive. |

- **Result:** One number. It has no unit. The `x` with ln(Phi(x)) = ln_p.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `ln_p` is not finite or is positive. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: `ln_p` is 0. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::NoConvergence`: The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(ln_normal_quantile);
printf "%.10g\n", ln_normal_quantile(-0.05);
```

```text
1.656892797
```

- **Method:** An inverse of the logarithm of the normal distribution function.

### `erfcx`

- **In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

- **Call:** `my $result = erfcx($x);`, after `use Math::RiceMath::Special qw(erfcx);`. Call `erfcx_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | A real number | It must be finite. |

- **Result:** One number. It has no unit. A positive value. It is 1 at `x = 0`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The result is larger than the biggest number of the type, for a very negative `x`. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::NoConvergence`: The continued fraction does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(erfcx);
printf "%.10g\n", erfcx(2);
```

```text
0.2553956763
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `dawson`

- **In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

- **Call:** `my $result = dawson($x);`, after `use Math::RiceMath::Special qw(dawson);`. Call `dawson_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | A real number | It must be finite. |

- **Result:** One number. It has no unit. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(dawson);
printf "%.10g\n", dawson(1);
```

```text
0.5380795069
```

- **Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### `erfi`

- **In plain words:** Gives the imaginary error function, erfi(x) = 2 exp(x^2) Dawson(x) / sqrt(pi). It grows fast with `x`.

- **Call:** `my $result = erfi($x);`, after `use Math::RiceMath::Special qw(erfi);`. Call `erfi_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | A real number | It must be finite. |

- **Result:** One number. It has no unit. The value of erfi at `x`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The result is larger than the biggest number of the type. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(erfi);
printf "%.10g\n", erfi(1);
```

```text
1.650425759
```

- **Method:** The relation to the Dawson function.

### `ln_erfc`

- **In plain words:** Gives the natural logarithm of erfc(x). It keeps the answer exact for large `x`, where erfc is too small to store.

- **Call:** `my $result = ln_erfc($x);`, after `use Math::RiceMath::Special qw(ln_erfc);`. Call `ln_erfc_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | A real number | It must not be NaN and not minus infinity. |

- **Result:** One number. It has no unit. The value of ln(erfc(x)).
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is NaN or minus infinity. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: `x` is plus infinity or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::NoConvergence`: The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(ln_erfc);
printf "%.10g\n", ln_erfc(3);
```

```text
-10.72036304
```

- **Method:** A direct calculation for small `x` and the scaled function erfcx for large `x`.

### `normal_cdf`

- **In plain words:** Gives the chance that a standard normal random value is at most `x`. Use it for z-score tests.

- **Call:** `my $result = normal_cdf($x);`, after `use Math::RiceMath::Special qw(normal_cdf);`. Call `normal_cdf_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | A real number | It must be finite. |

- **Result:** One number. It has no unit. A value from 0 to 1: Phi(x) = erfc(-x / sqrt(2)) / 2.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(normal_cdf);
printf "%.10g\n", normal_cdf(1.96);
```

```text
0.9750021049
```

- **Method:** The relation Phi(x) = erfc(-x / sqrt(2)) / 2.

### `ln_normal_cdf`

- **In plain words:** Gives the natural logarithm of the standard normal distribution function. Use it when the chance is too small to store.

- **Call:** `my $result = ln_normal_cdf($x);`, after `use Math::RiceMath::Special qw(ln_normal_cdf);`. Call `ln_normal_cdf_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | A real number | It must be finite. |

- **Result:** One number. It has no unit. The value of ln(Phi(x)).
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::NoConvergence`: The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(ln_normal_cdf);
printf "%.10g\n", ln_normal_cdf(-10);
```

```text
-53.23128515
```

- **Method:** The relation ln(Phi(x)) = ln(erfc(-x / sqrt(2))) - ln(2).

### `gamma`

- **In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

- **Call:** `my $result = gamma($x);`, after `use Math::RiceMath::Special qw(gamma);`. Call `gamma_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | A real number | It must be finite (not NaN and not infinite). |

- **Result:** One number. It has no unit. The value of gamma at `x`. It is negative for some negative `x`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: `x` is 0 or a negative whole number. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(gamma);
printf "%.10g\n", gamma(5);
```

```text
24
```

- **Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### `ln_gamma`

- **In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

- **Call:** `my $result = ln_gamma($x);`, after `use Math::RiceMath::Special qw(ln_gamma);`. Call `ln_gamma_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | A real number | It must be finite. |

- **Result:** One number. It has no unit. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: `x` is 0 or a negative whole number. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(ln_gamma);
printf "%.10g\n", ln_gamma(1000);
```

```text
5905.220423
```

- **Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### `gamma_sign`

- **In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

- **Call:** `my $result = gamma_sign($x);`, after `use Math::RiceMath::Special qw(gamma_sign);`. Call `gamma_sign_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | A real number | It must be finite. |

- **Result:** One number. It has no unit. `1` if gamma(x) is positive, `-1` if it is negative.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: `x` is 0 or a negative whole number. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(gamma_sign);
printf "%.10g\n", gamma_sign(-1.5);
```

```text
1
```

- **Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### `gamma_p_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

- **Call:** `my $result = gamma_p_inv($a, $p);`, after `use Math::RiceMath::Special qw(gamma_p_inv);`. Call `gamma_p_inv_f32($a, $p)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | no unit | Shape | It must be finite and greater than 0. |
| `p` | number | no unit | A chance | It must be finite and from 0 to 1. |

- **Result:** One number. It has no unit. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `a` or `p` is not valid. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(gamma_p_inv);
printf "%.10g\n", gamma_p_inv(2, 0.5);
```

```text
1.67834699
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_q_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

- **Call:** `my $result = gamma_q_inv($a, $q);`, after `use Math::RiceMath::Special qw(gamma_q_inv);`. Call `gamma_q_inv_f32($a, $q)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | no unit | Shape | It must be finite and greater than 0. |
| `q` | number | no unit | A chance | It must be finite and from 0 to 1. |

- **Result:** One number. It has no unit. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `a` or `q` is not valid. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(gamma_q_inv);
printf "%.10g\n", gamma_q_inv(2, 0.99);
```

```text
0.1485547403
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_ratio`

- **In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

- **Call:** `my $result = gamma_ratio($a, $b);`, after `use Math::RiceMath::Special qw(gamma_ratio);`. Call `gamma_ratio_f32($a, $b)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | no unit | No unit | It must be finite and greater than 0. |
| `b` | number | no unit | No unit | It must be finite and greater than 0. |

- **Result:** One number. It has no unit. The value of gamma(a) / gamma(b).
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `a` or `b` is not finite or not above 0. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The result is larger than the biggest number of the type. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(gamma_ratio);
printf "%.10g\n", gamma_ratio(10.5, 10);
```

```text
3.123011433
```

- **Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### `pochhammer`

- **In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

- **Call:** `my $result = pochhammer($x, $n);`, after `use Math::RiceMath::Special qw(pochhammer);`. Call `pochhammer_f32($x, $n)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | Start of the product | It must be finite and greater than 0. |
| `n` | number | no unit | Count of factors | It must be finite and at least 0. |

- **Result:** One number. It has no unit. The value of gamma(x + n) / gamma(x).
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite or not above 0. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::InvalidInput`: `n` is not finite or below 0. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The result is larger than the biggest number of the type. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(pochhammer);
printf "%.10g\n", pochhammer(3, 4);
```

```text
360
```

- **Method:** It uses the gamma ratio method.

### `binomial`

- **In plain words:** Gives the binomial coefficient: the number of ways to choose `k` items from `n`. It also works for numbers that are not whole.

- **Call:** `my $result = binomial($n, $k);`, after `use Math::RiceMath::Special qw(binomial);`. Call `binomial_f32($n, $k)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | no unit | The number of items | It must be finite and greater than -1. |
| `k` | number | no unit | The number chosen | It must be finite and greater than -1, and n - k must be greater than -1. |

- **Result:** One number. It has no unit. The value of C(n, k).
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `n` or `k` is not finite or is out of range. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The result is larger than the biggest number of the type. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(binomial);
printf "%.10g\n", binomial(5, 2);
```

```text
10
```

- **Method:** The relation C(n, k) = 1 / ((n + 1) B(n - k + 1, k + 1)).

### `ln_binomial`

- **In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store.

- **Call:** `my $result = ln_binomial($n, $k);`, after `use Math::RiceMath::Special qw(ln_binomial);`. Call `ln_binomial_f32($n, $k)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | no unit | The number of items | It must be finite and greater than -1. |
| `k` | number | no unit | The number chosen | It must be finite and greater than -1, and n - k must be greater than -1. |

- **Result:** One number. It has no unit. The value of ln C(n, k). It is exactly 0 at the ends.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `n` or `k` is not finite or is out of range. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(ln_binomial);
printf "%.10g\n", ln_binomial(50, 25);
```

```text
32.47055651
```

- **Method:** The relation ln C(n, k) = -ln(n + 1) - ln B(n - k + 1, k + 1).

### `ln_pochhammer`

- **In plain words:** Gives the natural logarithm of the rising factorial (x)_n. Use it when (x)_n is too big to store.

- **Call:** `my $result = ln_pochhammer($x, $n);`, after `use Math::RiceMath::Special qw(ln_pochhammer);`. Call `ln_pochhammer_f32($x, $n)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | The start | It must be finite and greater than 0. |
| `n` | number | no unit | The number of steps | It must be finite and not negative. It need not be whole. |

- **Result:** One number. It has no unit. The value of ln Gamma(x + n) - ln Gamma(x). It is 0 for `n` = 0.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` or `n` is not valid. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(ln_pochhammer);
printf "%.10g\n", ln_pochhammer(3, 4);
```

```text
5.886104031
```

- **Method:** The difference of two log-gamma values.

### `beta_inc`

- **In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

- **Call:** `my $result = beta_inc($a, $b, $x);`, after `use Math::RiceMath::Special qw(beta_inc);`. Call `beta_inc_f32($a, $b, $x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | no unit | Shape | It must be finite and greater than 0. |
| `b` | number | no unit | Shape | It must be finite and greater than 0. |
| `x` | number | no unit | Upper limit | It must be finite and from 0 to 1. |

- **Result:** One number. It has no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `a`, `b` or `x` is not valid. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: The continued fraction does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::NoValue`: The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(beta_inc);
printf "%.10g\n", beta_inc(2, 3, 0.4);
```

```text
0.5248
```

- **Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### `beta_inc_c`

- **In plain words:** Gives the upper tail of the beta distribution: the chance that a beta-distributed value is above `x`. It keeps small tails exact.

- **Call:** `my $result = beta_inc_c($a, $b, $x);`, after `use Math::RiceMath::Special qw(beta_inc_c);`. Call `beta_inc_c_f32($a, $b, $x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | no unit | Shape | It must be finite and greater than 0. |
| `b` | number | no unit | Shape | It must be finite and greater than 0. |
| `x` | number | no unit | Limit | It must be finite and from 0 to 1. |

- **Result:** One number. It has no unit. A value from 0 to 1: 1 - beta_inc(a, b, x).
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `a`, `b` or `x` is not valid. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: The continued fraction does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::NoValue`: The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(beta_inc_c);
printf "%.10g\n", beta_inc_c(2, 3, 0.4);
```

```text
0.4752
```

- **Method:** The same continued fraction as `beta_inc`, taken on the upper side.

### `student_t_cdf`

- **In plain words:** Gives the chance that a Student t random value is at most `t`. Use it for t-tests.

- **Call:** `my $result = student_t_cdf($df, $t);`, after `use Math::RiceMath::Special qw(student_t_cdf);`. Call `student_t_cdf_f32($df, $t)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `df` | number | no unit | Degrees of freedom | It must be finite and greater than 0. |
| `t` | number | no unit | The limit | It must be finite. |

- **Result:** One number. It has no unit. A value from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `df` or `t` is not valid. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: The beta function does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::NoValue`: The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(student_t_cdf);
printf "%.10g\n", student_t_cdf(10, 2.228);
```

```text
0.9749941141
```

- **Method:** The incomplete beta function I(df / (df + t^2); df / 2, 1/2), on the smaller tail.

### `f_cdf`

- **In plain words:** Gives the chance that an F random value is at most `x`. Use it for F-tests (analysis of variance).

- **Call:** `my $result = f_cdf($d1, $d2, $x);`, after `use Math::RiceMath::Special qw(f_cdf);`. Call `f_cdf_f32($d1, $d2, $x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | number | no unit | Degrees of freedom of the numerator | It must be finite and greater than 0. |
| `d2` | number | no unit | Degrees of freedom of the denominator | It must be finite and greater than 0. |
| `x` | number | no unit | The limit | It must be finite and not negative. |

- **Result:** One number. It has no unit. A value from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `d1`, `d2` or `x` is not valid. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: The beta function does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::NoValue`: The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(f_cdf);
printf "%.10g\n", f_cdf(3, 10, 3.71);
```

```text
0.9500574946
```

- **Method:** The incomplete beta function I(d1 x / (d2 + d1 x); d1 / 2, d2 / 2).

### `f_sf`

- **In plain words:** Gives the chance that an F random value is above `x`. It is the p-value of an F-test and it keeps small tails exact.

- **Call:** `my $result = f_sf($d1, $d2, $x);`, after `use Math::RiceMath::Special qw(f_sf);`. Call `f_sf_f32($d1, $d2, $x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | number | no unit | Degrees of freedom of the numerator | It must be finite and greater than 0. |
| `d2` | number | no unit | Degrees of freedom of the denominator | It must be finite and greater than 0. |
| `x` | number | no unit | The limit | It must be finite and not negative. |

- **Result:** One number. It has no unit. A value from 0 to 1: 1 - f_cdf(d1, d2, x).
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `d1`, `d2` or `x` is not valid. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: The beta function does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::NoValue`: The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(f_sf);
printf "%.10g\n", f_sf(3, 10, 3.71);
```

```text
0.04994250539
```

- **Method:** The upper tail of the incomplete beta function.

### `binomial_cdf`

- **In plain words:** Gives the chance of at most `k` successes in `n` tries, when each try succeeds with chance `p`.

- **Call:** `my $result = binomial_cdf($k, $n, $p);`, after `use Math::RiceMath::Special qw(binomial_cdf);`. Call `binomial_cdf_f32($k, $n, $p)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number | no unit | The number of successes | It must be a finite whole number. |
| `n` | number | no unit | The number of tries | It must be a finite whole number, not negative. |
| `p` | number | no unit | The chance of one success | It must be from 0 to 1. |

- **Result:** One number. It has no unit. A value from 0 to 1. It is 0 below the support and 1 at or above `n`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `k`, `n` or `p` is not valid. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: The beta function does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::NoValue`: The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(binomial_cdf);
printf "%.10g\n", binomial_cdf(3, 10, 0.5);
```

```text
0.171875
```

- **Method:** The relation P(X <= k) = 1 - I(p; k + 1, n - k) with the incomplete beta function.

### `expint_en`

- **In plain words:** Gives the exponential integral E_n(x): the integral from 1 to infinity of exp(-x t) / t^n. It appears in heat flow and radiation transport.

- **Call:** `my $result = expint_en($n, $x);`, after `use Math::RiceMath::Special qw(expint_en);`. Call `expint_en_f32($n, $x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | unsigned integer | no unit | The order | a whole number, the order, a whole number from 0 to 1000. It has no unit. |
| `x` | number | no unit | The argument | It must be finite and not negative. |

- **Result:** One number. It has no unit. The value of E_n(x).
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `n` is more than 1000, or `x` is not finite or is negative. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The value has a pole, or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::NoConvergence`: The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(expint_en);
printf "%.10g\n", expint_en(2, 1.5);
```

```text
0.07310078654
```

- **Method:** A series for small `x` and a continued fraction for large `x`.

### `expint_e1`

- **In plain words:** Gives the exponential integral E_1(x): the integral from `x` to infinity of exp(-t) / t.

- **Call:** `my $result = expint_e1($x);`, after `use Math::RiceMath::Special qw(expint_e1);`. Call `expint_e1_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | The argument | It must be finite and not negative. |

- **Result:** One number. It has no unit. The value of E_1(x). It is the same as `expint_en` with `n` = 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite or is negative. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: `x` is 0 (a pole) or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::NoConvergence`: The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(expint_e1);
printf "%.10g\n", expint_e1(1);
```

```text
0.2193839344
```

- **Method:** The method of `expint_en` with `n` = 1.

### `gamma_p`

- **In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

- **Call:** `my $result = gamma_p($a, $x);`, after `use Math::RiceMath::Special qw(gamma_p);`. Call `gamma_p_f32($a, $x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | no unit | Shape | It must be finite and greater than 0. |
| `x` | number | no unit | Upper limit | It must be finite and at least 0. |

- **Result:** One number. It has no unit. A value from 0 to 1 (the regularized lower incomplete gamma function).
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `a` is not finite or not above 0. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite or is negative. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: A series or fraction does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::NoValue`: The tail is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(gamma_p);
printf "%.10g\n", gamma_p(2, 1.5);
```

```text
0.4421745996
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_q`

- **In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

- **Call:** `my $result = gamma_q($a, $x);`, after `use Math::RiceMath::Special qw(gamma_q);`. Call `gamma_q_f32($a, $x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | no unit | Shape | It must be finite and greater than 0. |
| `x` | number | no unit | Lower limit | It must be finite and at least 0. |

- **Result:** One number. It has no unit. A value from 0 to 1. It is `1 - gamma_p(a, x)`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `a` is not finite or not above 0. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite or is negative. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoConvergence`: A series or fraction does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `Math::RiceMath::Special::Error::NoValue`: The tail is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(gamma_q);
printf "%.10g\n", gamma_q(2, 1.5);
```

```text
0.5578254004
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `digamma`

- **In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

- **Call:** `my $result = digamma($x);`, after `use Math::RiceMath::Special qw(digamma);`. Call `digamma_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | A real number | It must be finite. |

- **Result:** One number. It has no unit. The value of digamma at `x`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: `x` is 0 or a negative whole number. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(digamma);
printf "%.10g\n", digamma(1);
```

```text
-0.5772156649
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `trigamma`

- **In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

- **Call:** `my $result = trigamma($x);`, after `use Math::RiceMath::Special qw(trigamma);`. Call `trigamma_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | A real number | It must be finite. |

- **Result:** One number. It has no unit. The value of trigamma at `x`. It is positive for `x > 0`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: `x` is 0 or a negative whole number. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(trigamma);
printf "%.10g\n", trigamma(1);
```

```text
1.644934067
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `polygamma`

- **In plain words:** Gives the derivative of digamma of order `n`. Order 0 is digamma and order 1 is trigamma.

- **Call:** `my $result = polygamma($n, $x);`, after `use Math::RiceMath::Special qw(polygamma);`. Call `polygamma_f32($n, $x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | unsigned integer | no unit | The order | a whole number, the order, a whole number from 0 to 64. It has no unit. |
| `x` | number | no unit | The argument | It must be finite. For `n` above 1 it must be greater than 0. |

- **Result:** One number. It has no unit. The value of the `n`-th derivative of digamma at `x`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `n` is more than 64, or `x` is not valid. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: `x` is a pole, or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(polygamma);
printf "%.10g\n", polygamma(2, 1.5);
```

```text
-0.8287966442
```

- **Method:** A recurrence and an asymptotic series.

### `hurwitz_zeta`

- **In plain words:** Gives the Hurwitz zeta function: the sum of (q + k) to the power -s, for k = 0, 1, 2 and so on.

- **Call:** `my $result = hurwitz_zeta($s, $q);`, after `use Math::RiceMath::Special qw(hurwitz_zeta);`. Call `hurwitz_zeta_f32($s, $q)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number | no unit | The exponent | It must be finite and greater than 1. |
| `q` | number | no unit | The offset | It must be finite and greater than 0. |

- **Result:** One number. It has no unit. The value of the sum.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `s` or `q` is not valid. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(hurwitz_zeta);
printf "%.10g\n", hurwitz_zeta(2, 1.5);
```

```text
0.9348022005
```

- **Method:** The Euler-Maclaurin summation.

### `zeta`

- **In plain words:** Gives the Riemann zeta function: the sum of k to the power -s for k = 1, 2, 3 and so on, continued to all real `s`.

- **Call:** `my $result = zeta($s);`, after `use Math::RiceMath::Special qw(zeta);`. Call `zeta_f32($s)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number | no unit | The exponent | It must be finite and not equal to 1. |

- **Result:** One number. It has no unit. The value of zeta at `s`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `s` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: `s` is 1 (a pole) or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(zeta);
printf "%.10g\n", zeta(2);
```

```text
1.644934067
```

- **Method:** A direct sum, the Euler-Maclaurin summation, and a reflection formula for negative `s`.

### `zetac`

- **In plain words:** Gives zeta(s) - 1. It keeps small values exact for large `s`.

- **Call:** `my $result = zetac($s);`, after `use Math::RiceMath::Special qw(zetac);`. Call `zetac_f32($s)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number | no unit | The exponent | It must be finite and not equal to 1. |

- **Result:** One number. It has no unit. The value of zeta(s) - 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `s` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: `s` is 1 (a pole) or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(zetac);
printf "%.10g\n", zetac(2);
```

```text
0.6449340668
```

- **Method:** The method of `zeta`, with the 1 left out.

### `dilog`

- **In plain words:** Gives the dilogarithm Li_2(x): the integral of -ln(1 - t) / t from 0 to `x`.

- **Call:** `my $result = dilog($x);`, after `use Math::RiceMath::Special qw(dilog);`. Call `dilog_f32($x)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | no unit | The argument | It must be finite and not greater than 1. |

- **Result:** One number. It has no unit. The value of Li_2(x).
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite or is greater than 1. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(dilog);
printf "%.10g\n", dilog(0.5);
```

```text
0.5822405265
```

- **Method:** A series with inversion and reflection formulas.

### `dirichlet_eta`

- **In plain words:** Gives the Dirichlet eta function: the alternating sum of k to the power -s. It equals (1 - 2^(1 - s)) zeta(s).

- **Call:** `my $result = dirichlet_eta($s);`, after `use Math::RiceMath::Special qw(dirichlet_eta);`. Call `dirichlet_eta_f32($s)` for `f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | number | no unit | The exponent | It must be finite. |

- **Result:** One number. It has no unit. The value of eta at `s`. At `s` = 1 it is ln(2).
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `s` is not finite. Give a finite input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: The factor or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `Math::RiceMath::Special::Error::InvalidInput`: The call has the wrong number of arguments. Give each argument of the table above.
- **Example:**

```perl
use Math::RiceMath::Special qw(dirichlet_eta);
printf "%.10g\n", dirichlet_eta(2);
```

```text
0.8224670334
```

- **Method:** The relation eta(s) = (1 - 2^(1 - s)) zeta(s).

### Struve functions

- **In plain words:** `struve_h0` and `struve_h1` are the Struve functions H0 and H1. `struve_l0` and `struve_l1` are the modified functions L0 and L1. H0 and L0 are odd in `x`; H1 and L1 are even. The method is a power series, with asymptotic expansions for H above 36.
- **Call:** `my $result = struve_h0($x);`, after `use Math::RiceMath::Special qw(struve_h0);`. The other three are the same. Add `_f32` to a name for `f32`.
- **Inputs:** `x`, a number with no unit. It must be finite.
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: `x` is not finite, or the number of arguments is wrong.
  - `Math::RiceMath::Special::Error::NoValue`: L0 or L1 is larger than the biggest number of the type (`|x|` above about 713 for `f64`). Use a smaller `|x|`.

```perl
use Math::RiceMath::Special qw(struve_h0);
printf "%.10g\n", struve_h0(0);
```

```text
0
```
```perl
use Math::RiceMath::Special qw(struve_h1);
printf "%.10g\n", struve_h1(0);
```

```text
0
```
```perl
use Math::RiceMath::Special qw(struve_l0);
printf "%.10g\n", struve_l0(0);
```

```text
0
```
```perl
use Math::RiceMath::Special qw(struve_l1);
printf "%.10g\n", struve_l1(0);
```

```text
0
```

### Airy functions

- **In plain words:** `airy_ai` and `airy_bi` are the Airy functions Ai and Bi. `airy_aip` and `airy_bip` are their derivatives. The names with `e` (`airy_aie`, `airy_aipe`, `airy_bie`, `airy_bipe`) are the scaled forms that do not overflow or underflow for large `|x|`.
- **Call:** `my $result = airy_ai($x);`, after `use Math::RiceMath::Special qw(airy_ai);`. The other seven are the same. Add `_f32` to a name for `f32`.
- **Inputs:** `x`, a number with no unit. It must be finite.
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not finite or not in its domain, or the number of arguments is wrong. A `{ value, std_dev }` record is not valid: the C library has no uncertain form for these functions.
  - `Math::RiceMath::Special::Error::NoValue`: the result is larger than the biggest number of the type.

```perl
use Math::RiceMath::Special qw(airy_ai);
printf "%.10g\n", airy_ai(1);
```

```text
0.1352924163
```
```perl
use Math::RiceMath::Special qw(airy_aip);
printf "%.10g\n", airy_aip(1);
```

```text
-0.1591474413
```
```perl
use Math::RiceMath::Special qw(airy_bi);
printf "%.10g\n", airy_bi(1);
```

```text
1.207423595
```
```perl
use Math::RiceMath::Special qw(airy_bip);
printf "%.10g\n", airy_bip(1);
```

```text
0.9324359334
```
```perl
use Math::RiceMath::Special qw(airy_aie);
printf "%.10g\n", airy_aie(1);
```

```text
0.2635136447
```
```perl
use Math::RiceMath::Special qw(airy_aipe);
printf "%.10g\n", airy_aipe(1);
```

```text
-0.309976889
```
```perl
use Math::RiceMath::Special qw(airy_bie);
printf "%.10g\n", airy_bie(1);
```

```text
0.6199119436
```
```perl
use Math::RiceMath::Special qw(airy_bipe);
printf "%.10g\n", airy_bipe(1);
```

```text
0.4787285706
```

### Airy functions as a list

- **In plain words:** `airy` returns the four values Ai(x), Ai'(x), Bi(x) and Bi'(x). `airy_scaled` returns the four scaled values.
- **Call:** `my ($ai, $aip, $bi, $bip) = airy($x);`, after `use Math::RiceMath::Special qw(airy);`. `airy_scaled` is the same. Add `_f32` to a name for `f32`.
- **Inputs:** `x`, a number with no unit. It must be finite.
- **Result:** A list of four numbers with no unit, in the order Ai, Ai', Bi, Bi'.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not finite or not in its domain, or the number of arguments is wrong. A `{ value, std_dev }` record is not valid: the C library has no uncertain form for these functions.
  - `Math::RiceMath::Special::Error::NoValue`: the result is larger than the biggest number of the type.

```perl
use Math::RiceMath::Special qw(airy);
printf "%.10g\n", airy(1);
```

```text
0.1352924163
```
```perl
use Math::RiceMath::Special qw(airy_scaled);
printf "%.10g\n", airy_scaled(1);
```

```text
0.2635136447
```

### Airy zeros

- **In plain words:** These functions give the first `len` zeros on the negative axis of Ai, Ai', Bi and Bi'. The zeros are in order, from the one nearest to 0.
- **Call:** `my @zeros = airy_ai_zeros($len);`, after `use Math::RiceMath::Special qw(airy_ai_zeros);`. The other three are the same. Add `_f32` to a name for `f32`.
- **Inputs:** `len`, a whole number of 0 or more.
- **Result:** A list of `len` numbers with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not finite or not in its domain, or the number of arguments is wrong. A `{ value, std_dev }` record is not valid: the C library has no uncertain form for these functions.
  - `Math::RiceMath::Special::Error::NoValue`: the result is larger than the biggest number of the type.

```perl
use Math::RiceMath::Special qw(airy_ai_zeros);
printf "%.10g\n", airy_ai_zeros(3);
```

```text
-2.33810741
```
```perl
use Math::RiceMath::Special qw(airy_aip_zeros);
printf "%.10g\n", airy_aip_zeros(3);
```

```text
-1.018792972
```
```perl
use Math::RiceMath::Special qw(airy_bi_zeros);
printf "%.10g\n", airy_bi_zeros(3);
```

```text
-1.173713223
```
```perl
use Math::RiceMath::Special qw(airy_bip_zeros);
printf "%.10g\n", airy_bip_zeros(3);
```

```text
-2.294439683
```

### Bessel functions of order 0 and 1

- **In plain words:** These are the Bessel functions J, Y, I and K of order 0 and 1. The names with `e` are the exponentially scaled forms of I and K.
- **Call:** `my $result = bessel_j0($x);`, after `use Math::RiceMath::Special qw(bessel_j0);`. The other eleven are the same. Add `_f32` to a name for `f32`.
- **Inputs:** `x`, a number with no unit. It must be finite. `bessel_y0`, `bessel_y1`, `bessel_k0` and `bessel_k1` and their scaled forms need `x` above 0.
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not finite or not in its domain, or the number of arguments is wrong. A `{ value, std_dev }` record is not valid: the C library has no uncertain form for these functions.
  - `Math::RiceMath::Special::Error::NoValue`: the result is larger than the biggest number of the type.

```perl
use Math::RiceMath::Special qw(bessel_j0);
printf "%.10g\n", bessel_j0(1);
```

```text
0.7651976866
```
```perl
use Math::RiceMath::Special qw(bessel_j1);
printf "%.10g\n", bessel_j1(1);
```

```text
0.4400505857
```
```perl
use Math::RiceMath::Special qw(bessel_y0);
printf "%.10g\n", bessel_y0(1);
```

```text
0.08825696422
```
```perl
use Math::RiceMath::Special qw(bessel_y1);
printf "%.10g\n", bessel_y1(1);
```

```text
-0.7812128213
```
```perl
use Math::RiceMath::Special qw(bessel_i0);
printf "%.10g\n", bessel_i0(1);
```

```text
1.266065878
```
```perl
use Math::RiceMath::Special qw(bessel_i1);
printf "%.10g\n", bessel_i1(1);
```

```text
0.565159104
```
```perl
use Math::RiceMath::Special qw(bessel_i0e);
printf "%.10g\n", bessel_i0e(1);
```

```text
0.4657596076
```
```perl
use Math::RiceMath::Special qw(bessel_i1e);
printf "%.10g\n", bessel_i1e(1);
```

```text
0.2079104153
```
```perl
use Math::RiceMath::Special qw(bessel_k0);
printf "%.10g\n", bessel_k0(1);
```

```text
0.4210244382
```
```perl
use Math::RiceMath::Special qw(bessel_k1);
printf "%.10g\n", bessel_k1(1);
```

```text
0.6019072302
```
```perl
use Math::RiceMath::Special qw(bessel_k0e);
printf "%.10g\n", bessel_k0e(1);
```

```text
1.14446308
```
```perl
use Math::RiceMath::Special qw(bessel_k1e);
printf "%.10g\n", bessel_k1e(1);
```

```text
1.636153486
```

### Bessel fill functions

- **In plain words:** A fill function gives the orders 0 to `len - 1` of one Bessel family at one `x`, in one call. `ie` and `ke` are the scaled forms of I and K.
- **Call:** `my @values = bessel_j_fill($x, $len);`, after `use Math::RiceMath::Special qw(bessel_j_fill);`. The other five are the same. Add `_f32` to a name for `f32`.
- **Inputs:** `x`, a number with no unit; `len`, a whole number of 0 or more.
- **Result:** A list of `len` numbers with no unit. Element `n` is the function of order `n`.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not finite or not in its domain, or the number of arguments is wrong. A `{ value, std_dev }` record is not valid: the C library has no uncertain form for these functions.
  - `Math::RiceMath::Special::Error::NoValue`: the result is larger than the biggest number of the type.

```perl
use Math::RiceMath::Special qw(bessel_j_fill);
printf "%.10g\n", bessel_j_fill(0.5, 3);
```

```text
0.9384698072
```
```perl
use Math::RiceMath::Special qw(bessel_y_fill);
printf "%.10g\n", bessel_y_fill(0.5, 3);
```

```text
-0.4445187335
```
```perl
use Math::RiceMath::Special qw(bessel_i_fill);
printf "%.10g\n", bessel_i_fill(0.5, 3);
```

```text
1.063483371
```
```perl
use Math::RiceMath::Special qw(bessel_ie_fill);
printf "%.10g\n", bessel_ie_fill(0.5, 3);
```

```text
0.6450352704
```
```perl
use Math::RiceMath::Special qw(bessel_k_fill);
printf "%.10g\n", bessel_k_fill(0.5, 3);
```

```text
0.9244190712
```
```perl
use Math::RiceMath::Special qw(bessel_ke_fill);
printf "%.10g\n", bessel_ke_fill(0.5, 3);
```

```text
1.524109386
```

### Spherical Bessel functions

- **In plain words:** `spherical_bessel_j` and `spherical_bessel_y` are the spherical Bessel functions j and y of whole order `n`.
- **Call:** `my $result = spherical_bessel_j($n, $x);`, after `use Math::RiceMath::Special qw(spherical_bessel_j);`. `spherical_bessel_y` is the same. Add `_f32` to a name for `f32`.
- **Inputs:** `n`, a whole number of 0 or more; `x`, a number with no unit. It must be finite.
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not finite or not in its domain, or the number of arguments is wrong. A `{ value, std_dev }` record is not valid: the C library has no uncertain form for these functions.
  - `Math::RiceMath::Special::Error::NoValue`: the result is larger than the biggest number of the type.

```perl
use Math::RiceMath::Special qw(spherical_bessel_j);
printf "%.10g\n", spherical_bessel_j(1, 1);
```

```text
0.3011686789
```
```perl
use Math::RiceMath::Special qw(spherical_bessel_y);
printf "%.10g\n", spherical_bessel_y(1, 1);
```

```text
-1.381773291
```

### `hyp1f1`

- **In plain words:** Gives Kummer's function M(a, b, x) (1F1).
- **Call:** `my $result = hyp1f1($a, $b, $x);`, after `use Math::RiceMath::Special qw(hyp1f1);`. Call `hyp1f1_f32` for `f32`.
- **Inputs:** `a, b, x`: finite numbers with no unit. The guaranteed region is in the note of the Rust function (docs/expansion).
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is outside its region, or the number of arguments is wrong.
  - `Math::RiceMath::Special::Error::NoValue`: the library cannot reach the stated accuracy at this point (the reason is "not supported"), or the result overflows.

```perl
use Math::RiceMath::Special qw(hyp1f1);
printf "%.10g\n", hyp1f1(1, 2, 1);
```

```text
1.718281828
```

### `hyp1f1_regularized`

- **In plain words:** Gives Kummer's function M(a, b, x) divided by Gamma(b).
- **Call:** `my $result = hyp1f1_regularized($a, $b, $x);`, after `use Math::RiceMath::Special qw(hyp1f1_regularized);`. Call `hyp1f1_regularized_f32` for `f32`.
- **Inputs:** `a, b, x`: finite numbers with no unit. The guaranteed region is in the note of the Rust function (docs/expansion).
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is outside its region, or the number of arguments is wrong.
  - `Math::RiceMath::Special::Error::NoValue`: the library cannot reach the stated accuracy at this point (the reason is "not supported"), or the result overflows.

```perl
use Math::RiceMath::Special qw(hyp1f1_regularized);
printf "%.10g\n", hyp1f1_regularized(1, 2, 1);
```

```text
1.718281828
```

### `hyperu`

- **In plain words:** Gives Tricomi's function U(a, b, x).
- **Call:** `my $result = hyperu($a, $b, $x);`, after `use Math::RiceMath::Special qw(hyperu);`. Call `hyperu_f32` for `f32`.
- **Inputs:** `a, b, x`: finite numbers with no unit. The guaranteed region is in the note of the Rust function (docs/expansion).
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is outside its region, or the number of arguments is wrong.
  - `Math::RiceMath::Special::Error::NoValue`: the library cannot reach the stated accuracy at this point (the reason is "not supported"), or the result overflows.

```perl
use Math::RiceMath::Special qw(hyperu);
printf "%.10g\n", hyperu(1, 2, 1);
```

```text
1
```

### `hyp2f1`

- **In plain words:** Gives the Gauss hypergeometric function 2F1(a, b; c; x).
- **Call:** `my $result = hyp2f1($a, $b, $c, $x);`, after `use Math::RiceMath::Special qw(hyp2f1);`. Call `hyp2f1_f32` for `f32`.
- **Inputs:** `a, b, c, x`: finite numbers with no unit. The guaranteed region is in the note of the Rust function (docs/expansion).
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is outside its region, or the number of arguments is wrong.
  - `Math::RiceMath::Special::Error::NoValue`: the library cannot reach the stated accuracy at this point (the reason is "not supported"), or the result overflows.

```perl
use Math::RiceMath::Special qw(hyp2f1);
printf "%.10g\n", hyp2f1(1, 1, 2, 0.5);
```

```text
1.386294361
```

### `hyp2f1_regularized`

- **In plain words:** Gives 2F1(a, b; c; x) divided by Gamma(c).
- **Call:** `my $result = hyp2f1_regularized($a, $b, $c, $x);`, after `use Math::RiceMath::Special qw(hyp2f1_regularized);`. Call `hyp2f1_regularized_f32` for `f32`.
- **Inputs:** `a, b, c, x`: finite numbers with no unit. The guaranteed region is in the note of the Rust function (docs/expansion).
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is outside its region, or the number of arguments is wrong.
  - `Math::RiceMath::Special::Error::NoValue`: the library cannot reach the stated accuracy at this point (the reason is "not supported"), or the result overflows.

```perl
use Math::RiceMath::Special qw(hyp2f1_regularized);
printf "%.10g\n", hyp2f1_regularized(1, 1, 2, 0.5);
```

```text
1.386294361
```

### `polylog`

- **In plain words:** Gives the polylogarithm Li_s(x).
- **Call:** `my $result = polylog($s, $x);`, after `use Math::RiceMath::Special qw(polylog);`. Call `polylog_f32` for `f32`.
- **Inputs:** `s, x`: finite numbers with no unit. The guaranteed region is in the note of the Rust function (docs/expansion).
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is outside its region, or the number of arguments is wrong.
  - `Math::RiceMath::Special::Error::NoValue`: the library cannot reach the stated accuracy at this point (the reason is "not supported"), or the result overflows.

```perl
use Math::RiceMath::Special qw(polylog);
printf "%.10g\n", polylog(2, 0.5);
```

```text
0.5822405265
```

### `fermi_dirac`

- **In plain words:** Gives the Fermi-Dirac integral F_s(x), with the factor 1/Gamma(s+1).
- **Call:** `my $result = fermi_dirac($s, $x);`, after `use Math::RiceMath::Special qw(fermi_dirac);`. Call `fermi_dirac_f32` for `f32`.
- **Inputs:** `s, x`: finite numbers with no unit. The guaranteed region is in the note of the Rust function (docs/expansion).
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is outside its region, or the number of arguments is wrong.
  - `Math::RiceMath::Special::Error::NoValue`: the library cannot reach the stated accuracy at this point (the reason is "not supported"), or the result overflows.

```perl
use Math::RiceMath::Special qw(fermi_dirac);
printf "%.10g\n", fermi_dirac(1, 0);
```

```text
0.8224670334
```

### `fermi_dirac_minus_half`

- **In plain words:** Gives the Fermi-Dirac integral of order -1/2.
- **Call:** `my $result = fermi_dirac_minus_half($x);`, after `use Math::RiceMath::Special qw(fermi_dirac_minus_half);`. Call `fermi_dirac_minus_half_f32` for `f32`.
- **Inputs:** `x`: finite numbers with no unit. The guaranteed region is in the note of the Rust function (docs/expansion).
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is outside its region, or the number of arguments is wrong.
  - `Math::RiceMath::Special::Error::NoValue`: the library cannot reach the stated accuracy at this point (the reason is "not supported"), or the result overflows.

```perl
use Math::RiceMath::Special qw(fermi_dirac_minus_half);
printf "%.10g\n", fermi_dirac_minus_half(0);
```

```text
0.6048986434
```

### `fermi_dirac_half`

- **In plain words:** Gives the Fermi-Dirac integral of order 1/2.
- **Call:** `my $result = fermi_dirac_half($x);`, after `use Math::RiceMath::Special qw(fermi_dirac_half);`. Call `fermi_dirac_half_f32` for `f32`.
- **Inputs:** `x`: finite numbers with no unit. The guaranteed region is in the note of the Rust function (docs/expansion).
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is outside its region, or the number of arguments is wrong.
  - `Math::RiceMath::Special::Error::NoValue`: the library cannot reach the stated accuracy at this point (the reason is "not supported"), or the result overflows.

```perl
use Math::RiceMath::Special qw(fermi_dirac_half);
printf "%.10g\n", fermi_dirac_half(0);
```

```text
0.7651470246
```

### `fermi_dirac_three_halves`

- **In plain words:** Gives the Fermi-Dirac integral of order 3/2.
- **Call:** `my $result = fermi_dirac_three_halves($x);`, after `use Math::RiceMath::Special qw(fermi_dirac_three_halves);`. Call `fermi_dirac_three_halves_f32` for `f32`.
- **Inputs:** `x`: finite numbers with no unit. The guaranteed region is in the note of the Rust function (docs/expansion).
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is outside its region, or the number of arguments is wrong.
  - `Math::RiceMath::Special::Error::NoValue`: the library cannot reach the stated accuracy at this point (the reason is "not supported"), or the result overflows.

```perl
use Math::RiceMath::Special qw(fermi_dirac_three_halves);
printf "%.10g\n", fermi_dirac_three_halves(0);
```

```text
0.867199889
```

### `bose_einstein`

- **In plain words:** Gives the Bose-Einstein integral of order s.
- **Call:** `my $result = bose_einstein($s, $x);`, after `use Math::RiceMath::Special qw(bose_einstein);`. Call `bose_einstein_f32` for `f32`.
- **Inputs:** `s, x`: finite numbers with no unit. The guaranteed region is in the note of the Rust function (docs/expansion).
- **Result:** One number with no unit.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is outside its region, or the number of arguments is wrong.
  - `Math::RiceMath::Special::Error::NoValue`: the library cannot reach the stated accuracy at this point (the reason is "not supported"), or the result overflows.

```perl
use Math::RiceMath::Special qw(bose_einstein);
printf "%.10g\n", bose_einstein(1, -1);
```

```text
0.4087542873
```

### `chi2_cdf`

- **In plain words:** Chance that a chi-square value with `k` degrees of freedom is at most `x`.

- **Call:** `my $result = chi2_cdf($x, $k);`, after `use Math::RiceMath::Special qw(chi2_cdf);`. Call `chi2_cdf_f32($x, $k)` for `f32`.
- **Inputs:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, no unit, finite and greater than 0.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | see the line above | Argument `x` | As the line above says. |
| `k` | number | see the line above | Argument `k` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(chi2_cdf);
printf "%.10g\n", chi2_cdf(2.0, 2.0);
```

```text
0.6321205588
```

- **Method:** P(k/2, x/2) with `gamma_p`.

### `chi2_sf`

- **In plain words:** Chance that a chi-square value is above `x`: the p-value of a chi-square test.

- **Call:** `my $result = chi2_sf($x, $k);`, after `use Math::RiceMath::Special qw(chi2_sf);`. Call `chi2_sf_f32($x, $k)` for `f32`.
- **Inputs:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, finite and greater than 0.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | see the line above | Argument `x` | As the line above says. |
| `k` | number | see the line above | Argument `k` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(chi2_sf);
printf "%.10g\n", chi2_sf(100.0, 3.0);
```

```text
1.554159431e-21
```

- **Method:** Q(k/2, x/2) with `gamma_q`; a tiny tail keeps its digits.

### `chi_square_quantile`

- **In plain words:** The `x` where the chi-square chance of at most `x` is `p`.

- **Call:** `my $result = chi_square_quantile($p, $k);`, after `use Math::RiceMath::Special qw(chi_square_quantile);`. Call `chi_square_quantile_f32($p, $k)` for `f32`.
- **Inputs:** `p`: chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | see the line above | Argument `p` | As the line above says. |
| `k` | number | see the line above | Argument `k` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(chi_square_quantile);
printf "%.10g\n", chi_square_quantile(0.95, 9.0);
```

```text
16.9189776
```

- **Method:** 2 times `gamma_p_inv(k/2, p)`.

### `chi_square_quantile_upper`

- **In plain words:** The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value.

- **Call:** `my $result = chi_square_quantile_upper($q, $k);`, after `use Math::RiceMath::Special qw(chi_square_quantile_upper);`. Call `chi_square_quantile_upper_f32($q, $k)` for `f32`.
- **Inputs:** `q`: upper-tail chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number | see the line above | Argument `q` | As the line above says. |
| `k` | number | see the line above | Argument `k` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(chi_square_quantile_upper);
printf "%.10g\n", chi_square_quantile_upper(0.05, 9.0);
```

```text
16.9189776
```

- **Method:** 2 times `gamma_q_inv(k/2, q)`.

### `poisson_cdf`

- **In plain words:** Chance of at most `k` events when `mean` events are expected.

- **Call:** `my $result = poisson_cdf($k, $mean);`, after `use Math::RiceMath::Special qw(poisson_cdf);`. Call `poisson_cdf_f32($k, $mean)` for `f32`.
- **Inputs:** `k`: whole number of events, 0 or more. `mean`: expected count, finite and at least 0.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number | see the line above | Argument `k` | As the line above says. |
| `mean` | number | see the line above | Argument `mean` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(poisson_cdf);
printf "%.10g\n", poisson_cdf(3.0, 2.5);
```

```text
0.7575761331
```

- **Method:** Q(k + 1, mean).

### `poisson_sf`

- **In plain words:** Chance of more than `k` events when `mean` events are expected.

- **Call:** `my $result = poisson_sf($k, $mean);`, after `use Math::RiceMath::Special qw(poisson_sf);`. Call `poisson_sf_f32($k, $mean)` for `f32`.
- **Inputs:** As `poisson_cdf`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number | see the line above | Argument `k` | As the line above says. |
| `mean` | number | see the line above | Argument `mean` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(poisson_sf);
printf "%.10g\n", poisson_sf(3.0, 2.5);
```

```text
0.2424238669
```

- **Method:** P(k + 1, mean).

### `student_t_sf`

- **In plain words:** Chance that a Student t value is above `t`.

- **Call:** `my $result = student_t_sf($t, $df);`, after `use Math::RiceMath::Special qw(student_t_sf);`. Call `student_t_sf_f32($t, $df)` for `f32`.
- **Inputs:** `t`: finite, no unit. `df`: degrees of freedom, finite and greater than 0.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number | see the line above | Argument `t` | As the line above says. |
| `df` | number | see the line above | Argument `df` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(student_t_sf);
printf "%.10g\n", student_t_sf(0.0, 5.0);
```

```text
0.5
```

- **Method:** Built on `student_t_cdf` with the symmetry of the distribution.

### `student_t_ppf`

- **In plain words:** The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text).

- **Call:** `my $result = student_t_ppf($p, $df);`, after `use Math::RiceMath::Special qw(student_t_ppf);`. Call `student_t_ppf_f32($p, $df)` for `f32`.
- **Inputs:** `p`: chance, greater than 0 and less than 1. `df`: finite and greater than 0.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | see the line above | Argument `p` | As the line above says. |
| `df` | number | see the line above | Argument `df` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(student_t_ppf);
printf "%.10g\n", student_t_ppf(0.975, 326.0);
```

```text
1.967267522
```

- **Method:** The smaller tail goes through `beta_inc_inv`; closed forms for `df` = 1 and 2. It fails with no value at `p` = 0 and 1.

### `student_t_two_sided_quantile`

- **In plain words:** Critical value of a two-sided Student t interval.

- **Call:** `my $result = student_t_two_sided_quantile($confidence, $df);`, after `use Math::RiceMath::Special qw(student_t_two_sided_quantile);`. Call `student_t_two_sided_quantile_f32($confidence, $df)` for `f32`.
- **Inputs:** `confidence`: from 0 to 1. `df`: finite and greater than 0.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `confidence` | number | see the line above | Argument `confidence` | As the line above says. |
| `df` | number | see the line above | Argument `df` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(student_t_two_sided_quantile);
printf "%.10g\n", student_t_two_sided_quantile(0.95, 326.0);
```

```text
1.967267522
```

- **Method:** `student_t_ppf((1 + confidence)/2, df)`.

### `gamma_dist_cdf`

- **In plain words:** Chance that a gamma value is at most `x`.

- **Call:** `my $result = gamma_dist_cdf($x, $shape, $scale);`, after `use Math::RiceMath::Special qw(gamma_dist_cdf);`. Call `gamma_dist_cdf_f32($x, $shape, $scale)` for `f32`.
- **Inputs:** `x`: value in the unit of `scale`, finite and at least 0. `shape` and `scale`: finite and greater than 0.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | see the line above | Argument `x` | As the line above says. |
| `shape` | number | see the line above | Argument `shape` | As the line above says. |
| `scale` | number | see the line above | Argument `scale` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(gamma_dist_cdf);
printf "%.10g\n", gamma_dist_cdf(4.0, 2.0, 3.0);
```

```text
0.3849400111
```

- **Method:** P(shape, x/scale).

### `gamma_dist_sf`

- **In plain words:** Chance that a gamma value is above `x`.

- **Call:** `my $result = gamma_dist_sf($x, $shape, $scale);`, after `use Math::RiceMath::Special qw(gamma_dist_sf);`. Call `gamma_dist_sf_f32($x, $shape, $scale)` for `f32`.
- **Inputs:** As `gamma_dist_cdf`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | see the line above | Argument `x` | As the line above says. |
| `shape` | number | see the line above | Argument `shape` | As the line above says. |
| `scale` | number | see the line above | Argument `scale` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(gamma_dist_sf);
printf "%.10g\n", gamma_dist_sf(4.0, 2.0, 3.0);
```

```text
0.6150599889
```

- **Method:** Q(shape, x/scale).

### `gamma_dist_quantile`

- **In plain words:** The `x` where the gamma chance of at most `x` is `p`.

- **Call:** `my $result = gamma_dist_quantile($p, $shape, $scale);`, after `use Math::RiceMath::Special qw(gamma_dist_quantile);`. Call `gamma_dist_quantile_f32($p, $shape, $scale)` for `f32`.
- **Inputs:** `p`: chance from 0 to 1. `shape` and `scale`: finite and greater than 0; the result has the unit of `scale`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | see the line above | Argument `p` | As the line above says. |
| `shape` | number | see the line above | Argument `shape` | As the line above says. |
| `scale` | number | see the line above | Argument `scale` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(gamma_dist_quantile);
printf "%.10g\n", gamma_dist_quantile(0.3849400110633042, 2.0, 3.0);
```

```text
4
```

- **Method:** scale times `gamma_p_inv(shape, p)`.

### `f_quantile`

- **In plain words:** The `x` where the F chance of at most `x` is `p`.

- **Call:** `my $result = f_quantile($p, $d1, $d2);`, after `use Math::RiceMath::Special qw(f_quantile);`. Call `f_quantile_f32($p, $d1, $d2)` for `f32`.
- **Inputs:** `p`: from 0 to 1. `d1`, `d2`: degrees of freedom, finite and greater than 0.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | see the line above | Argument `p` | As the line above says. |
| `d1` | number | see the line above | Argument `d1` | As the line above says. |
| `d2` | number | see the line above | Argument `d2` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(f_quantile);
printf "%.10g\n", f_quantile(0.95, 2.0, 12.0);
```

```text
3.885293835
```

- **Method:** `x = d2 y / (d1 (1 - y))` with `y` from `beta_inc_inv`.

### `f_quantile_upper`

- **In plain words:** The `x` where the F chance of more than `x` is `q` (an F critical value).

- **Call:** `my $result = f_quantile_upper($q, $d1, $d2);`, after `use Math::RiceMath::Special qw(f_quantile_upper);`. Call `f_quantile_upper_f32($q, $d1, $d2)` for `f32`.
- **Inputs:** `q`: from 0 to 1. `d1`, `d2`: finite and greater than 0.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number | see the line above | Argument `q` | As the line above says. |
| `d1` | number | see the line above | Argument `d1` | As the line above says. |
| `d2` | number | see the line above | Argument `d2` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(f_quantile_upper);
printf "%.10g\n", f_quantile_upper(0.05, 2.0, 12.0);
```

```text
3.885293835
```

- **Method:** The complement inverse keeps the digits of a small `q`.

### `binomial_sf`

- **In plain words:** Chance of more than `k` successes in `n` trials.

- **Call:** `my $result = binomial_sf($k, $n, $p);`, after `use Math::RiceMath::Special qw(binomial_sf);`. Call `binomial_sf_f32($k, $n, $p)` for `f32`.
- **Inputs:** `k`, `n`: whole numbers, `n` at least 0. `p`: success chance from 0 to 1.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number | see the line above | Argument `k` | As the line above says. |
| `n` | number | see the line above | Argument `n` | As the line above says. |
| `p` | number | see the line above | Argument `p` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(binomial_sf);
printf "%.10g\n", binomial_sf(7.0, 10.0, 0.5);
```

```text
0.0546875
```

- **Method:** I_p(k + 1, n - k) with `beta_inc`; no 1 - cdf cancellation.

### `neg_binomial_cdf`

- **In plain words:** Chance of at most `k` failures before the `r`-th success.

- **Call:** `my $result = neg_binomial_cdf($k, $r, $p);`, after `use Math::RiceMath::Special qw(neg_binomial_cdf);`. Call `neg_binomial_cdf_f32($k, $r, $p)` for `f32`.
- **Inputs:** `k`: whole number, 0 or more. `r`: finite and greater than 0. `p`: success chance from 0 to 1.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number | see the line above | Argument `k` | As the line above says. |
| `r` | number | see the line above | Argument `r` | As the line above says. |
| `p` | number | see the line above | Argument `p` | As the line above says. |

- **Result:** One number. A real number; for a chance, from 0 to 1.
- **Errors:** The call throws an exception object. Catch it with `eval`.
  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.
  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::Special qw(neg_binomial_cdf);
printf "%.10g\n", neg_binomial_cdf(2.0, 3.0, 0.5);
```

```text
0.5
```

- **Method:** I_p(r, k + 1) with `beta_inc`.

### Additional integrals and helpers

| Function | f32 form |
| --- | --- |
| `log_integral` | `log_integral_f32` |
| `fresnel_c` | `fresnel_c_f32` |
| `fresnel_s` | `fresnel_s_f32` |
| `fresnel_f` | `fresnel_f_f32` |
| `fresnel_g` | `fresnel_g_f32` |
| `fresnel` | `fresnel_f32` |
| `lambert_w0` | `lambert_w0_f32` |
| `lambert_wm1` | `lambert_wm1_f32` |
| `lambert_w0_prime` | `lambert_w0_prime_f32` |
| `lambert_wm1_prime` | `lambert_wm1_prime_f32` |
| `lambert_w0_branch` | `lambert_w0_branch_f32` |
| `lambert_wm1_branch` | `lambert_wm1_branch_f32` |
| `lambert_w0_prime_branch` | `lambert_w0_prime_branch_f32` |
| `lambert_wm1_prime_branch` | `lambert_wm1_prime_branch_f32` |
| `hardy_z` | `hardy_z_f32` |
| `gram_point` | `gram_point_f32` |

`fresnel(x)` returns the list `(C, S)`. The other functions in this table return one
number. `gram_point(n)` requires a signed 32-bit integer index. `fresnel_f`,
`fresnel_g`, the Lambert W helpers, `hardy_z` and `gram_point` accept plain inputs.
Measured calls to `log_integral`, `fresnel_c` and `fresnel_s` use the records
described below and return a value, standard deviation and gradient.

`Math::RiceMath::Special::Complex` exports `faddeeva_w`, `faddeeva_w_f32`,
`hurwitz_zeta_complex` and `hurwitz_zeta_complex_f32`. Each returns real and
imaginary parts as a list. The Faddeeva call takes two components; the complex
Hurwitz zeta call takes those two components and a real shift.

`Math::RiceMath::Special::Bulk` exports `function_count`, `function_name`,
`function_id` and `function_arity`. Use them to count registry entries, get a
name from an id, get an id from a name, and find an entry's input arity.
Unknown names or ids throw an error. `perl/t/13-language-gaps.t` replays the
generated reference data for these additions.

## Measured inputs

A guide for all languages: [numbers with an uncertainty](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Every function above also accepts a measured input. A measured input is a hash reference
`{ value => ..., std_dev => ... }`, with `std_dev` in the units of the input. Put records in the same
positions as plain numbers. A call with plain numbers does not change: it has the same signature, errors,
return type and result bits as before. The module looks at a record only after it finds a reference among the
arguments.

| Plain call | Measured call |
|---|---|
| `erf(0.5)` | `erf({ value => 0.5, std_dev => 0.01 })` |
| `beta(2, 3)` | `beta({ value => 2, std_dev => 0.1 }, 3)` |

A measured call returns a hash reference with `value`, `std_dev`, `gradient` and `unavailable`. `value` has the
bits of the plain result. `gradient` is an array reference with the partial derivative for each argument, in
argument order. An argument that is a whole number or a count has the gradient 0, and its `std_dev` must be 0.

```perl
use Math::RiceMath::Special qw(erf);
my $r = erf( { value => 0.5, std_dev => 0.01 } );
printf "%.10g %.10g\n", $r->{value}, $r->{std_dev};
```

Notice: the library treats each measured input as independent of the others. A plain input is exact.
For correlated inputs, use the gradient and combine it with your own covariance matrix: the standard
deviation is the square root of `g' C g`, where `g` is `gradient` and `C` is the covariance of the inputs.

```perl
use Math::RiceMath::Special qw(beta);
my $r = beta( { value => 2, std_dev => 1 }, { value => 3, std_dev => 1 } );
my @g = @{ $r->{gradient} };
my @c = ( [ 0.01, 0.005 ], [ 0.005, 0.04 ] );    # your covariance matrix
my $variance = 0;
for my $i ( 0 .. 1 ) { for my $j ( 0 .. 1 ) { $variance += $g[$i] * $c[$i][$j] * $g[$j]; } }
printf "%.10g\n", sqrt $variance;
```

A record with a negative, infinite or NaN `std_dev` throws an error that names `std_dev`. A RiceMath Uncertain
object is rejected, because its correlations would be lost. When the nominal value plus or minus two standard
deviations leaves the range of an input, the result is complete and the module calls `carp` with `near_limit`
and the name of the input. A calculation that has no valid answer near a seam throws an error with the reason.

## Errors

A failed call throws an object. Its class is a subclass of `Math::RiceMath::Special::Error`:

- `InvalidInput`: an input is not finite or is out of range, or the argument count is wrong.
- `NoValue`: a pole or an overflow.
- `NoConvergence`: an iteration reached its limit.
- `NullPointer`, `Panic` and `UnknownError`: a failure at the C boundary.
- `LibraryNotFound`: the shared library cannot be loaded.

The object has the methods `status`, `kind`, `kind_name`, `field`, `reason` and `position`, and the numeric fields that the C library marked present (`expected`, `found`, `index`, `expected_value`, `found_value`). A field that is not set is `undef`. In string context the object gives its message.

Catch it with `eval`, and test the class with `->isa`:

```perl
use Math::RiceMath::Special qw(erf_inv);
my $ok = eval { erf_inv(2); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::Special::Error::InvalidInput') ) {
    print 'bad input: ', $@->field, "\n";
}
```

## Number types

- Each argument is a Perl number. The `f64` form reads it as a double-precision number.
- The `f32` form works in single precision (about 7 digits).
- The order `n` of `expint_en` and `polygamma` is an unsigned integer.
- All inputs and results have no unit. All logarithms are natural logarithms.

## Accuracy

The module has no numerical code of its own. It calls the Rust library, so each result has the same bits as the Rust result. The Rust results were compared with high-precision reference values. The largest error of each function is in the [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json). The tests of the module replay the reference rows through the module and compare every result.

Not in this language: call_array, call_array_stats

The bulk call (`call_array`) is not in Perl yet.

## Release notes

Newest first. Only changes that a Perl user can see are here.

- Every function accepts `{ value => ..., std_dev => ... }` records; see Measured inputs.
- This page has plain-language descriptions for the library and for each function.
- The C library that the module calls has every function in `f64` and `f32`, with error details.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.d/_frame.md).

## Additional integral, profile and zeta calls

`log_integral_offset` and `log_integral_offset_f32` use the same arguments as the C library.
`riemann_siegel_theta` and `riemann_siegel_theta_f32` use the same arguments as the C library.
`sin_integral` and `sin_integral_f32` use the same arguments as the C library.
`sin_integral_si` and `sin_integral_si_f32` use the same arguments as the C library.
`sinh_integral` and `sinh_integral_f32` use the same arguments as the C library.
`trig_integral_f` and `trig_integral_f_f32` use the same arguments as the C library.
`trig_integral_g` and `trig_integral_g_f32` use the same arguments as the C library.
`voigt_profile` and `voigt_profile_f32` use the same arguments as the C library.
`voigt_profile_dx` and `voigt_profile_dx_f32` use the same arguments as the C library.
`voigt_profile_dsigma` and `voigt_profile_dsigma_f32` use the same arguments as the C library.
`voigt_profile_dgamma` and `voigt_profile_dgamma_f32` use the same arguments as the C library.
`wright_omega` and `wright_omega_f32` use the same arguments as the C library.
`wright_omega_prime` and `wright_omega_prime_f32` use the same arguments as the C library.
`zeta_zero` and `zeta_zero_f32` use the same arguments as the C library.
`stieltjes_gamma` and `stieltjes_gamma_f32` use the same arguments as the C library.

`sin_cos_integral` and `sin_cos_integral_f32` return (Si, Ci).
`Math::RiceMath::Special::Complex::zeta_complex` and `zeta_complex_f32` return
(real, imaginary). The integral names `log_integral_offset`, `sin_integral`, and
`sinh_integral` accept measured records as described above.
Voigt and Wright omega accept plain inputs: their measured C forms pass records
by value, while this loader supports measured records through pointer forms.

`Math::RiceMath::Special::Bulk::call_batch_stats` initializes native summary records
and returns their `summary_values`. `Math::RiceMath::Special::Bulk::summary_merge`
merges only the overall summaries of two such results and refreshes the values;
use `bulk_stats_merge` to merge limits, histograms and groups as well.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-special/issues).

## Technical notes

### Status

Parts 1 to 5 are done: the module, errors, fixture replay, and this document with a checked example.
Install the dist from CPAN with `cpanm Math::RiceMath::Special`. To build it from a checkout, run `make dist`.

### Why this route

The module uses FFI::Platypus over the Rust C library. It has no numerical code of its own, so every
result has the same bits as the Rust core. Users need a built shared library but no C compiler when
that library is supplied.

The domain of each function is also in [c-api.md](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md).

### Lint and tests

The gate runs these steps on `perl/`: `perl -c` on every file, `podchecker` on every module,
`perlcritic` at severity 3 with `perl/.perlcriticrc`, `perltidy` with `perl/.perltidyrc` (no change
allowed), and `prove -r perl/t`. A lint exception needs a named policy and a reason:

```perl
## no critic (Policy::Name) -- reason
```

`perl/t/20-docs.t` runs the example and compares its output with this document.
`perl/t/21-dist.t` builds the dist in a temporary copy with `perl Makefile.PL`, `make distcheck` and
`make dist`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Additional integral and integer-order functions

`bessel_in`, `bessel_in_f32`, `bessel_ine`, `bessel_ine_f32`, `bessel_jn`, `bessel_jn_f32`, `bessel_kn`, `bessel_kn_f32`, `bessel_kne`, `bessel_kne_f32`, `bessel_yn`, `bessel_yn_f32`, `cos_integral`, `cos_integral_f32`, `cos_integral_cin`, `cos_integral_cin_f32`, `cosh_integral`, `cosh_integral_f32`, `expint_ei`, `expint_ei_f32`, `expint_ei_scaled`, `expint_ei_scaled_f32`, `expint_ein`, `expint_ein_f32`.

These names are optional exports of `Math::RiceMath::Special`. Integer-order
Bessel calls take `(n, x)` with a signed 32-bit order. The integrals take `(x)`;
except for `cos_integral_cin`, a measured record propagates its deviation.
See [the Perl package README](../perl/README.md) for complex and bulk calls.
