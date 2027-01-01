# Ricemath Special for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

COBOL programs call the C library `ricemath_special_capi` with `CALL`. The copybooks are in `cobol/copy`. Build with GnuCOBOL: `cobc -x -fstatic-call -I cobol/copy -o prog prog.cob libricemath_special_capi.a -lpthread -ldl -lm`.

## Call a function

Each function takes its inputs by value, and gives the result and a detail record by reference. The return value is the status. The status is 0 when the call works.

```cobol
       WORKING-STORAGE SECTION.
       01 WS-X          COMP-2.
       01 WS-R          COMP-2.
       01 WS-RC         BINARY-LONG.
       COPY RMSTATUS.
       COPY RMDETAIL.
       PROCEDURE DIVISION.
           MOVE 2.5 TO WS-X
           CALL "rm_special_gamma" USING BY VALUE WS-X
               BY REFERENCE WS-R BY REFERENCE RM-DETAIL
               RETURNING WS-RC
```

If the status is not 0, it is the kind of the error, and `RM-DETAIL` tells which input was wrong. The names of the kinds are in `RMSTATUS`.

`gamma_sign` (the sign of gamma, +1 or -1) is a plain call only: `CALL "rm_special_gamma_sign" USING BY VALUE WS-X BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC`. It has no `-U` form because a sign has no slope. The tests replay its reference rows.

<!-- distribution functions -->

## Distribution functions

The library gives the tail and quantile of a named distribution with these calls. Each has an `_f32` form with the same name and `COMP-1` arguments. The status is 0 when the call works. The test `cobol/tests/distributions.cob` replays the reference file.

| Call | What it does | Inputs |
|---|---|---|
| `CALL "rm_special_chi2_cdf"` with `x, k` | Chance that a chi-square value with `k` degrees of freedom is at most `x`. | `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, no unit, finite and greater than 0. |
| `CALL "rm_special_chi2_sf"` with `x, k` | Chance that a chi-square value is above `x`: the p-value of a chi-square test. | `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, finite and greater than 0. |
| `CALL "rm_special_chi_square_quantile"` with `p, k` | The `x` where the chi-square chance of at most `x` is `p`. | `p`: chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0. |
| `CALL "rm_special_chi_square_quantile_upper"` with `q, k` | The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value. | `q`: upper-tail chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0. |
| `CALL "rm_special_poisson_cdf"` with `k, mean` | Chance of at most `k` events when `mean` events are expected. | `k`: whole number of events, 0 or more. `mean`: expected count, finite and at least 0. |
| `CALL "rm_special_poisson_sf"` with `k, mean` | Chance of more than `k` events when `mean` events are expected. | As `poisson_cdf`. |
| `CALL "rm_special_student_t_sf"` with `t, df` | Chance that a Student t value is above `t`. | `t`: finite, no unit. `df`: degrees of freedom, finite and greater than 0. |
| `CALL "rm_special_student_t_ppf"` with `p, df` | The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text). | `p`: chance, greater than 0 and less than 1. `df`: finite and greater than 0. |
| `CALL "rm_special_student_t_two_sided_quantile"` with `confidence, df` | Critical value of a two-sided Student t interval. | `confidence`: from 0 to 1. `df`: finite and greater than 0. |
| `CALL "rm_special_gamma_dist_cdf"` with `x, shape, scale` | Chance that a gamma value is at most `x`. | `x`: value in the unit of `scale`, finite and at least 0. `shape` and `scale`: finite and greater than 0. |
| `CALL "rm_special_gamma_dist_sf"` with `x, shape, scale` | Chance that a gamma value is above `x`. | As `gamma_dist_cdf`. |
| `CALL "rm_special_gamma_dist_quantile"` with `p, shape, scale` | The `x` where the gamma chance of at most `x` is `p`. | `p`: chance from 0 to 1. `shape` and `scale`: finite and greater than 0; the result has the unit of `scale`. |
| `CALL "rm_special_f_quantile"` with `p, d1, d2` | The `x` where the F chance of at most `x` is `p`. | `p`: from 0 to 1. `d1`, `d2`: degrees of freedom, finite and greater than 0. |
| `CALL "rm_special_f_quantile_upper"` with `q, d1, d2` | The `x` where the F chance of more than `x` is `q` (an F critical value). | `q`: from 0 to 1. `d1`, `d2`: finite and greater than 0. |
| `CALL "rm_special_binomial_sf"` with `k, n, p` | Chance of more than `k` successes in `n` trials. | `k`, `n`: whole numbers, `n` at least 0. `p`: success chance from 0 to 1. |
| `CALL "rm_special_neg_binomial_cdf"` with `k, r, p` | Chance of at most `k` failures before the `r`-th success. | `k`: whole number, 0 or more. `r`: finite and greater than 0. `p`: success chance from 0 to 1. |

### Spreadsheet names

This table maps spreadsheet names to the functions of this library, with the argument order of each. Call the function that the table names. The page does not claim equal results.

| Spreadsheet name | Call | Notes |
|---|---|---|
| `CHISQ.DIST(x, k, TRUE)` | `rm_special_chi2_cdf(x, k)` | |
| `CHISQ.DIST.RT(x, k)` | `rm_special_chi2_sf(x, k)` | |
| `CHISQ.INV(p, k)` | `rm_special_chi_square_quantile(p, k)` | |
| `CHISQ.INV.RT(q, k)` | `rm_special_chi_square_quantile_upper(q, k)` | |
| `T.DIST(t, df, TRUE)` | `rm_special_student_t_cdf(df, t)` | The argument order differs. |
| `T.DIST.2T(t, df)` | `2 * rm_special_student_t_sf(t, df)` | For `t` at least 0. |
| `T.INV(p, df)` | `rm_special_student_t_ppf(p, df)` | |
| `T.INV.2T(a, df)` | `rm_special_student_t_two_sided_quantile(1 - a, df)` | |
| `F.DIST(x, d1, d2, TRUE)` | `rm_special_f_cdf(d1, d2, x)` | The argument order differs. |
| `F.DIST.RT(x, d1, d2)` | `rm_special_f_sf(d1, d2, x)` | The argument order differs. |
| `F.INV(p, d1, d2)` | `rm_special_f_quantile(p, d1, d2)` | |
| `F.INV.RT(q, d1, d2)` | `rm_special_f_quantile_upper(q, d1, d2)` | |
| `GAMMA.DIST(x, shape, scale, TRUE)` | `rm_special_gamma_dist_cdf(x, shape, scale)` | |
| `GAMMA.INV(p, shape, scale)` | `rm_special_gamma_dist_quantile(p, shape, scale)` | |
| `POISSON.DIST(k, mean, TRUE)` | `rm_special_poisson_cdf(k, mean)` | |
| `BETA.DIST(x, a, b, TRUE)` | `rm_special_beta_inc(a, b, x)` | The argument order differs. |
| `BETA.INV(p, a, b)` | `rm_special_beta_inc_inv(a, b, p)` | The argument order differs. |
| `BINOM.DIST(k, n, p, TRUE)` | `rm_special_binomial_cdf(k, n, p)` | |
| `NEGBINOM.DIST(k, r, p, TRUE)` | `rm_special_neg_binomial_cdf(k, r, p)` | |
 Each name is a CALL with the arguments BY VALUE, then the result and the detail BY REFERENCE.


## Numbers with an uncertainty (optional)

Use this section only when an input has a standard deviation. You do not need it for plain calls.

Add `COPY RMUNCERT.` in WORKING-STORAGE, and `COPY RMUNCERT-NOTE.` and `COPY rmuncert-proc.` in the PROCEDURE DIVISION. For each input, in the order of the plain call, move the value to `RM-U-VALUE(i)` and the standard deviation to `RM-U-SD(i)`. Then `PERFORM RM-<NAME>-U`.

| Plain call | Call with uncertainty |
|---|---|
| `CALL "rm_special_gamma" USING BY VALUE WS-X BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC` | `MOVE 2.5 TO RM-U-VALUE(1)`, `MOVE 0.1 TO RM-U-SD(1)`, `PERFORM RM-GAMMA-U` |

The paragraphs call the C functions with the ending `_propagate`. `RM-U-RESULT` has the same bits as the plain result. `RM-U-RESULT-SD` is the standard deviation of the result. `RM-U-SLOPE(i)` is the slope for each input. A standard deviation of 0 means an exact input. A standard deviation that is negative, infinite or NaN gives an error status that names `std_dev`. `RM-U-STATUS` is the status of the call. The full program is `cobol/examples/measured.cob`.

### How to read the note

After each `-U` call, `RM-U-NOTE-KIND` and `RM-U-NOTE-TEXT` hold the note. `RM-NOTE-TEXT-U` is the text call.

- `RM-U-NOTE-KIND` = 0: nothing to report.
- `RM-U-NOTE-KIND` = 1 (`near_limit`): the input `RM-U-NOTE-INPUT` is within 2 standard deviations of its limit, or a formula changes near the input. The result is complete and `RM-U-STATUS` is 0. Check that the standard deviation is good enough for you.
- `RM-U-NOTE-KIND` = 2 (`unavailable`): the output cannot be given with a correct standard deviation. `RM-U-NOTE-TEXT` says why.

Plain calls do not change: their names, arguments, errors and results are the same as before.

## Airy, Bessel and stable helper functions

COBOL calls these 42 functions of the C library directly. No wrapper is needed. Each takes its inputs by value. The result and the detail record go by reference, and the return value is the status, as in "Call a function". The C names are `rm_special_<name>`: `airy`, `airy_ai`, `airy_ai_zeros`, `airy_aie`, `airy_aip`, `airy_aip_zeros`, `airy_aipe`, `airy_bi`, `airy_bi_zeros`, `airy_bie`, `airy_bip`, `airy_bip_zeros`, `airy_bipe`, `airy_scaled`, `bessel_i0`, `bessel_i0e`, `bessel_i1`, `bessel_i1e`, `bessel_i_fill`, `bessel_ie_fill`, `bessel_j0`, `bessel_j1`, `bessel_j_fill`, `bessel_k0`, `bessel_k0e`, `bessel_k1`, `bessel_k1e`, `bessel_k_fill`, `bessel_ke_fill`, `bessel_y0`, `bessel_y1`, `bessel_y_fill`, `cosm1`, `expit`, `exprel`, `hypot3`, `log1mexp`, `log1pexp`, `log1pmx`, `log_expit`, `logaddexp`, `logit`. Part 2 adds 12 more: `logsubexp`, `logsumexp`, `logsumexp_weighted`, `powm1`, `rel_entr`, `sinc`, `sinc_pi`, `spherical_bessel_j`, `spherical_bessel_y`, `sqrt1pm1`, `xlog1py`, `xlogy`. `rm_special_logsumexp` takes a pointer to the values and their count; `rm_special_logsumexp_weighted` takes the values, the weights, the count and a second result for the sign. The spherical Bessel functions take the order `n` (a 32-bit unsigned whole number) first. The test program replays the reference rows of these functions, including the error rows, and checks `logsumexp_weighted` (which has no reference rows) with one sum and one invalid input.

- Scalar functions (for example `rm_special_airy_ai`, `rm_special_bessel_j0`, `rm_special_logit`): `CALL "rm_special_bessel_j0" USING BY VALUE WS-X BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC`.
- `rm_special_logaddexp` takes two inputs by value. `rm_special_hypot3` takes three.
- `rm_special_airy` and `rm_special_airy_scaled` write four `COMP-2` values (Ai, Ai', Bi, Bi'). Give a table `OCCURS 4` as the result.
- The `_fill` functions (`rm_special_bessel_j_fill` and the five others) take `x`, then a table of `COMP-2` by reference, then its length by value (`BINARY-DOUBLE UNSIGNED`). They write the orders 0 up to the length minus 1. The `_zeros` functions take the table and the length. They write the first zeros.
- An input that is NaN, infinite or outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.

The test `cobol/tests/special_extra.cob` replays the reference files `tests/data/airy/airy.tsv`, `tests/data/bessel/bessel.tsv` and `tests/data/stable.dat` (read in place) for these functions, at the tolerance of the Rust tests. It also checks the error rows. The Rust test `tests/cobol_special_coverage.rs` runs it, and fails when one of the 54 functions is not called in `cobol/`.

These functions have no uncertain form in the C library, so COBOL has none. No function of the list is left out.

## Not in this language

Not in this language: `call_array`, `call_array_stats`, `hyp1f1`, `hyp1f1_regularized`, `ln_hyp1f1`, `hyperu`, `hyp1f1_u`, `hyperu_u`, `hyp1f1_f32`, `hyp1f1_regularized_f32`, `ln_hyp1f1_f32`, `hyperu_f32`, `expint_ei`, `expint_ein`, `expint_ei_scaled`, `log_integral`, `log_integral_offset`, `bessel_jn`, `bessel_yn`, `bessel_in`, `bessel_ine`, `bessel_kn`, `bessel_kne`, `bessel_j_nu_u`, `bessel_y_nu_u`, `bessel_i_nu_u`, `bessel_k_nu_u`, `bessel_i_nu_scaled_u`, `bessel_k_nu_scaled_u`, `lambert_w0`, `lambert_wm1`, `wright_omega`, `lambert_w0_prime`, `lambert_wm1_prime`, `wright_omega_prime`, `lambert_w0_branch`, `lambert_wm1_branch`, `lambert_w0_prime_branch`, `lambert_wm1_prime_branch`, `lambert_w0_u`, `lambert_wm1_u`, `wright_omega_u`, `faddeeva_w`, `erf_complex`, `erfc_complex`, `erfi_complex`, `voigt_profile`, `voigt_profile_dx`, `voigt_profile_dsigma`, `voigt_profile_dgamma`, `voigt_profile_u`, `hyp2f1`, `hyp2f1_regularized`, `bessel_j_zeros`, `bessel_jy_nu`, `bessel_ik_nu`, `polylog`, `fermi_dirac`, `fermi_dirac_minus_half`, `fermi_dirac_half`, `fermi_dirac_three_halves`, `bose_einstein`, `fresnel_c`, `fresnel_s`, `fresnel`, `fresnel_f`, `fresnel_g`, `sin_integral`, `sin_integral_si`, `cos_integral`, `cos_integral_cin`, `sinh_integral`, `cosh_integral`, `sin_cos_integral`, `trig_integral_f`, `trig_integral_g`, `zeta_complex`, `hurwitz_zeta_complex`, `riemann_siegel_theta`, `hardy_z`, `gram_point`, `zeta_zero`, `stieltjes_gamma`, `dirichlet_l`, `entr`, `call_batch_stats`, `call_batch_stats_f32`

The bulk call (`call_array`) is not in COBOL yet.

<!-- bessel functions of real order and zeros -->

## Bessel functions of real order and Bessel zeros

These calls take the order and the argument by value and give the result and the detail record by reference. The return value is the status.

| Call name | What it does | Inputs |
|---|---|---|
| `rm_special_bessel_j_nu`, `rm_special_bessel_y_nu` | Bessel function J or Y of real order `nu`. | `nu`: order, no unit, at most 200 in size, `COMP-2`. `x`: no unit, 0 to 100000, `COMP-2`. |
| `rm_special_bessel_i_nu`, `rm_special_bessel_k_nu` | Modified Bessel function I or K of real order `nu`. | Same. |
| `rm_special_bessel_i_nu_scaled`, `rm_special_bessel_k_nu_scaled` | `exp(-x)` times I, or `exp(x)` times K. | Same. |
| `rm_special_bessel_jy_nu`, `rm_special_bessel_ik_nu` | The pair (J, Y) or (I, K): two result fields by reference. | Same. |
| `rm_special_bessel_j_zero`, `rm_special_bessel_y_zero`, `rm_special_bessel_j_prime_zero` | The k-th positive zero of J, of Y or of the derivative of J, of whole order `n`. | `n`: 0 to 100, `k`: 1 to 1000, both `BINARY-LONG UNSIGNED`. |
| `rm_special_bessel_j_zeros` | Fills a table with the first zeros of J. | `n`, the table by reference, its length (`BINARY-DOUBLE UNSIGNED`). |

```cobol
           MOVE 0 TO WS-ZN
           MOVE 1 TO WS-ZK
           CALL "rm_special_bessel_j_zero" USING BY VALUE WS-ZN BY VALUE WS-ZK
               BY REFERENCE WS-R64 BY REFERENCE RM-DETAIL RETURNING WS-RC
      *> WS-RC is 0 and WS-R64 is 2.404825557695773
```

A value outside the limits gives the kind `RM-INVALID-INPUT`; a point that the library does not answer ("not supported") gives `RM-NO-VALUE` and the text in `RM-DETAIL`. The `_f32` forms are called through the shim made by `cobol/tools/gen_dispatch.py`. The test `cobol/tests/bessel_real.cob` replays the reference files of `tests/data/bessel_real` and `tests/data/bessel_zeros`.

## Function reference

Each function of this package has a section below. The order is the order of the function catalogue. A name that this language does not call is on the line "Not in this language" above.

### `gamma`

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

**Call:** `CALL "rm_special_gamma" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_gamma_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. It must be finite (not NaN and not infinite).

**Result:** The value of gamma at `x`. It is negative for some negative `x`.

**Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`. `RM-DETAIL` names the input.


### `ln_gamma`

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

**Call:** `CALL "rm_special_ln_gamma" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_ln_gamma_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.

**Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). `RM-DETAIL` names the input.


```cobol
           MOVE 100.0 TO WS-A(1)
           CALL "rm_special_ln_gamma" USING BY VALUE WS-A(1)
               BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC
      *> WS-RC is 0 and WS-R is 359.1342053695754
```


### `gamma_sign`

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

**Call:** `CALL "rm_special_gamma_sign" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_gamma_sign_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** `1` if gamma(x) is positive, `-1` if it is negative.

**Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). `RM-DETAIL` names the input.


### `digamma`

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

**Call:** `CALL "rm_special_digamma" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_digamma_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of digamma at `x`.

**Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). `RM-DETAIL` names the input.


### `trigamma`

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

**Call:** `CALL "rm_special_trigamma" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_trigamma_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of trigamma at `x`. It is positive for `x > 0`.

**Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). `RM-DETAIL` names the input.


### `beta`

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

**Call:** `CALL "rm_special_beta" USING BY VALUE a BY VALUE b BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_beta_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).

**Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). `RM-DETAIL` names the input.


```cobol
           MOVE 2.0 TO WS-A(1)
           MOVE 3.0 TO WS-A(2)
           CALL "rm_special_beta" USING BY VALUE WS-A(1) BY VALUE WS-A(2)
               BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC
      *> WS-RC is 0 and WS-R is 1
```


### `ln_beta`

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

**Call:** `CALL "rm_special_ln_beta" USING BY VALUE a BY VALUE b BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_ln_beta_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of ln(beta(a, b)).

**Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value). `RM-DETAIL` names the input.


### `gamma_ratio`

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

**Call:** `CALL "rm_special_gamma_ratio" USING BY VALUE a BY VALUE b BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_gamma_ratio_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `a`: no unit. It must be finite and greater than 0.
- `b`: no unit. It must be finite and greater than 0.

**Result:** The value of gamma(a) / gamma(b).

**Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). `RM-DETAIL` names the input.


### `pochhammer`

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

**Call:** `CALL "rm_special_pochhammer" USING BY VALUE x BY VALUE n BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_pochhammer_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: start of the product, no unit. It must be finite and greater than 0.
- `n`: count of factors, no unit. It must be finite and at least 0.

**Result:** The value of gamma(x + n) / gamma(x).

**Errors:** `x` is not finite or not above 0 (invalid input). `n` is not finite or below 0 (invalid input). The result is larger than the biggest number of the type (no value). `RM-DETAIL` names the input.


### `erf`

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

**Call:** `CALL "rm_special_erf" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_erf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from -1 to 1. It is 0 at `x = 0`.

**Errors:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. `RM-DETAIL` names the input.


```cobol
           MOVE 0.5 TO WS-A(1)
           CALL "rm_special_erf" USING BY VALUE WS-A(1)
               BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC
      *> WS-RC is 0 and WS-R is 0.5204998778130465.
```


### `erfc`

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

**Call:** `CALL "rm_special_erfc" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_erfc_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from 0 to 2.

**Errors:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. `RM-DETAIL` names the input.


### `erfcx`

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

**Call:** `CALL "rm_special_erfcx" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_erfcx_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A positive value. It is 1 at `x = 0`.

**Errors:** `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence). `RM-DETAIL` names the input.


### `dawson`

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

**Call:** `CALL "rm_special_dawson" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_dawson_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.

**Errors:** `x` is not finite (invalid input). `RM-DETAIL` names the input.


### `erf_inv`

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

**Call:** `CALL "rm_special_erf_inv" USING BY VALUE p BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_erf_inv_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `p`: a value of the error function, no unit. It must be finite and from -1 to 1.

**Result:** The `x` with `erf(x) = p`.

**Errors:** `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). `RM-DETAIL` names the input.


### `erfc_inv`

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

**Call:** `CALL "rm_special_erfc_inv" USING BY VALUE q BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_erfc_inv_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `q`: a value of the complementary error function, no unit. It must be finite and from 0 to 2.

**Result:** The `x` with `erfc(x) = q`.

**Errors:** `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). `RM-DETAIL` names the input.


### `gamma_p`

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

**Call:** `CALL "rm_special_gamma_p" USING BY VALUE a BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_gamma_p_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: upper limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1 (the regularized lower incomplete gamma function).

**Errors:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). `RM-DETAIL` names the input.


```cobol
           MOVE 2.0 TO WS-A(1)
           MOVE 3.0 TO WS-A(2)
           CALL "rm_special_gamma_p" USING BY VALUE WS-A(1) BY VALUE WS-A(2)
               BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC
      *> WS-RC is 0 and WS-R is 0.8008517265285443.
```


### `gamma_q`

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

**Call:** `CALL "rm_special_gamma_q" USING BY VALUE a BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_gamma_q_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: lower limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1. It is `1 - gamma_p(a, x)`.

**Errors:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). `RM-DETAIL` names the input.


### `gamma_p_inv`

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

**Call:** `CALL "rm_special_gamma_p_inv" USING BY VALUE a BY VALUE p BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_gamma_p_inv_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1.

**Result:** The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.

**Errors:** `a` or `p` is not valid (invalid input). `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge (no convergence). `RM-DETAIL` names the input.


### `gamma_q_inv`

**In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

**Call:** `CALL "rm_special_gamma_q_inv" USING BY VALUE a BY VALUE q BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_gamma_q_inv_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `q`: a chance, no unit. It must be finite and from 0 to 1.

**Result:** The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.

**Errors:** `a` or `q` is not valid (invalid input). `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge (no convergence). `RM-DETAIL` names the input.


### `beta_inc`

**In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

**Call:** `CALL "rm_special_beta_inc" USING BY VALUE a BY VALUE b BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_beta_inc_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.
- `x`: upper limit, no unit. It must be finite and from 0 to 1.

**Result:** A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.

**Errors:** `a`, `b` or `x` is not valid (invalid input). The continued fraction does not converge (no convergence). The result is not finite (no value). `RM-DETAIL` names the input.


```cobol
           MOVE 2.0 TO WS-A(1)
           MOVE 3.0 TO WS-A(2)
           MOVE 0.4 TO WS-A(3)
           CALL "rm_special_beta_inc" USING BY VALUE WS-A(1) BY VALUE WS-A(2) BY VALUE WS-A(3)
               BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC
      *> WS-RC is 0 and WS-R is 0.5248.
```


### `beta_inc_inv`

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

**Call:** `CALL "rm_special_beta_inc_inv" USING BY VALUE a BY VALUE b BY VALUE p BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_beta_inc_inv_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1. Do not use percent.

**Result:** The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.

**Errors:** `a`, `b` or `p` is not valid (invalid input). The solver does not converge (no convergence). A step has no finite value (no value). `RM-DETAIL` names the input.


### `bessel_j0`

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 0 form of [bessel_jn](#bessel_jn) (no `n` argument).

**Call:** `CALL "rm_special_bessel_j0" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_j0_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. See [bessel_jn](#bessel_jn) for the limits.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). `RM-DETAIL` names the input.


### `bessel_j1`

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 1 form of [bessel_jn](#bessel_jn) (no `n` argument).

**Call:** `CALL "rm_special_bessel_j1" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_j1_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. See [bessel_jn](#bessel_jn) for the limits.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). `RM-DETAIL` names the input.


### `bessel_y0`

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 0 form of [bessel_yn](#bessel_yn) (no `n` argument).

**Call:** `CALL "rm_special_bessel_y0" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_y0_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. See [bessel_yn](#bessel_yn) for the limits.

**Result:** The value of Y.

**Errors:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). `RM-DETAIL` names the input.


### `bessel_y1`

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 1 form of [bessel_yn](#bessel_yn) (no `n` argument).

**Call:** `CALL "rm_special_bessel_y1" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_y1_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. See [bessel_yn](#bessel_yn) for the limits.

**Result:** The value of Y.

**Errors:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). `RM-DETAIL` names the input.


### `bessel_i0`

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 0 form of [bessel_in](#bessel_in) (no `n` argument).

**Call:** `CALL "rm_special_bessel_i0" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_i0_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. See [bessel_in](#bessel_in) for the limits.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there. `RM-DETAIL` names the input.


### `bessel_i1`

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 1 form of [bessel_in](#bessel_in) (no `n` argument).

**Call:** `CALL "rm_special_bessel_i1" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_i1_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. See [bessel_in](#bessel_in) for the limits.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there. `RM-DETAIL` names the input.


### `bessel_i0e`

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 0 form of [bessel_ine](#bessel_ine) (no `n` argument).

**Call:** `CALL "rm_special_bessel_i0e" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_i0e_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. See [bessel_ine](#bessel_ine) for the limits.

**Result:** The scaled value of I.

**Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). `RM-DETAIL` names the input.


### `bessel_i1e`

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 1 form of [bessel_ine](#bessel_ine) (no `n` argument).

**Call:** `CALL "rm_special_bessel_i1e" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_i1e_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. See [bessel_ine](#bessel_ine) for the limits.

**Result:** The scaled value of I.

**Errors:** `x` is not finite or `|n|` is above 100000 (invalid input). `RM-DETAIL` names the input.


### `bessel_k0`

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 0 form of [bessel_kn](#bessel_kn) (no `n` argument).

**Call:** `CALL "rm_special_bessel_k0" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_k0_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. See [bessel_kn](#bessel_kn) for the limits.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**Errors:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). `RM-DETAIL` names the input.


### `bessel_k1`

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 1 form of [bessel_kn](#bessel_kn) (no `n` argument).

**Call:** `CALL "rm_special_bessel_k1" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_k1_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. See [bessel_kn](#bessel_kn) for the limits.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**Errors:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value). `RM-DETAIL` names the input.


### `bessel_k0e`

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 0 form of [bessel_kne](#bessel_kne) (no `n` argument).

**Call:** `CALL "rm_special_bessel_k0e" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_k0e_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. See [bessel_kne](#bessel_kne) for the limits.

**Result:** The scaled value of K.

**Errors:** As [bessel_kn](#bessel_kn), but it does not fall to 0. `RM-DETAIL` names the input.


### `bessel_k1e`

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 1 form of [bessel_kne](#bessel_kne) (no `n` argument).

**Call:** `CALL "rm_special_bessel_k1e" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_k1e_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit. See [bessel_kne](#bessel_kne) for the limits.

**Result:** The scaled value of K.

**Errors:** As [bessel_kn](#bessel_kn), but it does not fall to 0. `RM-DETAIL` names the input.


### `spherical_bessel_j`

**In plain words:** Gives the spherical Bessel function j of integer order `n`. Use it for waves in three dimensions and for scattering.

**Call:** `CALL "rm_special_spherical_bessel_j" USING BY VALUE n BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_spherical_bessel_j_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `n`: the order, a whole number from 0 to 100000.
- `x`: a real number, no unit, finite.

**Result:** The value of j. `j(n, -x) = (-1)^n j(n, x)`.

**Errors:** `x` is not finite or `n` is above 100000 (invalid input). `RM-DETAIL` names the input.


### `spherical_bessel_y`

**In plain words:** Gives the spherical Bessel function y of integer order `n`; the second solution, which grows at 0.

**Call:** `CALL "rm_special_spherical_bessel_y" USING BY VALUE n BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_spherical_bessel_y_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `n`: the order, a whole number from 0 to 100000.
- `x`: a real number, no unit, greater than 0.

**Result:** The value of y.

**Errors:** `x` is negative or not finite, or `n` is above 100000 (invalid input). `x` is 0 or the result is too large (no value). `RM-DETAIL` names the input.


### `bessel_j_fill`

**In plain words:** Fills a caller-owned slice `out` with J of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Call:** `CALL "rm_special_bessel_j_fill" USING BY VALUE x BY REFERENCE out BY VALUE len BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_j_fill_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_jn](#bessel_jn) with `n = k`. The recurrence runs in the stable direction (stable direction: backward for large orders).

**Errors:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). `RM-DETAIL` names the input.


### `bessel_y_fill`

**In plain words:** Fills a caller-owned slice `out` with Y of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Call:** `CALL "rm_special_bessel_y_fill" USING BY VALUE x BY REFERENCE out BY VALUE len BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_y_fill_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_yn](#bessel_yn) with `n = k`. The recurrence runs in the stable direction (forward).

**Errors:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). `RM-DETAIL` names the input.


### `bessel_i_fill`

**In plain words:** Fills a caller-owned slice `out` with I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Call:** `CALL "rm_special_bessel_i_fill" USING BY VALUE x BY REFERENCE out BY VALUE len BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_i_fill_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_in](#bessel_in) with `n = k`. The recurrence runs in the stable direction (backward).

**Errors:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). `RM-DETAIL` names the input.


### `bessel_ie_fill`

**In plain words:** Fills a caller-owned slice `out` with the scaled I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Call:** `CALL "rm_special_bessel_ie_fill" USING BY VALUE x BY REFERENCE out BY VALUE len BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_ie_fill_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_ine](#bessel_ine) with `n = k`. The recurrence runs in the stable direction (backward).

**Errors:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). `RM-DETAIL` names the input.


### `bessel_k_fill`

**In plain words:** Fills a caller-owned slice `out` with K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Call:** `CALL "rm_special_bessel_k_fill" USING BY VALUE x BY REFERENCE out BY VALUE len BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_k_fill_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_kn](#bessel_kn) with `n = k`. The recurrence runs in the stable direction (forward).

**Errors:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). `RM-DETAIL` names the input.


### `bessel_ke_fill`

**In plain words:** Fills a caller-owned slice `out` with the scaled K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Call:** `CALL "rm_special_bessel_ke_fill" USING BY VALUE x BY REFERENCE out BY VALUE len BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_ke_fill_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_kne](#bessel_kne) with `n = k`. The recurrence runs in the stable direction (forward).

**Errors:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value). `RM-DETAIL` names the input.


### `airy_ai`

**In plain words:** Gives the Airy function `Ai(x)`, the solution that goes to 0 for large positive `x`.

**Call:** `CALL "rm_special_airy_ai" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_ai_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ai(x)`. It underflows to 0 above about `x = 105`; use [airy_aie](#airy_aie) there.

**Errors:** `x` is not finite (invalid input). `RM-DETAIL` names the input.


### `airy_aip`

**In plain words:** Gives the derivative `Ai'(x)` of the Airy function `Ai`.

**Call:** `CALL "rm_special_airy_aip" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_aip_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ai'(x)`.

**Errors:** `x` is not finite (invalid input). `RM-DETAIL` names the input.


### `airy_bi`

**In plain words:** Gives the Airy function `Bi(x)`, the solution that grows for large positive `x`.

**Call:** `CALL "rm_special_airy_bi" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_bi_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Bi(x)`.

**Errors:** `x` is not finite (invalid input), or `Bi` does not fit in the type (above about `x = 104` for `f64`; no value). `RM-DETAIL` names the input.


### `airy_bip`

**In plain words:** Gives the derivative `Bi'(x)` of the Airy function `Bi`.

**Call:** `CALL "rm_special_airy_bip" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_bip_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Bi'(x)`.

**Errors:** `x` is not finite (invalid input), or the result does not fit in the type (no value). `RM-DETAIL` names the input.


### `airy_aie`

**In plain words:** Gives `exp(2/3 x^(3/2)) Ai(x)`, the scaled `Ai`, so that it does not underflow.

**Call:** `CALL "rm_special_airy_aie" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_aie_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value; it is near `1 / (2 sqrt(pi) x^(1/4))` for large `x`.

**Errors:** `x` is negative or not finite (invalid input). `RM-DETAIL` names the input.


### `airy_aipe`

**In plain words:** Gives `exp(2/3 x^(3/2)) Ai'(x)`, the scaled derivative of `Ai`.

**Call:** `CALL "rm_special_airy_aipe" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_aipe_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value.

**Errors:** `x` is negative or not finite (invalid input). `RM-DETAIL` names the input.


### `airy_bie`

**In plain words:** Gives `exp(-2/3 x^(3/2)) Bi(x)`, the scaled `Bi`, so that it does not overflow.

**Call:** `CALL "rm_special_airy_bie" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_bie_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value; it is near `1 / (sqrt(pi) x^(1/4))` for large `x`.

**Errors:** `x` is negative or not finite (invalid input). `RM-DETAIL` names the input.


### `airy_bipe`

**In plain words:** Gives `exp(-2/3 x^(3/2)) Bi'(x)`, the scaled derivative of `Bi`.

**Call:** `CALL "rm_special_airy_bipe" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_bipe_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value.

**Errors:** `x` is negative or not finite (invalid input). `RM-DETAIL` names the input.


### `airy`

**In plain words:** Gives `Ai(x)`, `Ai'(x)`, `Bi(x)` and `Bi'(x)` in one call.

**Call:** `CALL "rm_special_airy" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** Four `COMP-2` values (Ai, Ai', Bi, Bi'). Give a table `OCCURS 4` as the result.

**Errors:** `x` is not finite (invalid input), or `Bi` or `Bi'` does not fit in the type (no value). `RM-DETAIL` names the input.


### `airy_scaled`

**In plain words:** Gives the four scaled values `(exp(z) Ai, exp(z) Ai', exp(-z) Bi, exp(-z) Bi')`, `z = 2/3 x^(3/2)`, in one call.

**Call:** `CALL "rm_special_airy_scaled" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_scaled_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** Four `COMP-2` values (Ai, Ai', Bi, Bi'). Give a table `OCCURS 4` as the result.

**Errors:** `x` is negative or not finite (invalid input). `RM-DETAIL` names the input.


### `airy_ai_zeros`

**In plain words:** Fills a slice with the first zeros of `Ai`, from the nearest to 0 downward. All are negative.

**Call:** `CALL "rm_special_airy_ai_zeros" USING BY REFERENCE out BY VALUE len BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_ai_zeros_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**Errors:** `out` is longer than 100000 (invalid input), or a refinement does not converge. `RM-DETAIL` names the input.


### `airy_aip_zeros`

**In plain words:** Fills a slice with the first zeros of `Ai'`, from the nearest to 0 downward. All are negative.

**Call:** `CALL "rm_special_airy_aip_zeros" USING BY REFERENCE out BY VALUE len BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_aip_zeros_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**Errors:** `out` is longer than 100000 (invalid input), or a refinement does not converge. `RM-DETAIL` names the input.


### `airy_bi_zeros`

**In plain words:** Fills a slice with the first zeros of `Bi`, from the nearest to 0 downward. All are negative.

**Call:** `CALL "rm_special_airy_bi_zeros" USING BY REFERENCE out BY VALUE len BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_bi_zeros_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**Errors:** `out` is longer than 100000 (invalid input), or a refinement does not converge. `RM-DETAIL` names the input.


### `airy_bip_zeros`

**In plain words:** Fills a slice with the first zeros of `Bi'`, from the nearest to 0 downward. All are negative.

**Call:** `CALL "rm_special_airy_bip_zeros" USING BY REFERENCE out BY VALUE len BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_airy_bip_zeros_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**Errors:** `out` is longer than 100000 (invalid input), or a refinement does not converge. `RM-DETAIL` names the input.


### `bessel_j_zero`

**In plain words:** Gives the k-th positive zero of the Bessel function J of order `n`. Use it for the vibration modes of a round membrane.

**Call:** `CALL "rm_special_bessel_j_zero" USING BY VALUE n BY VALUE k BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_j_zero_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `k`: the index of the zero, from 1 to 1000.

**Result:** A real number, no unit (the zero, as the argument `x` of the Bessel function).

**Errors:** `n` is above 100, `k` is 0 or above 1000 (not supported). `RM-DETAIL` names the input.


### `bessel_y_zero`

**In plain words:** Gives the k-th positive zero of the Bessel function Y of order `n`.

**Call:** `CALL "rm_special_bessel_y_zero" USING BY VALUE n BY VALUE k BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_y_zero_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `k`: the index of the zero, from 1 to 1000.

**Result:** A real number, no unit (the zero, as the argument `x` of the Bessel function).

**Errors:** `n` is above 100, `k` is 0 or above 1000 (not supported). `RM-DETAIL` names the input.


### `bessel_j_prime_zero`

**In plain words:** Gives the k-th positive zero of the derivative of J of order `n`. Use it for the cut-off of the TE modes of a round waveguide.

**Call:** `CALL "rm_special_bessel_j_prime_zero" USING BY VALUE n BY VALUE k BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_j_prime_zero_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `k`: the index of the zero, from 1 to 1000.

**Result:** A real number, no unit (the zero, as the argument `x` of the Bessel function).

**Errors:** `n` is above 100, `k` is 0 or above 1000 (not supported). `RM-DETAIL` names the input.


### `bessel_i_nu`

**In plain words:** Gives the modified Bessel function I of real order `nu`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Call:** `CALL "rm_special_bessel_i_nu" USING BY VALUE nu BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_i_nu_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** I_nu(x); for the pair, a tuple of two numbers.

**Errors:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported). `RM-DETAIL` names the input.


### `bessel_j_nu`

**In plain words:** Gives the Bessel function J of real order `nu`. Use it for heat conduction in wedges and Airy-type solutions.

**Call:** `CALL "rm_special_bessel_j_nu" USING BY VALUE nu BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_j_nu_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** J_nu(x). At `x = 0`: 1 for `nu = 0`, 0 for `nu > 0`.

**Errors:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported". `RM-DETAIL` names the input.


### `bessel_y_nu`

**In plain words:** Gives the Bessel function Y of real order `nu`; it gives `-infinity` at `x = 0` for `nu >= 0`.

**Call:** `CALL "rm_special_bessel_y_nu" USING BY VALUE nu BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_y_nu_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** Y_nu(x).

**Errors:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported". The result outside the range of `f64` (small `x`, large `nu`) is an error, as for `bessel_yn`. `RM-DETAIL` names the input.


### `bessel_k_nu`

**In plain words:** Gives the modified Bessel function K of real order `nu`; it gives `+infinity` at `x = 0`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Call:** `CALL "rm_special_bessel_k_nu" USING BY VALUE nu BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_k_nu_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** K_nu(x); for the pair, a tuple of two numbers.

**Errors:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported). `RM-DETAIL` names the input.


### `bessel_i_nu_scaled`

**In plain words:** Gives `exp(-x)` times [bessel_i_nu](#bessel_i_nu); it does not overflow for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Call:** `CALL "rm_special_bessel_i_nu_scaled" USING BY VALUE nu BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_i_nu_scaled_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** exp(-x) I_nu(x); for the pair, a tuple of two numbers.

**Errors:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported). `RM-DETAIL` names the input.


### `bessel_k_nu_scaled`

**In plain words:** Gives `exp(x)` times [bessel_k_nu](#bessel_k_nu); it does not fall to 0 for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Call:** `CALL "rm_special_bessel_k_nu_scaled" USING BY VALUE nu BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_bessel_k_nu_scaled_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** exp(x) K_nu(x); for the pair, a tuple of two numbers.

**Errors:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported). `RM-DETAIL` names the input.


### `chi2_cdf`

**In plain words:** Chance that a chi-square value with `k` degrees of freedom is at most `x`.

**Call:** `CALL "rm_special_chi2_cdf" USING BY VALUE x BY VALUE k BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_chi2_cdf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.
- `k`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `chi2_sf`

**In plain words:** Chance that a chi-square value is above `x`: the p-value of a chi-square test.

**Call:** `CALL "rm_special_chi2_sf" USING BY VALUE x BY VALUE k BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_chi2_sf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.
- `k`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `chi_square_quantile`

**In plain words:** The `x` where the chi-square chance of at most `x` is `p`.

**Call:** `CALL "rm_special_chi_square_quantile" USING BY VALUE p BY VALUE k BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_chi_square_quantile_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `p`: COMP-2, by value. No unit.
- `k`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `chi_square_quantile_upper`

**In plain words:** The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value.

**Call:** `CALL "rm_special_chi_square_quantile_upper" USING BY VALUE q BY VALUE k BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_chi_square_quantile_upper_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `q`: COMP-2, by value. No unit.
- `k`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `gamma_dist_cdf`

**In plain words:** Chance that a gamma value is at most `x`.

**Call:** `CALL "rm_special_gamma_dist_cdf" USING BY VALUE x BY VALUE shape BY VALUE scale BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_gamma_dist_cdf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.
- `shape`: COMP-2, by value. No unit.
- `scale`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `gamma_dist_sf`

**In plain words:** Chance that a gamma value is above `x`.

**Call:** `CALL "rm_special_gamma_dist_sf" USING BY VALUE x BY VALUE shape BY VALUE scale BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_gamma_dist_sf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.
- `shape`: COMP-2, by value. No unit.
- `scale`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `gamma_dist_quantile`

**In plain words:** The `x` where the gamma chance of at most `x` is `p`.

**Call:** `CALL "rm_special_gamma_dist_quantile" USING BY VALUE p BY VALUE shape BY VALUE scale BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_gamma_dist_quantile_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `p`: COMP-2, by value. No unit.
- `shape`: COMP-2, by value. No unit.
- `scale`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `poisson_cdf`

**In plain words:** Chance of at most `k` events when `mean` events are expected.

**Call:** `CALL "rm_special_poisson_cdf" USING BY VALUE k BY VALUE mean BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_poisson_cdf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `k`: COMP-2, by value. No unit.
- `mean`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `poisson_sf`

**In plain words:** Chance of more than `k` events when `mean` events are expected.

**Call:** `CALL "rm_special_poisson_sf" USING BY VALUE k BY VALUE mean BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_poisson_sf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `k`: COMP-2, by value. No unit.
- `mean`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `student_t_sf`

**In plain words:** Chance that a Student t value is above `t`.

**Call:** `CALL "rm_special_student_t_sf" USING BY VALUE t BY VALUE df BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_student_t_sf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `t`: COMP-2, by value. No unit.
- `df`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `student_t_ppf`

**In plain words:** The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text).

**Call:** `CALL "rm_special_student_t_ppf" USING BY VALUE p BY VALUE df BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_student_t_ppf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `p`: COMP-2, by value. No unit.
- `df`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `student_t_two_sided_quantile`

**In plain words:** Critical value of a two-sided Student t interval.

**Call:** `CALL "rm_special_student_t_two_sided_quantile" USING BY VALUE confidence BY VALUE df BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_student_t_two_sided_quantile_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `confidence`: COMP-2, by value. No unit.
- `df`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `f_quantile`

**In plain words:** The `x` where the F chance of at most `x` is `p`.

**Call:** `CALL "rm_special_f_quantile" USING BY VALUE p BY VALUE d1 BY VALUE d2 BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_f_quantile_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `p`: COMP-2, by value. No unit.
- `d1`: COMP-2, by value. No unit.
- `d2`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `f_quantile_upper`

**In plain words:** The `x` where the F chance of more than `x` is `q` (an F critical value).

**Call:** `CALL "rm_special_f_quantile_upper" USING BY VALUE q BY VALUE d1 BY VALUE d2 BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_f_quantile_upper_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `q`: COMP-2, by value. No unit.
- `d1`: COMP-2, by value. No unit.
- `d2`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `binomial_sf`

**In plain words:** Chance of more than `k` successes in `n` trials.

**Call:** `CALL "rm_special_binomial_sf" USING BY VALUE k BY VALUE n BY VALUE p BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_binomial_sf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `k`: COMP-2, by value. No unit.
- `n`: COMP-2, by value. No unit.
- `p`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `neg_binomial_cdf`

**In plain words:** Chance of at most `k` failures before the `r`-th success.

**Call:** `CALL "rm_special_neg_binomial_cdf" USING BY VALUE k BY VALUE r BY VALUE p BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_neg_binomial_cdf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `k`: COMP-2, by value. No unit.
- `r`: COMP-2, by value. No unit.
- `p`: COMP-2, by value. No unit.

**Result:** A real number; for a chance, from 0 to 1.

**Errors:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value). `RM-DETAIL` names the input.


### `log1pexp`

**In plain words:** Gives ln(1 + e^x). Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_log1pexp" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_log1pexp_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit.

**Result:** A positive number.

**Errors:** Never. NaN gives NaN. `RM-DETAIL` names the input.


```cobol
           MOVE -40.0 TO WS-A(1)
           CALL "rm_special_log1pexp" USING BY VALUE WS-A(1)
               BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC
      *> WS-RC is 0 and WS-R is 4.248354255291589e-18.
```


### `log1mexp`

**In plain words:** Gives ln(1 - e^x) for x at most 0. Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_log1mexp" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_log1mexp_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit, at most 0.

**Result:** A value at most 0; `-infinity` at `x = 0`.

**Errors:** `x` above 0 or NaN (invalid input). `RM-DETAIL` names the input.


### `logaddexp`

**In plain words:** Gives ln(e^a + e^b). Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_logaddexp" USING BY VALUE a BY VALUE b BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_logaddexp_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `a`: COMP-2, by value. No unit.
- `b`: COMP-2, by value. No unit.

**Result:** A real number.

**Errors:** Never. NaN gives NaN. `RM-DETAIL` names the input.


### `logsubexp`

**In plain words:** Gives ln(e^a - e^b) for a at least b. Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_logsubexp" USING BY VALUE a BY VALUE b BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_logsubexp_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `a`: COMP-2, by value. No unit.
- `b`: COMP-2, by value. No unit.

**Result:** A real number; `-infinity` when `a = b`.

**Errors:** `a` below `b`, NaN, or `a = b = +infinity` (invalid input). `RM-DETAIL` names the input.


### `logsumexp`

**In plain words:** Gives ln of the sum of e^x_i over a slice. Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_logsumexp" USING BY REFERENCE x BY VALUE len BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_logsumexp_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `xs`: a slice of real numbers, no unit.

**Result:** A real number. The empty slice gives `-infinity`; a `+infinity` member gives `+infinity`; a NaN member gives NaN.

**Errors:** Never. `RM-DETAIL` names the input.


### `logit`

**In plain words:** Gives ln(p / (1 - p)). Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_logit" USING BY VALUE p BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_logit_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `p`: a real number, no unit, from 0 to 1.

**Result:** A real number; `-infinity` at 0 and `+infinity` at 1.

**Errors:** `p` outside 0 to 1, or NaN (invalid input). `RM-DETAIL` names the input.


### `expit`

**In plain words:** Gives 1 / (1 + e^-x), the logistic function. Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_expit" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_expit_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit.

**Result:** A number from 0 to 1.

**Errors:** Never. NaN gives NaN. `RM-DETAIL` names the input.


### `log_expit`

**In plain words:** Gives ln(expit(x)). Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_log_expit" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_log_expit_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit.

**Result:** A number at most 0.

**Errors:** Never. NaN gives NaN. `RM-DETAIL` names the input.


### `xlogy`

**In plain words:** Gives x ln y, with 0 when x = 0. Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_xlogy" USING BY VALUE x BY VALUE y BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_xlogy_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.
- `y`: COMP-2, by value. No unit.

**Result:** A real number.

**Errors:** Never. A negative `y` gives NaN. `RM-DETAIL` names the input.


### `xlog1py`

**In plain words:** Gives x ln(1 + y), with 0 when x = 0. Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_xlog1py" USING BY VALUE x BY VALUE y BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_xlog1py_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.
- `y`: COMP-2, by value. No unit.

**Result:** A real number.

**Errors:** Never. `RM-DETAIL` names the input.


### `rel_entr`

**In plain words:** Gives x ln(x / y). Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_rel_entr" USING BY VALUE x BY VALUE y BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_rel_entr_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.
- `y`: COMP-2, by value. No unit.

**Result:** `x ln(x/y)` for both above 0; 0 for `x = 0` and `y >= 0`; else `+infinity`.

**Errors:** Never. `RM-DETAIL` names the input.


### `sinc`

**In plain words:** Gives sin(x) / x. Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_sinc" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_sinc_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number in radian.

**Result:** A number from about -0.22 to 1; 1 at 0; 0 for infinite `x`.

**Errors:** Never. `RM-DETAIL` names the input.


### `sinc_pi`

**In plain words:** Gives sin(pi x) / (pi x), the NumPy sinc. Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_sinc_pi" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_sinc_pi_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number in half turns.

**Result:** A number from about -0.22 to 1; exact 0 at the whole numbers other than 0.

**Errors:** Never. `RM-DETAIL` names the input.


### `cosm1`

**In plain words:** Gives cos(x) - 1. Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_cosm1" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_cosm1_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number in radian.

**Result:** A number from -2 to 0.

**Errors:** Never. `RM-DETAIL` names the input.


### `exprel`

**In plain words:** Gives (e^x - 1) / x. Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_exprel" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_exprel_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit.

**Result:** A positive number; 1 at 0.

**Errors:** Never. `RM-DETAIL` names the input.


### `powm1`

**In plain words:** Gives x^y - 1. Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_powm1" USING BY VALUE x BY VALUE y BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_powm1_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.
- `y`: COMP-2, by value. No unit.

**Result:** A real number.

**Errors:** NaN, or `x` below 0 with a non-whole `y` (invalid input). `RM-DETAIL` names the input.


### `sqrt1pm1`

**In plain words:** Gives sqrt(1 + x) - 1. Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_sqrt1pm1" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_sqrt1pm1_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit, at least -1.

**Result:** A number at least -1.

**Errors:** `x` below -1 or NaN (invalid input). `RM-DETAIL` names the input.


### `log1pmx`

**In plain words:** Gives ln(1 + x) - x. Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_log1pmx" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_log1pmx_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: a real number, no unit, above -1.

**Result:** A number at most 0; `-infinity` for `x = +infinity`.

**Errors:** `x` at most -1 or NaN (invalid input). `RM-DETAIL` names the input.


### `hypot3`

**In plain words:** Gives sqrt(x^2 + y^2 + z^2). Use it where the plain formula loses digits.

**Call:** `CALL "rm_special_hypot3" USING BY VALUE x BY VALUE y BY VALUE z BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_hypot3_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.
- `y`: COMP-2, by value. No unit.
- `z`: COMP-2, by value. No unit.

**Result:** A number at least 0, in the unit of the inputs.

**Errors:** Never. An infinite input gives `+infinity`, else NaN gives NaN. `RM-DETAIL` names the input.


### `binomial`

**In plain words:** Gives the binomial coefficient: the number of ways to choose `k` items from `n`, for real `n` and `k`.

**Call:** `CALL "rm_special_binomial" USING BY VALUE n BY VALUE k BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_binomial_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `n`: COMP-2, by value. No unit.
- `k`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `ln_binomial`

**In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store.

**Call:** `CALL "rm_special_ln_binomial" USING BY VALUE n BY VALUE k BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_ln_binomial_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `n`: COMP-2, by value. No unit.
- `k`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `ln_pochhammer`

**In plain words:** Gives the natural logarithm of the rising product `x (x+1) ... (x+n-1)`. Use it when the product is too big to store.

**Call:** `CALL "rm_special_ln_pochhammer" USING BY VALUE x BY VALUE n BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_ln_pochhammer_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.
- `n`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `expint_e1`

**In plain words:** Gives the exponential integral E1 of `x`, the integral from `x` to infinity of exp(-t)/t.

**Call:** `CALL "rm_special_expint_e1" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_expint_e1_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `student_t_cdf`

**In plain words:** Gives the chance that a Student t variable with `df` degrees of freedom is at or below `t`.

**Call:** `CALL "rm_special_student_t_cdf" USING BY VALUE df BY VALUE t BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_student_t_cdf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `df`: COMP-2, by value. No unit.
- `t`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `normal_quantile`

**In plain words:** Gives the value `x` where the normal distribution has the lower chance `p`. It is the inverse of `normal_cdf`.

**Call:** `CALL "rm_special_normal_quantile" USING BY VALUE p BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_normal_quantile_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `p`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `normal_quantile_upper`

**In plain words:** Gives the value `x` where the normal distribution has the upper chance `q`. Use it for a small upper tail.

**Call:** `CALL "rm_special_normal_quantile_upper" USING BY VALUE q BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_normal_quantile_upper_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `q`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `ln_normal_quantile`

**In plain words:** Gives the value `x` where the logarithm of the normal lower chance is `ln_p`. Use it when the chance is too small to store.

**Call:** `CALL "rm_special_ln_normal_quantile" USING BY VALUE ln_p BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_ln_normal_quantile_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `ln_p`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `erfi`

**In plain words:** Gives the imaginary error function: erf of an imaginary argument, divided by i.

**Call:** `CALL "rm_special_erfi" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_erfi_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `ln_erfc`

**In plain words:** Gives the natural logarithm of erfc(x) without underflow in the tail.

**Call:** `CALL "rm_special_ln_erfc" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_ln_erfc_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `normal_cdf`

**In plain words:** Gives the chance that a standard normal variable is at or below `x`.

**Call:** `CALL "rm_special_normal_cdf" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_normal_cdf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `ln_normal_cdf`

**In plain words:** Gives the natural logarithm of the standard normal chance at or below `x`. It does not underflow in the tail.

**Call:** `CALL "rm_special_ln_normal_cdf" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_ln_normal_cdf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `beta_inc_c`

**In plain words:** COBOL calls `rm_special_beta_inc_c` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_beta_inc_c" USING BY VALUE a BY VALUE b BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_beta_inc_c_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `a`: COMP-2, by value. No unit.
- `b`: COMP-2, by value. No unit.
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `binomial_cdf`

**In plain words:** COBOL calls `rm_special_binomial_cdf` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_binomial_cdf" USING BY VALUE k BY VALUE n BY VALUE p BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_binomial_cdf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `k`: COMP-2, by value. No unit.
- `n`: COMP-2, by value. No unit.
- `p`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `dilog`

**In plain words:** COBOL calls `rm_special_dilog` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_dilog" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_dilog_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `dirichlet_eta`

**In plain words:** COBOL calls `rm_special_dirichlet_eta` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_dirichlet_eta" USING BY VALUE s BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_dirichlet_eta_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `s`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `expint_en`

**In plain words:** COBOL calls `rm_special_expint_en` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_expint_en" USING BY VALUE n BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_expint_en_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `n`: BINARY-LONG UNSIGNED, by value. No unit.
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `f_cdf`

**In plain words:** COBOL calls `rm_special_f_cdf` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_f_cdf" USING BY VALUE d1 BY VALUE d2 BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_f_cdf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `d1`: COMP-2, by value. No unit.
- `d2`: COMP-2, by value. No unit.
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `f_sf`

**In plain words:** COBOL calls `rm_special_f_sf` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_f_sf" USING BY VALUE d1 BY VALUE d2 BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_f_sf_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `d1`: COMP-2, by value. No unit.
- `d2`: COMP-2, by value. No unit.
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `hurwitz_zeta`

**In plain words:** COBOL calls `rm_special_hurwitz_zeta` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_hurwitz_zeta" USING BY VALUE s BY VALUE q BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_hurwitz_zeta_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `s`: COMP-2, by value. No unit.
- `q`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `logsumexp_weighted`

**In plain words:** COBOL calls `rm_special_logsumexp_weighted` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_logsumexp_weighted" USING BY REFERENCE x BY REFERENCE w BY VALUE len BY REFERENCE out BY REFERENCE sign BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_logsumexp_weighted_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2 table, by reference. No unit.
- `w`: COMP-2 table, by reference. No unit.
- `len`: BINARY-DOUBLE UNSIGNED, by value. No unit.

**Result:** The call writes the table that the caller gives.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `polygamma`

**In plain words:** COBOL calls `rm_special_polygamma` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_polygamma" USING BY VALUE n BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_polygamma_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `n`: BINARY-LONG UNSIGNED, by value. No unit.
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `struve_h0`

**In plain words:** COBOL calls `rm_special_struve_h0` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_struve_h0" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_struve_h0_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `struve_h1`

**In plain words:** COBOL calls `rm_special_struve_h1` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_struve_h1" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_struve_h1_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `struve_l0`

**In plain words:** COBOL calls `rm_special_struve_l0` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_struve_l0" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_struve_l0_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `struve_l1`

**In plain words:** COBOL calls `rm_special_struve_l1` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_struve_l1" USING BY VALUE x BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_struve_l1_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `x`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `zeta`

**In plain words:** COBOL calls `rm_special_zeta` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_zeta" USING BY VALUE s BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_zeta_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `s`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


### `zetac`

**In plain words:** COBOL calls `rm_special_zetac` in the C library. The shared call rules are in the sections above.

**Call:** `CALL "rm_special_zetac" USING BY VALUE s BY REFERENCE out BY REFERENCE RM-DETAIL RETURNING status`. The status is `BINARY-LONG`. The status is 0 when the call works. The `_f32` form is `CALL "rm_special_zetac_f32"` with `COMP-1` in place of each `COMP-2`.

**Inputs:**
- `s`: COMP-2, by value. No unit.

**Result:** One `COMP-2` result.

**Errors:** An input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`. A pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input.


## Release notes

- **Unreleased:** each function that COBOL calls has its own section. A function of the catalogue that COBOL does not call is named on the line "Not in this language".

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Character information, function lookup and bulk summaries

These calls use the C ABI directly. `BINARY-LONG` is a signed 32-bit
integer; add `UNSIGNED` for character arguments and properties. On a
64-bit C ABI, use `BINARY-DOUBLE UNSIGNED` for lengths, row numbers and
counts (`size_t` and `uint64_t`). Values are `COMP-2`. Pointers are
`USAGE POINTER`. Each example returns its status in `WS-RC` (`BINARY-LONG`),
except `function_count` and `function_arity`, whose return values are data.
The bulk and lookup functions have no detail argument.

### `dirichlet_character_value`

Gives the real and imaginary parts of the character with Conrey label
`q, n`, evaluated at the whole number `m`. Declare `WS-Q`, `WS-N` and
`WS-M` as `BINARY-LONG UNSIGNED` and `WS-COMPLEX` as a group of two
`COMP-2` fields, real part first.

```cobol
           CALL "rm_special_dirichlet_character_value" USING
               BY VALUE WS-Q WS-N WS-M
               BY REFERENCE WS-COMPLEX RM-DETAIL RETURNING WS-RC
```

A bad modulus or label returns invalid input; `RM-DETAIL` names the input.

### `dirichlet_character_info`

Gives four `BINARY-LONG UNSIGNED` fields in `WS-PROPS`: principal (1 or 0),
even (1 or 0), order and conductor, in that order. `q, n` label the character.

```cobol
           CALL "rm_special_dirichlet_character_info" USING
               BY VALUE WS-Q WS-N BY REFERENCE WS-PROPS RM-DETAIL
               RETURNING WS-RC
```

A bad modulus or label returns invalid input with the detail record.

### `function_count`

Gives the number of table functions. Their ids run from zero to this count
minus one. `WS-COUNT` is `BINARY-LONG`.

```cobol
           CALL "rm_special_function_count" RETURNING WS-COUNT
```

### `function_id`

Finds a table function by its NUL-terminated name. `WS-NAME` is a `PIC X`
buffer and `WS-ID` is `BINARY-LONG`. An unknown name returns 1 and leaves
`WS-ID` unchanged; a null pointer returns 4.

```cobol
           MOVE Z"normal_cdf" TO WS-NAME
           CALL "rm_special_function_id" USING
               BY REFERENCE WS-NAME WS-ID RETURNING WS-RC
```

### `function_name`

Copies the NUL-terminated name for `WS-ID` to a `PIC X` buffer.
`WS-CAPACITY` is its byte capacity, as `BINARY-DOUBLE UNSIGNED` on a 64-bit
C ABI. An unknown id or capacity too small for the name and NUL returns 1
and writes nothing. A null buffer returns 4.

```cobol
           CALL "rm_special_function_name" USING BY VALUE WS-ID
               BY REFERENCE WS-NAME BY VALUE WS-CAPACITY
               RETURNING WS-RC
```

### `function_arity`

Gives the number of input columns for `WS-ID`, or -1 for an unknown id.
`WS-ARITY` is `BINARY-LONG`.

```cobol
           CALL "rm_special_function_arity" USING BY VALUE WS-ID
               RETURNING WS-ARITY
```

### `call_batch`

Evaluates a table function over `WS-ROWS` rows. `WS-INPUTS` is a group of
`USAGE POINTER` fields, each pointing at a contiguous input column of
`COMP-2` values. `WS-OUTPUTS` holds one pointer to the result column.
`WS-STATUS` is a table of `BINARY-LONG`, one per row. Set the pointers with
`SET ... TO ADDRESS OF ...`. Row and column counts are
`BINARY-DOUBLE UNSIGNED` on a 64-bit C ABI.

```cobol
           CALL "rm_special_call_batch" USING BY VALUE WS-ID
               WS-ROWS WS-N-INPUTS BY REFERENCE WS-INPUTS
               BY VALUE WS-N-OUTPUTS BY REFERENCE WS-OUTPUTS WS-STATUS
               RETURNING WS-RC
```

A bad row gets NaN and a nonzero row status. An unknown id or wrong column
count returns 1; null required pointers return 4. These call errors write
nothing. The successful call status is 0 even when individual rows fail.

### `summary_init`

`COPY RMSUMMARY.` declares an opaque `RM-SUMMARY` record. Do not inspect or
change its state fields. Initialize each record before it is used, including
each record of a contiguous table. `WS-N` here is a count, declared
`BINARY-DOUBLE UNSIGNED` on a 64-bit C ABI.

```cobol
           CALL "rm_special_summary_init" USING BY REFERENCE RM-SUMMARY
               BY VALUE WS-N RETURNING WS-RC
```

Returns 0, or 4 for a null summary pointer.

### `summary_values_get`

`COPY RMVALUES.` declares `RM-VALUES`: count of finite results, failed
count, mean, sample standard deviation, minimum row and value, maximum row
and value. The counts and row numbers are unsigned 64-bit integers; the
other fields are `COMP-2`. Row numbers refer to the whole input file.
The mean and extremes are NaN for no finite results; the deviation is NaN
for fewer than two finite results.

```cobol
           CALL "rm_special_summary_values_get" USING
               BY REFERENCE RM-SUMMARY RM-VALUES RETURNING WS-RC
```

Returns 0, or 4 for a null pointer.

### `summary_merge`

Combines two initialized summaries into the first. Make a second record
with `COPY RMSUMMARY REPLACING ==RM-SUMMARY== BY ==WS-OTHER==.`.

```cobol
           CALL "rm_special_summary_merge" USING
               BY REFERENCE RM-SUMMARY WS-OTHER RETURNING WS-RC
```

Returns 0, 4 for a null pointer, or 1 if both records are the same.

### `bulk_stats_merge`

`COPY RMBULK.` declares the C statistics record for a 64-bit C ABI.
Initialize the record, set all unused pointer fields to NULL and set
`RM-SIZE` to `FUNCTION LENGTH(RM-BULK)`. Set `RM-SUMMARY-PTR` to an
initialized summary, or NULL to omit it. The remaining fields describe
optional limit counters, histogram bins and group summaries, in C header
order. Pointer fields address caller-owned contiguous tables that must
remain valid throughout a call. A limit record has a `COMP-2` limit then
two unsigned 64-bit counters. Bins hold unsigned 64-bit counters; group
ids hold unsigned 32-bit integers. Initialize counters to zero and each
group summary with `summary_init`.

Declare the second statistics record with
`COPY RMBULK REPLACING ==RM-BULK== BY ==WS-OTHER==.`. Both records must
have matching optional parts, limit values, bin count and edges, and
group count. They must not share summary or counter storage.

```cobol
           CALL "rm_special_bulk_stats_merge" USING
               BY REFERENCE RM-BULK WS-OTHER RETURNING WS-RC
```

Returns 0, 4 for a null pointer, or 1 for incompatible records (no change).
The record is for the 64-bit ABI; do not pass it to a 32-bit C library.

`cobol/tests/metadata_bulk.cob` replays
`tests/data/zeta_complex/dirichlet_characters.tsv` and the `normal_cdf` rows
of `tests/data/erfi_normal.tsv`. It round trips every table function name,
checks invalid calls, and compares whole-input statistics with merged
summaries through both merge calls. All statistics are calculated by the
C library.
