# MATLAB and Octave (`ricemath.special`)

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

## In plain words

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.
The library needs no other package. It allocates no memory and it works without the standard library.

## Install

The package is not in a registry. Build it from a checkout of the repository. Octave 8.0.0 or newer and MATLAB (R2017b or newer, for the `mex -R2017b` flag) are the supported hosts. The build commands below are for Linux. Other systems need their own Rust library and linker arguments.

The bindings are not published; no File Exchange upload or public Octave package is available.
All 44 numerical functions use the Rust C library through one MEX gateway, without a second
numerical implementation. The checked local package contains a prebuilt gateway for the Octave
version, operating system and architecture used to build it. Rebuild for another host.

### Build with Octave

From the repository root, with Rust, Python 3, Octave >= 8.0.0 and `mkoctfile` installed:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-special-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_special_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_special_mex.mex
```

These are the Linux build commands. Start Octave in the repository root and run:

```octave
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
run('matlab/examples/example.m');
addpath('matlab/pkg');
archive = build_pkg(tempname(), fullfile(pwd(), 'target/matlab/ricemath_special_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-special');
ricemath.special.gamma(4.5)
```

`build_pkg(out_dir, mex_file)` stages everything under `out_dir`, which must be outside the
repository, and returns `ricemath-special-0.1.2.tar.gz` there. It removes its staging directory
on exit. The archive contains the source helpers, generated namespace, MEX gateway, DESCRIPTION,
an INDEX enumerated with `python3 -I tools/matlab/gen_mex.py --list`, and both licence files.
Python 3 and a POSIX shell with `tar` are needed at package build time. Installation uses only the local archive.
Use `pkg unload ricemath-special` and `pkg uninstall -local ricemath-special` to remove it.
The tests use temporary prefixes and package registries in a separate Octave process.

### Build with MATLAB

Build the C static library as above. On Linux, from MATLAB in the repository root:

```octave
mex('-R2017b', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_special_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_special_mex');
addpath(fullfile(pwd(), 'matlab/src'), fullfile(pwd(), 'matlab/generated'), ...
        fullfile(pwd(), 'target/matlab'));
```

You can run `checkcode` by hand. Other platforms need their native Rust library and linker arguments.
Octave's binary package is for Octave; MATLAB uses the namespace directories directly.

The import line in both programs is the `addpath` call. After it, call `ricemath.special.<name>`.

## Quick start

The script [matlab/examples/example.m](https://github.com/ricemath/ricemath-special/blob/main/matlab/examples/example.m) gets four results and shows one error. It prints 12 significant digits. Run it after you add the namespace and gateway paths.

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

## Bulk call: a whole array

`[y, status] = ricemath.special.call_array(name, x1, ...)` calculates one function of the bulk table
for all rows with one call into the C library. `y` is a double array of the input shape. `status` is an
`int32` array: 0 for a good row, 1 invalid input, 2 no value, 3 no convergence. A bad row has NaN in
`y`. A scalar input is used for every row. Statistics of the results: pass a struct from `ricemath.special.bulk_stats` to `call_array` and join two with `ricemath.special.bulk_stats_merge`. See `docs/guide/bulk-data.md`.

```matlab
[y, status] = ricemath.special.call_array('gamma_p', 2.5, [0.5 1 2 4]);
```

## Functions

The table lists each function. Each name links to its section. Every function works on `double` and on `single` values; the Inputs and Result lines tell how.

The complex functions `faddeeva_w`, `erf_complex`, `erfc_complex`, `erfi_complex`, `zeta_complex`, `hurwitz_zeta_complex`, `dirichlet_l` and `dirichlet_character_value` are not offered here. Each returns a real part and an imaginary part, and the one-value call of this package cannot return two values. The function `dirichlet_character_info` is not offered because it returns four values. Use the C library for them.
The function `ln_hyp1f1` is not offered here. It returns two values, the log of the absolute value of M and its sign, and the one-value call of this package cannot return two values. Use the C library for it.

Not in this language: `ln_hyp1f1`, `hyp1f1_u`, `hyperu_u`, `ln_hyp1f1_f32`, `bessel_j_nu_u`, `bessel_y_nu_u`, `bessel_i_nu_u`, `bessel_k_nu_u`, `bessel_i_nu_scaled_u`, `bessel_k_nu_scaled_u`, `lambert_w0_u`, `lambert_wm1_u`, `wright_omega_u`, `faddeeva_w`, `erf_complex`, `erfc_complex`, `erfi_complex`, `voigt_profile_u`, `bessel_j_zeros`, `bessel_jy_nu`, `bessel_ik_nu`, `fresnel`, `sin_cos_integral`, `zeta_complex`, `hurwitz_zeta_complex`, `dirichlet_l`

| Function | Call |
|---|---|
| [`beta`](#beta) | `ricemath.special.beta(a, b)` |
| [`beta_inc`](#beta_inc) | `ricemath.special.beta_inc(a, b, x)` |
| [`beta_inc_c`](#beta_inc_c) | `ricemath.special.beta_inc_c(a, b, x)` |
| [`beta_inc_inv`](#beta_inc_inv) | `ricemath.special.beta_inc_inv(a, b, p)` |
| [`binomial`](#binomial) | `ricemath.special.binomial(n, k)` |
| [`binomial_cdf`](#binomial_cdf) | `ricemath.special.binomial_cdf(k, n, p)` |
| [`dawson`](#dawson) | `ricemath.special.dawson(x)` |
| [`digamma`](#digamma) | `ricemath.special.digamma(x)` |
| [`dilog`](#dilog) | `ricemath.special.dilog(x)` |
| [`dirichlet_eta`](#dirichlet_eta) | `ricemath.special.dirichlet_eta(s)` |
| [`erf`](#erf) | `ricemath.special.erf(x)` |
| [`erf_inv`](#erf_inv) | `ricemath.special.erf_inv(p)` |
| [`erfc`](#erfc) | `ricemath.special.erfc(x)` |
| [`erfc_inv`](#erfc_inv) | `ricemath.special.erfc_inv(q)` |
| [`erfcx`](#erfcx) | `ricemath.special.erfcx(x)` |
| [`erfi`](#erfi) | `ricemath.special.erfi(x)` |
| [`expint_e1`](#expint_e1) | `ricemath.special.expint_e1(x)` |
| [`expint_en`](#expint_en) | `ricemath.special.expint_en(n, x)` |
| [`f_cdf`](#f_cdf) | `ricemath.special.f_cdf(d1, d2, x)` |
| [`f_sf`](#f_sf) | `ricemath.special.f_sf(d1, d2, x)` |
| [`gamma`](#gamma) | `ricemath.special.gamma(x)` |
| [`gamma_p`](#gamma_p) | `ricemath.special.gamma_p(a, x)` |
| [`gamma_p_inv`](#gamma_p_inv) | `ricemath.special.gamma_p_inv(a, p)` |
| [`gamma_q`](#gamma_q) | `ricemath.special.gamma_q(a, x)` |
| [`gamma_q_inv`](#gamma_q_inv) | `ricemath.special.gamma_q_inv(a, q)` |
| [`gamma_ratio`](#gamma_ratio) | `ricemath.special.gamma_ratio(a, b)` |
| [`gamma_sign`](#gamma_sign) | `ricemath.special.gamma_sign(x)` |
| [`hurwitz_zeta`](#hurwitz_zeta) | `ricemath.special.hurwitz_zeta(s, q)` |
| [`ln_beta`](#ln_beta) | `ricemath.special.ln_beta(a, b)` |
| [`ln_binomial`](#ln_binomial) | `ricemath.special.ln_binomial(n, k)` |
| [`ln_erfc`](#ln_erfc) | `ricemath.special.ln_erfc(x)` |
| [`ln_gamma`](#ln_gamma) | `ricemath.special.ln_gamma(x)` |
| [`ln_normal_cdf`](#ln_normal_cdf) | `ricemath.special.ln_normal_cdf(x)` |
| [`ln_normal_quantile`](#ln_normal_quantile) | `ricemath.special.ln_normal_quantile(ln_p)` |
| [`ln_pochhammer`](#ln_pochhammer) | `ricemath.special.ln_pochhammer(x, n)` |
| [`normal_cdf`](#normal_cdf) | `ricemath.special.normal_cdf(x)` |
| [`normal_quantile`](#normal_quantile) | `ricemath.special.normal_quantile(p)` |
| [`normal_quantile_upper`](#normal_quantile_upper) | `ricemath.special.normal_quantile_upper(q)` |
| [`pochhammer`](#pochhammer) | `ricemath.special.pochhammer(x, n)` |
| [`polygamma`](#polygamma) | `ricemath.special.polygamma(n, x)` |
| [`struve_h0`](#struve_h0) | `ricemath.special.struve_h0(x)` |
| [`struve_h1`](#struve_h1) | `ricemath.special.struve_h1(x)` |
| [`struve_l0`](#struve_l0) | `ricemath.special.struve_l0(x)` |
| [`struve_l1`](#struve_l1) | `ricemath.special.struve_l1(x)` |
| [`student_t_cdf`](#student_t_cdf) | `ricemath.special.student_t_cdf(df, t)` |
| [`trigamma`](#trigamma) | `ricemath.special.trigamma(x)` |
| [`zeta`](#zeta) | `ricemath.special.zeta(s)` |
| [`zetac`](#zetac) | `ricemath.special.zetac(s)` |
| [`lambert_w0`](#lambert_w0) | `ricemath.special.lambert_w0(x)` |
| [`lambert_wm1`](#lambert_wm1) | `ricemath.special.lambert_wm1(x)` |
| [`wright_omega`](#wright_omega) | `ricemath.special.wright_omega(x)` |
| [`lambert_w0_prime`](#lambert_w0_prime) | `ricemath.special.lambert_w0_prime(x)` |
| [`lambert_wm1_prime`](#lambert_wm1_prime) | `ricemath.special.lambert_wm1_prime(x)` |
| [`wright_omega_prime`](#wright_omega_prime) | `ricemath.special.wright_omega_prime(x)` |
| [`lambert_w0_branch`](#lambert_w0_branch) | `ricemath.special.lambert_w0_branch(p)` |
| [`lambert_wm1_branch`](#lambert_wm1_branch) | `ricemath.special.lambert_wm1_branch(p)` |
| [`lambert_w0_prime_branch`](#lambert_w0_prime_branch) | `ricemath.special.lambert_w0_prime_branch(p)` |
| [`lambert_wm1_prime_branch`](#lambert_wm1_prime_branch) | `ricemath.special.lambert_wm1_prime_branch(p)` |
| [`voigt_profile`](#voigt_profile) | `ricemath.special.voigt_profile(x, sigma, gamma)` |
| [`voigt_profile_dx`](#voigt_profile_dx) | `ricemath.special.voigt_profile_dx(x, sigma, gamma)` |
| [`voigt_profile_dsigma`](#voigt_profile_dsigma) | `ricemath.special.voigt_profile_dsigma(x, sigma, gamma)` |
| [`voigt_profile_dgamma`](#voigt_profile_dgamma) | `ricemath.special.voigt_profile_dgamma(x, sigma, gamma)` |
| [`fresnel_c`](#fresnel_c) | `ricemath.special.fresnel_c(x)` |
| [`fresnel_s`](#fresnel_s) | `ricemath.special.fresnel_s(x)` |
| [`fresnel_f`](#fresnel_f) | `ricemath.special.fresnel_f(x)` |
| [`fresnel_g`](#fresnel_g) | `ricemath.special.fresnel_g(x)` |
| [`sin_integral`](#sin_integral) | `ricemath.special.sin_integral(x)` |
| [`sin_integral_si`](#sin_integral_si) | `ricemath.special.sin_integral_si(x)` |
| [`cos_integral`](#cos_integral) | `ricemath.special.cos_integral(x)` |
| [`cos_integral_cin`](#cos_integral_cin) | `ricemath.special.cos_integral_cin(x)` |
| [`sinh_integral`](#sinh_integral) | `ricemath.special.sinh_integral(x)` |
| [`cosh_integral`](#cosh_integral) | `ricemath.special.cosh_integral(x)` |
| [`trig_integral_f`](#trig_integral_f) | `ricemath.special.trig_integral_f(x)` |
| [`trig_integral_g`](#trig_integral_g) | `ricemath.special.trig_integral_g(x)` |
| [`expint_ein`](#expint_ein) | `ricemath.special.expint_ein(x)` |
| [`expint_ei`](#expint_ei) | `ricemath.special.expint_ei(x)` |
| [`expint_ei_scaled`](#expint_ei_scaled) | `ricemath.special.expint_ei_scaled(x)` |
| [`log_integral`](#log_integral) | `ricemath.special.log_integral(x)` |
| [`log_integral_offset`](#log_integral_offset) | `ricemath.special.log_integral_offset(x)` |
| [`riemann_siegel_theta`](#riemann_siegel_theta) | `ricemath.special.riemann_siegel_theta(t)` |
| [`hardy_z`](#hardy_z) | `ricemath.special.hardy_z(t)` |
| [`gram_point`](#gram_point) | `ricemath.special.gram_point(n)` |
| [`zeta_zero`](#zeta_zero) | `ricemath.special.zeta_zero(k)` |
| [`stieltjes_gamma`](#stieltjes_gamma) | `ricemath.special.stieltjes_gamma(k)` |
| [`log1pexp`](#log1pexp) | `ricemath.special.log1pexp(x)` |
| [`log1mexp`](#log1mexp) | `ricemath.special.log1mexp(x)` |
| [`logaddexp`](#logaddexp) | `ricemath.special.logaddexp(a, b)` |
| [`logsubexp`](#logsubexp) | `ricemath.special.logsubexp(a, b)` |
| [`logit`](#logit) | `ricemath.special.logit(p)` |
| [`expit`](#expit) | `ricemath.special.expit(x)` |
| [`log_expit`](#log_expit) | `ricemath.special.log_expit(x)` |
| [`xlogy`](#xlogy) | `ricemath.special.xlogy(x, y)` |
| [`xlog1py`](#xlog1py) | `ricemath.special.xlog1py(x, y)` |
| [`entr`](#entr) | `ricemath.special.entr(x)` |
| [`rel_entr`](#rel_entr) | `ricemath.special.rel_entr(x, y)` |
| [`sinc`](#sinc) | `ricemath.special.sinc(x)` |
| [`sinc_pi`](#sinc_pi) | `ricemath.special.sinc_pi(x)` |
| [`cosm1`](#cosm1) | `ricemath.special.cosm1(x)` |
| [`exprel`](#exprel) | `ricemath.special.exprel(x)` |
| [`powm1`](#powm1) | `ricemath.special.powm1(x, y)` |
| [`sqrt1pm1`](#sqrt1pm1) | `ricemath.special.sqrt1pm1(x)` |
| [`log1pmx`](#log1pmx) | `ricemath.special.log1pmx(x)` |
| [`hypot3`](#hypot3) | `ricemath.special.hypot3(x, y, z)` |
| [`hyp1f1`](#hyp1f1) | `ricemath.special.hyp1f1(a, b, x)` |
| [`hyp1f1_regularized`](#hyp1f1_regularized) | `ricemath.special.hyp1f1_regularized(a, b, x)` |
| [`hyperu`](#hyperu) | `ricemath.special.hyperu(a, b, x)` |
| [`hyp2f1`](#hyp2f1) | `ricemath.special.hyp2f1(a, b, c, x)` |
| [`hyp2f1_regularized`](#hyp2f1_regularized) | `ricemath.special.hyp2f1_regularized(a, b, c, x)` |
| [`polylog`](#polylog) | `ricemath.special.polylog(s, x)` |
| [`fermi_dirac`](#fermi_dirac) | `ricemath.special.fermi_dirac(s, x)` |
| [`fermi_dirac_minus_half`](#fermi_dirac_minus_half) | `ricemath.special.fermi_dirac_minus_half(x)` |
| [`fermi_dirac_half`](#fermi_dirac_half) | `ricemath.special.fermi_dirac_half(x)` |
| [`fermi_dirac_three_halves`](#fermi_dirac_three_halves) | `ricemath.special.fermi_dirac_three_halves(x)` |
| [`bose_einstein`](#bose_einstein) | `ricemath.special.bose_einstein(s, x)` |
| [`bessel_j0`](#bessel_j0) | `ricemath.special.bessel_j0(x)` |
| [`bessel_j1`](#bessel_j1) | `ricemath.special.bessel_j1(x)` |
| [`bessel_y0`](#bessel_y0) | `ricemath.special.bessel_y0(x)` |
| [`bessel_y1`](#bessel_y1) | `ricemath.special.bessel_y1(x)` |
| [`bessel_i0`](#bessel_i0) | `ricemath.special.bessel_i0(x)` |
| [`bessel_i1`](#bessel_i1) | `ricemath.special.bessel_i1(x)` |
| [`bessel_i0e`](#bessel_i0e) | `ricemath.special.bessel_i0e(x)` |
| [`bessel_i1e`](#bessel_i1e) | `ricemath.special.bessel_i1e(x)` |
| [`bessel_k0`](#bessel_k0) | `ricemath.special.bessel_k0(x)` |
| [`bessel_k1`](#bessel_k1) | `ricemath.special.bessel_k1(x)` |
| [`bessel_k0e`](#bessel_k0e) | `ricemath.special.bessel_k0e(x)` |
| [`bessel_k1e`](#bessel_k1e) | `ricemath.special.bessel_k1e(x)` |
| [`spherical_bessel_j`](#spherical_bessel_j) | `ricemath.special.spherical_bessel_j(n, x)` |
| [`spherical_bessel_y`](#spherical_bessel_y) | `ricemath.special.spherical_bessel_y(n, x)` |
| [`bessel_j_fill`](#bessel_j_fill) | `ricemath.special.bessel_j_fill(x, len)` |
| [`bessel_y_fill`](#bessel_y_fill) | `ricemath.special.bessel_y_fill(x, len)` |
| [`bessel_i_fill`](#bessel_i_fill) | `ricemath.special.bessel_i_fill(x, len)` |
| [`bessel_ie_fill`](#bessel_ie_fill) | `ricemath.special.bessel_ie_fill(x, len)` |
| [`bessel_k_fill`](#bessel_k_fill) | `ricemath.special.bessel_k_fill(x, len)` |
| [`bessel_ke_fill`](#bessel_ke_fill) | `ricemath.special.bessel_ke_fill(x, len)` |
| [`airy_ai`](#airy_ai) | `ricemath.special.airy_ai(x)` |
| [`airy_aip`](#airy_aip) | `ricemath.special.airy_aip(x)` |
| [`airy_bi`](#airy_bi) | `ricemath.special.airy_bi(x)` |
| [`airy_bip`](#airy_bip) | `ricemath.special.airy_bip(x)` |
| [`airy_aie`](#airy_aie) | `ricemath.special.airy_aie(x)` |
| [`airy_aipe`](#airy_aipe) | `ricemath.special.airy_aipe(x)` |
| [`airy_bie`](#airy_bie) | `ricemath.special.airy_bie(x)` |
| [`airy_bipe`](#airy_bipe) | `ricemath.special.airy_bipe(x)` |
| [`airy`](#airy) | `ricemath.special.airy(x)` |
| [`airy_scaled`](#airy_scaled) | `ricemath.special.airy_scaled(x)` |
| [`airy_ai_zeros`](#airy_ai_zeros) | `ricemath.special.airy_ai_zeros(len)` |
| [`airy_aip_zeros`](#airy_aip_zeros) | `ricemath.special.airy_aip_zeros(len)` |
| [`airy_bi_zeros`](#airy_bi_zeros) | `ricemath.special.airy_bi_zeros(len)` |
| [`airy_bip_zeros`](#airy_bip_zeros) | `ricemath.special.airy_bip_zeros(len)` |
| [`bessel_j_zero`](#bessel_j_zero) | `ricemath.special.bessel_j_zero(n, k)` |
| [`bessel_y_zero`](#bessel_y_zero) | `ricemath.special.bessel_y_zero(n, k)` |
| [`bessel_j_prime_zero`](#bessel_j_prime_zero) | `ricemath.special.bessel_j_prime_zero(n, k)` |
| [`bessel_j_nu`](#bessel_j_nu) | `ricemath.special.bessel_j_nu(nu, x)` |
| [`bessel_y_nu`](#bessel_y_nu) | `ricemath.special.bessel_y_nu(nu, x)` |
| [`bessel_i_nu_scaled`](#bessel_i_nu_scaled) | `ricemath.special.bessel_i_nu_scaled(nu, x)` |
| [`bessel_k_nu_scaled`](#bessel_k_nu_scaled) | `ricemath.special.bessel_k_nu_scaled(nu, x)` |
| [`chi2_cdf`](#chi2_cdf) | `ricemath.special.chi2_cdf(x, k)` |
| [`chi2_sf`](#chi2_sf) | `ricemath.special.chi2_sf(x, k)` |
| [`chi_square_quantile`](#chi_square_quantile) | `ricemath.special.chi_square_quantile(p, k)` |
| [`chi_square_quantile_upper`](#chi_square_quantile_upper) | `ricemath.special.chi_square_quantile_upper(q, k)` |
| [`gamma_dist_cdf`](#gamma_dist_cdf) | `ricemath.special.gamma_dist_cdf(x, shape, scale)` |
| [`gamma_dist_sf`](#gamma_dist_sf) | `ricemath.special.gamma_dist_sf(x, shape, scale)` |
| [`gamma_dist_quantile`](#gamma_dist_quantile) | `ricemath.special.gamma_dist_quantile(p, shape, scale)` |
| [`poisson_cdf`](#poisson_cdf) | `ricemath.special.poisson_cdf(k, mean)` |
| [`poisson_sf`](#poisson_sf) | `ricemath.special.poisson_sf(k, mean)` |
| [`student_t_sf`](#student_t_sf) | `ricemath.special.student_t_sf(t, df)` |
| [`student_t_ppf`](#student_t_ppf) | `ricemath.special.student_t_ppf(p, df)` |
| [`student_t_two_sided_quantile`](#student_t_two_sided_quantile) | `ricemath.special.student_t_two_sided_quantile(confidence, df)` |
| [`f_quantile`](#f_quantile) | `ricemath.special.f_quantile(p, d1, d2)` |
| [`f_quantile_upper`](#f_quantile_upper) | `ricemath.special.f_quantile_upper(q, d1, d2)` |
| [`binomial_sf`](#binomial_sf) | `ricemath.special.binomial_sf(k, n, p)` |
| [`neg_binomial_cdf`](#neg_binomial_cdf) | `ricemath.special.neg_binomial_cdf(k, r, p)` |
| [`bessel_jn`](#bessel_jn) | `ricemath.special.bessel_jn(n, x)` |
| [`bessel_yn`](#bessel_yn) | `ricemath.special.bessel_yn(n, x)` |
| [`bessel_in`](#bessel_in) | `ricemath.special.bessel_in(n, x)` |
| [`bessel_ine`](#bessel_ine) | `ricemath.special.bessel_ine(n, x)` |
| [`bessel_kn`](#bessel_kn) | `ricemath.special.bessel_kn(n, x)` |
| [`bessel_kne`](#bessel_kne) | `ricemath.special.bessel_kne(n, x)` |
| [`bessel_i_nu`](#bessel_i_nu) | `ricemath.special.bessel_i_nu(nu, x)` |
| [`bessel_k_nu`](#bessel_k_nu) | `ricemath.special.bessel_k_nu(nu, x)` |
| `version` | `ricemath.special.version()` gives the library version as a character vector. |

### `beta`

- **In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

- **Call:** `y = ricemath.special.beta(a, b)`, or `[y, err] = ricemath.special.beta(a, b)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | finite shape | finite shape > 0. |
| `b` | `double` or `single` array | none | finite shape | finite shape > 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).
- **Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.beta(2.5, 3.5));
```
```text
0.0368155389093
```

- **Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### `beta_inc`

- **In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

- **Call:** `y = ricemath.special.beta_inc(a, b, x)`, or `[y, err] = ricemath.special.beta_inc(a, b, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | finite shape | finite shape > 0. |
| `b` | `double` or `single` array | none | finite shape | finite shape > 0. |
| `x` | `double` or `single` array | none | finite coordinate | finite coordinate in [0, 1]. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.
- **Errors:** `a`, `b` or `x` is not valid (invalid input). The continued fraction does not converge (no convergence). The result is not finite (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.beta_inc(2.5, 3.5, 0.4));
```
```text
0.486904191526
```

- **Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### `beta_inc_c`

- **In plain words:** Gives the upper tail of the regularized incomplete beta function: 1 minus `beta_inc`, without loss of accuracy.

- **Call:** `y = ricemath.special.beta_inc_c(a, b, x)`, or `[y, err] = ricemath.special.beta_inc_c(a, b, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | finite shape | finite shape > 0. |
| `b` | `double` or `single` array | none | finite shape | finite shape > 0. |
| `x` | `double` or `single` array | none | finite coordinate | finite coordinate in [0, 1]. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.beta_inc_c(2.5, 3.5, 0.4));
```
```text
0.513095808474
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `beta_inc_inv`

- **In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

- **Call:** `y = ricemath.special.beta_inc_inv(a, b, p)`, or `[y, err] = ricemath.special.beta_inc_inv(a, b, p)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | finite shape | finite shape > 0. |
| `b` | `double` or `single` array | none | finite shape | finite shape > 0. |
| `p` | `double` or `single` array | none | finite probability | finite probability in [0, 1]. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.
- **Errors:** `a`, `b` or `p` is not valid (invalid input). The solver does not converge (no convergence). A step has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.beta_inc_inv(2.5, 3.5, 0.5));
```
```text
0.406844940893
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `binomial`

- **In plain words:** Gives the binomial coefficient: the number of ways to choose `k` items from `n`, for real `n` and `k`.

- **Call:** `y = ricemath.special.binomial(n, k)`, or `[y, err] = ricemath.special.binomial(n, k)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` array | none | finite real number | finite real number > -1; n - k > -1. |
| `k` | `double` or `single` array | none | finite real number | finite real number > -1; n - k > -1. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.binomial(10, 3));
```
```text
120
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `binomial_cdf`

- **In plain words:** Gives the chance of `k` successes or fewer in `n` trials, when each trial succeeds with chance `p`.

- **Call:** `y = ricemath.special.binomial_cdf(k, n, p)`, or `[y, err] = ricemath.special.binomial_cdf(k, n, p)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `single` array | none | finite whole threshold | finite whole threshold. |
| `n` | `double` or `single` array | none | finite whole trial count | finite whole trial count >= 0. |
| `p` | `double` or `single` array | none | finite probability | finite probability in [0, 1]. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.binomial_cdf(3, 10, 0.5));
```
```text
0.171875
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `dawson`

- **In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

- **Call:** `y = ricemath.special.dawson(x)`, or `[y, err] = ricemath.special.dawson(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real number | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.
- **Errors:** `x` is not finite (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.dawson(1.5));
```
```text
0.428249071085
```

- **Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### `digamma`

- **In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

- **Call:** `y = ricemath.special.digamma(x)`, or `[y, err] = ricemath.special.digamma(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real coordinate | finite real coordinate excluding zero and negative integers. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of digamma at `x`.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.digamma(2.5));
```
```text
0.703156640645
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `dilog`

- **In plain words:** Gives the dilogarithm (Spence function) at `x`.

- **Call:** `y = ricemath.special.dilog(x)`, or `[y, err] = ricemath.special.dilog(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite coordinate | finite coordinate <= 1. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.dilog(0.5));
```
```text
0.582240526465
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `dirichlet_eta`

- **In plain words:** Gives the Dirichlet eta function at `s`, the alternating form of zeta.

- **Call:** `y = ricemath.special.dirichlet_eta(s)`, or `[y, err] = ricemath.special.dirichlet_eta(s)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` or `single` array | none | finite real exponent | finite real exponent. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.dirichlet_eta(2));
```
```text
0.822467033424
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `erf`

- **In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

- **Call:** `y = ricemath.special.erf(x)`, or `[y, err] = ricemath.special.erf(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real number | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. A value from -1 to 1. It is 0 at `x = 0`.
- **Errors:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.erf(0.5));
```
```text
0.520499877813
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erf_inv`

- **In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

- **Call:** `y = ricemath.special.erf_inv(p)`, or `[y, err] = ricemath.special.erf_inv(p)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `single` array | none | finite probability | finite probability in [-1, 1]; endpoints give no value. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The `x` with `erf(x) = p`.
- **Errors:** `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.erf_inv(0.5));
```
```text
0.476936276204
```

- **Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### `erfc`

- **In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

- **Call:** `y = ricemath.special.erfc(x)`, or `[y, err] = ricemath.special.erfc(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real number | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. A value from 0 to 2.
- **Errors:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.erfc(0.5));
```
```text
0.479500122187
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfc_inv`

- **In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

- **Call:** `y = ricemath.special.erfc_inv(q)`, or `[y, err] = ricemath.special.erfc_inv(q)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` or `single` array | none | finite probability | finite probability in [0, 2]; endpoints give no value. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The `x` with `erfc(x) = q`.
- **Errors:** `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.erfc_inv(0.5));
```
```text
0.476936276204
```

- **Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### `erfcx`

- **In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

- **Call:** `y = ricemath.special.erfcx(x)`, or `[y, err] = ricemath.special.erfcx(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real number | finite real number; negative inputs can overflow. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. A positive value. It is 1 at `x = 0`.
- **Errors:** `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.erfcx(2));
```
```text
0.255395676311
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfi`

- **In plain words:** Gives the imaginary error function: erf of an imaginary argument, divided by i.

- **Call:** `y = ricemath.special.erfi(x)`, or `[y, err] = ricemath.special.erfi(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real number | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.erfi(0.5));
```
```text
0.614952094697
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `expint_e1`

- **In plain words:** Gives the exponential integral E1 of `x`, the integral from `x` to infinity of exp(-t)/t.

- **Call:** `y = ricemath.special.expint_e1(x)`, or `[y, err] = ricemath.special.expint_e1(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite coordinate | finite coordinate >= 0; zero is a pole. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.expint_e1(1.5));
```
```text
0.100019582407
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `expint_en`

- **In plain words:** Gives the generalized exponential integral of order `n` at `x`.

- **Call:** `y = ricemath.special.expint_en(n, x)`, or `[y, err] = ricemath.special.expint_en(n, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` array | none | whole order | whole order in [0, 1000]. |
| `x` | `double` or `single` array | none | finite coordinate | finite coordinate >= 0; zero is a pole for n <= 1. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.expint_en(2, 1.5));
```
```text
0.0731007865385
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `f_cdf`

- **In plain words:** Gives the chance that an F variable with `d1` and `d2` degrees of freedom is below `x`.

- **Call:** `y = ricemath.special.f_cdf(d1, d2, x)`, or `[y, err] = ricemath.special.f_cdf(d1, d2, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `double` or `single` array | none | finite numerator degrees | finite numerator degrees > 0. |
| `d2` | `double` or `single` array | none | finite denominator degrees | finite denominator degrees > 0. |
| `x` | `double` or `single` array | none | finite coordinate | finite coordinate >= 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.f_cdf(5, 10, 2));
```
```text
0.8358050491
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `f_sf`

- **In plain words:** Gives the chance that an F variable with `d1` and `d2` degrees of freedom is above `x`. This is the p-value of an F test.

- **Call:** `y = ricemath.special.f_sf(d1, d2, x)`, or `[y, err] = ricemath.special.f_sf(d1, d2, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `double` or `single` array | none | finite numerator degrees | finite numerator degrees > 0. |
| `d2` | `double` or `single` array | none | finite denominator degrees | finite denominator degrees > 0. |
| `x` | `double` or `single` array | none | finite coordinate | finite coordinate >= 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.f_sf(5, 10, 2));
```
```text
0.1641949509
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `gamma`

- **In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

- **Call:** `y = ricemath.special.gamma(x)`, or `[y, err] = ricemath.special.gamma(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real number | finite real number excluding zero and negative integers. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of gamma at `x`. It is negative for some negative `x`.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`. MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma(4.5));
```
```text
11.6317283966
```

- **Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### `gamma_p`

- **In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

- **Call:** `y = ricemath.special.gamma_p(a, x)`, or `[y, err] = ricemath.special.gamma_p(a, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | finite shape | finite shape > 0. |
| `x` | `double` or `single` array | none | finite coordinate | finite coordinate >= 0; negative zero is invalid. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. A value from 0 to 1 (the regularized lower incomplete gamma function).
- **Errors:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_p(2.5, 1.5));
```
```text
0.300014164121
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_p_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

- **Call:** `y = ricemath.special.gamma_p_inv(a, p)`, or `[y, err] = ricemath.special.gamma_p_inv(a, p)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | finite shape | finite shape > 0. |
| `p` | `double` or `single` array | none | finite probability | finite probability in [0, 1]; one gives no value. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.
- **Errors:** `a` or `p` is not valid (invalid input). `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge (no convergence). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_p_inv(2.5, 0.5));
```
```text
2.17573009555
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_q`

- **In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

- **Call:** `y = ricemath.special.gamma_q(a, x)`, or `[y, err] = ricemath.special.gamma_q(a, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | finite shape | finite shape > 0. |
| `x` | `double` or `single` array | none | finite coordinate | finite coordinate >= 0; negative zero is invalid. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. A value from 0 to 1. It is `1 - gamma_p(a, x)`.
- **Errors:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_q(2.5, 1.5));
```
```text
0.699985835879
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_q_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

- **Call:** `y = ricemath.special.gamma_q_inv(a, q)`, or `[y, err] = ricemath.special.gamma_q_inv(a, q)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | finite shape | finite shape > 0. |
| `q` | `double` or `single` array | none | finite probability | finite probability in [0, 1]; zero gives no value. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.
- **Errors:** `a` or `q` is not valid (invalid input). `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge (no convergence). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_q_inv(2.5, 0.5));
```
```text
2.17573009555
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_ratio`

- **In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

- **Call:** `y = ricemath.special.gamma_ratio(a, b)`, or `[y, err] = ricemath.special.gamma_ratio(a, b)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | finite real number | finite real number > 0. |
| `b` | `double` or `single` array | none | finite real number | finite real number > 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of gamma(a) / gamma(b).
- **Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_ratio(4.5, 3.5));
```
```text
3.5
```

- **Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### `gamma_sign`

- **In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

- **Call:** `y = ricemath.special.gamma_sign(x)`, or `[y, err] = ricemath.special.gamma_sign(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real number | finite real number excluding zero and negative integers. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. `1` if gamma(x) is positive, `-1` if it is negative.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_sign(-1.5));
```
```text
1
```

- **Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### `hurwitz_zeta`

- **In plain words:** Gives the Hurwitz zeta function: the sum of 1 / (k + q) to the power `s`, for k from 0 up.

- **Call:** `y = ricemath.special.hurwitz_zeta(s, q)`, or `[y, err] = ricemath.special.hurwitz_zeta(s, q)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` or `single` array | none | finite exponent | finite exponent > 1. |
| `q` | `double` or `single` array | none | finite shift | finite shift > 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.hurwitz_zeta(2, 1.5));
```
```text
0.934802200545
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `ln_beta`

- **In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

- **Call:** `y = ricemath.special.ln_beta(a, b)`, or `[y, err] = ricemath.special.ln_beta(a, b)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | finite shape | finite shape > 0. |
| `b` | `double` or `single` array | none | finite shape | finite shape > 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of ln(beta(a, b)).
- **Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_beta(2.5, 3.5));
```
```text
-3.30183526996
```

- **Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### `ln_binomial`

- **In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store.

- **Call:** `y = ricemath.special.ln_binomial(n, k)`, or `[y, err] = ricemath.special.ln_binomial(n, k)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` array | none | finite real number | finite real number > -1; n - k > -1. |
| `k` | `double` or `single` array | none | finite real number | finite real number > -1; n - k > -1. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_binomial(10, 3));
```
```text
4.78749174278
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `ln_erfc`

- **In plain words:** Gives the natural logarithm of erfc(x) without underflow in the tail.

- **Call:** `y = ricemath.special.ln_erfc(x)`, or `[y, err] = ricemath.special.ln_erfc(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real number | finite real number; positive infinity gives no value. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_erfc(2));
```
```text
-5.36494126462
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `ln_gamma`

- **In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

- **Call:** `y = ricemath.special.ln_gamma(x)`, or `[y, err] = ricemath.special.ln_gamma(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real number | finite real number excluding zero and negative integers. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_gamma(10.5));
```
```text
13.9406252194
```

- **Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### `ln_normal_cdf`

- **In plain words:** Gives the natural logarithm of the standard normal chance at or below `x`. It does not underflow in the tail.

- **Call:** `y = ricemath.special.ln_normal_cdf(x)`, or `[y, err] = ricemath.special.ln_normal_cdf(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real number | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_normal_cdf(-2));
```
```text
-3.78318433368
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `ln_normal_quantile`

- **In plain words:** Gives the value `x` where the logarithm of the normal lower chance is `ln_p`. Use it when the chance is too small to store.

- **Call:** `y = ricemath.special.ln_normal_quantile(ln_p)`, or `[y, err] = ricemath.special.ln_normal_quantile(ln_p)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ln_p` | `double` or `single` array | none | finite natural log probability | finite natural log probability <= 0; zero gives no value. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_normal_quantile(-1.5));
```
```text
-0.761664412639
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `ln_pochhammer`

- **In plain words:** Gives the natural logarithm of the rising product `x (x+1) ... (x+n-1)`. Use it when the product is too big to store.

- **Call:** `y = ricemath.special.ln_pochhammer(x, n)`, or `[y, err] = ricemath.special.ln_pochhammer(x, n)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real number | finite real number > 0. |
| `n` | `double` or `single` array | none | finite real increment | finite real increment >= 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.ln_pochhammer(2.5, 3));
```
```text
3.67313109715
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `normal_cdf`

- **In plain words:** Gives the chance that a standard normal variable is at or below `x`.

- **Call:** `y = ricemath.special.normal_cdf(x)`, or `[y, err] = ricemath.special.normal_cdf(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real number | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.normal_cdf(1.5));
```
```text
0.933192798731
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `normal_quantile`

- **In plain words:** Gives the value `x` where the normal distribution has the lower chance `p`. It is the inverse of `normal_cdf`.

- **Call:** `y = ricemath.special.normal_quantile(p)`, or `[y, err] = ricemath.special.normal_quantile(p)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `single` array | none | finite probability | finite probability in [0, 1]; endpoints give no value. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.normal_quantile(0.975));
```
```text
1.95996398454
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `normal_quantile_upper`

- **In plain words:** Gives the value `x` where the normal distribution has the upper chance `q`. Use it for a small upper tail.

- **Call:** `y = ricemath.special.normal_quantile_upper(q)`, or `[y, err] = ricemath.special.normal_quantile_upper(q)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` or `single` array | none | finite probability | finite probability in [0, 1]; endpoints give no value. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.normal_quantile_upper(0.025));
```
```text
1.95996398454
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `pochhammer`

- **In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

- **Call:** `y = ricemath.special.pochhammer(x, n)`, or `[y, err] = ricemath.special.pochhammer(x, n)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real number | finite real number > 0. |
| `n` | `double` or `single` array | none | finite real increment | finite real increment >= 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of gamma(x + n) / gamma(x).
- **Errors:** `x` is not finite or not above 0 (invalid input). `n` is not finite or below 0 (invalid input). The result is larger than the biggest number of the type (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.pochhammer(2.5, 3));
```
```text
39.375
```

- **Method:** It uses the gamma ratio method.

### `polygamma`

- **In plain words:** Gives the `n`-th derivative of digamma at `x`. Order 0 is digamma and order 1 is trigamma.

- **Call:** `y = ricemath.special.polygamma(n, x)`, or `[y, err] = ricemath.special.polygamma(n, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` array | none | whole order | whole order in [0, 64]. |
| `x` | `double` or `single` array | none | finite coordinate; x | finite coordinate; x > 0 for n >= 2; no poles. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.polygamma(2, 3.5));
```
```text
-0.108204051642
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `struve_h0`

- **In plain words:** Gives the Struve function H0, an odd function of `x` that appears with Bessel functions.

- **Call:** `y = ricemath.special.struve_h0(x)`, or `[y, err] = ricemath.special.struve_h0(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real argument | finite real argument. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN or infinite (invalid input). The result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.struve_h0(1.5));
```
```text
0.736723465604
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `struve_h1`

- **In plain words:** Gives the Struve function H1, an even function of `x`.

- **Call:** `y = ricemath.special.struve_h1(x)`, or `[y, err] = ricemath.special.struve_h1(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real argument | finite real argument. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN or infinite (invalid input). The result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.struve_h1(1.5));
```
```text
0.410288475969
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `struve_l0`

- **In plain words:** Gives the modified Struve function L0, an odd function of `x`.

- **Call:** `y = ricemath.special.struve_l0(x)`, or `[y, err] = ricemath.special.struve_l0(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real argument | finite real argument. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN or infinite (invalid input). The result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.struve_l0(1.5));
```
```text
1.21616251072
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `struve_l1`

- **In plain words:** Gives the modified Struve function L1, an even function of `x`.

- **Call:** `y = ricemath.special.struve_l1(x)`, or `[y, err] = ricemath.special.struve_l1(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real argument | finite real argument. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN or infinite (invalid input). The result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.struve_l1(1.5));
```
```text
0.553856908447
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `student_t_cdf`

- **In plain words:** Gives the chance that a Student t variable with `df` degrees of freedom is at or below `t`.

- **Call:** `y = ricemath.special.student_t_cdf(df, t)`, or `[y, err] = ricemath.special.student_t_cdf(df, t)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `df` | `double` or `single` array | none | finite degrees of freedom | finite degrees of freedom > 0. |
| `t` | `double` or `single` array | none | finite real coordinate | finite real coordinate. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.student_t_cdf(5, 2));
```
```text
0.949030260585
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `trigamma`

- **In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

- **Call:** `y = ricemath.special.trigamma(x)`, or `[y, err] = ricemath.special.trigamma(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | finite real coordinate | finite real coordinate excluding zero and negative integers. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of trigamma at `x`. It is positive for `x > 0`.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.trigamma(2.5));
```
```text
0.4903577561
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `zeta`

- **In plain words:** Gives the Riemann zeta function at `s`.

- **Call:** `y = ricemath.special.zeta(s)`, or `[y, err] = ricemath.special.zeta(s)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` or `single` array | none | finite real exponent | finite real exponent; one is a pole. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.zeta(3));
```
```text
1.20205690316
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `zetac`

- **In plain words:** Gives zeta(s) minus 1. Use it for large `s`, where zeta is close to 1.

- **Call:** `y = ricemath.special.zetac(s)`, or `[y, err] = ricemath.special.zetac(s)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` or `single` array | none | finite real exponent | finite real exponent; one is a pole. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the function, no unit.
- **Errors:** An input is NaN, infinite or outside the limits in the table (invalid input). The input is a pole of the function, or the result is too large to store (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.zetac(3));
```
```text
0.20205690316
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `bessel_j0`

- **In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 0 form of [bessel_jn](#bessel_jn) (no `n` argument).

- **Call:** `y = ricemath.special.bessel_j0(x)`, or `[y, err] = ricemath.special.bessel_j0(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_j0`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_j0(1.5));
```
```text
0.511827671736
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_j1`

- **In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 1 form of [bessel_jn](#bessel_jn) (no `n` argument).

- **Call:** `y = ricemath.special.bessel_j1(x)`, or `[y, err] = ricemath.special.bessel_j1(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_j1`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_j1(1.5));
```
```text
0.55793650791
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_y0`

- **In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 0 form of [bessel_yn](#bessel_yn) (no `n` argument).

- **Call:** `y = ricemath.special.bessel_y0(x)`, or `[y, err] = ricemath.special.bessel_y0(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_y0`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_y0(1.5));
```
```text
0.382448923798
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_y1`

- **In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 1 form of [bessel_yn](#bessel_yn) (no `n` argument).

- **Call:** `y = ricemath.special.bessel_y1(x)`, or `[y, err] = ricemath.special.bessel_y1(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_y1`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_y1(1.5));
```
```text
-0.412308626974
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_i0`

- **In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 0 form of [bessel_in](#bessel_in) (no `n` argument).

- **Call:** `y = ricemath.special.bessel_i0(x)`, or `[y, err] = ricemath.special.bessel_i0(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_i0`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_i0(1.5));
```
```text
1.64672318977
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_i1`

- **In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 1 form of [bessel_in](#bessel_in) (no `n` argument).

- **Call:** `y = ricemath.special.bessel_i1(x)`, or `[y, err] = ricemath.special.bessel_i1(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_i1`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_i1(1.5));
```
```text
0.981666428578
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_i0e`

- **In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 0 form of [bessel_ine](#bessel_ine) (no `n` argument).

- **Call:** `y = ricemath.special.bessel_i0e(x)`, or `[y, err] = ricemath.special.bessel_i0e(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_i0e`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_i0e(1.5));
```
```text
0.367433609054
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_i1e`

- **In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 1 form of [bessel_ine](#bessel_ine) (no `n` argument).

- **Call:** `y = ricemath.special.bessel_i1e(x)`, or `[y, err] = ricemath.special.bessel_i1e(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_i1e`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_i1e(1.5));
```
```text
0.219039387421
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_k0`

- **In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 0 form of [bessel_kn](#bessel_kn) (no `n` argument).

- **Call:** `y = ricemath.special.bessel_k0(x)`, or `[y, err] = ricemath.special.bessel_k0(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_k0`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_k0(1.5));
```
```text
0.213805562648
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_k1`

- **In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 1 form of [bessel_kn](#bessel_kn) (no `n` argument).

- **Call:** `y = ricemath.special.bessel_k1(x)`, or `[y, err] = ricemath.special.bessel_k1(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_k1`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_k1(1.5));
```
```text
0.277387800457
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_k0e`

- **In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 0 form of [bessel_kne](#bessel_kne) (no `n` argument).

- **Call:** `y = ricemath.special.bessel_k0e(x)`, or `[y, err] = ricemath.special.bessel_k0e(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_k0e`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_k0e(1.5));
```
```text
0.958210053295
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_k1e`

- **In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 1 form of [bessel_kne](#bessel_kne) (no `n` argument).

- **Call:** `y = ricemath.special.bessel_k1e(x)`, or `[y, err] = ricemath.special.bessel_k1e(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_k1e`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_k1e(1.5));
```
```text
1.24316587355
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `airy_ai`

- **In plain words:** Gives the Airy function `Ai(x)`, the solution that goes to 0 for large positive `x`.

- **Call:** `y = ricemath.special.airy_ai(x)`, or `[y, err] = ricemath.special.airy_ai(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `airy_ai`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.airy_ai(1.5));
```
```text
0.0717494970081
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `airy_aip`

- **In plain words:** Gives the derivative `Ai'(x)` of the Airy function `Ai`.

- **Call:** `y = ricemath.special.airy_aip(x)`, or `[y, err] = ricemath.special.airy_aip(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `airy_aip`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.airy_aip(1.5));
```
```text
-0.0973820128423
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `airy_bi`

- **In plain words:** Gives the Airy function `Bi(x)`, the solution that grows for large positive `x`.

- **Call:** `y = ricemath.special.airy_bi(x)`, or `[y, err] = ricemath.special.airy_bi(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `airy_bi`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.airy_bi(1.5));
```
```text
1.87894150375
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `airy_bip`

- **In plain words:** Gives the derivative `Bi'(x)` of the Airy function `Bi`.

- **Call:** `y = ricemath.special.airy_bip(x)`, or `[y, err] = ricemath.special.airy_bip(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `airy_bip`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.airy_bip(1.5));
```
```text
1.88621225485
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `airy_aie`

- **In plain words:** Gives `exp(2/3 x^(3/2)) Ai(x)`, the scaled `Ai`, so that it does not underflow.

- **Call:** `y = ricemath.special.airy_aie(x)`, or `[y, err] = ricemath.special.airy_aie(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `airy_aie`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.airy_aie(1.5));
```
```text
0.244184897671
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `airy_aipe`

- **In plain words:** Gives `exp(2/3 x^(3/2)) Ai'(x)`, the scaled derivative of `Ai`.

- **Call:** `y = ricemath.special.airy_aipe(x)`, or `[y, err] = ricemath.special.airy_aipe(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `airy_aipe`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.airy_aipe(1.5));
```
```text
-0.331419979686
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `airy_bie`

- **In plain words:** Gives `exp(-2/3 x^(3/2)) Bi(x)`, the scaled `Bi`, so that it does not overflow.

- **Call:** `y = ricemath.special.airy_bie(x)`, or `[y, err] = ricemath.special.airy_bie(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `airy_bie`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.airy_bie(1.5));
```
```text
0.552094372286
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `airy_bipe`

- **In plain words:** Gives `exp(-2/3 x^(3/2)) Bi'(x)`, the scaled derivative of `Bi`.

- **Call:** `y = ricemath.special.airy_bipe(x)`, or `[y, err] = ricemath.special.airy_bipe(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `airy_bipe`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.airy_bipe(1.5));
```
```text
0.554230756392
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_jn`

- **In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna.

- **Call:** `y = ricemath.special.bessel_jn(n, x)`, or `[y, err] = ricemath.special.bessel_jn(n, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | order | whole number, 0 or more. |
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_jn`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_jn(2, 1.5));
```
```text
0.232087672144
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_yn`

- **In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0.

- **Call:** `y = ricemath.special.bessel_yn(n, x)`, or `[y, err] = ricemath.special.bessel_yn(n, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | order | whole number, 0 or more. |
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_yn`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_yn(2, 1.5));
```
```text
-0.932193759763
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_in`

- **In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder.

- **Call:** `y = ricemath.special.bessel_in(n, x)`, or `[y, err] = ricemath.special.bessel_in(n, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | order | whole number, 0 or more. |
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_in`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_in(2, 1.5));
```
```text
0.337834618336
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_ine`

- **In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`.

- **Call:** `y = ricemath.special.bessel_ine(n, x)`, or `[y, err] = ricemath.special.bessel_ine(n, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | order | whole number, 0 or more. |
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_ine`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_ine(2, 1.5));
```
```text
0.0753810924929
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_kn`

- **In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials.

- **Call:** `y = ricemath.special.bessel_kn(n, x)`, or `[y, err] = ricemath.special.bessel_kn(n, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | order | whole number, 0 or more. |
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_kn`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_kn(2, 1.5));
```
```text
0.583655963257
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `bessel_kne`

- **In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`.

- **Call:** `y = ricemath.special.bessel_kne(n, x)`, or `[y, err] = ricemath.special.bessel_kne(n, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | order | whole number, 0 or more. |
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `bessel_kne`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_kne(2, 1.5));
```
```text
2.61576455136
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `spherical_bessel_j`

- **In plain words:** Gives the spherical Bessel function j of integer order `n`. Use it for waves in three dimensions and for scattering.

- **Call:** `y = ricemath.special.spherical_bessel_j(n, x)`, or `[y, err] = ricemath.special.spherical_bessel_j(n, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | order | whole number, 0 or more. |
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `spherical_bessel_j`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.spherical_bessel_j(2, 1.5));
```
```text
0.127349283688
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `spherical_bessel_y`

- **In plain words:** Gives the spherical Bessel function y of integer order `n`; the second solution, which grows at 0.

- **Call:** `y = ricemath.special.spherical_bessel_y(n, x)`, or `[y, err] = ricemath.special.spherical_bessel_y(n, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | whole number | none | order | whole number, 0 or more. |
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `spherical_bessel_y`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.spherical_bessel_y(2, 1.5));
```
```text
-1.34571269362
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `airy`

- **In plain words:** Gives `Ai(x)`, `Ai'(x)`, `Bi(x)` and `Bi'(x)` in one call.

- **Call:** `y = ricemath.special.airy(x)`, or `[y, err] = ricemath.special.airy(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `airy`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.airy(1.5));
```
```text
0.0717494970081
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `airy_scaled`

- **In plain words:** Gives the four scaled values `(exp(z) Ai, exp(z) Ai', exp(-z) Bi, exp(-z) Bi')`, `z = 2/3 x^(3/2)`, in one call.

- **Call:** `y = ricemath.special.airy_scaled(x)`, or `[y, err] = ricemath.special.airy_scaled(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | argument | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of `airy_scaled`.
- **Errors:** An input is not valid or outside the limits (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.airy_scaled(1.5));
```
```text
0.244184897671
```

- **Method:** The same Rust core as every other language. The `airy` and `airy_scaled` functions return Ai(x) here; the other three values are in the Rust and C libraries.

### `lambert_w0`

- **In plain words:** Gives the Lambert W function of branch 0: the solution `w >= -1` of `w exp(w) = x`.

- **Call:** `y = ricemath.special.lambert_w0(x)`, or `[y, err] = ricemath.special.lambert_w0(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | any | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the principal branch W0 of the Lambert W function: the solution w of w*exp(w) = x with w >= -1. Valid input: x >= -1/e (about -0.3679).
- **Errors:** An input is outside the limits (x >= -1/e (about -0.3679)) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.lambert_w0(1));
```
```text
0.56714329041
```

- **Method:** The same Rust core as every other language.

### `lambert_wm1`

- **In plain words:** Gives the Lambert W function of branch -1: the solution `w <= -1` of `w exp(w) = x`.

- **Call:** `y = ricemath.special.lambert_wm1(x)`, or `[y, err] = ricemath.special.lambert_wm1(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | any | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the lower branch W-1 of the Lambert W function: the solution w of w*exp(w) = x with w <= -1. Valid input: -1/e <= x < 0.
- **Errors:** An input is outside the limits (-1/e <= x < 0) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.lambert_wm1(-0.2));
```
```text
-2.54264135777
```

- **Method:** The same Rust core as every other language.

### `wright_omega`

- **In plain words:** Gives the Wright omega function `omega(x) = W0(exp(x))`, with no overflow of `exp(x)`.

- **Call:** `y = ricemath.special.wright_omega(x)`, or `[y, err] = ricemath.special.wright_omega(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | any | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the Wright omega function: the solution w of w + ln(w) = x. Valid input: finite real number.
- **Errors:** An input is outside the limits (finite real number) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.wright_omega(1));
```
```text
1
```

- **Method:** The same Rust core as every other language.

### `lambert_w0_prime`

- **In plain words:** Gives the slope `W0'(x) = 1 / (exp(W) (1 + W))` of branch 0.

- **Call:** `y = ricemath.special.lambert_w0_prime(x)`, or `[y, err] = ricemath.special.lambert_w0_prime(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | any | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). Unit: the inverse of the unit of x. The value of the derivative of W0 at x. Valid input: x > -1/e.
- **Errors:** An input is outside the limits (x > -1/e) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.lambert_w0_prime(1));
```
```text
0.361896256635
```

- **Method:** The same Rust core as every other language.

### `lambert_wm1_prime`

- **In plain words:** Gives the slope `W-1'(x) = 1 / (exp(W) (1 + W))` of branch -1.

- **Call:** `y = ricemath.special.lambert_wm1_prime(x)`, or `[y, err] = ricemath.special.lambert_wm1_prime(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | any | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). Unit: the inverse of the unit of x. The value of the derivative of W-1 at x. Valid input: -1/e < x < 0.
- **Errors:** An input is outside the limits (-1/e < x < 0) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.lambert_wm1_prime(-0.2));
```
```text
-8.24119405642
```

- **Method:** The same Rust core as every other language.

### `wright_omega_prime`

- **In plain words:** Gives the slope `omega'(x) = omega / (1 + omega)` of the Wright omega function.

- **Call:** `y = ricemath.special.wright_omega_prime(x)`, or `[y, err] = ricemath.special.wright_omega_prime(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | any | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the derivative of the Wright omega function at x. Valid input: finite real number.
- **Errors:** An input is outside the limits (finite real number) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.wright_omega_prime(1));
```
```text
0.5
```

- **Method:** The same Rust core as every other language.

### `lambert_w0_branch`

- **In plain words:** Gives `W0(p - 1/e)` for the distance `p` from the branch point `-1/e`: all digits are kept for very small `p`.

- **Call:** `y = ricemath.special.lambert_w0_branch(p)`, or `[y, err] = ricemath.special.lambert_w0_branch(p)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `single` array | same unit as `x` | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of W0 at the point -1/e + p. Valid input: p >= 0.
- **Errors:** An input is outside the limits (p >= 0) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.lambert_w0_branch(0.01));
```
```text
-0.783229198981
```

- **Method:** The same Rust core as every other language.

### `lambert_wm1_branch`

- **In plain words:** Gives `W-1(p - 1/e)` for the distance `p` from the branch point `-1/e`.

- **Call:** `y = ricemath.special.lambert_wm1_branch(p)`, or `[y, err] = ricemath.special.lambert_wm1_branch(p)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `single` array | same unit as `x` | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of W-1 at the point -1/e + p. Valid input: 0 <= p < 1/e.
- **Errors:** An input is outside the limits (0 <= p < 1/e) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.lambert_wm1_branch(0.01));
```
```text
-1.25349379137
```

- **Method:** The same Rust core as every other language.

### `lambert_w0_prime_branch`

- **In plain words:** Gives the slope of branch 0 at `x = p - 1/e`.

- **Call:** `y = ricemath.special.lambert_w0_prime_branch(p)`, or `[y, err] = ricemath.special.lambert_w0_prime_branch(p)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `single` array | same unit as `x` | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the derivative of W0 at the point -1/e + p. Valid input: p > 0.
- **Errors:** An input is outside the limits (p > 0) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.lambert_w0_prime_branch(0.01));
```
```text
10.0960463742
```

- **Method:** The same Rust core as every other language.

### `lambert_wm1_prime_branch`

- **In plain words:** Gives the slope of branch -1 at `x = p - 1/e`.

- **Call:** `y = ricemath.special.lambert_wm1_prime_branch(p)`, or `[y, err] = ricemath.special.lambert_wm1_prime_branch(p)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `single` array | same unit as `x` | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of the derivative of W-1 at the point -1/e + p. Valid input: 0 < p < 1/e.
- **Errors:** An input is outside the limits (0 < p < 1/e) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.lambert_wm1_prime_branch(0.01));
```
```text
-13.8171384635
```

- **Method:** The same Rust core as every other language.

### `voigt_profile`

- **In plain words:** Gives the Voigt line profile `V(x; sigma, gamma)`: a Gaussian of standard deviation `sigma` convolved with a Lorentz profile of half width `gamma`, with area 1.

- **Call:** `y = ricemath.special.voigt_profile(x, sigma, gamma)`, or `[y, err] = ricemath.special.voigt_profile(x, sigma, gamma)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | any | real input | finite real number. |
| `sigma` | `double` or `single` array | same unit as `x` | real input | finite real number. |
| `gamma` | `double` or `single` array | same unit as `x` | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). Unit: the inverse of the unit of x. The value of the Voigt line profile. Valid input: sigma >= 0 and gamma >= 0, not both zero.
- **Errors:** An input is outside the limits (sigma >= 0 and gamma >= 0, not both zero) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.voigt_profile(0.5, 1, 0.5));
```
```text
0.256364094109
```

- **Method:** The same Rust core as every other language.

### `voigt_profile_dx`

- **In plain words:** Gives the derivative of the Voigt profile with respect to `x`.

- **Call:** `y = ricemath.special.voigt_profile_dx(x, sigma, gamma)`, or `[y, err] = ricemath.special.voigt_profile_dx(x, sigma, gamma)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | any | real input | finite real number. |
| `sigma` | `double` or `single` array | same unit as `x` | real input | finite real number. |
| `gamma` | `double` or `single` array | same unit as `x` | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). Unit: the inverse square of the unit of x. The value of the derivative of the Voigt profile with respect to x. Valid input: sigma >= 0 and gamma >= 0, not both zero.
- **Errors:** An input is outside the limits (sigma >= 0 and gamma >= 0, not both zero) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.voigt_profile_dx(0.5, 1, 0.5));
```
```text
-0.0861071469126
```

- **Method:** The same Rust core as every other language.

### `voigt_profile_dsigma`

- **In plain words:** Gives the derivative of the Voigt profile with respect to `sigma`.

- **Call:** `y = ricemath.special.voigt_profile_dsigma(x, sigma, gamma)`, or `[y, err] = ricemath.special.voigt_profile_dsigma(x, sigma, gamma)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | any | real input | finite real number. |
| `sigma` | `double` or `single` array | same unit as `x` | real input | finite real number. |
| `gamma` | `double` or `single` array | same unit as `x` | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). Unit: the inverse square of the unit of x. The value of the derivative of the Voigt profile with respect to sigma. Valid input: sigma >= 0 and gamma >= 0, not both zero.
- **Errors:** An input is outside the limits (sigma >= 0 and gamma >= 0, not both zero) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.voigt_profile_dsigma(0.5, 1, 0.5));
```
```text
-0.139284051158
```

- **Method:** The same Rust core as every other language.

### `voigt_profile_dgamma`

- **In plain words:** Gives the derivative of the Voigt profile with respect to `gamma`.

- **Call:** `y = ricemath.special.voigt_profile_dgamma(x, sigma, gamma)`, or `[y, err] = ricemath.special.voigt_profile_dgamma(x, sigma, gamma)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | any | real input | finite real number. |
| `sigma` | `double` or `single` array | same unit as `x` | real input | finite real number. |
| `gamma` | `double` or `single` array | same unit as `x` | real input | finite real number. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). Unit: the inverse square of the unit of x. The value of the derivative of the Voigt profile with respect to gamma. Valid input: sigma >= 0 and gamma >= 0, not both zero.
- **Errors:** An input is outside the limits (sigma >= 0 and gamma >= 0, not both zero) (invalid input). The result has no finite value (no value). MATLAB throws `ricemath:special:invalid_input` or `ricemath:special:no_value`. Catch it with `try ... catch err`, and read `err.identifier`; or use the two-output form and read `err.kind_name`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.voigt_profile_dgamma(0.5, 1, 0.5));
```
```text
-0.148052938988
```

- **Method:** The same Rust core as every other language.

### `log1pexp`

- **In plain words:** Gives ln(1 + e^x). Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.log1pexp(x)`, or `[y, err] = ricemath.special.log1pexp(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. ln(1 + e^x).
- **Errors:** none for a real input. A NaN gives NaN. With two outputs, `err` is empty.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.log1pexp(30.0));
```
```text
30
```

- **Method:** x + ln(1 + e^-x) above 0, ln(1 + e^x) below.

### `log1mexp`

- **In plain words:** Gives ln(1 - e^x) for x at most 0. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.log1mexp(x)`, or `[y, err] = ricemath.special.log1mexp(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | At most 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. ln(1 - e^x). It is -infinity at 0.
- **Errors:** an input is outside its limits (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.log1mexp(-1e-10));
```
```text
-23.02585093
```

- **Method:** ln(-expm1(x)) near 0 and ln_1p(-e^x) far from 0.

### `logaddexp`

- **In plain words:** Gives ln(e^a + e^b). Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.logaddexp(a, b)`, or `[y, err] = ricemath.special.logaddexp(a, b)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | A real number. | Any. |
| `b` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. ln(e^a + e^b).
- **Errors:** none for a real input. A NaN gives NaN. With two outputs, `err` is empty.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.logaddexp(1000.0, 1000.0));
```
```text
1000.69314718
```

- **Method:** The larger argument plus ln_1p of e to the difference.

### `logsubexp`

- **In plain words:** Gives ln(e^a - e^b) for a at least b. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.logsubexp(a, b)`, or `[y, err] = ricemath.special.logsubexp(a, b)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | A real number. | At least `b`. |
| `b` | `double` or `single` array | none | A real number. | At most `a`. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. ln(e^a - e^b).
- **Errors:** an input is outside its limits (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.logsubexp(2.0, 1.0));
```
```text
1.54132485461
```

- **Method:** a + log1mexp(b - a).

### `logit`

- **In plain words:** Gives ln(p / (1 - p)). Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.logit(p)`, or `[y, err] = ricemath.special.logit(p)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `single` array | none | A chance. | From 0 to 1. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. ln(p / (1 - p)). It is -infinity at 0 and +infinity at 1.
- **Errors:** an input is outside its limits (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.logit(0.25));
```
```text
-1.09861228867
```

- **Method:** ln_1p of (2p - 1) / (1 - p) near the middle, ln(p) - ln_1p(-p) elsewhere.

### `expit`

- **In plain words:** Gives 1 / (1 + e^-x), the logistic function. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.expit(x)`, or `[y, err] = ricemath.special.expit(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. A value from 0 to 1.
- **Errors:** none for a real input. A NaN gives NaN. With two outputs, `err` is empty.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.expit(0.0));
```
```text
0.5
```

- **Method:** One form for x below 0 and the mirror form above, so e^|x| never overflows.

### `log_expit`

- **In plain words:** Gives ln(expit(x)). Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.log_expit(x)`, or `[y, err] = ricemath.special.log_expit(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. ln(1 / (1 + e^-x)). It is at most 0.
- **Errors:** none for a real input. A NaN gives NaN. With two outputs, `err` is empty.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.log_expit(-40.0));
```
```text
-40
```

- **Method:** -log1pexp(-x).

### `xlogy`

- **In plain words:** Gives x ln y, with 0 when x = 0. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.xlogy(x, y)`, or `[y, err] = ricemath.special.xlogy(x, y)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | Any. |
| `y` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. x ln(y), with 0 when x = 0.
- **Errors:** none for a real input. A NaN gives NaN. With two outputs, `err` is empty.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.xlogy(0.0, 0.0));
```
```text
0
```

- **Method:** A check for x = 0 before the product.

### `xlog1py`

- **In plain words:** Gives x ln(1 + y), with 0 when x = 0. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.xlog1py(x, y)`, or `[y, err] = ricemath.special.xlog1py(x, y)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | Any. |
| `y` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. x ln(1 + y), with 0 when x = 0.
- **Errors:** none for a real input. A NaN gives NaN. With two outputs, `err` is empty.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.xlog1py(2.0, 1e-20));
```
```text
2e-20
```

- **Method:** A check for x = 0 and ln_1p for the logarithm.

### `entr`

- **In plain words:** Gives -x ln x. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.entr(x)`, or `[y, err] = ricemath.special.entr(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. -x ln(x). It is 0 at 0 and -infinity for x below 0.
- **Errors:** none for a real input. A NaN gives NaN. With two outputs, `err` is empty.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.entr(0.5));
```
```text
0.34657359028
```

- **Method:** A check for x = 0 and for x below 0.

### `rel_entr`

- **In plain words:** Gives x ln(x / y). Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.rel_entr(x, y)`, or `[y, err] = ricemath.special.rel_entr(x, y)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | Any. |
| `y` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. x ln(x / y), with 0 when x = y = 0.
- **Errors:** none for a real input. A NaN gives NaN. With two outputs, `err` is empty.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.rel_entr(0.5, 0.25));
```
```text
0.34657359028
```

- **Method:** Cases for zero and negative arguments, then x ln(x / y).

### `sinc`

- **In plain words:** Gives sin(x) / x. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.sinc(x)`, or `[y, err] = ricemath.special.sinc(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. sin(x) / x.
- **Errors:** none for a real input. A NaN gives NaN. With two outputs, `err` is empty.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.sinc(3.0));
```
```text
0.0470400026866
```

- **Method:** A series near 0 and the quotient elsewhere.

### `sinc_pi`

- **In plain words:** Gives sin(pi x) / (pi x), the NumPy sinc. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.sinc_pi(x)`, or `[y, err] = ricemath.special.sinc_pi(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. sin(pi x) / (pi x).
- **Errors:** none for a real input. A NaN gives NaN. With two outputs, `err` is empty.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.sinc_pi(0.5));
```
```text
0.636619772368
```

- **Method:** A reduction of x modulo 2 so that the zeros are exact.

### `cosm1`

- **In plain words:** Gives cos(x) - 1. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.cosm1(x)`, or `[y, err] = ricemath.special.cosm1(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. cos(x) - 1.
- **Errors:** none for a real input. A NaN gives NaN. With two outputs, `err` is empty.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.cosm1(1e-05));
```
```text
-4.99999999996e-11
```

- **Method:** -2 sin(x / 2)^2.

### `exprel`

- **In plain words:** Gives (e^x - 1) / x. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.exprel(x)`, or `[y, err] = ricemath.special.exprel(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. (e^x - 1) / x.
- **Errors:** none for a real input. A NaN gives NaN. With two outputs, `err` is empty.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.exprel(1e-10));
```
```text
1.00000000005
```

- **Method:** expm1(x) / x with a series near 0.

### `powm1`

- **In plain words:** Gives x^y - 1. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.powm1(x, y)`, or `[y, err] = ricemath.special.powm1(x, y)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | A negative `x` needs a whole `y`. |
| `y` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. x^y - 1.
- **Errors:** an input is outside its limits (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.powm1(1.0000001, 3.0));
```
```text
3.00000030175e-07
```

- **Method:** expm1(y ln(x)) for positive x.

### `sqrt1pm1`

- **In plain words:** Gives sqrt(1 + x) - 1. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.sqrt1pm1(x)`, or `[y, err] = ricemath.special.sqrt1pm1(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | At least -1. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. sqrt(1 + x) - 1.
- **Errors:** an input is outside its limits (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.sqrt1pm1(1e-10));
```
```text
4.99999999988e-11
```

- **Method:** x / (sqrt(1 + x) + 1).

### `log1pmx`

- **In plain words:** Gives ln(1 + x) - x. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.log1pmx(x)`, or `[y, err] = ricemath.special.log1pmx(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | More than -1. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. ln(1 + x) - x.
- **Errors:** an input is outside its limits (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.log1pmx(0.0001));
```
```text
-4.99966669166e-09
```

- **Method:** A series for |x| below 1/2 and ln_1p(x) - x elsewhere.

### `hypot3`

- **In plain words:** Gives sqrt(x^2 + y^2 + z^2). Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.hypot3(x, y, z)`, or `[y, err] = ricemath.special.hypot3(x, y, z)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | A real number. | Any. |
| `y` | `double` or `single` array | none | A real number. | Any. |
| `z` | `double` or `single` array | none | A real number. | Any. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The length of the vector (x, y, z).
- **Errors:** none for a real input. A NaN gives NaN. With two outputs, `err` is empty.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.hypot3(3.0, 4.0, 12.0));
```
```text
13
```

- **Method:** Scaling by the largest magnitude.

### `logsumexp`

- **In plain words:** Gives ln of the sum of e^x_i over a slice. Use it where the plain formula loses digits.

- **Call:** `y = ricemath.special.logsumexp(x)`, or `[y, err] = ricemath.special.logsumexp(x)`.
- **Inputs:** real numeric or logical arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` vector | none | The values. | Each value is a real number or inf. |

- **Result:** `y`, a scalar of class `double` (class `single` if `x` is `single`). No unit.
- **Errors:** An input is not valid (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.logsumexp([0 0 0]));
```
```text
1.09861228867
```

- **Method:** The same Rust core as every other language. The wrapper passes a vector and its length to the C export.

### `logsumexp_weighted`

- **In plain words:** Gives ln of the absolute value of sum(w .* exp(x)), and the sign of the sum, without overflow.

- **Call:** `[y, sign] = ricemath.special.logsumexp_weighted(x, w)`, or `[y, sign, err] = ricemath.special.logsumexp_weighted(x, w)`.
- **Inputs:** real numeric or logical arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` vector | none | The values. | Real numbers. |
| `w` | `double` or `single` vector | none | The weights. | Same size as `x`. |

- **Result:** `y`, a scalar, and `sign`, -1, 0 or 1. With three outputs, `err` is the third.
- **Errors:** The sizes differ or an input is not valid (invalid input). MATLAB throws `ricemath:special:invalid_input`. With three outputs, `y` is empty and `err.status` holds the code.
- **Example:**

<!-- function example -->
```matlab
[y, sg] = ricemath.special.logsumexp_weighted([1 2], [1 -0.5]);
fprintf('%.12g %d\n', y, sg);
```
```text
-0.024040448764 -1
```

- **Method:** The same Rust core as every other language. The wrapper passes a vector and its length to the C export.

### `bessel_j_fill`

- **In plain words:** Fills a caller-owned slice `out` with J of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:** `y = ricemath.special.bessel_j_fill(x, len)`, or `[y, err] = ricemath.special.bessel_j_fill(x, len)`.
- **Inputs:** real numeric or logical arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` scalar | none | The argument. | A finite real number; see the C limits of the function. |
| `len` | integer scalar | none | The number of orders. | 0 to 16777216. |

- **Result:** `y`, a row vector of `len` values. `y(k)` is the value of order `k - 1`.
- **Errors:** An input is not valid (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code.
- **Example:**

<!-- function example -->
```matlab
y = ricemath.special.bessel_j_fill(2.5, 3);
fprintf('%.12g\n', y(end));
```
```text
0.44605905844
```

- **Method:** The same Rust core as every other language. The wrapper passes a vector and its length to the C export.

### `bessel_y_fill`

- **In plain words:** Fills a caller-owned slice `out` with Y of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:** `y = ricemath.special.bessel_y_fill(x, len)`, or `[y, err] = ricemath.special.bessel_y_fill(x, len)`.
- **Inputs:** real numeric or logical arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` scalar | none | The argument. | A finite real number; see the C limits of the function. |
| `len` | integer scalar | none | The number of orders. | 0 to 16777216. |

- **Result:** `y`, a row vector of `len` values. `y(k)` is the value of order `k - 1`.
- **Errors:** An input is not valid (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code.
- **Example:**

<!-- function example -->
```matlab
y = ricemath.special.bessel_y_fill(2.5, 3);
fprintf('%.12g\n', y(end));
```
```text
-0.381335849242
```

- **Method:** The same Rust core as every other language. The wrapper passes a vector and its length to the C export.

### `bessel_i_fill`

- **In plain words:** Fills a caller-owned slice `out` with I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:** `y = ricemath.special.bessel_i_fill(x, len)`, or `[y, err] = ricemath.special.bessel_i_fill(x, len)`.
- **Inputs:** real numeric or logical arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` scalar | none | The argument. | A finite real number; see the C limits of the function. |
| `len` | integer scalar | none | The number of orders. | 0 to 16777216. |

- **Result:** `y`, a row vector of `len` values. `y(k)` is the value of order `k - 1`.
- **Errors:** An input is not valid (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code.
- **Example:**

<!-- function example -->
```matlab
y = ricemath.special.bessel_i_fill(2.5, 3);
fprintf('%.12g\n', y(end));
```
```text
1.27646614782
```

- **Method:** The same Rust core as every other language. The wrapper passes a vector and its length to the C export.

### `bessel_ie_fill`

- **In plain words:** Fills a caller-owned slice `out` with the scaled I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:** `y = ricemath.special.bessel_ie_fill(x, len)`, or `[y, err] = ricemath.special.bessel_ie_fill(x, len)`.
- **Inputs:** real numeric or logical arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` scalar | none | The argument. | A finite real number; see the C limits of the function. |
| `len` | integer scalar | none | The number of orders. | 0 to 16777216. |

- **Result:** `y`, a row vector of `len` values. `y(k)` is the value of order `k - 1`.
- **Errors:** An input is not valid (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code.
- **Example:**

<!-- function example -->
```matlab
y = ricemath.special.bessel_ie_fill(2.5, 3);
fprintf('%.12g\n', y(end));
```
```text
0.104778721987
```

- **Method:** The same Rust core as every other language. The wrapper passes a vector and its length to the C export.

### `bessel_k_fill`

- **In plain words:** Fills a caller-owned slice `out` with K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:** `y = ricemath.special.bessel_k_fill(x, len)`, or `[y, err] = ricemath.special.bessel_k_fill(x, len)`.
- **Inputs:** real numeric or logical arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` scalar | none | The argument. | A finite real number; see the C limits of the function. |
| `len` | integer scalar | none | The number of orders. | 0 to 16777216. |

- **Result:** `y`, a row vector of `len` values. `y(k)` is the value of order `k - 1`.
- **Errors:** An input is not valid (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code.
- **Example:**

<!-- function example -->
```matlab
y = ricemath.special.bessel_k_fill(2.5, 3);
fprintf('%.12g\n', y(end));
```
```text
0.121460206279
```

- **Method:** The same Rust core as every other language. The wrapper passes a vector and its length to the C export.

### `bessel_ke_fill`

- **In plain words:** Fills a caller-owned slice `out` with the scaled K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

- **Call:** `y = ricemath.special.bessel_ke_fill(x, len)`, or `[y, err] = ricemath.special.bessel_ke_fill(x, len)`.
- **Inputs:** real numeric or logical arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` scalar | none | The argument. | A finite real number; see the C limits of the function. |
| `len` | integer scalar | none | The number of orders. | 0 to 16777216. |

- **Result:** `y`, a row vector of `len` values. `y(k)` is the value of order `k - 1`.
- **Errors:** An input is not valid (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code.
- **Example:**

<!-- function example -->
```matlab
y = ricemath.special.bessel_ke_fill(2.5, 3);
fprintf('%.12g\n', y(end));
```
```text
1.47968822945
```

- **Method:** The same Rust core as every other language. The wrapper passes a vector and its length to the C export.

### `airy_ai_zeros`

- **In plain words:** Fills a slice with the first zeros of `Ai`, from the nearest to 0 downward. All are negative.

- **Call:** `y = ricemath.special.airy_ai_zeros(len)`, or `[y, err] = ricemath.special.airy_ai_zeros(len)`.
- **Inputs:** real numeric or logical arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `len` | integer scalar | none | The number of zeros. | 0 to 16777216. |

- **Result:** `y`, a row vector of `len` values in falling order.
- **Errors:** An input is not valid (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code.
- **Example:**

<!-- function example -->
```matlab
y = ricemath.special.airy_ai_zeros(2);
fprintf('%.12g\n', y(end));
```
```text
-4.08794944413
```

- **Method:** The same Rust core as every other language. The wrapper passes a vector and its length to the C export.

### `airy_aip_zeros`

- **In plain words:** Fills a slice with the first zeros of `Ai'`, from the nearest to 0 downward. All are negative.

- **Call:** `y = ricemath.special.airy_aip_zeros(len)`, or `[y, err] = ricemath.special.airy_aip_zeros(len)`.
- **Inputs:** real numeric or logical arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `len` | integer scalar | none | The number of zeros. | 0 to 16777216. |

- **Result:** `y`, a row vector of `len` values in falling order.
- **Errors:** An input is not valid (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code.
- **Example:**

<!-- function example -->
```matlab
y = ricemath.special.airy_aip_zeros(2);
fprintf('%.12g\n', y(end));
```
```text
-3.24819758218
```

- **Method:** The same Rust core as every other language. The wrapper passes a vector and its length to the C export.

### `airy_bi_zeros`

- **In plain words:** Fills a slice with the first zeros of `Bi`, from the nearest to 0 downward. All are negative.

- **Call:** `y = ricemath.special.airy_bi_zeros(len)`, or `[y, err] = ricemath.special.airy_bi_zeros(len)`.
- **Inputs:** real numeric or logical arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `len` | integer scalar | none | The number of zeros. | 0 to 16777216. |

- **Result:** `y`, a row vector of `len` values in falling order.
- **Errors:** An input is not valid (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code.
- **Example:**

<!-- function example -->
```matlab
y = ricemath.special.airy_bi_zeros(2);
fprintf('%.12g\n', y(end));
```
```text
-3.27109330284
```

- **Method:** The same Rust core as every other language. The wrapper passes a vector and its length to the C export.

### `airy_bip_zeros`

- **In plain words:** Fills a slice with the first zeros of `Bi'`, from the nearest to 0 downward. All are negative.

- **Call:** `y = ricemath.special.airy_bip_zeros(len)`, or `[y, err] = ricemath.special.airy_bip_zeros(len)`.
- **Inputs:** real numeric or logical arrays.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `len` | integer scalar | none | The number of zeros. | 0 to 16777216. |

- **Result:** `y`, a row vector of `len` values in falling order.
- **Errors:** An input is not valid (invalid input). MATLAB throws `ricemath:special:invalid_input`. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code.
- **Example:**

<!-- function example -->
```matlab
y = ricemath.special.airy_bip_zeros(2);
fprintf('%.12g\n', y(end));
```
```text
-4.07315508907
```

- **Method:** The same Rust core as every other language. The wrapper passes a vector and its length to the C export.

### `hyp1f1`

- **In plain words:** Gives Kummer's function M(a, b, x), the sum of the series (a)(a+1)... x^s / ((b)(b+1)... s!).

- **Call:** `y = ricemath.special.hyp1f1(a, b, x)`, or `[y, err] = ricemath.special.hyp1f1(a, b, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | Parameter. | abs(a) at most 50. |
| `b` | `double` or `single` array | none | Parameter. | abs(b) from 1e-3 to 100, not within 1e-9 of 0, -1, -2, ... |
| `x` | `double` or `single` array | none | Argument. | abs(x) at most 700. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of M(a, b, x).
- **Errors:** an input outside the limits gives `ricemath:special:invalid_input`. It gives "not supported" where the series cannot reach the tolerance. With two outputs, `err` holds the error and `y` is empty.
- **Guaranteed region:** Region: |a| <= 50, 1e-3 <= |b| <= 100, |x| <= 700. Relative error 1e-13 except near a zero of M.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.hyp1f1(1, 2, 1));
```
```text
1.71828182846
```

### `hyp1f1_regularized`

- **In plain words:** Gives M(a, b, x) divided by gamma(b). Unlike [hyp1f1](#hyp1f1) it has a finite value also when `b` is 0, -1, -2, ...

- **Call:** `y = ricemath.special.hyp1f1_regularized(a, b, x)`, or `[y, err] = ricemath.special.hyp1f1_regularized(a, b, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | Parameter. | abs(a) at most 50. |
| `b` | `double` or `single` array | none | Parameter. | abs(b) at most 100. |
| `x` | `double` or `single` array | none | Argument. | abs(x) at most 700. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of M(a, b, x) / Gamma(b).
- **Errors:** an input outside the limits gives `ricemath:special:invalid_input`. It gives "not supported" where the series cannot reach the tolerance. With two outputs, `err` holds the error and `y` is empty.
- **Guaranteed region:** Region: |a| <= 50, |b| <= 100, |x| <= 700.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.hyp1f1_regularized(1, 2, 1));
```
```text
1.71828182846
```

### `hyperu`

- **In plain words:** Gives Tricomi's function U(a, b, x), the second solution of Kummer's equation, which decays like x^(-a) for large x.

- **Call:** `y = ricemath.special.hyperu(a, b, x)`, or `[y, err] = ricemath.special.hyperu(a, b, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | Parameter. | abs(a) at most 30. |
| `b` | `double` or `single` array | none | Parameter. | abs(b) at most 30. |
| `x` | `double` or `single` array | none | Argument. | 0 < x <= 700. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of U(a, b, x).
- **Errors:** an input outside the limits gives `ricemath:special:invalid_input`. It gives "not supported" where the series cannot reach the tolerance. With two outputs, `err` holds the error and `y` is empty.
- **Guaranteed region:** Region: |a| <= 30, |b| <= 30, 0 < x <= 700.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.hyperu(1, 2, 1));
```
```text
1
```

### `hyp2f1`

- **In plain words:** Gives the Gauss hypergeometric function `F(a, b; c; x)`.

- **Call:** `y = ricemath.special.hyp2f1(a, b, c, x)`, or `[y, err] = ricemath.special.hyp2f1(a, b, c, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | Parameter. | Finite. |
| `b` | `double` or `single` array | none | Parameter. | Finite. |
| `c` | `double` or `single` array | none | Parameter. | Not within 1e-9 of 0, -1, -2, ... |
| `x` | `double` or `single` array | none | Argument. | Real; the direct series is used. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of 2F1(a, b; c; x).
- **Errors:** an input outside the limits gives `ricemath:special:invalid_input`. It gives "not supported" where the series cannot reach the tolerance. With two outputs, `err` holds the error and `y` is empty.
- **Guaranteed region:** Region: -1 <= x <= 0.9, |a|, |b| <= 30, 1e-3 <= |c| <= 60 (polynomial cases for any x).
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.hyp2f1(1, 1, 2, 0.5));
```
```text
1.38629436112
```

### `hyp2f1_regularized`

- **In plain words:** Gives the regularized Gauss hypergeometric function `F(a, b; c; x) / Gamma(c)`.

- **Call:** `y = ricemath.special.hyp2f1_regularized(a, b, c, x)`, or `[y, err] = ricemath.special.hyp2f1_regularized(a, b, c, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `double` or `single` array | none | Parameter. | Finite. |
| `b` | `double` or `single` array | none | Parameter. | Finite. |
| `c` | `double` or `single` array | none | Parameter. | Finite. |
| `x` | `double` or `single` array | none | Argument. | Real; same region as `hyp2f1`. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of 2F1(a, b; c; x) / Gamma(c).
- **Errors:** an input outside the limits gives `ricemath:special:invalid_input`. It gives "not supported" where the series cannot reach the tolerance. With two outputs, `err` holds the error and `y` is empty.
- **Guaranteed region:** Region: the same as `hyp2f1`.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.hyp2f1_regularized(1, 1, 2, 0.5));
```
```text
1.38629436112
```

### `polylog`

- **In plain words:** Gives the polylogarithm `Li_s(x)` of real order `s` for real `x` up to 1.

- **Call:** `y = ricemath.special.polylog(s, x)`, or `[y, err] = ricemath.special.polylog(s, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` or `single` array | none | Order. | Real. |
| `x` | `double` or `single` array | none | Argument. | At most 1. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of Li_s(x).
- **Errors:** an input outside the limits gives `ricemath:special:invalid_input`. With two outputs, `err` holds the error and `y` is empty.
- **Guaranteed region:** Region: x <= 1.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.polylog(2, 0.5));
```
```text
0.582240526465
```

### `fermi_dirac`

- **In plain words:** Gives the Fermi-Dirac integral `F_s(x)` of order `s`: the integral of `t^s / (e^(t-x) + 1)` from 0 to infinity, divided by `Gamma(s+1)`.

- **Call:** `y = ricemath.special.fermi_dirac(s, x)`, or `[y, err] = ricemath.special.fermi_dirac(s, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` or `single` array | none | Order. | Above -1. |
| `x` | `double` or `single` array | none | Argument. | Real. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of F_s(x).
- **Errors:** an input outside the limits gives `ricemath:special:invalid_input`. With two outputs, `err` holds the error and `y` is empty.
- **Guaranteed region:** Region: s > -1.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.fermi_dirac(1, 0));
```
```text
0.822467033424
```

### `fermi_dirac_minus_half`

- **In plain words:** Gives the Fermi-Dirac integral of order -1/2, with the factor `1/Gamma(1/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

- **Call:** `y = ricemath.special.fermi_dirac_minus_half(x)`, or `[y, err] = ricemath.special.fermi_dirac_minus_half(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | Argument. | Real. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of F_{-1/2}(x).
- **Errors:** an input outside the limits gives `ricemath:special:invalid_input`. With two outputs, `err` holds the error and `y` is empty.
- **Guaranteed region:** Region: any real x.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.fermi_dirac_minus_half(0));
```
```text
0.604898643422
```

### `fermi_dirac_half`

- **In plain words:** Gives the Fermi-Dirac integral of order 1/2, with the factor `1/Gamma(3/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

- **Call:** `y = ricemath.special.fermi_dirac_half(x)`, or `[y, err] = ricemath.special.fermi_dirac_half(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | Argument. | Real. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of F_{1/2}(x).
- **Errors:** an input outside the limits gives `ricemath:special:invalid_input`. With two outputs, `err` holds the error and `y` is empty.
- **Guaranteed region:** Region: any real x.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.fermi_dirac_half(0));
```
```text
0.765147024625
```

### `fermi_dirac_three_halves`

- **In plain words:** Gives the Fermi-Dirac integral of order 3/2, with the factor `1/Gamma(5/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

- **Call:** `y = ricemath.special.fermi_dirac_three_halves(x)`, or `[y, err] = ricemath.special.fermi_dirac_three_halves(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | Argument. | Real. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of F_{3/2}(x).
- **Errors:** an input outside the limits gives `ricemath:special:invalid_input`. With two outputs, `err` holds the error and `y` is empty.
- **Guaranteed region:** Region: any real x.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.fermi_dirac_three_halves(0));
```
```text
0.867199889012
```

### `bose_einstein`

- **In plain words:** Gives the Bose-Einstein integral `G_s(x)` of order `s`: the integral of `t^s / (e^(t-x) - 1)` from 0 to infinity, divided by `Gamma(s+1)`.

- **Call:** `y = ricemath.special.bose_einstein(s, x)`, or `[y, err] = ricemath.special.bose_einstein(s, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `double` or `single` array | none | Order. | Real. |
| `x` | `double` or `single` array | none | Argument. | Below 0; x = 0 only for s > 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). No unit. The value of G_s(x).
- **Errors:** an input outside the limits gives `ricemath:special:invalid_input`. With two outputs, `err` holds the error and `y` is empty.
- **Guaranteed region:** Region: x < 0, or x = 0 with s > 0.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bose_einstein(2, 0));
```
```text
1.20205690316
```


<!-- distribution functions -->

### Distribution functions

These functions give the tail and quantile of a named distribution. The plain call comes first in each section. Each has a `single` form with the same name.

### `chi2_cdf`

- **In plain words:** Chance that a chi-square value with `k` degrees of freedom is at most `x`.

- **Call:** `y = ricemath.special.chi2_cdf(x, k)`, or `[y, err] = ricemath.special.chi2_cdf(x, k)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none, except as the line above says | Argument `x`. | As the line above says. |
| `k` | `double` or `single` array | none, except as the line above says | Argument `k`. | As the line above says. |

- **Limits:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, no unit, finite and greater than 0.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.chi2_cdf(2.0, 2.0));
```
```text
0.632120558829
```

### `chi2_sf`

- **In plain words:** Chance that a chi-square value is above `x`: the p-value of a chi-square test.

- **Call:** `y = ricemath.special.chi2_sf(x, k)`, or `[y, err] = ricemath.special.chi2_sf(x, k)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none, except as the line above says | Argument `x`. | As the line above says. |
| `k` | `double` or `single` array | none, except as the line above says | Argument `k`. | As the line above says. |

- **Limits:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, finite and greater than 0.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.chi2_sf(100.0, 3.0));
```
```text
1.55415943139e-21
```

### `chi_square_quantile`

- **In plain words:** The `x` where the chi-square chance of at most `x` is `p`.

- **Call:** `y = ricemath.special.chi_square_quantile(p, k)`, or `[y, err] = ricemath.special.chi_square_quantile(p, k)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `single` array | none, except as the line above says | Argument `p`. | As the line above says. |
| `k` | `double` or `single` array | none, except as the line above says | Argument `k`. | As the line above says. |

- **Limits:** `p`: chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.chi_square_quantile(0.95, 9.0));
```
```text
16.9189776046
```

### `chi_square_quantile_upper`

- **In plain words:** The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value.

- **Call:** `y = ricemath.special.chi_square_quantile_upper(q, k)`, or `[y, err] = ricemath.special.chi_square_quantile_upper(q, k)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` or `single` array | none, except as the line above says | Argument `q`. | As the line above says. |
| `k` | `double` or `single` array | none, except as the line above says | Argument `k`. | As the line above says. |

- **Limits:** `q`: upper-tail chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.chi_square_quantile_upper(0.05, 9.0));
```
```text
16.9189776046
```

### `poisson_cdf`

- **In plain words:** Chance of at most `k` events when `mean` events are expected.

- **Call:** `y = ricemath.special.poisson_cdf(k, mean)`, or `[y, err] = ricemath.special.poisson_cdf(k, mean)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `single` array | none, except as the line above says | Argument `k`. | As the line above says. |
| `mean` | `double` or `single` array | none, except as the line above says | Argument `mean`. | As the line above says. |

- **Limits:** `k`: whole number of events, 0 or more. `mean`: expected count, finite and at least 0.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.poisson_cdf(3.0, 2.5));
```
```text
0.757576133133
```

### `poisson_sf`

- **In plain words:** Chance of more than `k` events when `mean` events are expected.

- **Call:** `y = ricemath.special.poisson_sf(k, mean)`, or `[y, err] = ricemath.special.poisson_sf(k, mean)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `single` array | none, except as the line above says | Argument `k`. | As the line above says. |
| `mean` | `double` or `single` array | none, except as the line above says | Argument `mean`. | As the line above says. |

- **Limits:** As `poisson_cdf`.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.poisson_sf(3.0, 2.5));
```
```text
0.242423866867
```

### `student_t_sf`

- **In plain words:** Chance that a Student t value is above `t`.

- **Call:** `y = ricemath.special.student_t_sf(t, df)`, or `[y, err] = ricemath.special.student_t_sf(t, df)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `double` or `single` array | none, except as the line above says | Argument `t`. | As the line above says. |
| `df` | `double` or `single` array | none, except as the line above says | Argument `df`. | As the line above says. |

- **Limits:** `t`: finite, no unit. `df`: degrees of freedom, finite and greater than 0.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.student_t_sf(0.0, 5.0));
```
```text
0.5
```

### `student_t_ppf`

- **In plain words:** The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text).

- **Call:** `y = ricemath.special.student_t_ppf(p, df)`, or `[y, err] = ricemath.special.student_t_ppf(p, df)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `single` array | none, except as the line above says | Argument `p`. | As the line above says. |
| `df` | `double` or `single` array | none, except as the line above says | Argument `df`. | As the line above says. |

- **Limits:** `p`: chance, greater than 0 and less than 1. `df`: finite and greater than 0.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.student_t_ppf(0.975, 326.0));
```
```text
1.96726752226
```

### `student_t_two_sided_quantile`

- **In plain words:** Critical value of a two-sided Student t interval.

- **Call:** `y = ricemath.special.student_t_two_sided_quantile(confidence, df)`, or `[y, err] = ricemath.special.student_t_two_sided_quantile(confidence, df)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `confidence` | `double` or `single` array | none, except as the line above says | Argument `confidence`. | As the line above says. |
| `df` | `double` or `single` array | none, except as the line above says | Argument `df`. | As the line above says. |

- **Limits:** `confidence`: from 0 to 1. `df`: finite and greater than 0.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.student_t_two_sided_quantile(0.95, 326.0));
```
```text
1.96726752226
```

### `gamma_dist_cdf`

- **In plain words:** Chance that a gamma value is at most `x`.

- **Call:** `y = ricemath.special.gamma_dist_cdf(x, shape, scale)`, or `[y, err] = ricemath.special.gamma_dist_cdf(x, shape, scale)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none, except as the line above says | Argument `x`. | As the line above says. |
| `shape` | `double` or `single` array | none, except as the line above says | Argument `shape`. | As the line above says. |
| `scale` | `double` or `single` array | none, except as the line above says | Argument `scale`. | As the line above says. |

- **Limits:** `x`: value in the unit of `scale`, finite and at least 0. `shape` and `scale`: finite and greater than 0.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_dist_cdf(4.0, 2.0, 3.0));
```
```text
0.384940011063
```

### `gamma_dist_sf`

- **In plain words:** Chance that a gamma value is above `x`.

- **Call:** `y = ricemath.special.gamma_dist_sf(x, shape, scale)`, or `[y, err] = ricemath.special.gamma_dist_sf(x, shape, scale)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none, except as the line above says | Argument `x`. | As the line above says. |
| `shape` | `double` or `single` array | none, except as the line above says | Argument `shape`. | As the line above says. |
| `scale` | `double` or `single` array | none, except as the line above says | Argument `scale`. | As the line above says. |

- **Limits:** As `gamma_dist_cdf`.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_dist_sf(4.0, 2.0, 3.0));
```
```text
0.615059988937
```

### `gamma_dist_quantile`

- **In plain words:** The `x` where the gamma chance of at most `x` is `p`.

- **Call:** `y = ricemath.special.gamma_dist_quantile(p, shape, scale)`, or `[y, err] = ricemath.special.gamma_dist_quantile(p, shape, scale)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `single` array | none, except as the line above says | Argument `p`. | As the line above says. |
| `shape` | `double` or `single` array | none, except as the line above says | Argument `shape`. | As the line above says. |
| `scale` | `double` or `single` array | none, except as the line above says | Argument `scale`. | As the line above says. |

- **Limits:** `p`: chance from 0 to 1. `shape` and `scale`: finite and greater than 0; the result has the unit of `scale`.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.gamma_dist_quantile(0.3849400110633042, 2.0, 3.0));
```
```text
4
```

### `f_quantile`

- **In plain words:** The `x` where the F chance of at most `x` is `p`.

- **Call:** `y = ricemath.special.f_quantile(p, d1, d2)`, or `[y, err] = ricemath.special.f_quantile(p, d1, d2)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `single` array | none, except as the line above says | Argument `p`. | As the line above says. |
| `d1` | `double` or `single` array | none, except as the line above says | Argument `d1`. | As the line above says. |
| `d2` | `double` or `single` array | none, except as the line above says | Argument `d2`. | As the line above says. |

- **Limits:** `p`: from 0 to 1. `d1`, `d2`: degrees of freedom, finite and greater than 0.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.f_quantile(0.95, 2.0, 12.0));
```
```text
3.88529383465
```

### `f_quantile_upper`

- **In plain words:** The `x` where the F chance of more than `x` is `q` (an F critical value).

- **Call:** `y = ricemath.special.f_quantile_upper(q, d1, d2)`, or `[y, err] = ricemath.special.f_quantile_upper(q, d1, d2)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `double` or `single` array | none, except as the line above says | Argument `q`. | As the line above says. |
| `d1` | `double` or `single` array | none, except as the line above says | Argument `d1`. | As the line above says. |
| `d2` | `double` or `single` array | none, except as the line above says | Argument `d2`. | As the line above says. |

- **Limits:** `q`: from 0 to 1. `d1`, `d2`: finite and greater than 0.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.f_quantile_upper(0.05, 2.0, 12.0));
```
```text
3.88529383465
```

### `binomial_sf`

- **In plain words:** Chance of more than `k` successes in `n` trials.

- **Call:** `y = ricemath.special.binomial_sf(k, n, p)`, or `[y, err] = ricemath.special.binomial_sf(k, n, p)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `single` array | none, except as the line above says | Argument `k`. | As the line above says. |
| `n` | `double` or `single` array | none, except as the line above says | Argument `n`. | As the line above says. |
| `p` | `double` or `single` array | none, except as the line above says | Argument `p`. | As the line above says. |

- **Limits:** `k`, `n`: whole numbers, `n` at least 0. `p`: success chance from 0 to 1.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.binomial_sf(7.0, 10.0, 0.5));
```
```text
0.0546875
```

### `neg_binomial_cdf`

- **In plain words:** Chance of at most `k` failures before the `r`-th success.

- **Call:** `y = ricemath.special.neg_binomial_cdf(k, r, p)`, or `[y, err] = ricemath.special.neg_binomial_cdf(k, r, p)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `single` array | none, except as the line above says | Argument `k`. | As the line above says. |
| `r` | `double` or `single` array | none, except as the line above says | Argument `r`. | As the line above says. |
| `p` | `double` or `single` array | none, except as the line above says | Argument `p`. | As the line above says. |

- **Limits:** `k`: whole number, 0 or more. `r`: finite and greater than 0. `p`: success chance from 0 to 1.
- **Result:** A real number; for a chance, from 0 to 1.
- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
- **Example:**

<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.neg_binomial_cdf(2.0, 3.0, 0.5));
```
```text
0.5
```

### Spreadsheet names

This table maps spreadsheet names to the functions of this library, with the argument order of each. Call the function that the table names. The page does not claim equal results.

| Spreadsheet name | Call | Notes |
|---|---|---|
| `CHISQ.DIST(x, k, TRUE)` | `ricemath.special.chi2_cdf(x, k)` | |
| `CHISQ.DIST.RT(x, k)` | `ricemath.special.chi2_sf(x, k)` | |
| `CHISQ.INV(p, k)` | `ricemath.special.chi_square_quantile(p, k)` | |
| `CHISQ.INV.RT(q, k)` | `ricemath.special.chi_square_quantile_upper(q, k)` | |
| `T.DIST(t, df, TRUE)` | `ricemath.special.student_t_cdf(df, t)` | The argument order differs. |
| `T.DIST.2T(t, df)` | `2 * ricemath.special.student_t_sf(t, df)` | For `t` at least 0. |
| `T.INV(p, df)` | `ricemath.special.student_t_ppf(p, df)` | |
| `T.INV.2T(a, df)` | `ricemath.special.student_t_two_sided_quantile(1 - a, df)` | |
| `F.DIST(x, d1, d2, TRUE)` | `ricemath.special.f_cdf(d1, d2, x)` | The argument order differs. |
| `F.DIST.RT(x, d1, d2)` | `ricemath.special.f_sf(d1, d2, x)` | The argument order differs. |
| `F.INV(p, d1, d2)` | `ricemath.special.f_quantile(p, d1, d2)` | |
| `F.INV.RT(q, d1, d2)` | `ricemath.special.f_quantile_upper(q, d1, d2)` | |
| `GAMMA.DIST(x, shape, scale, TRUE)` | `ricemath.special.gamma_dist_cdf(x, shape, scale)` | |
| `GAMMA.INV(p, shape, scale)` | `ricemath.special.gamma_dist_quantile(p, shape, scale)` | |
| `POISSON.DIST(k, mean, TRUE)` | `ricemath.special.poisson_cdf(k, mean)` | |
| `BETA.DIST(x, a, b, TRUE)` | `ricemath.special.beta_inc(a, b, x)` | The argument order differs. |
| `BETA.INV(p, a, b)` | `ricemath.special.beta_inc_inv(a, b, p)` | The argument order differs. |
| `BINOM.DIST(k, n, p, TRUE)` | `ricemath.special.binomial_cdf(k, n, p)` | |
| `NEGBINOM.DIST(k, r, p, TRUE)` | `ricemath.special.neg_binomial_cdf(k, r, p)` | |


## Measured inputs

Pass a scalar struct with fields `value` and `std_dev` in place of a number. The result is a struct with `value`, `std_dev` and `gradient`. A plain numeric call is unchanged.

These newer functions accept that struct: `sin_integral`, `cos_integral`, `sinh_integral`, `cosh_integral`, `fresnel_c`, `fresnel_s`, `expint_ein`, `expint_ei`, `expint_ei_scaled`, `log_integral`, `log_integral_offset`, `expit`, `logit`, `exprel`, `log1pexp`, `sinc`, `xlogy`, `polylog`, `fermi_dirac`, `bose_einstein`, `bessel_j_nu`, `bessel_y_nu`, `bessel_i_nu`, `bessel_k_nu`, `bessel_i_nu_scaled`, `bessel_k_nu_scaled`, `hyp1f1`, `hyperu`, `lambert_w0`, `lambert_wm1`, `wright_omega` and `voigt_profile`. For the six real-order Bessel functions and for `hyp1f1` and `hyperu`, every argument except `x` must have `std_dev` 0. The pairs `fresnel`, `sin_cos_integral`, `bessel_jy_nu` and `bessel_ik_nu`, and the zero functions, stay plain.

## Errors

Every numerical function supports `y = ricemath.special.f(...)` and
`[y, err] = ricemath.special.f(...)`. On success `err` is empty. A C error throws in the
one-output form; in the two-output form `y` is empty and `err` has these fields:

| Field | Meaning |
|---|---|
| `status` | Full C return code, including argument position when present. |
| `kind_name` | C kind name, such as `invalid_input`, `no_value`, or `no_convergence`. |
| `field` | Core argument name, empty if unnamed. |
| `reason` | Core explanation. |
| `message` | Formatted text also used by the thrown error. |

Thrown identifiers are `ricemath:special:invalid_input`, `ricemath:special:no_value`,
`ricemath:special:no_convergence`, `ricemath:special:null_pointer`, `ricemath:special:panic`,
and `ricemath:special:unknown_error`. Shape/type/arity errors use `ricemath:special:usage`.
Wrapper usage errors and invalid unsigned integer conversions throw even with two outputs.
For arrays, the first C error discards the entire result; no partial result is returned.

## Number types

All arguments and results are dimensionless. Calls operate element by element on real numeric
or logical arrays. Scalars broadcast; all other sizes must agree. Sparse inputs become full.
The result `y` has the input shape. It is double by default; if any argument is single, real
arguments are rounded to single, computation uses the C `_f32` export, and `y` is single.
Integer orders `n` for `polygamma` and `expint_en` remain unsigned 32-bit integers.
Their inputs must be whole values in `[0, 4294967295]`, with the smaller core limits still applying.
Finite inputs, domains and endpoints follow the [C API](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md#functions).

Octave and MATLAB differ in these points: the Octave route installs a binary package with `pkg install -local`; MATLAB uses the namespace folders with `addpath`. The behaviour of the functions is the same, because both use one MEX gateway source.

## Accuracy

The MATLAB and Octave results have the same bits as the Rust results, in `double` and in `single`, for every checked input. This shows equality at those inputs. It is not a proof of accuracy over the whole domain. The [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json) gives the largest error of each function against high-precision references. See also the [accuracy section](https://github.com/ricemath/ricemath-special/blob/main/README.md#accuracy-and-validation).

## Release notes

Newest first.

- **Unreleased:** this page has a plain section for each function. The MATLAB and Octave binding is in the repository only, not in a registry.
- The C library that the gateway calls has every function in `double` and `single`, with error details.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.md).

## Help

To report a problem or ask a question, open an issue at [the issues page](https://github.com/ricemath/ricemath-special/issues).


## Technical notes

These notes are for maintainers.

### `cos_integral`

- **In plain words:** Gives the cosine integral Ci(x) for positive `x`. Use it in signal processing and in the study of oscillating integrals.

- **Call:** `y = ricemath.special.cos_integral(x)`, or `[y, err] = ricemath.special.cos_integral(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit | a real number, no unit. It must be finite and greater than 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). Ci(x), which goes to 0 for large `x` and is 0 near 0.6165. Near a zero the error is absolute, below 2e-16.
- **Errors:** `x` is not finite, or it is 0 or negative (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.cos_integral(1.5));
```
```text
0.470356317195
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `cos_integral_cin`

- **In plain words:** Gives the entire cosine integral Cin(x), the integral of (1 - cos t)/t from 0 to x. It is defined for all `x`, also at 0 and below.

- **Call:** `y = ricemath.special.cos_integral_cin(x)`, or `[y, err] = ricemath.special.cos_integral_cin(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit | a real number, no unit. It must be finite. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). Cin(x). It is even, and Cin(x) = ln|x| + gamma - Ci(|x|).
- **Errors:** `x` is not finite (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.cos_integral_cin(1.5));
```
```text
0.512324455814
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `cosh_integral`

- **In plain words:** Gives the hyperbolic cosine integral Chi(x) for positive `x`.

- **Call:** `y = ricemath.special.cosh_integral(x)`, or `[y, err] = ricemath.special.cosh_integral(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit | a real number, no unit. It must be finite and greater than 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). Chi(x) = gamma + ln x + the integral of (cosh t - 1)/t from 0 to x. It is 0 near 0.5238, where the error is absolute, below 2e-16.
- **Errors:** `x` is not finite, or it is 0 or negative (invalid input), or the result is above the largest finite number (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.cosh_integral(1.5));
```
```text
1.60063293336
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `expint_ei`

- **In plain words:** Gives the exponential integral `Ei(x)` for a real `x`. For negative `x` it is minus the function `E1` of `-x`.

- **Call:** `y = ricemath.special.expint_ei(x)`, or `[y, err] = ricemath.special.expint_ei(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit, finite | a real number, no unit, finite. `x = 0` gives minus infinity. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). The value `Ei(x)`, no unit. It is 0 at `x = 0.3725074107813666`.
- **Errors:** `x` is not finite (invalid input). `x` is above about 709.7 and the result does not fit in the type (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.expint_ei(1.5));
```
```text
3.30128544913
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `expint_ei_scaled`

- **In plain words:** Gives `e^-x Ei(x)`. Use it for large `x`, where `Ei(x)` itself does not fit in the type.

- **Call:** `y = ricemath.special.expint_ei_scaled(x)`, or `[y, err] = ricemath.special.expint_ei_scaled(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit, finite | a real number, no unit, finite. `x = 0` gives minus infinity. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). The value `e^-x Ei(x)`, no unit. For large `|x|` it is close to `1/x`.
- **Errors:** `x` is not finite (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.expint_ei_scaled(1.5));
```
```text
0.73661635096
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `expint_ein`

- **In plain words:** Gives the entire function `Ein(x)`, the integral of `(1 - e^-t) / t` from 0 to `x`, for every real `x`.

- **Call:** `y = ricemath.special.expint_ein(x)`, or `[y, err] = ricemath.special.expint_ein(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit, finite | a real number, no unit, finite. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). The value `Ein(x)`, no unit. `Ein(0)` is 0.
- **Errors:** `x` is not finite (invalid input). `x` is below about -710 and the result does not fit in the type (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.expint_ein(1.5));
```
```text
1.08270035542
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `fresnel_c`

- **In plain words:** Gives the Fresnel cosine integral C(x), the integral of cos(pi t squared / 2) from 0 to x. Use it for diffraction, antenna work and transition curves (clothoids) of roads and rails.

- **Call:** `y = ricemath.special.fresnel_c(x)`, or `[y, err] = ricemath.special.fresnel_c(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit | a real number, no unit. It must be finite. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). It is odd, and it goes to 1/2 for large `x`.
- **Errors:** `x` is not finite (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.fresnel_c(1.5));
```
```text
0.44526117604
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `fresnel_f`

- **In plain words:** Gives the Fresnel auxiliary function f(x). It is smooth, and `fresnel_c` and `fresnel_s` for large `x` are made from it.

- **Call:** `y = ricemath.special.fresnel_f(x)`, or `[y, err] = ricemath.special.fresnel_f(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit | a real number, no unit. It must be finite and 0 or more. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). f(x) for `x` of 0 or more. `f(0)` is 1/2, and `f(x)` goes to 1/(pi x) for large `x`.
- **Errors:** `x` is negative or not finite (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.fresnel_f(1.5));
```
```text
0.203418431226
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `fresnel_g`

- **In plain words:** Gives the Fresnel auxiliary function g(x), the companion of `fresnel_f`.

- **Call:** `y = ricemath.special.fresnel_g(x)`, or `[y, err] = ricemath.special.fresnel_g(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit | a real number, no unit. It must be finite and 0 or more. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). g(x) for `x` of 0 or more. `g(0)` is 1/2, and `g(x)` goes to 1/(pi squared x cubed) for large `x`.
- **Errors:** `x` is negative or not finite (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.fresnel_g(1.5));
```
```text
0.0250097969428
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `fresnel_s`

- **In plain words:** Gives the Fresnel sine integral S(x), the integral of sin(pi t squared / 2) from 0 to x. Use it with `fresnel_c` for diffraction and clothoid curves.

- **Call:** `y = ricemath.special.fresnel_s(x)`, or `[y, err] = ricemath.special.fresnel_s(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit | a real number, no unit. It must be finite. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). It is odd, and it goes to 1/2 for large `x`.
- **Errors:** `x` is not finite (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.fresnel_s(1.5));
```
```text
0.697504960082
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `log_integral`

- **In plain words:** Gives the logarithmic integral `li(x)`, the integral of `1 / ln t` from 0 to `x`. It estimates the number of primes up to `x`.

- **Call:** `y = ricemath.special.log_integral(x)`, or `[y, err] = ricemath.special.log_integral(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit, finite, at least 0 | a real number, no unit, finite, at least 0. `x = 1` gives minus infinity. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). The value `li(x) = Ei(ln x)`, no unit. `li(0)` is 0. The zero of `li` is at `1.4513692348833811`.
- **Errors:** `x` is not finite or is negative (invalid input). The result does not fit in the type (no value). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.log_integral(1.5));
```
```text
0.125064986315
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `log_integral_offset`

- **In plain words:** Gives `li(x) - li(2)` for `x` of at least 2. Use it as the estimate of the number of primes up to `x`.

- **Call:** `y = ricemath.special.log_integral_offset(x)`, or `[y, err] = ricemath.special.log_integral_offset(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit, finite, at least 2 | a real number, no unit, finite, at least 2. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). The value of the integral of `1 / ln t` from 2 to `x`, no unit. `x = 2` gives 0.
- **Errors:** `x` is below 2 or not finite (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.log_integral_offset(2.5));
```
```text
0.622130887389
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `riemann_siegel_theta`

- **In plain words:** Gives the phase `theta(t)` that turns `zeta(1/2 + i t)` into a real number.

- **Call:** `y = ricemath.special.riemann_siegel_theta(t)`, or `[y, err] = ricemath.special.riemann_siegel_theta(t)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `double` or `single` array | none | height on the critical line, no unit, `abs(t) <= 1000000` | height on the critical line, no unit, `abs(t) <= 1000000` |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). `theta(t)` in radians. It is odd in `t`.
- **Errors:** `t` is not finite or `|t| > 10^6` (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.riemann_siegel_theta(20));
```
```text
1.18689480844
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `hardy_z`

- **In plain words:** Gives the real function `Z(t) = exp(i theta(t)) zeta(1/2 + i t)`, which is zero where zeta has a zero on the critical line.

- **Call:** `y = ricemath.special.hardy_z(t)`, or `[y, err] = ricemath.special.hardy_z(t)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `double` or `single` array | none | height on the critical line, no unit, `abs(t) <= 1000000` | height on the critical line, no unit, `abs(t) <= 1000000` |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). `Z(t)`, no unit. It is real and even.
- **Errors:** `t` is not finite or `|t| > 10^6` (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.hardy_z(10));
```
```text
-1.54919454618
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `gram_point`

- **In plain words:** Gives the Gram point `g_n`, where `theta(t) = n pi`.

- **Call:** `y = ricemath.special.gram_point(n)`, or `[y, err] = ricemath.special.gram_point(n)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` array | none | the index, no unit, `-1 <= n <= 10001` | the index, no unit, `-1 <= n <= 10001` |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). The height `g_n`, no unit. `g_0` is 17.8456.
- **Errors:** `n` is outside the range (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.gram_point(0));
```
```text
17.8455995404
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `zeta_zero`

- **In plain words:** Gives the height `t` of the `n`-th zero of zeta on the line `Re s = 1/2`.

- **Call:** `y = ricemath.special.zeta_zero(n)`, or `[y, err] = ricemath.special.zeta_zero(n)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` array | none | the number of the zero, no unit, `1 <= n <= 10000` | the number of the zero, no unit, `1 <= n <= 10000` |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). The height `t` of the zero `1/2 + i t`. `zeta_zero(1)` is 14.134725141734694.
- **Errors:** `n` is 0 or above 10000 (invalid input), or the count of sign changes of `Z` in the Gram block does not agree with `n` (no convergence). It never returns a wrong index. MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.zeta_zero(1));
```
```text
14.1347251417
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `stieltjes_gamma`

- **In plain words:** Gives the Stieltjes constant `gamma_k`, a coefficient of the series of zeta at its pole `s = 1`.

- **Call:** `y = ricemath.special.stieltjes_gamma(k)`, or `[y, err] = ricemath.special.stieltjes_gamma(k)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `double` or `single` array | none | the index, no unit, `0 <= k <= 20` | the index, no unit, `0 <= k <= 20` |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). `gamma_k`, no unit. `gamma_0` is 0.5772156649015329.
- **Errors:** `k > 20` (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.stieltjes_gamma(1));
```
```text
-0.0728158454837
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `sin_integral`

- **In plain words:** Gives the sine integral Si(x), the integral of sin(t)/t from 0 to x. Use it in signal processing (the Gibbs effect) and in diffraction.

- **Call:** `y = ricemath.special.sin_integral(x)`, or `[y, err] = ricemath.special.sin_integral(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit | a real number, no unit. It must be finite. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). Si(x). It is odd, and it goes to pi/2 for large `x`.
- **Errors:** `x` is not finite (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.sin_integral(1.5));
```
```text
1.32468353117
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `sin_integral_si`

- **In plain words:** Gives si(x), which is Si(x) minus pi/2, without the loss of digits that the subtraction has for large `x`.

- **Call:** `y = ricemath.special.sin_integral_si(x)`, or `[y, err] = ricemath.special.sin_integral_si(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit | a real number, no unit. It must be finite. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). si(x) = Si(x) - pi/2. For negative `x`, si(-x) = -si(x) - pi.
- **Errors:** `x` is not finite (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.sin_integral_si(1.5));
```
```text
-0.246112795623
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `sinh_integral`

- **In plain words:** Gives the hyperbolic sine integral Shi(x), the integral of sinh(t)/t from 0 to x.

- **Call:** `y = ricemath.special.sinh_integral(x)`, or `[y, err] = ricemath.special.sinh_integral(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit | a real number, no unit. It must be finite. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). Shi(x). It is odd, and it grows like exp(x)/(2x).
- **Errors:** `x` is not finite (invalid input), or the result is above the largest finite number (no value, for `|x|` above about 713). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.sinh_integral(1.5));
```
```text
1.70065251577
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `trig_integral_f`

- **In plain words:** Gives the auxiliary function f(x) = Ci(x) sin x - si(x) cos x for positive `x`. It is smooth, and it is the base of the large-`x` values of Si and Ci.

- **Call:** `y = ricemath.special.trig_integral_f(x)`, or `[y, err] = ricemath.special.trig_integral_f(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit | a real number, no unit. It must be finite and greater than 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). f(x), which goes to 1/x for large `x`.
- **Errors:** `x` is not finite, or it is 0 or negative (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.trig_integral_f(1.5));
```
```text
0.486587398777
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `trig_integral_g`

- **In plain words:** Gives the auxiliary function g(x) = -Ci(x) cos x - si(x) sin x for positive `x`, the companion of `trig_integral_f`.

- **Call:** `y = ricemath.special.trig_integral_g(x)`, or `[y, err] = ricemath.special.trig_integral_g(x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | none | a real number, no unit | a real number, no unit. It must be finite and greater than 0. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). g(x), which goes to 1/x squared for large `x`.
- **Errors:** `x` is not finite, or it is 0 or negative (invalid input). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.trig_integral_g(1.5));
```
```text
0.212224590108
```

- **Method:** It uses the standard definition of this function, calculated by the same Rust core for every language.

### `bessel_j_nu`

- **In plain words:** Gives the Bessel function J of real order `nu`. Use it for heat conduction in wedges and Airy-type solutions.

- **Call:** `y = ricemath.special.bessel_j_nu(nu, x)`, or `[y, err] = ricemath.special.bessel_j_nu(nu, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | `double` or `single` array | none | the order, a real number, no unit, `abs(nu) <= 200` | the order, a real number, no unit, `abs(nu) <= 200`. |
| `x` | `double` or `single` array | none | a real number, no unit, from 0 to 100000 | a real number, no unit, from 0 to 100000. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). J_nu(x). At `x = 0`: 1 for `nu = 0`, 0 for `nu > 0`.
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported". MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_j_nu(0.5, 1.5));
```
```text
0.649838074754
```

### `bessel_y_nu`

- **In plain words:** Gives the Bessel function Y of real order `nu`; it gives `-infinity` at `x = 0` for `nu >= 0`.

- **Call:** `y = ricemath.special.bessel_y_nu(nu, x)`, or `[y, err] = ricemath.special.bessel_y_nu(nu, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | `double` or `single` array | none | the order, a real number, no unit, `abs(nu) <= 200` | the order, a real number, no unit, `abs(nu) <= 200`. |
| `x` | `double` or `single` array | none | a real number, no unit, from 0 to 100000 | a real number, no unit, from 0 to 100000. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). Y_nu(x).
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported". The result outside the range of `f64` (small `x`, large `nu`) is an error, as for `bessel_yn`. MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_y_nu(0.5, 1.5));
```
```text
-0.0460831658931
```

### `bessel_i_nu`

- **In plain words:** Gives the modified Bessel function I of real order `nu`. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** `y = ricemath.special.bessel_i_nu(nu, x)`, or `[y, err] = ricemath.special.bessel_i_nu(nu, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | `double` or `single` array | none | the order, a real number, no unit, `abs(nu) <= 200` | the order, a real number, no unit, `abs(nu) <= 200`. |
| `x` | `double` or `single` array | none | a real number, no unit, from 0 to 100000 | a real number, no unit, from 0 to 100000. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). I_nu(x); for the pair, a tuple of two numbers.
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_i_nu(0.5, 1.5));
```
```text
1.3871617204
```

### `bessel_k_nu`

- **In plain words:** Gives the modified Bessel function K of real order `nu`; it gives `+infinity` at `x = 0`. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** `y = ricemath.special.bessel_k_nu(nu, x)`, or `[y, err] = ricemath.special.bessel_k_nu(nu, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | `double` or `single` array | none | the order, a real number, no unit, `abs(nu) <= 200` | the order, a real number, no unit, `abs(nu) <= 200`. |
| `x` | `double` or `single` array | none | a real number, no unit, from 0 to 100000 | a real number, no unit, from 0 to 100000. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). K_nu(x); for the pair, a tuple of two numbers.
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_k_nu(0.5, 1.5));
```
```text
0.228335052228
```

### `bessel_i_nu_scaled`

- **In plain words:** Gives `exp(-x)` times [bessel_i_nu](#bessel_i_nu); it does not overflow for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** `y = ricemath.special.bessel_i_nu_scaled(nu, x)`, or `[y, err] = ricemath.special.bessel_i_nu_scaled(nu, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | `double` or `single` array | none | the order, a real number, no unit, `abs(nu) <= 200` | the order, a real number, no unit, `abs(nu) <= 200`. |
| `x` | `double` or `single` array | none | a real number, no unit, from 0 to 100000 | a real number, no unit, from 0 to 100000. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). exp(-x) I_nu(x); for the pair, a tuple of two numbers.
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_i_nu_scaled(0.5, 1.5));
```
```text
0.309517616825
```

### `bessel_k_nu_scaled`

- **In plain words:** Gives `exp(x)` times [bessel_k_nu](#bessel_k_nu); it does not fall to 0 for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

- **Call:** `y = ricemath.special.bessel_k_nu_scaled(nu, x)`, or `[y, err] = ricemath.special.bessel_k_nu_scaled(nu, x)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `nu` | `double` or `single` array | none | the order, a real number, no unit, `abs(nu) <= 200` | the order, a real number, no unit, `abs(nu) <= 200`. |
| `x` | `double` or `single` array | none | a real number, no unit, from 0 to 100000 | a real number, no unit, from 0 to 100000. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). exp(x) K_nu(x); for the pair, a tuple of two numbers.
- **Errors:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_k_nu_scaled(0.5, 1.5));
```
```text
1.02332670795
```

### `bessel_j_zero`

- **In plain words:** Gives the k-th positive zero of the Bessel function J of order `n`. Use it for the vibration modes of a round membrane.

- **Call:** `y = ricemath.special.bessel_j_zero(n, k)`, or `[y, err] = ricemath.special.bessel_j_zero(n, k)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` array | none | the order, a whole number from 0 to 100 | the order, a whole number from 0 to 100. |
| `k` | `double` or `single` array | none | the index of the zero, from 1 to 1000 | the index of the zero, from 1 to 1000. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). A real number, no unit (the zero, as the argument `x` of the Bessel function).
- **Errors:** `n` is above 100, `k` is 0 or above 1000 (not supported). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_j_zero(0, 1));
```
```text
2.4048255577
```

### `bessel_y_zero`

- **In plain words:** Gives the k-th positive zero of the Bessel function Y of order `n`.

- **Call:** `y = ricemath.special.bessel_y_zero(n, k)`, or `[y, err] = ricemath.special.bessel_y_zero(n, k)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` array | none | the order, a whole number from 0 to 100 | the order, a whole number from 0 to 100. |
| `k` | `double` or `single` array | none | the index of the zero, from 1 to 1000 | the index of the zero, from 1 to 1000. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). A real number, no unit (the zero, as the argument `x` of the Bessel function).
- **Errors:** `n` is above 100, `k` is 0 or above 1000 (not supported). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_y_zero(0, 1));
```
```text
0.893576966279
```

### `bessel_j_prime_zero`

- **In plain words:** Gives the k-th positive zero of the derivative of J of order `n`. Use it for the cut-off of the TE modes of a round waveguide.

- **Call:** `y = ricemath.special.bessel_j_prime_zero(n, k)`, or `[y, err] = ricemath.special.bessel_j_prime_zero(n, k)`.
- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `double` or `single` array | none | the order, a whole number from 0 to 100 | the order, a whole number from 0 to 100. |
| `k` | `double` or `single` array | none | the index of the zero, from 1 to 1000 | the index of the zero, from 1 to 1000. |

- **Result:** `y`, the same shape as the inputs, class `double` (class `single` if any input is `single`). A real number, no unit (the zero, as the argument `x` of the Bessel function).
- **Errors:** `n` is above 100, `k` is 0 or above 1000 (not supported). MATLAB throws `ricemath:special:invalid_input` for an invalid input and `ricemath:special:no_value` for a pole or an overflow. Catch it with `try ... catch err`, and read `err.identifier`. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.
<!-- function example -->
```matlab
fprintf('%.12g\n', ricemath.special.bessel_j_prime_zero(0, 1));
```
```text
3.83170597021
```

The pair exports `bessel_jy_nu` and `bessel_ik_nu` have two outputs and do not fit
this gateway's one-value calls; use the individual real-order functions above.
`bessel_j_zeros` takes both an integer order and an output length, which the existing
vector gateway does not accept. Use `bessel_j_zero(n, k)` for each index instead.

### C exports behind each call

| C exports (double / single) | MATLAB / Octave call | Arguments in signature order | Result fields |
|---|---|---|---|
| `rm_special_beta` / `rm_special_beta_f32` | `ricemath.special.beta(a, b)` | `a, b` | `y`, `err` |
| `rm_special_beta_inc` / `rm_special_beta_inc_f32` | `ricemath.special.beta_inc(a, b, x)` | `a, b, x` | `y`, `err` |
| `rm_special_beta_inc_c` / `rm_special_beta_inc_c_f32` | `ricemath.special.beta_inc_c(a, b, x)` | `a, b, x` | `y`, `err` |
| `rm_special_beta_inc_inv` / `rm_special_beta_inc_inv_f32` | `ricemath.special.beta_inc_inv(a, b, p)` | `a, b, p` | `y`, `err` |
| `rm_special_binomial` / `rm_special_binomial_f32` | `ricemath.special.binomial(n, k)` | `n, k` | `y`, `err` |
| `rm_special_binomial_cdf` / `rm_special_binomial_cdf_f32` | `ricemath.special.binomial_cdf(k, n, p)` | `k, n, p` | `y`, `err` |
| `rm_special_dawson` / `rm_special_dawson_f32` | `ricemath.special.dawson(x)` | `x` | `y`, `err` |
| `rm_special_digamma` / `rm_special_digamma_f32` | `ricemath.special.digamma(x)` | `x` | `y`, `err` |
| `rm_special_dilog` / `rm_special_dilog_f32` | `ricemath.special.dilog(x)` | `x` | `y`, `err` |
| `rm_special_dirichlet_eta` / `rm_special_dirichlet_eta_f32` | `ricemath.special.dirichlet_eta(s)` | `s` | `y`, `err` |
| `rm_special_erf` / `rm_special_erf_f32` | `ricemath.special.erf(x)` | `x` | `y`, `err` |
| `rm_special_erf_inv` / `rm_special_erf_inv_f32` | `ricemath.special.erf_inv(p)` | `p` | `y`, `err` |
| `rm_special_erfc` / `rm_special_erfc_f32` | `ricemath.special.erfc(x)` | `x` | `y`, `err` |
| `rm_special_erfc_inv` / `rm_special_erfc_inv_f32` | `ricemath.special.erfc_inv(q)` | `q` | `y`, `err` |
| `rm_special_erfcx` / `rm_special_erfcx_f32` | `ricemath.special.erfcx(x)` | `x` | `y`, `err` |
| `rm_special_erfi` / `rm_special_erfi_f32` | `ricemath.special.erfi(x)` | `x` | `y`, `err` |
| `rm_special_expint_e1` / `rm_special_expint_e1_f32` | `ricemath.special.expint_e1(x)` | `x` | `y`, `err` |
| `rm_special_expint_en` / `rm_special_expint_en_f32` | `ricemath.special.expint_en(n, x)` | `n, x` | `y`, `err` |
| `rm_special_f_cdf` / `rm_special_f_cdf_f32` | `ricemath.special.f_cdf(d1, d2, x)` | `d1, d2, x` | `y`, `err` |
| `rm_special_f_sf` / `rm_special_f_sf_f32` | `ricemath.special.f_sf(d1, d2, x)` | `d1, d2, x` | `y`, `err` |
| `rm_special_gamma` / `rm_special_gamma_f32` | `ricemath.special.gamma(x)` | `x` | `y`, `err` |
| `rm_special_gamma_p` / `rm_special_gamma_p_f32` | `ricemath.special.gamma_p(a, x)` | `a, x` | `y`, `err` |
| `rm_special_gamma_p_inv` / `rm_special_gamma_p_inv_f32` | `ricemath.special.gamma_p_inv(a, p)` | `a, p` | `y`, `err` |
| `rm_special_gamma_q` / `rm_special_gamma_q_f32` | `ricemath.special.gamma_q(a, x)` | `a, x` | `y`, `err` |
| `rm_special_gamma_q_inv` / `rm_special_gamma_q_inv_f32` | `ricemath.special.gamma_q_inv(a, q)` | `a, q` | `y`, `err` |
| `rm_special_gamma_ratio` / `rm_special_gamma_ratio_f32` | `ricemath.special.gamma_ratio(a, b)` | `a, b` | `y`, `err` |
| `rm_special_gamma_sign` / `rm_special_gamma_sign_f32` | `ricemath.special.gamma_sign(x)` | `x` | `y`, `err` |
| `rm_special_hurwitz_zeta` / `rm_special_hurwitz_zeta_f32` | `ricemath.special.hurwitz_zeta(s, q)` | `s, q` | `y`, `err` |
| `rm_special_ln_beta` / `rm_special_ln_beta_f32` | `ricemath.special.ln_beta(a, b)` | `a, b` | `y`, `err` |
| `rm_special_ln_binomial` / `rm_special_ln_binomial_f32` | `ricemath.special.ln_binomial(n, k)` | `n, k` | `y`, `err` |
| `rm_special_ln_erfc` / `rm_special_ln_erfc_f32` | `ricemath.special.ln_erfc(x)` | `x` | `y`, `err` |
| `rm_special_ln_gamma` / `rm_special_ln_gamma_f32` | `ricemath.special.ln_gamma(x)` | `x` | `y`, `err` |
| `rm_special_ln_normal_cdf` / `rm_special_ln_normal_cdf_f32` | `ricemath.special.ln_normal_cdf(x)` | `x` | `y`, `err` |
| `rm_special_ln_normal_quantile` / `rm_special_ln_normal_quantile_f32` | `ricemath.special.ln_normal_quantile(ln_p)` | `ln_p` | `y`, `err` |
| `rm_special_ln_pochhammer` / `rm_special_ln_pochhammer_f32` | `ricemath.special.ln_pochhammer(x, n)` | `x, n` | `y`, `err` |
| `rm_special_normal_cdf` / `rm_special_normal_cdf_f32` | `ricemath.special.normal_cdf(x)` | `x` | `y`, `err` |
| `rm_special_normal_quantile` / `rm_special_normal_quantile_f32` | `ricemath.special.normal_quantile(p)` | `p` | `y`, `err` |
| `rm_special_normal_quantile_upper` / `rm_special_normal_quantile_upper_f32` | `ricemath.special.normal_quantile_upper(q)` | `q` | `y`, `err` |
| `rm_special_pochhammer` / `rm_special_pochhammer_f32` | `ricemath.special.pochhammer(x, n)` | `x, n` | `y`, `err` |
| `rm_special_polygamma` / `rm_special_polygamma_f32` | `ricemath.special.polygamma(n, x)` | `n, x` | `y`, `err` |
| `rm_special_struve_h0` / `rm_special_struve_h0_f32` | `ricemath.special.struve_h0(x)` | `x` | `y`, `err` |
| `rm_special_struve_h1` / `rm_special_struve_h1_f32` | `ricemath.special.struve_h1(x)` | `x` | `y`, `err` |
| `rm_special_struve_l0` / `rm_special_struve_l0_f32` | `ricemath.special.struve_l0(x)` | `x` | `y`, `err` |
| `rm_special_struve_l1` / `rm_special_struve_l1_f32` | `ricemath.special.struve_l1(x)` | `x` | `y`, `err` |
| `rm_special_student_t_cdf` / `rm_special_student_t_cdf_f32` | `ricemath.special.student_t_cdf(df, t)` | `df, t` | `y`, `err` |
| `rm_special_trigamma` / `rm_special_trigamma_f32` | `ricemath.special.trigamma(x)` | `x` | `y`, `err` |
| `rm_special_zeta` / `rm_special_zeta_f32` | `ricemath.special.zeta(s)` | `s` | `y`, `err` |
| `rm_special_zetac` / `rm_special_zetac_f32` | `ricemath.special.zetac(s)` | `s` | `y`, `err` |
| `rm_special_version` | `ricemath.special.version()` | none | version character vector |
| `rm_special_lambert_w0` / `rm_special_lambert_w0_f32` | `ricemath.special.lambert_w0(x)` | `x` | `y`, `err` |
| `rm_special_lambert_wm1` / `rm_special_lambert_wm1_f32` | `ricemath.special.lambert_wm1(x)` | `x` | `y`, `err` |
| `rm_special_wright_omega` / `rm_special_wright_omega_f32` | `ricemath.special.wright_omega(x)` | `x` | `y`, `err` |
| `rm_special_lambert_w0_prime` / `rm_special_lambert_w0_prime_f32` | `ricemath.special.lambert_w0_prime(x)` | `x` | `y`, `err` |
| `rm_special_lambert_wm1_prime` / `rm_special_lambert_wm1_prime_f32` | `ricemath.special.lambert_wm1_prime(x)` | `x` | `y`, `err` |
| `rm_special_wright_omega_prime` / `rm_special_wright_omega_prime_f32` | `ricemath.special.wright_omega_prime(x)` | `x` | `y`, `err` |
| `rm_special_lambert_w0_branch` / `rm_special_lambert_w0_branch_f32` | `ricemath.special.lambert_w0_branch(p)` | `p` | `y`, `err` |
| `rm_special_lambert_wm1_branch` / `rm_special_lambert_wm1_branch_f32` | `ricemath.special.lambert_wm1_branch(p)` | `p` | `y`, `err` |
| `rm_special_lambert_w0_prime_branch` / `rm_special_lambert_w0_prime_branch_f32` | `ricemath.special.lambert_w0_prime_branch(p)` | `p` | `y`, `err` |
| `rm_special_lambert_wm1_prime_branch` / `rm_special_lambert_wm1_prime_branch_f32` | `ricemath.special.lambert_wm1_prime_branch(p)` | `p` | `y`, `err` |
| `rm_special_voigt_profile` / `rm_special_voigt_profile_f32` | `ricemath.special.voigt_profile(x, sigma, gamma)` | `x, sigma, gamma` | `y`, `err` |
| `rm_special_voigt_profile_dx` / `rm_special_voigt_profile_dx_f32` | `ricemath.special.voigt_profile_dx(x, sigma, gamma)` | `x, sigma, gamma` | `y`, `err` |
| `rm_special_voigt_profile_dsigma` / `rm_special_voigt_profile_dsigma_f32` | `ricemath.special.voigt_profile_dsigma(x, sigma, gamma)` | `x, sigma, gamma` | `y`, `err` |
| `rm_special_voigt_profile_dgamma` / `rm_special_voigt_profile_dgamma_f32` | `ricemath.special.voigt_profile_dgamma(x, sigma, gamma)` | `x, sigma, gamma` | `y`, `err` |
| `rm_special_lambert_w0` / `rm_special_lambert_w0_f32` | `ricemath.special.lambert_w0(x)` | `x` | `y`, `err` |
| `rm_special_lambert_wm1` / `rm_special_lambert_wm1_f32` | `ricemath.special.lambert_wm1(x)` | `x` | `y`, `err` |
| `rm_special_wright_omega` / `rm_special_wright_omega_f32` | `ricemath.special.wright_omega(x)` | `x` | `y`, `err` |
| `rm_special_lambert_w0_prime` / `rm_special_lambert_w0_prime_f32` | `ricemath.special.lambert_w0_prime(x)` | `x` | `y`, `err` |
| `rm_special_lambert_wm1_prime` / `rm_special_lambert_wm1_prime_f32` | `ricemath.special.lambert_wm1_prime(x)` | `x` | `y`, `err` |
| `rm_special_wright_omega_prime` / `rm_special_wright_omega_prime_f32` | `ricemath.special.wright_omega_prime(x)` | `x` | `y`, `err` |
| `rm_special_lambert_w0_branch` / `rm_special_lambert_w0_branch_f32` | `ricemath.special.lambert_w0_branch(p)` | `p` | `y`, `err` |
| `rm_special_lambert_wm1_branch` / `rm_special_lambert_wm1_branch_f32` | `ricemath.special.lambert_wm1_branch(p)` | `p` | `y`, `err` |
| `rm_special_lambert_w0_prime_branch` / `rm_special_lambert_w0_prime_branch_f32` | `ricemath.special.lambert_w0_prime_branch(p)` | `p` | `y`, `err` |
| `rm_special_lambert_wm1_prime_branch` / `rm_special_lambert_wm1_prime_branch_f32` | `ricemath.special.lambert_wm1_prime_branch(p)` | `p` | `y`, `err` |
| `rm_special_voigt_profile` / `rm_special_voigt_profile_f32` | `ricemath.special.voigt_profile(x, sigma, gamma)` | `x, sigma, gamma` | `y`, `err` |
| `rm_special_voigt_profile_dx` / `rm_special_voigt_profile_dx_f32` | `ricemath.special.voigt_profile_dx(x, sigma, gamma)` | `x, sigma, gamma` | `y`, `err` |
| `rm_special_voigt_profile_dsigma` / `rm_special_voigt_profile_dsigma_f32` | `ricemath.special.voigt_profile_dsigma(x, sigma, gamma)` | `x, sigma, gamma` | `y`, `err` |
| `rm_special_voigt_profile_dgamma` / `rm_special_voigt_profile_dgamma_f32` | `ricemath.special.voigt_profile_dgamma(x, sigma, gamma)` | `x, sigma, gamma` | `y`, `err` |

`rm_special_error_kind` and `rm_special_error_kind_name` are C utilities used internally;
the public MATLAB error form exposes the status and kind name directly.
### Bits

The gateway calls the same C exports as the other bindings. Double results retain Rust f64
bits; single results retain Rust f32 bits, including signed zero. Tests replay all fixture
records supplied by the Rust producer, in both precisions, and compare successful result bits,
error codes, fields and thrown messages. This proves equality at those inputs, rather than
an accuracy guarantee over the full domain. See the [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json)
and [accuracy discussion](https://github.com/ricemath/ricemath-special/blob/main/README.md#accuracy-and-validation).
### Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Its MATLAB steps check generated files
with `python3 -I tools/matlab/gen_mex.py --check`, run `mh_style matlab`, `mh_lint matlab` and
`mh_metric --ci matlab` when installed, and lint the gateway C with strict GCC warnings,
clang-tidy and cppcheck when available. The gate builds the MEX gateway, produces Rust fixture
results and runs every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-special-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_SPECIAL_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` checks the example source and output against this document and checks every
function name from `--list`. A changed output line reports its document line number.
`test_pkg.m` builds, installs, loads, calls and uninstalls the package with temporary registries;
`onCleanup` removes all temporary directories. The Octave tests must finish in under one minute.
MATLAB lint exceptions require a reason and use only
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

`test_docs.m` also runs every function example of this page and compares its printed output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
