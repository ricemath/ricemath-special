# Ricemath Special for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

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

`gamma_sign` (the sign of gamma, +1 or -1) is a plain call only: `CALL "rm_special_gamma_sign" USING BY VALUE WS-X BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC`. It has no `-U` form because a sign has no slope. The tests replay its fixture rows.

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

Not in this language: call_array, call_array_stats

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
