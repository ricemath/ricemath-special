# ricemath-special for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

## What it does

This library calculates special functions on real numbers. Examples are the gamma function, the error function, the incomplete gamma and beta functions and the zeta function.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `rm_gamma_q`.
Each function checks its inputs. When an input is not valid, you get an R error and not a wrong number.
The R package calls the C library of ricemath-special, so it gives the same numbers as the other languages.

## Install

The package is not on CRAN. You build it from the source. These steps are tested on Linux.
You need R, a C compiler and Rust (with `cargo`).

```sh
git clone https://github.com/ricemath/ricemath-special
cd ricemath-special
cargo build --release -p ricemath-special-capi
export RICEMATH_SPECIAL_INCLUDE="$PWD/capi/include"
export RICEMATH_SPECIAL_LIBRARY="$PWD/target/release/libricemath_special_capi.a"
R CMD INSTALL r
```

## Example

A test gives a chi-squared value of 7.8 with 3 degrees of freedom. The p-value is `rm_gamma_q(3 / 2, 7.8 / 2)`.
The last lines show an input that is not valid.

```r
library(ricemathspecial)

p <- rm_gamma_q(3 / 2, 7.8 / 2)
print(p, digits = 10)
print(rm_gamma(5))

tryCatch(rm_gamma_p(-1, 2), ricemath_invalid_input = function(e) {
  print(e$field)
  print(conditionMessage(e))
})
```

```text
[1] 0.05033109786
[1] 24
[1] "a"
[1] "gamma_p: invalid_input (a): must be finite and greater than 0"
```

## How to call a function

- Each function starts with `rm_`, so that it does not hide a function of R such as `gamma` or `beta`.
- Each argument is one number. Use `vapply` to work on a vector.
- Each result is one number.
- Each function has a second form with `_f32` at the end, for example `rm_gamma_f32`. It calculates in single precision.
- `rm_version()` gives the version of the C library.

<!-- distribution functions -->

## Distribution functions

These functions give the tail and quantile of a named distribution. Each has an `_f32` form with the same arguments. An error raises an R condition of class `ricemath_invalid_input` or `ricemath_no_value`.

| Call | What it does | Inputs |
|---|---|---|
| `rm_chi2_cdf(x, k)` | Chance that a chi-square value with `k` degrees of freedom is at most `x`. | `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, no unit, finite and greater than 0. |
| `rm_chi2_sf(x, k)` | Chance that a chi-square value is above `x`: the p-value of a chi-square test. | `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, finite and greater than 0. |
| `rm_chi_square_quantile(p, k)` | The `x` where the chi-square chance of at most `x` is `p`. | `p`: chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0. |
| `rm_chi_square_quantile_upper(q, k)` | The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value. | `q`: upper-tail chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0. |
| `rm_poisson_cdf(k, mean)` | Chance of at most `k` events when `mean` events are expected. | `k`: whole number of events, 0 or more. `mean`: expected count, finite and at least 0. |
| `rm_poisson_sf(k, mean)` | Chance of more than `k` events when `mean` events are expected. | As `poisson_cdf`. |
| `rm_student_t_sf(t, df)` | Chance that a Student t value is above `t`. | `t`: finite, no unit. `df`: degrees of freedom, finite and greater than 0. |
| `rm_student_t_ppf(p, df)` | The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text). | `p`: chance, greater than 0 and less than 1. `df`: finite and greater than 0. |
| `rm_student_t_two_sided_quantile(confidence, df)` | Critical value of a two-sided Student t interval. | `confidence`: from 0 to 1. `df`: finite and greater than 0. |
| `rm_gamma_dist_cdf(x, shape, scale)` | Chance that a gamma value is at most `x`. | `x`: value in the unit of `scale`, finite and at least 0. `shape` and `scale`: finite and greater than 0. |
| `rm_gamma_dist_sf(x, shape, scale)` | Chance that a gamma value is above `x`. | As `gamma_dist_cdf`. |
| `rm_gamma_dist_quantile(p, shape, scale)` | The `x` where the gamma chance of at most `x` is `p`. | `p`: chance from 0 to 1. `shape` and `scale`: finite and greater than 0; the result has the unit of `scale`. |
| `rm_f_quantile(p, d1, d2)` | The `x` where the F chance of at most `x` is `p`. | `p`: from 0 to 1. `d1`, `d2`: degrees of freedom, finite and greater than 0. |
| `rm_f_quantile_upper(q, d1, d2)` | The `x` where the F chance of more than `x` is `q` (an F critical value). | `q`: from 0 to 1. `d1`, `d2`: finite and greater than 0. |
| `rm_binomial_sf(k, n, p)` | Chance of more than `k` successes in `n` trials. | `k`, `n`: whole numbers, `n` at least 0. `p`: success chance from 0 to 1. |
| `rm_neg_binomial_cdf(k, r, p)` | Chance of at most `k` failures before the `r`-th success. | `k`: whole number, 0 or more. `r`: finite and greater than 0. `p`: success chance from 0 to 1. |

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


## How to read an error

A rejected input raises an R error. R does not stop, and you can catch the error with `tryCatch`.
Each error has the class `ricemath_error` and one of these classes:

- `ricemath_invalid_input`: the function does not accept the input, for example NaN, `NA` or a value out of range.
- `ricemath_no_value`: there is no finite result, for example gamma at 0 or a result that is too large.
- `ricemath_no_convergence`: the calculation did not finish. This is rare.

The error message names the function and the cause. The part `e$field` names the argument and `e$reason` says why. They can be empty.

## Bulk call: a whole column

`rm_call_array(name, ...)` calculates one function of the bulk table for every row of the given
vectors or data frame columns, with one call into the C library. It gives a list with `value` and
`status`. A bad row has `NA` in `value` and its code in `status` (0 good, 1 invalid input, 2 no
value, 3 no convergence). A vector of length 1 is used for every row.

```r
out <- rm_call_array("gamma_p", 2.5, c(0.5, 1, 2, 4))
out$value
out$status
```

## Gamma family

Functions that extend the factorial.

### gamma

Call it as `rm_gamma(x)`.

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

**Inputs:**
- `x`: a real number, no unit. It must be finite (not NaN and not infinite).

**Result:** The value of gamma at `x`. It is negative for some negative `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`.

**Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### ln_gamma

Call it as `rm_ln_gamma(x)`.

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

**Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### gamma_sign

Call it as `rm_gamma_sign(x)`.

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** `1` if gamma(x) is positive, `-1` if it is negative.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

**Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### digamma

Call it as `rm_digamma(x)`.

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of digamma at `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

**Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### trigamma

Call it as `rm_trigamma(x)`.

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of trigamma at `x`. It is positive for `x > 0`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

**Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

## Beta function and ratios

Functions that combine two gamma values.

### beta

Call it as `rm_beta(a, b)`.

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).

**Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### ln_beta

Call it as `rm_ln_beta(a, b)`.

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of ln(beta(a, b)).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value).

**Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### gamma_ratio

Call it as `rm_gamma_ratio(a, b)`.

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

**Inputs:**
- `a`: no unit. It must be finite and greater than 0.
- `b`: no unit. It must be finite and greater than 0.

**Result:** The value of gamma(a) / gamma(b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).

**Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### pochhammer

Call it as `rm_pochhammer(x, n)`.

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

**Inputs:**
- `x`: start of the product, no unit. It must be finite and greater than 0.
- `n`: count of factors, no unit. It must be finite and at least 0.

**Result:** The value of gamma(x + n) / gamma(x).

**It fails when:** `x` is not finite or not above 0 (invalid input). `n` is not finite or below 0 (invalid input). The result is larger than the biggest number of the type (no value).

**Method:** It uses the gamma ratio method.

### hyp1f1

Call it as `rm_hyp1f1(a, b, x)`.

**In plain words:** Gives Kummer's function M(a, b, x), the sum of the series (a)(a+1)... x^s / ((b)(b+1)... s!).

**Inputs:**
- `a`: a real number, no unit, with absolute value at most 50.
- `b`: a real number, no unit, with absolute value from 0.001 to 100, and not within 1e-9 of 0, -1, -2, ...
- `x`: a real number, no unit, with absolute value at most 700.

**Result:** M(a, b, x), no unit. The relative error is at most 1e-13 where the result is not within 1e-3 relative of a zero (the worst error measured is in the note `docs/expansion/kummer-hypergeometric-rs.md`).

**It fails when:** an input is not finite or is outside its range, or `b` is at a pole (invalid input for `a`, `b` or `x`). The series would lose too many digits (no value, reason "not supported"; the table of the sub-regions is in the note: about a at most -25 with x from 5 to 400, and a at least 20 with x from -400 to -5). The result is larger than the biggest `f64` (no value).

### hyp1f1_regularized

Call it as `rm_hyp1f1_regularized(a, b, x)`.

**In plain words:** Gives M(a, b, x) divided by gamma(b). Unlike [hyp1f1](#hyp1f1) it has a finite value also when `b` is 0, -1, -2, ...

**Inputs:**
- `a`: a real number, no unit, with absolute value at most 50.
- `b`: a real number, no unit, with absolute value at most 100. Whole numbers at or below 0 are allowed.
- `x`: a real number, no unit, with absolute value at most 700.

**Result:** M(a, b, x) / gamma(b), no unit. The relative error is at most 1e-13.

**It fails when:** an input is not finite or is outside its range (invalid input), the series loses too many digits (no value, "not supported"), or the result is larger than the biggest `f64` (no value).

### hyperu

Call it as `rm_hyperu(a, b, x)`.

**In plain words:** Gives Tricomi's function U(a, b, x), the second solution of Kummer's equation, which decays like x^(-a) for large x.

**Inputs:**
- `a`: a real number, no unit, with absolute value at most 30.
- `b`: a real number, no unit, with absolute value at most 30.
- `x`: a real number, no unit, with 0 < x <= 700.

**Result:** U(a, b, x), no unit. The relative error is at most 1e-13 where the result is not within 1e-3 relative of a zero (the worst error measured is in the note `docs/expansion/kummer-hypergeometric-rs.md`).

**It fails when:** an input is not finite or is outside its range, or `x` is 0 or negative (invalid input for `a`, `b` or `x`). The two-term form loses more than a factor 50 (no value, reason "not supported"): `b` a whole number (when `a` and `a - b + 1` are not whole numbers <= 0), `b` near a whole number, and `x` from about 1 up (the table of a, b, x ranges is in the note). An honest smaller region is kept instead of a wrong digit.

## Error functions

Functions about the normal curve.

### erf

Call it as `rm_erf(x)`.

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from -1 to 1. It is 0 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### erfc

Call it as `rm_erfc(x)`.

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from 0 to 2.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### erfcx

Call it as `rm_erfcx(x)`.

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A positive value. It is 1 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence).

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### dawson

Call it as `rm_dawson(x)`.

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.

**It fails when:** `x` is not finite (invalid input).

**Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### erf_inv

Call it as `rm_erf_inv(p)`.

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

**Inputs:**
- `p`: a value of the error function, no unit. It must be finite and from -1 to 1.

**Result:** The `x` with `erf(x) = p`.

**It fails when:** `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).

**Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### erfc_inv

Call it as `rm_erfc_inv(q)`.

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

**Inputs:**
- `q`: a value of the complementary error function, no unit. It must be finite and from 0 to 2.

**Result:** The `x` with `erfc(x) = q`.

**It fails when:** `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).

**Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

## Incomplete gamma functions

Chances for the gamma distribution, and their inverses.

### gamma_p

Call it as `rm_gamma_p(a, x)`.

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: upper limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1 (the regularized lower incomplete gamma function).

**It fails when:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value).

**Method:** A power series for small `x` and a continued fraction for large `x`.

### gamma_q

Call it as `rm_gamma_q(a, x)`.

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: lower limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1. It is `1 - gamma_p(a, x)`.

**It fails when:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value).

**Method:** A power series for small `x` and a continued fraction for large `x`.

### gamma_p_inv

Call it as `rm_gamma_p_inv(a, p)`.

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1.

**Result:** The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.

**It fails when:** `a` or `p` is not valid (invalid input). `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge (no convergence).

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

### gamma_q_inv

Call it as `rm_gamma_q_inv(a, q)`.

**In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `q`: a chance, no unit. It must be finite and from 0 to 1.

**Result:** The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.

**It fails when:** `a` or `q` is not valid (invalid input). `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge (no convergence).

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

## Incomplete beta functions

Chances for the beta distribution, and their inverse.

### beta_inc

Call it as `rm_beta_inc(a, b, x)`.

**In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.
- `x`: upper limit, no unit. It must be finite and from 0 to 1.

**Result:** A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.

**It fails when:** `a`, `b` or `x` is not valid (invalid input). The continued fraction does not converge (no convergence). The result is not finite (no value).

**Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### beta_inc_inv

Call it as `rm_beta_inc_inv(a, b, p)`.

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1. Do not use percent.

**Result:** The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.

**It fails when:** `a`, `b` or `p` is not valid (invalid input). The solver does not converge (no convergence). A step has no finite value (no value).

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

### expint_ei

Call it as `rm_expint_ei(x)`.

**In plain words:** Gives the exponential integral `Ei(x)` for a real `x`. For negative `x` it is minus the function `E1` of `-x`.

**Inputs:**
- `x`: a real number, no unit, finite. `x = 0` gives minus infinity.

**Result:** The value `Ei(x)`, no unit. It is 0 at `x = 0.3725074107813666`.

**It fails when:** `x` is not finite (invalid input). `x` is above about 709.7 and the result does not fit in the type (no value).

### expint_ein

Call it as `rm_expint_ein(x)`.

**In plain words:** Gives the entire function `Ein(x)`, the integral of `(1 - e^-t) / t` from 0 to `x`, for every real `x`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ein(x)`, no unit. `Ein(0)` is 0.

**It fails when:** `x` is not finite (invalid input). `x` is below about -710 and the result does not fit in the type (no value).

### expint_ei_scaled

Call it as `rm_expint_ei_scaled(x)`.

**In plain words:** Gives `e^-x Ei(x)`. Use it for large `x`, where `Ei(x)` itself does not fit in the type.

**Inputs:**
- `x`: a real number, no unit, finite. `x = 0` gives minus infinity.

**Result:** The value `e^-x Ei(x)`, no unit. For large `|x|` it is close to `1/x`.

**It fails when:** `x` is not finite (invalid input).

### log_integral

Call it as `rm_log_integral(x)`.

**In plain words:** Gives the logarithmic integral `li(x)`, the integral of `1 / ln t` from 0 to `x`. It estimates the number of primes up to `x`.

**Inputs:**
- `x`: a real number, no unit, finite, at least 0. `x = 1` gives minus infinity.

**Result:** The value `li(x) = Ei(ln x)`, no unit. `li(0)` is 0. The zero of `li` is at `1.4513692348833811`.

**It fails when:** `x` is not finite or is negative (invalid input). The result does not fit in the type (no value).

### log_integral_offset

Call it as `rm_log_integral_offset(x)`.

**In plain words:** Gives `li(x) - li(2)` for `x` of at least 2. Use it as the estimate of the number of primes up to `x`.

**Inputs:**
- `x`: a real number, no unit, finite, at least 2.

**Result:** The value of the integral of `1 / ln t` from 2 to `x`, no unit. `x = 2` gives 0.

**It fails when:** `x` is below 2 or not finite (invalid input).

### bessel_jn

Call it as `rm_bessel_jn(n, x)`.

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna.

**Inputs:**
- `n`: the order, a whole number with `-100000 <= n <= 100000`.
- `x`: a real number, no unit, finite.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### bessel_j0

Call it as `rm_bessel_j0(x)`.

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 0 form of [bessel_jn](#bessel_jn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_jn](#bessel_jn) for the limits.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### bessel_j1

Call it as `rm_bessel_j1(x)`.

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 1 form of [bessel_jn](#bessel_jn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_jn](#bessel_jn) for the limits.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### bessel_yn

Call it as `rm_bessel_yn(n, x)`.

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, greater than 0.

**Result:** The value of Y.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### bessel_y0

Call it as `rm_bessel_y0(x)`.

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 0 form of [bessel_yn](#bessel_yn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_yn](#bessel_yn) for the limits.

**Result:** The value of Y.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### bessel_y1

Call it as `rm_bessel_y1(x)`.

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 1 form of [bessel_yn](#bessel_yn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_yn](#bessel_yn) for the limits.

**Result:** The value of Y.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### bessel_in

Call it as `rm_bessel_in(n, x)`.

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, finite.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there.

### bessel_i0

Call it as `rm_bessel_i0(x)`.

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 0 form of [bessel_in](#bessel_in) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_in](#bessel_in) for the limits.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there.

### bessel_i1

Call it as `rm_bessel_i1(x)`.

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 1 form of [bessel_in](#bessel_in) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_in](#bessel_in) for the limits.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there.

### bessel_ine

Call it as `rm_bessel_ine(n, x)`.

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, finite.

**Result:** The scaled value of I.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### bessel_i0e

Call it as `rm_bessel_i0e(x)`.

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 0 form of [bessel_ine](#bessel_ine) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_ine](#bessel_ine) for the limits.

**Result:** The scaled value of I.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### bessel_i1e

Call it as `rm_bessel_i1e(x)`.

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 1 form of [bessel_ine](#bessel_ine) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_ine](#bessel_ine) for the limits.

**Result:** The scaled value of I.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### bessel_kn

Call it as `rm_bessel_kn(n, x)`.

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, greater than 0.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### bessel_k0

Call it as `rm_bessel_k0(x)`.

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 0 form of [bessel_kn](#bessel_kn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kn](#bessel_kn) for the limits.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### bessel_k1

Call it as `rm_bessel_k1(x)`.

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 1 form of [bessel_kn](#bessel_kn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kn](#bessel_kn) for the limits.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### bessel_kne

Call it as `rm_bessel_kne(n, x)`.

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, greater than 0.

**Result:** The scaled value of K.

**It fails when:** As [bessel_kn](#bessel_kn), but it does not fall to 0.

### bessel_k0e

Call it as `rm_bessel_k0e(x)`.

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 0 form of [bessel_kne](#bessel_kne) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kne](#bessel_kne) for the limits.

**Result:** The scaled value of K.

**It fails when:** As [bessel_kn](#bessel_kn), but it does not fall to 0.

### bessel_k1e

Call it as `rm_bessel_k1e(x)`.

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 1 form of [bessel_kne](#bessel_kne) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kne](#bessel_kne) for the limits.

**Result:** The scaled value of K.

**It fails when:** As [bessel_kn](#bessel_kn), but it does not fall to 0.

### spherical_bessel_j

Call it as `rm_spherical_bessel_j(n, x)`.

**In plain words:** Gives the spherical Bessel function j of integer order `n`. Use it for waves in three dimensions and for scattering.

**Inputs:**
- `n`: the order, a whole number from 0 to 100000.
- `x`: a real number, no unit, finite.

**Result:** The value of j. `j(n, -x) = (-1)^n j(n, x)`.

**It fails when:** `x` is not finite or `n` is above 100000 (invalid input).

### spherical_bessel_y

Call it as `rm_spherical_bessel_y(n, x)`.

**In plain words:** Gives the spherical Bessel function y of integer order `n`; the second solution, which grows at 0.

**Inputs:**
- `n`: the order, a whole number from 0 to 100000.
- `x`: a real number, no unit, greater than 0.

**Result:** The value of y.

**It fails when:** `x` is negative or not finite, or `n` is above 100000 (invalid input). `x` is 0 or the result is too large (no value).

### bessel_j_fill

Call it as `rm_bessel_j_fill(x, len)`.

**In plain words:** Fills a caller-owned slice `out` with J of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_jn](#bessel_jn) with `n = k`. The recurrence runs in the stable direction (stable direction: backward for large orders).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### bessel_y_fill

Call it as `rm_bessel_y_fill(x, len)`.

**In plain words:** Fills a caller-owned slice `out` with Y of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_yn](#bessel_yn) with `n = k`. The recurrence runs in the stable direction (forward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### bessel_i_fill

Call it as `rm_bessel_i_fill(x, len)`.

**In plain words:** Fills a caller-owned slice `out` with I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_in](#bessel_in) with `n = k`. The recurrence runs in the stable direction (backward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### bessel_ie_fill

Call it as `rm_bessel_ie_fill(x, len)`.

**In plain words:** Fills a caller-owned slice `out` with the scaled I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_ine](#bessel_ine) with `n = k`. The recurrence runs in the stable direction (backward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### bessel_k_fill

Call it as `rm_bessel_k_fill(x, len)`.

**In plain words:** Fills a caller-owned slice `out` with K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_kn](#bessel_kn) with `n = k`. The recurrence runs in the stable direction (forward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### bessel_ke_fill

Call it as `rm_bessel_ke_fill(x, len)`.

**In plain words:** Fills a caller-owned slice `out` with the scaled K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_kne](#bessel_kne) with `n = k`. The recurrence runs in the stable direction (forward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### airy_ai

Call it as `rm_airy_ai(x)`.

**In plain words:** Gives the Airy function `Ai(x)`, the solution that goes to 0 for large positive `x`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ai(x)`. It underflows to 0 above about `x = 105`; use [airy_aie](#airy_aie) there.

**It fails when:** `x` is not finite (invalid input).

### airy_aip

Call it as `rm_airy_aip(x)`.

**In plain words:** Gives the derivative `Ai'(x)` of the Airy function `Ai`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ai'(x)`.

**It fails when:** `x` is not finite (invalid input).

### airy_bi

Call it as `rm_airy_bi(x)`.

**In plain words:** Gives the Airy function `Bi(x)`, the solution that grows for large positive `x`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Bi(x)`.

**It fails when:** `x` is not finite (invalid input), or `Bi` does not fit in the type (above about `x = 104` for `f64`; no value).

### airy_bip

Call it as `rm_airy_bip(x)`.

**In plain words:** Gives the derivative `Bi'(x)` of the Airy function `Bi`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Bi'(x)`.

**It fails when:** `x` is not finite (invalid input), or the result does not fit in the type (no value).

### airy_aie

Call it as `rm_airy_aie(x)`.

**In plain words:** Gives `exp(2/3 x^(3/2)) Ai(x)`, the scaled `Ai`, so that it does not underflow.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value; it is near `1 / (2 sqrt(pi) x^(1/4))` for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

### airy_aipe

Call it as `rm_airy_aipe(x)`.

**In plain words:** Gives `exp(2/3 x^(3/2)) Ai'(x)`, the scaled derivative of `Ai`.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value.

**It fails when:** `x` is negative or not finite (invalid input).

### airy_bie

Call it as `rm_airy_bie(x)`.

**In plain words:** Gives `exp(-2/3 x^(3/2)) Bi(x)`, the scaled `Bi`, so that it does not overflow.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value; it is near `1 / (sqrt(pi) x^(1/4))` for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

### airy_bipe

Call it as `rm_airy_bipe(x)`.

**In plain words:** Gives `exp(-2/3 x^(3/2)) Bi'(x)`, the scaled derivative of `Bi`.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value.

**It fails when:** `x` is negative or not finite (invalid input).

### airy

Call it as `rm_airy(x)`.

**In plain words:** Gives `Ai(x)`, `Ai'(x)`, `Bi(x)` and `Bi'(x)` in one call.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** A tuple `(Ai, Ai', Bi, Bi')`.

**It fails when:** `x` is not finite (invalid input), or `Bi` or `Bi'` does not fit in the type (no value).

### airy_scaled

Call it as `rm_airy_scaled(x)`.

**In plain words:** Gives the four scaled values `(exp(z) Ai, exp(z) Ai', exp(-z) Bi, exp(-z) Bi')`, `z = 2/3 x^(3/2)`, in one call.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** A tuple of the four scaled values.

**It fails when:** `x` is negative or not finite (invalid input).

### airy_ai_zeros

Call it as `rm_airy_ai_zeros(len)`.

**In plain words:** Fills a slice with the first zeros of `Ai`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

### airy_aip_zeros

Call it as `rm_airy_aip_zeros(len)`.

**In plain words:** Fills a slice with the first zeros of `Ai'`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

### airy_bi_zeros

Call it as `rm_airy_bi_zeros(len)`.

**In plain words:** Fills a slice with the first zeros of `Bi`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

### airy_bip_zeros

Call it as `rm_airy_bip_zeros(len)`.

**In plain words:** Fills a slice with the first zeros of `Bi'`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

### lambert_w0

Call it as `rm_lambert_w0(x)`.

**In plain words:** Gives the Lambert W function of branch 0: the solution `w >= -1` of `w exp(w) = x`.

**Inputs:**
- `x`: a real number, no unit, finite, at least `-1/e` (about -0.3679)

**Result:** The value `W0(x)`, no unit. `W0(0) = 0` and `W0(e) = 1`.

**It fails when:** `x` is not finite, or `x < -1/e` (invalid input).

### lambert_wm1

Call it as `rm_lambert_wm1(x)`.

**In plain words:** Gives the Lambert W function of branch -1: the solution `w <= -1` of `w exp(w) = x`.

**Inputs:**
- `x`: a real number, no unit, finite, from `-1/e` up to but not including 0

**Result:** The value `W-1(x)`, no unit. It falls from -1 at `x = -1/e` to minus infinity at `x = 0`.

**It fails when:** `x` is not finite, below `-1/e` or above 0 (invalid input). `x` is 0 (no value).

### wright_omega

Call it as `rm_wright_omega(x)`.

**In plain words:** Gives the Wright omega function `omega(x) = W0(exp(x))`, with no overflow of `exp(x)`.

**Inputs:**
- `x`: a real number, no unit, finite

**Result:** The positive value `omega(x)`. It solves `omega + ln omega = x`. It is 0 for `x` below about -745.

**It fails when:** `x` is not finite (invalid input).

### lambert_w0_prime

Call it as `rm_lambert_w0_prime(x)`.

**In plain words:** Gives the slope `W0'(x) = 1 / (exp(W) (1 + W))` of branch 0.

**Inputs:**
- `x`: a real number, no unit, finite, at least `-1/e`

**Result:** The slope, no unit. It is 1 at `x = 0`.

**It fails when:** `x` is not finite or below `-1/e` (invalid input). `x` is `-1/e` (no value: the slope is infinite).

### lambert_wm1_prime

Call it as `rm_lambert_wm1_prime(x)`.

**In plain words:** Gives the slope `W-1'(x) = 1 / (exp(W) (1 + W))` of branch -1.

**Inputs:**
- `x`: a real number, no unit, finite, from `-1/e` up to but not including 0

**Result:** The slope, no unit. It is negative.

**It fails when:** `x` is not finite, below `-1/e` or above 0 (invalid input). `x` is `-1/e` or 0, or the slope is larger than the biggest number of the type (no value).

### wright_omega_prime

Call it as `rm_wright_omega_prime(x)`.

**In plain words:** Gives the slope `omega'(x) = omega / (1 + omega)` of the Wright omega function.

**Inputs:**
- `x`: a real number, no unit, finite

**Result:** The slope, between 0 and 1.

**It fails when:** `x` is not finite (invalid input).

### lambert_w0_branch

Call it as `rm_lambert_w0_branch(p)`.

**In plain words:** Gives `W0(p - 1/e)` for the distance `p` from the branch point `-1/e`: all digits are kept for very small `p`.

**Inputs:**
- `p`: a real number, no unit, finite, at least 0. It is `x + 1/e`

**Result:** The value `W0(p - 1/e)`. At `p = 0` it is -1.

**It fails when:** `p` is not finite or negative (invalid input, named `p`).

### lambert_wm1_branch

Call it as `rm_lambert_wm1_branch(p)`.

**In plain words:** Gives `W-1(p - 1/e)` for the distance `p` from the branch point `-1/e`.

**Inputs:**
- `p`: a real number, no unit, finite, from 0 up to `1/e` (that is `x <= 0`)

**Result:** The value `W-1(p - 1/e)`. At `p = 0` it is -1.

**It fails when:** `p` is not finite, negative or above `1/e` (invalid input, named `p`). `p = 1/e` is the pole at `x = 0` (no value).

### lambert_w0_prime_branch

Call it as `rm_lambert_w0_prime_branch(p)`.

**In plain words:** Gives the slope of branch 0 at `x = p - 1/e`.

**Inputs:**
- `p`: a real number, no unit, finite, at least 0

**Result:** The slope, no unit.

**It fails when:** `p` is not finite or negative (invalid input). `p` is 0 (no value: the slope is infinite).

### lambert_wm1_prime_branch

Call it as `rm_lambert_wm1_prime_branch(p)`.

**In plain words:** Gives the slope of branch -1 at `x = p - 1/e`.

**Inputs:**
- `p`: a real number, no unit, finite, from 0 up to `1/e`

**Result:** The slope, no unit. It is negative.

**It fails when:** `p` is not finite, negative or above `1/e` (invalid input). `p` is 0 or `1/e`, or the slope overflows (no value).

### faddeeva_w

Call it as `rm_faddeeva_w(re, im)`.

**In plain words:** Gives the Faddeeva function `w(z) = exp(-z^2) erfc(-i z)` for a complex `z = re + i im`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `z`, no unit, finite

**Result:** The pair `(Re w, Im w)`, no unit. `w(0) = 1`, and `w(-conj(z)) = conj(w(z))`.

**It fails when:** `re` or `im` is not finite (invalid input), or `exp(-z^2)` is above the largest finite value (no value; about `im^2 - re^2 > 709`).

### erf_complex

Call it as `rm_erf_complex(re, im)`.

**In plain words:** Gives the error function `erf(z)` for a complex `z`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `z`, no unit, finite

**Result:** The pair `(Re, Im)`, no unit. `erf(-z) = -erf(z)`.

**It fails when:** `re` or `im` is not finite (invalid input), or `exp(-z^2)` is above the largest finite value (no value; about `im^2 - re^2 > 709`).

### erfc_complex

Call it as `rm_erfc_complex(re, im)`.

**In plain words:** Gives the complementary error function `erfc(z) = 1 - erf(z)` for a complex `z`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `z`, no unit, finite

**Result:** The pair `(Re, Im)`, no unit.

**It fails when:** `re` or `im` is not finite (invalid input), or `exp(-z^2)` is above the largest finite value (no value; about `im^2 - re^2 > 709`).

### erfi_complex

Call it as `rm_erfi_complex(re, im)`.

**In plain words:** Gives the imaginary error function `erfi(z) = -i erf(i z)` for a complex `z`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `z`, no unit, finite

**Result:** The pair `(Re, Im)`, no unit. `erfi(-z) = -erfi(z)`.

**It fails when:** `re` or `im` is not finite (invalid input), or `exp(-z^2)` is above the largest finite value (no value; about `im^2 - re^2 > 709`). The overflow rule is the one of `erf(i z)`.

### voigt_profile

Call it as `rm_voigt_profile(x, sigma, gamma)`.

**In plain words:** Gives the Voigt line profile `V(x; sigma, gamma)`: a Gaussian of standard deviation `sigma` convolved with a Lorentz profile of half width `gamma`, with area 1.

**Inputs:**
- `x`: the distance from the line centre, finite
- `sigma`: the Gaussian standard deviation, at least 0, finite
- `gamma`: the Lorentz half width at half maximum, at least 0, finite
- `x`, `sigma` and `gamma` share one unit

**Result:** The value `V` in the inverse of the unit of `x`. At `sigma = 0` it is `gamma / (pi (x^2 + gamma^2))`; at `gamma = 0` it is the Gaussian density.

**It fails when:** `x` is not finite, or `sigma` or `gamma` is negative or not finite (invalid input), or `sigma` and `gamma` are both 0 (no value: a delta function).

### voigt_profile_dx

Call it as `rm_voigt_profile_dx(x, sigma, gamma)`.

**In plain words:** Gives the derivative of the Voigt profile with respect to `x`.

**Inputs:**
- `x`: the distance from the line centre, finite
- `sigma`: the Gaussian standard deviation, at least 0, finite
- `gamma`: the Lorentz half width at half maximum, at least 0, finite
- `x`, `sigma` and `gamma` share one unit

**Result:** The derivative, in the unit of `V` divided by the unit of `x`. At `sigma = 0` the profile is even in `sigma`, so its derivative in `sigma` is 0; at `gamma = 0` the derivative in `gamma` is one-sided.

**It fails when:** `x` is not finite, or `sigma` or `gamma` is negative or not finite (invalid input), or `sigma` and `gamma` are both 0 (no value: a delta function).

### voigt_profile_dsigma

Call it as `rm_voigt_profile_dsigma(x, sigma, gamma)`.

**In plain words:** Gives the derivative of the Voigt profile with respect to `sigma`.

**Inputs:**
- `x`: the distance from the line centre, finite
- `sigma`: the Gaussian standard deviation, at least 0, finite
- `gamma`: the Lorentz half width at half maximum, at least 0, finite
- `x`, `sigma` and `gamma` share one unit

**Result:** The derivative, in the unit of `V` divided by the unit of `sigma`. At `sigma = 0` the profile is even in `sigma`, so its derivative in `sigma` is 0; at `gamma = 0` the derivative in `gamma` is one-sided.

**It fails when:** `x` is not finite, or `sigma` or `gamma` is negative or not finite (invalid input), or `sigma` and `gamma` are both 0 (no value: a delta function).

### voigt_profile_dgamma

Call it as `rm_voigt_profile_dgamma(x, sigma, gamma)`.

**In plain words:** Gives the derivative of the Voigt profile with respect to `gamma`.

**Inputs:**
- `x`: the distance from the line centre, finite
- `sigma`: the Gaussian standard deviation, at least 0, finite
- `gamma`: the Lorentz half width at half maximum, at least 0, finite
- `x`, `sigma` and `gamma` share one unit

**Result:** The derivative, in the unit of `V` divided by the unit of `gamma`. At `sigma = 0` the profile is even in `sigma`, so its derivative in `sigma` is 0; at `gamma = 0` the derivative in `gamma` is one-sided.

**It fails when:** `x` is not finite, or `sigma` or `gamma` is negative or not finite (invalid input), or `sigma` and `gamma` are both 0 (no value: a delta function).

### bessel_i_nu

Call it as `rm_bessel_i_nu(nu, x)`.

**In plain words:** Gives the modified Bessel function I of real order `nu`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** I_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

### bessel_j_nu

Call it as `rm_bessel_j_nu(nu, x)`.

**In plain words:** Gives the Bessel function J of real order `nu`. Use it for heat conduction in wedges and Airy-type solutions.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** J_nu(x). At `x = 0`: 1 for `nu = 0`, 0 for `nu > 0`.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported".

### bessel_y_nu

Call it as `rm_bessel_y_nu(nu, x)`.

**In plain words:** Gives the Bessel function Y of real order `nu`; it gives `-infinity` at `x = 0` for `nu >= 0`.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** Y_nu(x).

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported". The result outside the range of `f64` (small `x`, large `nu`) is an error, as for `bessel_yn`.

### bessel_k_nu

Call it as `rm_bessel_k_nu(nu, x)`.

**In plain words:** Gives the modified Bessel function K of real order `nu`; it gives `+infinity` at `x = 0`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** K_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

### bessel_i_nu_scaled

Call it as `rm_bessel_i_nu_scaled(nu, x)`.

**In plain words:** Gives `exp(-x)` times [bessel_i_nu](#bessel_i_nu); it does not overflow for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** exp(-x) I_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

### bessel_k_nu_scaled

Call it as `rm_bessel_k_nu_scaled(nu, x)`.

**In plain words:** Gives `exp(x)` times [bessel_k_nu](#bessel_k_nu); it does not fall to 0 for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** exp(x) K_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

### chi2_cdf

Call it as `rm_chi2_cdf(x, k)`.

**In plain words:** Chance that a chi-square value with `k` degrees of freedom is at most `x`.

**Inputs:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, no unit, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### chi2_sf

Call it as `rm_chi2_sf(x, k)`.

**In plain words:** Chance that a chi-square value is above `x`: the p-value of a chi-square test.

**Inputs:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### chi_square_quantile

Call it as `rm_chi_square_quantile(p, k)`.

**In plain words:** The `x` where the chi-square chance of at most `x` is `p`.

**Inputs:** `p`: chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### chi_square_quantile_upper

Call it as `rm_chi_square_quantile_upper(q, k)`.

**In plain words:** The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value.

**Inputs:** `q`: upper-tail chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### gamma_dist_cdf

Call it as `rm_gamma_dist_cdf(x, shape, scale)`.

**In plain words:** Chance that a gamma value is at most `x`.

**Inputs:** `x`: value in the unit of `scale`, finite and at least 0. `shape` and `scale`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### gamma_dist_sf

Call it as `rm_gamma_dist_sf(x, shape, scale)`.

**In plain words:** Chance that a gamma value is above `x`.

**Inputs:** As `gamma_dist_cdf`.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### gamma_dist_quantile

Call it as `rm_gamma_dist_quantile(p, shape, scale)`.

**In plain words:** The `x` where the gamma chance of at most `x` is `p`.

**Inputs:** `p`: chance from 0 to 1. `shape` and `scale`: finite and greater than 0; the result has the unit of `scale`.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### poisson_cdf

Call it as `rm_poisson_cdf(k, mean)`.

**In plain words:** Chance of at most `k` events when `mean` events are expected.

**Inputs:** `k`: whole number of events, 0 or more. `mean`: expected count, finite and at least 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### poisson_sf

Call it as `rm_poisson_sf(k, mean)`.

**In plain words:** Chance of more than `k` events when `mean` events are expected.

**Inputs:** As `poisson_cdf`.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### student_t_sf

Call it as `rm_student_t_sf(t, df)`.

**In plain words:** Chance that a Student t value is above `t`.

**Inputs:** `t`: finite, no unit. `df`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### student_t_ppf

Call it as `rm_student_t_ppf(p, df)`.

**In plain words:** The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text).

**Inputs:** `p`: chance, greater than 0 and less than 1. `df`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### student_t_two_sided_quantile

Call it as `rm_student_t_two_sided_quantile(confidence, df)`.

**In plain words:** Critical value of a two-sided Student t interval.

**Inputs:** `confidence`: from 0 to 1. `df`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### f_quantile

Call it as `rm_f_quantile(p, d1, d2)`.

**In plain words:** The `x` where the F chance of at most `x` is `p`.

**Inputs:** `p`: from 0 to 1. `d1`, `d2`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### f_quantile_upper

Call it as `rm_f_quantile_upper(q, d1, d2)`.

**In plain words:** The `x` where the F chance of more than `x` is `q` (an F critical value).

**Inputs:** `q`: from 0 to 1. `d1`, `d2`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### binomial_sf

Call it as `rm_binomial_sf(k, n, p)`.

**In plain words:** Chance of more than `k` successes in `n` trials.

**Inputs:** `k`, `n`: whole numbers, `n` at least 0. `p`: success chance from 0 to 1.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### neg_binomial_cdf

Call it as `rm_neg_binomial_cdf(k, r, p)`.

**In plain words:** Chance of at most `k` failures before the `r`-th success.

**Inputs:** `k`: whole number, 0 or more. `r`: finite and greater than 0. `p`: success chance from 0 to 1.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### polylog

Call it as `rm_polylog(s, x)`.

**In plain words:** Gives the polylogarithm `Li_s(x)` of real order `s` for real `x` up to 1.

**Inputs:**
- `s`: the order, a real number, no unit, finite (guaranteed from -10 to 30)
- `x`: a real number, no unit, finite, at most 1 (at 1 the order must be above 1)

**Result:** The value `Li_s(x)`, no unit. `Li_s(1)` is `zeta(s)`.

**It fails when:** `s` or `x` is not finite, `x > 1` (the value is complex), or `x = 1` with `s <= 1` (invalid input). The text "not supported" (no value) means that no method reaches 1e-13 there: non-whole `s < 0` with `x < -1`, and non-whole `s` within 0.01 of a whole number for `1/2 < x < 1`.

### fermi_dirac

Call it as `rm_fermi_dirac(s, x)`.

**In plain words:** Gives the Fermi-Dirac integral `F_s(x)` of order `s`: the integral of `t^s / (e^(t-x) + 1)` from 0 to infinity, divided by `Gamma(s+1)`.

**Inputs:**
- `s`: the order, a real number, no unit, above -1 (guaranteed up to 30)
- `x`: a real number, no unit, finite: the chemical potential in units of `kT` (guaranteed from -700 to 100000)

**Result:** The value `F_s(x)`, no unit. For `x` far below 0 it is `e^x`; for large `x` it is about `x^(s+1) / Gamma(s+2)`.

**It fails when:** `s` or `x` is not finite, or `s <= -1` (invalid input). The result is above the largest number (no value).

### fermi_dirac_minus_half

Call it as `rm_fermi_dirac_minus_half(x)`.

**In plain words:** Gives the Fermi-Dirac integral of order -1/2, with the factor `1/Gamma(1/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

**Inputs:**
- `x`: a real number, no unit, finite (guaranteed from -700 to 100000)

**Result:** The value `F_(-1/2)(x)`, no unit.

**It fails when:** `x` is not finite (invalid input). The result is above the largest number (no value).

### fermi_dirac_half

Call it as `rm_fermi_dirac_half(x)`.

**In plain words:** Gives the Fermi-Dirac integral of order 1/2, with the factor `1/Gamma(3/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

**Inputs:**
- `x`: a real number, no unit, finite (guaranteed from -700 to 100000)

**Result:** The value `F_(1/2)(x)`, no unit.

**It fails when:** `x` is not finite (invalid input). The result is above the largest number (no value).

### fermi_dirac_three_halves

Call it as `rm_fermi_dirac_three_halves(x)`.

**In plain words:** Gives the Fermi-Dirac integral of order 3/2, with the factor `1/Gamma(5/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

**Inputs:**
- `x`: a real number, no unit, finite (guaranteed from -700 to 100000)

**Result:** The value `F_(3/2)(x)`, no unit.

**It fails when:** `x` is not finite (invalid input). The result is above the largest number (no value).

### bose_einstein

Call it as `rm_bose_einstein(s, x)`.

**In plain words:** Gives the Bose-Einstein integral `G_s(x)` of order `s`: the integral of `t^s / (e^(t-x) - 1)` from 0 to infinity, divided by `Gamma(s+1)`.

**Inputs:**
- `s`: the order, a real number, no unit, above -1 (above 0 when `x = 0`)
- `x`: a real number, no unit, at most 0

**Result:** The value `G_s(x)`, no unit. `G_s(0)` is `zeta(s+1)`.

**It fails when:** `s` or `x` is not finite, `s <= -1`, `x > 0`, or `x = 0` with `s <= 0` (invalid input). The text "not supported" (no value) means a non-whole `s + 1` within 0.01 of a whole number for `-ln 2 < x < 0`.

### fresnel_c

Call it as `rm_fresnel_c(x)`.

**In plain words:** Gives the Fresnel cosine integral C(x), the integral of cos(pi t squared / 2) from 0 to x. Use it for diffraction, antenna work and transition curves (clothoids) of roads and rails.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** It is odd, and it goes to 1/2 for large `x`.

**It fails when:** `x` is not finite (invalid input).

### fresnel_s

Call it as `rm_fresnel_s(x)`.

**In plain words:** Gives the Fresnel sine integral S(x), the integral of sin(pi t squared / 2) from 0 to x. Use it with `fresnel_c` for diffraction and clothoid curves.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** It is odd, and it goes to 1/2 for large `x`.

**It fails when:** `x` is not finite (invalid input).

### fresnel_f

Call it as `rm_fresnel_f(x)`.

**In plain words:** Gives the Fresnel auxiliary function f(x). It is smooth, and `fresnel_c` and `fresnel_s` for large `x` are made from it.

**Inputs:**
- `x`: a real number, no unit. It must be finite and 0 or more.

**Result:** f(x) for `x` of 0 or more. `f(0)` is 1/2, and `f(x)` goes to 1/(pi x) for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

### fresnel_g

Call it as `rm_fresnel_g(x)`.

**In plain words:** Gives the Fresnel auxiliary function g(x), the companion of `fresnel_f`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and 0 or more.

**Result:** g(x) for `x` of 0 or more. `g(0)` is 1/2, and `g(x)` goes to 1/(pi squared x cubed) for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

### sin_integral

Call it as `rm_sin_integral(x)`.

**In plain words:** Gives the sine integral Si(x), the integral of sin(t)/t from 0 to x. Use it in signal processing (the Gibbs effect) and in diffraction.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** Si(x). It is odd, and it goes to pi/2 for large `x`.

**It fails when:** `x` is not finite (invalid input).

### sin_integral_si

Call it as `rm_sin_integral_si(x)`.

**In plain words:** Gives si(x), which is Si(x) minus pi/2, without the loss of digits that the subtraction has for large `x`.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** si(x) = Si(x) - pi/2. For negative `x`, si(-x) = -si(x) - pi.

**It fails when:** `x` is not finite (invalid input).

### cos_integral

Call it as `rm_cos_integral(x)`.

**In plain words:** Gives the cosine integral Ci(x) for positive `x`. Use it in signal processing and in the study of oscillating integrals.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** Ci(x), which goes to 0 for large `x` and is 0 near 0.6165. Near a zero the error is absolute, below 2e-16.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

### cos_integral_cin

Call it as `rm_cos_integral_cin(x)`.

**In plain words:** Gives the entire cosine integral Cin(x), the integral of (1 - cos t)/t from 0 to x. It is defined for all `x`, also at 0 and below.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** Cin(x). It is even, and Cin(x) = ln|x| + gamma - Ci(|x|).

**It fails when:** `x` is not finite (invalid input).

### sinh_integral

Call it as `rm_sinh_integral(x)`.

**In plain words:** Gives the hyperbolic sine integral Shi(x), the integral of sinh(t)/t from 0 to x.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** Shi(x). It is odd, and it grows like exp(x)/(2x).

**It fails when:** `x` is not finite (invalid input), or the result is above the largest finite number (no value, for `|x|` above about 713).

### cosh_integral

Call it as `rm_cosh_integral(x)`.

**In plain words:** Gives the hyperbolic cosine integral Chi(x) for positive `x`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** Chi(x) = gamma + ln x + the integral of (cosh t - 1)/t from 0 to x. It is 0 near 0.5238, where the error is absolute, below 2e-16.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input), or the result is above the largest finite number (no value).

### trig_integral_f

Call it as `rm_trig_integral_f(x)`.

**In plain words:** Gives the auxiliary function f(x) = Ci(x) sin x - si(x) cos x for positive `x`. It is smooth, and it is the base of the large-`x` values of Si and Ci.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** f(x), which goes to 1/x for large `x`.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

### trig_integral_g

Call it as `rm_trig_integral_g(x)`.

**In plain words:** Gives the auxiliary function g(x) = -Ci(x) cos x - si(x) sin x for positive `x`, the companion of `trig_integral_f`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** g(x), which goes to 1/x squared for large `x`.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

### zeta_complex

Call it as `rm_zeta_complex(re, im)`.

**In plain words:** Gives the Riemann zeta function `zeta(s)` for a complex `s = re + i im`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `s`, no unit, `|re| <= 200`, `|im| <= 10000`

**Result:** The pair `(Re zeta, Im zeta)`, no unit. The negative even integers give exactly `(0, 0)`.

**It fails when:** an input is not finite or outside the range (invalid input), `s = 1` (no value, the pole), or the result is above the largest finite value (no value).

### hurwitz_zeta_complex

Call it as `rm_hurwitz_zeta_complex(re, im, a)`.

**In plain words:** Gives the Hurwitz zeta function `zeta(s, a)` for a complex `s` and a real `a > 0`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `s`, no unit, `0 <= re <= 200`, `|im| <= 10000`
- `a`: the shift, no unit, `0 < a <= 1000`

**Result:** The pair `(Re, Im)`, no unit.

**It fails when:** an input is not finite or outside the range (invalid input), or `s = 1` (no value).

### riemann_siegel_theta

Call it as `rm_riemann_siegel_theta(t)`.

**In plain words:** Gives the phase `theta(t)` that turns `zeta(1/2 + i t)` into a real number.

**Inputs:**
- `t`: height on the critical line, no unit, `|t| <= 1000000`

**Result:** `theta(t)` in radians. It is odd in `t`.

**It fails when:** `t` is not finite or `|t| > 10^6` (invalid input).

### hardy_z

Call it as `rm_hardy_z(t)`.

**In plain words:** Gives the real function `Z(t) = exp(i theta(t)) zeta(1/2 + i t)`, which is zero where zeta has a zero on the critical line.

**Inputs:**
- `t`: height on the critical line, no unit, `|t| <= 1000000`

**Result:** `Z(t)`, no unit. It is real and even.

**It fails when:** `t` is not finite or `|t| > 10^6` (invalid input).

### gram_point

Call it as `rm_gram_point(n)`.

**In plain words:** Gives the Gram point `g_n`, where `theta(t) = n pi`.

**Inputs:**
- `n`: the index, no unit, `-1 <= n <= 10001`

**Result:** The height `g_n`, no unit. `g_0` is 17.8456.

**It fails when:** `n` is outside the range (invalid input).

### zeta_zero

Call it as `rm_zeta_zero(n)`.

**In plain words:** Gives the height `t` of the `n`-th zero of zeta on the line `Re s = 1/2`.

**Inputs:**
- `n`: the number of the zero, no unit, `1 <= n <= 10000`

**Result:** The height `t` of the zero `1/2 + i t`. `zeta_zero(1)` is 14.134725141734694.

**It fails when:** `n` is 0 or above 10000 (invalid input), or the count of sign changes of `Z` in the Gram block does not agree with `n` (no convergence). It never returns a wrong index.

### stieltjes_gamma

Call it as `rm_stieltjes_gamma(k)`.

**In plain words:** Gives the Stieltjes constant `gamma_k`, a coefficient of the series of zeta at its pole `s = 1`.

**Inputs:**
- `k`: the index, no unit, `0 <= k <= 20`

**Result:** `gamma_k`, no unit. `gamma_0` is 0.5772156649015329.

**It fails when:** `k > 20` (invalid input).

### dirichlet_l

Call it as `rm_dirichlet_l(re, im, q, n)`.

**In plain words:** Gives the Dirichlet L-function `L(s, chi)` of a character `chi` for a complex `s`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `s`, no unit, `0 <= re <= 100`, `|im| <= 1000`
- `chi`: a `DirichletCharacter::new(q, n)` with the label of Conrey, `1 <= q <= 1000`, `gcd(n, q) = 1`

**Result:** The pair `(Re L, Im L)`, no unit. `L(2, chi_4)` is Catalan's constant 0.915965594177219; `L(1, chi_4)` is `pi/4`.

**It fails when:** an input is not finite or outside the range (invalid input), or `s = 1` for the principal character (no value, the pole).

## More functions

Each of these also has an `_f32` form. A function fails with an error when an input is outside its range or when there is no finite result.

| Call | Result (no unit) | Inputs (no unit, finite) |
| --- | --- | --- |
| `rm_erfi(x)` | The imaginary error function. | `x`: a real number. |
| `rm_ln_erfc(x)` | The natural logarithm of erfc(x). It works where erfc(x) is too small to store. | `x`: a real number. |
| `rm_normal_cdf(x)` | The chance that a standard normal value is at most x. | `x`: a real number. |
| `rm_ln_normal_cdf(x)` | The natural logarithm of normal_cdf(x). | `x`: a real number. |
| `rm_normal_quantile(p)` | The x with normal_cdf(x) = p. | `p`: a chance, above 0 and below 1. |
| `rm_normal_quantile_upper(q)` | The x with an upper tail chance q. | `q`: a chance, above 0 and below 1. |
| `rm_ln_normal_quantile(ln_p)` | The x with normal_cdf(x) = exp(ln_p). | `ln_p`: the logarithm of a chance, below 0. |
| `rm_binomial(n, k)` | The binomial coefficient, also for numbers that are not whole. | `n`, `k`: above -1, and `n - k` above -1. |
| `rm_ln_binomial(n, k)` | The natural logarithm of the binomial coefficient. | As for binomial. |
| `rm_ln_pochhammer(x, n)` | The natural logarithm of pochhammer(x, n). | `x` above 0, `n` at least 0. |
| `rm_beta_inc_c(a, b, x)` | The upper tail 1 - beta_inc(a, b, x), with full accuracy. | `a`, `b` above 0; `x` from 0 to 1. |
| `rm_student_t_cdf(df, t)` | The chance that a Student t value is at most t. | `df` above 0; `t` a real number. |
| `rm_f_cdf(d1, d2, x)` | The chance that an F value is at most x. | `d1`, `d2` above 0; `x` at least 0. |
| `rm_f_sf(d1, d2, x)` | The chance that an F value is more than x. | `d1`, `d2` above 0; `x` at least 0. |
| `rm_binomial_cdf(k, n, p)` | The chance of at most k successes in n trials. | `k`, `n` whole numbers, `n` at least 0; `p` from 0 to 1. |
| `rm_expint_e1(x)` | The exponential integral of order 1. | `x` above 0. |
| `rm_expint_en(n, x)` | The exponential integral of order n. | `n` a whole number from 0 to 1000; `x` at least 0. |
| `rm_polygamma(n, x)` | The derivative of order n of digamma. | `n` a whole number from 0 to 64; `x` above 0 when `n` is 2 or more. |
| `rm_hurwitz_zeta(s, q)` | The sum of (q + k) to the power -s over k = 0, 1, 2 and so on. | `s` above 1; `q` above 0. |
| `rm_zeta(s)` | The Riemann zeta function. | `s`: a real number other than 1. |
| `rm_zetac(s)` | zeta(s) - 1, with full accuracy for large s. | `s`: a real number other than 1. |
| `rm_dilog(x)` | The dilogarithm. | `x` at most 1. |
| `rm_dirichlet_eta(s)` | The alternating zeta function. | `s`: a real number. |
| `rm_struve_h0(x)` | The Struve function H of order 0. | `x`: a real number. |
| `rm_struve_h1(x)` | The Struve function H of order 1. | `x`: a real number. |
| `rm_struve_l0(x)` | The modified Struve function L of order 0. | `x`: a real number. |
| `rm_struve_l1(x)` | The modified Struve function L of order 1. | `x`: a real number. |
| `rm_zeta_complex(re, im)` | The Riemann zeta function of re + i im. It gives two values: the real and the imaginary part. | `re`, `im`: real numbers; the point 1 has no value. |
| `rm_hurwitz_zeta_complex(re, im, a)` | The Hurwitz zeta function of re + i im with shift a. It gives two values: the real and the imaginary part. | `re`, `im`: real numbers; `a` greater than 0. |
| `rm_riemann_siegel_theta(t)` | The Riemann-Siegel theta function. | `t`: a real number, in radians. |
| `rm_hardy_z(t)` | The Hardy Z function, which is real and has the zeros of zeta on the critical line. | `t`: a real number. |
| `rm_gram_point(n)` | The Gram point of index n. | `n`: a whole number from -1. |
| `rm_zeta_zero(n)` | The height of the n-th zero of zeta on the critical line. | `n`: a whole number from 1. |
| `rm_stieltjes_gamma(k)` | The Stieltjes constant of order k. | `k`: a whole number from 0. |
| `rm_dirichlet_l(re, im, q, n)` | The Dirichlet L-function of re + i im for the character with the Conrey label q, n. It gives two values: the real and the imaginary part. | `re`, `im`: real numbers; `q`, `n`: whole numbers. |
| `rm_dirichlet_character_value(q, n, m)` | The value of the character with the Conrey label q, n at m. It gives two values: the real and the imaginary part. | `q`, `n`, `m`: whole numbers. |
| `rm_hyp1f1(a, b, x)` | Kummer's function M(a, b, x), also written 1F1. | `a`, `b`, `x`: real numbers. The guaranteed region is in `docs/expansion/kummer-hypergeometric-rs.md`: \|a\| at most 50, `b` from 1e-3 to 100 in size and not a whole number at or below 0, \|x\| at most 700. Some points answer "not supported". |
| `rm_hyp1f1_regularized(a, b, x)` | M(a, b, x) divided by gamma(b). It is finite when `b` is 0 or a negative whole number. | As for `rm_hyp1f1`, with \|b\| at most 100. |
| `rm_hyperu(a, b, x)` | The Tricomi function U(a, b, x). | `x` above 0, up to the limits of the Kummer note. |
| `rm_polylog(s, x)` | The polylogarithm Li_s(x) of real order. | `x` at most 1; see `docs/expansion/polylog-and-fermi-dirac-rs.md`. |
| `rm_fermi_dirac(s, x)` | The complete Fermi-Dirac integral of real order `s`. | The orders and arguments of the polylog note. |
| `rm_fermi_dirac_minus_half(x)` | The Fermi-Dirac integral of order -1/2. | As for `rm_fermi_dirac`. |
| `rm_fermi_dirac_half(x)` | The Fermi-Dirac integral of order 1/2. | As for `rm_fermi_dirac`. |
| `rm_fermi_dirac_three_halves(x)` | The Fermi-Dirac integral of order 3/2. | As for `rm_fermi_dirac`. |
| `rm_bose_einstein(s, x)` | The complete Bose-Einstein integral of real order `s`. | `x` below 0, as in the polylog note. |

R has no call with four numbers and no call that returns two numbers from one buffer. So R does not offer `hyp2f1`, `hyp2f1_regularized` (four inputs) and `ln_hyp1f1` (two results). Use the C library or another language for them.

Not in this language: `ln_hyp1f1`, `ln_hyp1f1_f32`, `hyp1f1_u`, `hyperu_u`, `bessel_j_nu_u`, `bessel_y_nu_u`, `bessel_i_nu_u`, `bessel_k_nu_u`, `bessel_i_nu_scaled_u`, `bessel_k_nu_scaled_u`, `lambert_w0_u`, `lambert_wm1_u`, `wright_omega_u`, `voigt_profile_u`, `hyp2f1`, `hyp2f1_regularized`, `bessel_j_zero`, `bessel_y_zero`, `bessel_j_prime_zero`, `bessel_j_zeros`, `bessel_jy_nu`, `bessel_ik_nu`, `fresnel`, `sin_cos_integral`.

## Release notes

- **0.1.0:** first version of the R package. It has all functions of the C library, in double and in single precision.

## Uncertain inputs

A guide for all languages: [numbers with an uncertainty](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/numbers-with-an-uncertainty.md).

An uncertain number is an S3 object for which your session defines `nominal(x)` and `std_dev(x)` and the arithmetic operators. A function accepts it in place of a number, next to plain numbers. The result is built with your operators: `value + g * (x - nominal(x))`, where `value` is the plain result and `g` is the gradient from the C library.

```r
library(ricemathspecial)

# Your session defines the uncertain number and its accessors (a minimal sketch).
uncertain <- function(nominal, std_dev) structure(list(nominal = nominal, std_dev = std_dev), class = "uncertain")
nominal <- function(x) UseMethod("nominal")
nominal.uncertain <- function(x) x$nominal
nominal.default <- function(x) x
std_dev <- function(x) UseMethod("std_dev")
std_dev.uncertain <- function(x) x$std_dev
std_dev.default <- function(x) 0
Ops.uncertain <- function(e1, e2) get(.Generic)(nominal(e1), nominal(e2))

# Plain call, as before.
rm_erf(0.5)

# The same function with an uncertain number `x` (nominal 0.5, std_dev 0.01), next to the plain call.
x <- uncertain(0.5, 0.01)
rm_erf(0.5)
rm_erf(x)
```

- A plain call does not change: its signature, errors and result bits stay the same.
- If your session defines `covariance(x, y)`, the correlation of two inputs goes to the C library.
- A count or an order (`k`, `n` of `rm_binomial_cdf`, `n` of `rm_polygamma` and `rm_expint_en`) must be a plain number.
- An input near a limit gives a warning of class `ricemath_near_limit`; `w$field` names the input.
- A negative `std_dev` or a point where C has no value raises a `ricemath_error` that names `std_dev` or the input.
- A list of uncertain numbers (a batch) raises `ricemath_type_error`. So does a function with no uncertain form, such as `rm_gamma_sign`.

## Weighted log-sum

### logsumexp_weighted

`rm_logsumexp_weighted(x, w)` gives the natural logarithm of the absolute value of the sum of `w * exp(x)`, and the sign of that sum. `x` and `w` are numeric vectors of one length. The result is a named vector `c(value = , sign = )`. The function is stable for large `x`. Use `rm_logsumexp_weighted_f32` for single precision.

An input that is NaN, or two vectors of different lengths, raises a condition of class `ricemath_invalid_input`. A sum of zero gives the value minus infinity and the sign 0.

## Source and help

The source is in the [r folder](https://github.com/ricemath/ricemath-special/tree/main/r).
Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-special/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
