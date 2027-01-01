# Math::RiceMath::Special

Calculate real gamma, beta, error, probability, zeta, and related functions. Requires FFI::Platypus 2.00 and Perl 5.20 or later.
Get the C library archive for your system from [GitHub Releases](https://github.com/ricemath/ricemath-special/releases).
Extract the archive. Set `RICEMATH_SPECIAL_LIB` to the full shared library path (`.so`, `.dylib`, or `.dll`).
Install the Perl distribution from CPAN:

```sh
cpanm Math::RiceMath::Special
export RICEMATH_SPECIAL_LIB=/absolute/path/libricemath_special_capi.so
perl -MMath::RiceMath::Special=erf,gamma -E 'say erf(0); say gamma(1)'
```

If the registry does not have this version, build it from the source; see the [source build steps](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md).

See the [Perl guide](https://github.com/ricemath/ricemath-special/blob/HEAD/docs/perl.md). This distribution is licensed under MIT OR Apache-2.0. See `LICENSE`.

The additional functions and their replay tests are listed below. Each scalar or complex
function also has an `_f32` form. Measured inputs use `{ value => ..., std_dev => ... }`.

| Package | Functions | Result |
| --- | --- | --- |
| `Math::RiceMath::Special` | `bessel_in`, `bessel_ine`, `bessel_jn`, `bessel_kn`, `bessel_kne`, `bessel_yn` | One number; signed integer order |
| `Math::RiceMath::Special` | `cos_integral`, `cosh_integral`, `expint_ei`, `expint_ei_scaled`, `expint_ein` | One number or a measured result with gradient |
| `Math::RiceMath::Special` | `cos_integral_cin` | One number |
| `Math::RiceMath::Special::Complex` | `erf_complex`, `erfc_complex`, `erfi_complex`, `dirichlet_l`, `dirichlet_character_value` | List: real part, imaginary part |
| `Math::RiceMath::Special` | `log_integral`, `fresnel_c`, `fresnel_s` | One number or a measured result with gradient |
| `Math::RiceMath::Special` | `fresnel_f`, `fresnel_g`, `lambert_w0`, `lambert_wm1`, `lambert_w0_prime`, `lambert_wm1_prime`, `lambert_w0_branch`, `lambert_wm1_branch`, `lambert_w0_prime_branch`, `lambert_wm1_prime_branch`, `hardy_z`, `gram_point` | One number |
| `Math::RiceMath::Special` | `fresnel` | List: C, S |
| `Math::RiceMath::Special::Complex` | `faddeeva_w`, `hurwitz_zeta_complex` | List: real part, imaginary part |
| `Math::RiceMath::Special::Bulk` | `function_count`, `function_name`, `function_id`, `function_arity` | Number of bulk functions; function names, ids and input arities |
| `Math::RiceMath::Special::Complex` | `dirichlet_character_info` | List: principal, even, order, conductor |
| `Math::RiceMath::Special::Bulk` | `call_batch`, `call_batch_stats`, `bulk_stats_merge` | Column results with row statuses and optional native statistics |

`perl/t/13-language-gaps.t` replays the generated reference data for these functions.
The uncertain C forms ending in `_u` and `_propagate` are reached through the plain
Perl name with a measured input.

Part 3 adds `log_integral_offset`, `riemann_siegel_theta`, `sin_integral`,
`sin_integral_si`, `sinh_integral`, `stieltjes_gamma`, `trig_integral_f`,
`trig_integral_g`, `voigt_profile`, `voigt_profile_dx`, `voigt_profile_dsigma`,
`voigt_profile_dgamma`, `wright_omega`, `wright_omega_prime`, and `zeta_zero`.
`sin_cos_integral` returns (Si, Ci). `Math::RiceMath::Special::Complex::zeta_complex`
returns (real, imaginary). Each has an `_f32` form.

`log_integral_offset`, `sin_integral`, and `sinh_integral` also accept measured
records and return value, standard deviation and gradient. The Voigt and Wright
omega measured C forms pass records by value, which this pointer-based measured
loader cannot call; use plain inputs for those functions.

`Math::RiceMath::Special::Bulk::summary_merge` merges the overall summaries of
results from `call_batch_stats`. That batch call initializes native summaries and
returns extracted `summary_values`; merges refresh them. `perl/t/14-language-gaps.t`
replays the generated references for these additions.
