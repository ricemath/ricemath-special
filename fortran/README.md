# Ricemath Special for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

The Fortran module `ricemath_special` (file `fortran/src/ricemath_special.f90`) wraps the C library. It needs the C library `ricemath_special_capi` at link time.

## Example

This complete program uses the module, calls three functions and reads one error. Copy it to `example.f90`.

```fortran
program example
  use, intrinsic :: iso_c_binding
  use ricemath_special
  implicit none
  real(c_double) :: g, e, z, bad
  integer :: status, bad_status
  call rm_gamma(5.0_c_double, g, status)
  call rm_erf(0.5_c_double, e, status)
  call rm_bessel_j_zero(0, 1, z, status)
  print '(a, f14.10)', 'gamma(5)        = ', g
  print '(a, f14.10)', 'erf(0.5)        = ', e
  print '(a, f14.10)', 'first zero of J0 = ', z
  call rm_gamma(0.0_c_double, bad, bad_status)
  if (bad_status /= 0) print '(a, a)', 'gamma(0) gives: ', rm_error_kind_name(bad_status)
end program example
```

Its output:

```text
gamma(5)        =  24.0000000000
erf(0.5)        =   0.5204998778
first zero of J0 =   2.4048255577
gamma(0) gives: no_value
```

Compile and run it (the file `fortran/src/ricemath_special.f90` and the C library `ricemath_special_capi` must be built; `-L` names the folder of the library):

```sh
gfortran fortran/src/ricemath_special.f90 example.f90 -o example -L target/release -lricemath_special_capi
LD_LIBRARY_PATH=target/release ./example
```

## Call a function

Each function is a subroutine. The status is 0 when the call works.

```fortran
use, intrinsic :: iso_c_binding
use ricemath_special
real(c_double) :: r
integer :: status
call rm_gamma(2.5_c_double, r, status)
if (status /= 0) print '(a)', rm_error_kind_name(status)
```

If the status is not 0, `rm_error_kind(status)` tells the kind of the error, and the optional last argument `detail` tells which input was wrong.

## Airy, Bessel and stable helper functions

The module has the Airy functions (`rm_airy`, `rm_airy_scaled`, `rm_airy_ai`, `rm_airy_aip`, `rm_airy_bi`, `rm_airy_bip`, the scaled forms `rm_airy_aie`, `rm_airy_aipe`, `rm_airy_bie`, `rm_airy_bipe`, and the zeros `rm_airy_ai_zeros`, `rm_airy_aip_zeros`, `rm_airy_bi_zeros`, `rm_airy_bip_zeros`), the Bessel functions of order 0 and 1 (`rm_bessel_j0`, `rm_bessel_j1`, `rm_bessel_y0`, `rm_bessel_y1`, `rm_bessel_i0`, `rm_bessel_i1`, `rm_bessel_i0e`, `rm_bessel_i1e`, `rm_bessel_k0`, `rm_bessel_k1`, `rm_bessel_k0e`, `rm_bessel_k1e`), the fill subroutines (`rm_bessel_j_fill`, `rm_bessel_y_fill`, `rm_bessel_i_fill`, `rm_bessel_ie_fill`, `rm_bessel_k_fill`, `rm_bessel_ke_fill`) and the stable helpers (`rm_cosm1`, `rm_expit`, `rm_exprel`, `rm_hypot3`, `rm_log1mexp`, `rm_log1pexp`, `rm_log1pmx`, `rm_log_expit`, `rm_logaddexp`, `rm_logit`). Each has a double and a single precision form under one generic name. These calls give a plain number only.

The module also has the stable and spherical Bessel functions `rm_logsubexp`, `rm_logsumexp`, `rm_logsumexp_weighted`, `rm_powm1`, `rm_rel_entr`, `rm_sinc`, `rm_sinc_pi`, `rm_spherical_bessel_j`, `rm_spherical_bessel_y`, `rm_sqrt1pm1`, `rm_xlog1py` and `rm_xlogy`. `rm_logsumexp(x, result, status)` takes an array. `rm_logsumexp_weighted(x, w, result, sign, status)` also gives the sign of the sum. An array of different length for `x` and `w` gives `rm_invalid_input`.

- `call rm_airy(x, v, status)` writes Ai, Ai', Bi and Bi' to `v(4)`.
- A fill subroutine writes the values of order 0 to `size(result) - 1` to `result(:)`. A zeros subroutine writes the first `size(result)` zeros.
- An invalid input gives `rm_invalid_input` in `status`; a pole or an overflow gives `rm_no_value`.

The tests `airy_bessel` and `stable` compare the results with the reference data of `tests/data`. The test `coverage` reads the C header and fails when a function is not in the module and not in its list of exceptions.

## Additional special functions

These calls use the same `result, status, detail` convention as the other subroutines.
`detail` is optional. Plain real calls accept `real(c_double)` or `real(c_float)` inputs
under one generic name; the result uses the same kind.

| Call (before result and status) | Result |
|---|---|
| `rm_bessel_in(n, x)` | Integer-order modified Bessel I. |
| `rm_bessel_ine(n, x)` | Scaled integer-order modified Bessel I. |
| `rm_bessel_jn(n, x)` | Integer-order Bessel J. |
| `rm_bessel_kn(n, x)` | Integer-order modified Bessel K. |
| `rm_bessel_kne(n, x)` | Scaled integer-order modified Bessel K. |
| `rm_bessel_yn(n, x)` | Integer-order Bessel Y. |
| `rm_cos_integral(x)` | Cosine integral Ci, for positive `x`. |
| `rm_cos_integral_cin(x)` | Entire cosine integral Cin. |
| `rm_cosh_integral(x)` | Hyperbolic cosine integral Chi. |
| `rm_expint_ei(x)` | Exponential integral Ei. |
| `rm_expint_ei_scaled(x)` | Scaled exponential integral Ei. |
| `rm_expint_ein(x)` | Entire exponential integral Ein. |
| `rm_fermi_dirac(s, x)` | Fermi-Dirac integral of order `s`. |
| `rm_bose_einstein(s, x)` | Bose-Einstein integral of order `s`. |
| `rm_erf_complex(re, im)` | Complex error function. |
| `rm_erfc_complex(re, im)` | Complex complementary error function. |
| `rm_erfi_complex(re, im)` | Complex imaginary error function. |
| `rm_faddeeva_w(re, im)` | Faddeeva function. |
| `rm_dirichlet_l(re, im, q, n)` | Dirichlet L-function for the Conrey character `(q, n)`. |
| `rm_dirichlet_character_value(q, n, m)` | Character value at `m`. |
| `rm_dirichlet_character_info(q, n)` | Four integer properties: principal flag, even flag, order, conductor. |

Complex results use a two-element real array, with the real part first and the imaginary
part second. Character properties use `integer(c_int32_t) :: result(4)`. Bessel orders and
character labels use `integer(c_int32_t)`. Character labels and properties carry the C
unsigned 32-bit bit patterns in this storage; the wrappers perform no integer arithmetic.
The character-info call has one form because it has only integer inputs and outputs.

The measured overloads of `rm_cos_integral`, `rm_cosh_integral`, `rm_expint_ei`,
`rm_expint_ei_scaled`, `rm_expint_ein`, `rm_fermi_dirac` and `rm_bose_einstein` accept
`measured` inputs and return `measured_result`. They reach the C `_u` and `_propagate`
operations through the `_propagate` binding, as the other measured calls do. They accept
optional `correlation` and `detail`. For Fermi-Dirac and Bose-Einstein, the order `s` must
have standard deviation zero: its derivative is unavailable. The output gradient has
an unavailable entry for that exact order and a derivative with respect to `x`.

## Fresnel, hypergeometric, Lambert W and zeta calls

These subroutines accept both `real(c_double)` and `real(c_float)` under the
same generic name, with `result, status` and optional `detail` after the inputs.

| Call before result and status | Result |
| --- | --- |
| `rm_fermi_dirac_half(x)`, `rm_fermi_dirac_minus_half(x)`, `rm_fermi_dirac_three_halves(x)` | Fixed-order Fermi-Dirac integrals. |
| `rm_fresnel_c(x)`, `rm_fresnel_s(x)` | Fresnel cosine and sine integrals. |
| `rm_fresnel_f(x)`, `rm_fresnel_g(x)` | Fresnel auxiliary functions. |
| `rm_fresnel(x)` | Two-element array: S first, C second, as in the C header. |
| `rm_hyp1f1(a, b, x)`, `rm_hyp1f1_regularized(a, b, x)` | Confluent hypergeometric M and its regularized form. |
| `rm_hyperu(a, b, x)` | Confluent hypergeometric U. |
| `rm_hyp2f1(a, b, c, x)`, `rm_hyp2f1_regularized(a, b, c, x)` | Gauss hypergeometric function and its regularized form. |
| `rm_lambert_w0(x)`, `rm_lambert_wm1(x)` | Principal and negative real Lambert W branches. |
| `rm_lambert_w0_prime(x)`, `rm_lambert_wm1_prime(x)` | Derivatives with respect to x. |
| `rm_lambert_w0_branch(p)`, `rm_lambert_wm1_branch(p)` | W at the distance p from the branch point, where x = p - 1/e. |
| `rm_lambert_w0_prime_branch(p)`, `rm_lambert_wm1_prime_branch(p)` | Derivatives at that distance. |
| `rm_hurwitz_zeta_complex(re, im, a)` | Two-element real array: real and imaginary parts. |
| `rm_hardy_z(t)` | Hardy Z on the critical line. |
| `rm_gram_point(n)` | Gram point with `integer(c_int32_t)` index. |

`rm_fresnel_c` and `rm_fresnel_s` also accept `measured` and return
`measured_result`, including the propagation gradient. Their optional
`correlation` and `detail` arguments follow the other measured overloads.
These calls cover the C `_u` and `_propagate` operations.

The measured overloads of `rm_hyp1f1`, `rm_hyperu`, `rm_lambert_w0` and
`rm_lambert_wm1` call the C `_u` operation directly. All inputs are `measured`;
`a` and `b` must have zero deviation. They return `measured_result` with value,
standard deviation and note, and accept optional `detail`. The C calls expose
no gradient array or correlation argument: `n_inputs` is zero for these results.

`rm_function_count()` returns the registry count as `integer(c_int32_t)`.
`call rm_function_name(id, name, status)` copies the name for a zero-based
`integer(c_int32_t)` ID to a caller-sized character string. Invalid IDs and a
string too short for the name give a nonzero status and a blank string.

`test/special_gaps_2.f90` replays the oracle tables under `tests/data/`, checks
measured deviations and Fresnel gradients, and tests registry boundaries and
invalid inputs. `test/coverage.f90` requires all these nominal bindings.

The module also wraps these functions: `rm_ln_hyp1f1`, `rm_polylog`, `rm_log_integral`,
`rm_log_integral_offset`, `rm_sin_integral`, `rm_sin_integral_si`, `rm_sin_cos_integral`,
`rm_sinh_integral`, `rm_trig_integral_f`, `rm_trig_integral_g`, `rm_riemann_siegel_theta`,
`rm_zeta_complex`, `rm_zeta_zero`, `rm_stieltjes_gamma`, `rm_wright_omega`, `rm_wright_omega_prime`,
`rm_voigt_profile` (and the `_dx`, `_dsigma` and `_dgamma` forms) and `rm_summary_merge`. The measured
forms (`_u` and `_propagate` of the C names) are the generic calls with `type(measured)` arguments, for
example `rm_sin_integral(measured(x, sd), result, status)`. `test/special_gaps_3.f90` replays the
oracle tables under `tests/data/` for all of them.

## Bulk call

`call rm_call_array(name, value, status, call_status, x1, x2)` calculates a whole column with one call into
the C library. `x2` is only for a function of two inputs. `value` and `status` have one entry for each row
(0 value, 1 invalid input, 2 no value, 3 no convergence); a bad row has NaN. A column of length 1 is used
for every row. `call_status` is 0, or 1 when the call itself is wrong (unknown name, wrong number of columns,
columns of other lengths); then nothing is written.

```fortran
call rm_call_array('ln_gamma', value, status, call_status, [1.0_c_double, 2.5_c_double, 4.0_c_double])
```

<!-- distribution functions -->

## Distribution functions

These subroutines give the tail and quantile of a named distribution. Each has a `real(c_double)` and a `real(c_float)` form under one generic name. The status is 0 when the call works. `detail` is optional.

| Call | What it does | Inputs |
|---|---|---|
| `call rm_chi2_cdf(x, k, result, status)` | Chance that a chi-square value with `k` degrees of freedom is at most `x`. | `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, no unit, finite and greater than 0. |
| `call rm_chi2_sf(x, k, result, status)` | Chance that a chi-square value is above `x`: the p-value of a chi-square test. | `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, finite and greater than 0. |
| `call rm_chi_square_quantile(p, k, result, status)` | The `x` where the chi-square chance of at most `x` is `p`. | `p`: chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0. |
| `call rm_chi_square_quantile_upper(q, k, result, status)` | The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value. | `q`: upper-tail chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0. |
| `call rm_poisson_cdf(k, mean, result, status)` | Chance of at most `k` events when `mean` events are expected. | `k`: whole number of events, 0 or more. `mean`: expected count, finite and at least 0. |
| `call rm_poisson_sf(k, mean, result, status)` | Chance of more than `k` events when `mean` events are expected. | As `poisson_cdf`. |
| `call rm_student_t_sf(t, df, result, status)` | Chance that a Student t value is above `t`. | `t`: finite, no unit. `df`: degrees of freedom, finite and greater than 0. |
| `call rm_student_t_ppf(p, df, result, status)` | The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text). | `p`: chance, greater than 0 and less than 1. `df`: finite and greater than 0. |
| `call rm_student_t_two_sided_quantile(confidence, df, result, status)` | Critical value of a two-sided Student t interval. | `confidence`: from 0 to 1. `df`: finite and greater than 0. |
| `call rm_gamma_dist_cdf(x, shape, scale, result, status)` | Chance that a gamma value is at most `x`. | `x`: value in the unit of `scale`, finite and at least 0. `shape` and `scale`: finite and greater than 0. |
| `call rm_gamma_dist_sf(x, shape, scale, result, status)` | Chance that a gamma value is above `x`. | As `gamma_dist_cdf`. |
| `call rm_gamma_dist_quantile(p, shape, scale, result, status)` | The `x` where the gamma chance of at most `x` is `p`. | `p`: chance from 0 to 1. `shape` and `scale`: finite and greater than 0; the result has the unit of `scale`. |
| `call rm_f_quantile(p, d1, d2, result, status)` | The `x` where the F chance of at most `x` is `p`. | `p`: from 0 to 1. `d1`, `d2`: degrees of freedom, finite and greater than 0. |
| `call rm_f_quantile_upper(q, d1, d2, result, status)` | The `x` where the F chance of more than `x` is `q` (an F critical value). | `q`: from 0 to 1. `d1`, `d2`: finite and greater than 0. |
| `call rm_binomial_sf(k, n, p, result, status)` | Chance of more than `k` successes in `n` trials. | `k`, `n`: whole numbers, `n` at least 0. `p`: success chance from 0 to 1. |
| `call rm_neg_binomial_cdf(k, r, p, result, status)` | Chance of at most `k` failures before the `r`-th success. | `k`: whole number, 0 or more. `r`: finite and greater than 0. `p`: success chance from 0 to 1. |

### Spreadsheet names

This table maps spreadsheet names to the functions of this library, with the argument order of each. Call the function that the table names. The page does not claim equal results.

| Spreadsheet name | Call | Notes |
|---|---|---|
| `CHISQ.DIST(x, k, TRUE)` | `rm_chi2_cdf(x, k)` | |
| `CHISQ.DIST.RT(x, k)` | `rm_chi2_sf(x, k)` | |
| `CHISQ.INV(p, k)` | `rm_chi_square_quantile(p, k)` | |
| `CHISQ.INV.RT(q, k)` | `rm_chi_square_quantile_upper(q, k)` | |
| `T.DIST(t, df, TRUE)` | `rm_student_t_cdf(df, t)` | The argument order differs. |
| `T.DIST.2T(t, df)` | `2 * rm_student_t_sf(t, df)` | For `t` at least 0. |
| `T.INV(p, df)` | `rm_student_t_ppf(p, df)` | |
| `T.INV.2T(a, df)` | `rm_student_t_two_sided_quantile(1 - a, df)` | |
| `F.DIST(x, d1, d2, TRUE)` | `rm_f_cdf(d1, d2, x)` | The argument order differs. |
| `F.DIST.RT(x, d1, d2)` | `rm_f_sf(d1, d2, x)` | The argument order differs. |
| `F.INV(p, d1, d2)` | `rm_f_quantile(p, d1, d2)` | |
| `F.INV.RT(q, d1, d2)` | `rm_f_quantile_upper(q, d1, d2)` | |
| `GAMMA.DIST(x, shape, scale, TRUE)` | `rm_gamma_dist_cdf(x, shape, scale)` | |
| `GAMMA.INV(p, shape, scale)` | `rm_gamma_dist_quantile(p, shape, scale)` | |
| `POISSON.DIST(k, mean, TRUE)` | `rm_poisson_cdf(k, mean)` | |
| `BETA.DIST(x, a, b, TRUE)` | `rm_beta_inc(a, b, x)` | The argument order differs. |
| `BETA.INV(p, a, b)` | `rm_beta_inc_inv(a, b, p)` | The argument order differs. |
| `BINOM.DIST(k, n, p, TRUE)` | `rm_binomial_cdf(k, n, p)` | |
| `NEGBINOM.DIST(k, r, p, TRUE)` | `rm_neg_binomial_cdf(k, r, p)` | |
 Each name is a subroutine: `call rm_name(arguments, result, status)`.


## Numbers with an uncertainty (optional)

A guide for all languages: [numbers with an uncertainty](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Use this section only when an input has a standard deviation. You do not need it for plain calls.

A `measured` number holds a value and a standard deviation. The measured call has the same name as the plain call. It takes one `measured` for each input, in the order of the plain call, and gives a `measured_result`.

| Plain call | Measured call |
|---|---|
| `call rm_beta(2.5_c_double, 3.5_c_double, r, status)` | `call rm_beta(measured(2.5_c_double, 0.1_c_double), measured(3.5_c_double, 0.2_c_double), res, status)` |

The value `res%value` has the same bits as the plain result. `res%std_dev` is the standard deviation of the result. `res%gradient(1:res%n_inputs)` holds the slope for each input. A standard deviation of 0 means an exact input. A negative, infinite or NaN standard deviation gives an error, and `rm_detail_field(detail)` is `std_dev`.

To tell the library that the inputs are linked, give the optional argument `correlation`, a square matrix with one row for each input: `call rm_beta(a, b, res, status, correlation=c)`. Without it, the inputs are independent.

### How to read the note

A result can carry a note. Read it with `rm_note_text(res)`.

- Empty text: nothing to report.
- `near_limit: x`: the input `x` is within 2 standard deviations of its limit, or a formula changes near the input. The result is complete and the status is 0. Check that the standard deviation is good enough for you.
- No result: when the only output cannot be given with a correct standard deviation, the status is `rm_unavailable` and there is no value.

Plain calls do not change: their names, arguments, errors and results are the same as before.

Functions with a measured call: `rm_gamma`, `rm_ln_gamma`, `rm_digamma`, `rm_trigamma`, `rm_erf`, `rm_erfc`, `rm_erfcx`, `rm_dawson`, `rm_beta`, `rm_ln_beta`, `rm_gamma_ratio`, `rm_pochhammer`, `rm_gamma_p`, `rm_gamma_q`, `rm_gamma_p_inv`, `rm_gamma_q_inv`, `rm_beta_inc`, `rm_beta_inc_inv`, `rm_binomial`, `rm_binomial_cdf`, `rm_dilog`, `rm_dirichlet_eta`, `rm_erfc_inv`, `rm_expint_en`, `rm_f_cdf`, `rm_f_sf`, `rm_hurwitz_zeta`, `rm_ln_binomial`, `rm_ln_erfc`, `rm_ln_normal_cdf`, `rm_ln_normal_quantile`, `rm_ln_pochhammer`, `rm_normal_cdf`, `rm_normal_quantile`, `rm_normal_quantile_upper`, `rm_polygamma`, `rm_struve_h0`, `rm_struve_h1`, `rm_struve_l0`, `rm_struve_l1`, `rm_student_t_cdf`, `rm_zetac`.

The module also reaches the C functions with the ending `_propagate` through these calls.

<!-- bessel functions of real order and zeros -->

## Bessel functions of real order and Bessel zeros

Each subroutine has a `real(c_double)` and a `real(c_float)` form under one generic name. The status is 0 when the call works, and `detail` is optional.

| Call | What it does | Inputs |
|---|---|---|
| `call rm_bessel_j_nu(nu, x, result, status)` | Bessel function J of real order `nu`. | `nu`: order, no unit, at most 200 in size. `x`: no unit, 0 to 100000. |
| `call rm_bessel_y_nu(nu, x, result, status)` | Bessel function Y of real order `nu`. | Same as `rm_bessel_j_nu`. |
| `call rm_bessel_i_nu(nu, x, result, status)` | Modified Bessel function I of real order `nu`. | Same as `rm_bessel_j_nu`. |
| `call rm_bessel_k_nu(nu, x, result, status)` | Modified Bessel function K of real order `nu`. | Same as `rm_bessel_j_nu`. |
| `call rm_bessel_i_nu_scaled(nu, x, result, status)` | `exp(-x)` times I. | Same as `rm_bessel_j_nu`. |
| `call rm_bessel_k_nu_scaled(nu, x, result, status)` | `exp(x)` times K. | Same as `rm_bessel_j_nu`. |
| `call rm_bessel_jy_nu(nu, x, j, y, status)` | The pair J and Y; each value is the same as the single call. | Same as `rm_bessel_j_nu`. |
| `call rm_bessel_ik_nu(nu, x, i, k, status)` | The pair I and K. | Same as `rm_bessel_j_nu`. |
| `call rm_bessel_j_zero(n, k, result, status)` | The k-th positive zero of J of whole order `n`. | `n`: 0 to 100. `k`: 1 to 1000. |
| `call rm_bessel_y_zero(n, k, result, status)` | The k-th positive zero of Y of whole order `n`. | Same as `rm_bessel_j_zero`. |
| `call rm_bessel_j_prime_zero(n, k, result, status)` | The k-th positive zero of the derivative of J (for `n = 0` the zero at 0 is not counted). | Same as `rm_bessel_j_zero`. |
| `call rm_bessel_j_zeros(n, result, status)` | Fills the array `result` with the first `size(result)` zeros of J (at most 1000). | `n`: 0 to 100. |

```fortran
call rm_bessel_j_zero(0, 1, r, status)   ! r = 2.404825557695773, status = 0
call rm_bessel_j_nu(-0.5_c_double, 0.0_c_double, r, status, detail)
! status is rm_no_value; rm_detail_reason(detail) is 'not supported'
```

An order or index outside the limits gives `rm_invalid_input`. A point that the library does not answer, for example J at `x = 0` with a negative order that is not whole, gives `rm_no_value` with the text "not supported". `bessel_j_zeros` is the only fill call; an array longer than 1000 gives a status. The test `fortran/test/bessel_real.f90` replays the reference files of `tests/data/bessel_real` and `tests/data/bessel_zeros`.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
