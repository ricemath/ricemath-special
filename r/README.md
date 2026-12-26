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

## Release notes

- **0.1.0:** first version of the R package. It has all functions of the C library, in double and in single precision.

## Uncertain inputs

A guide for all languages: [numbers with an uncertainty](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/numbers-with-an-uncertainty.md).

An uncertain number is an S3 object for which your session defines `nominal(x)` and `std_dev(x)` and the arithmetic operators. A function accepts it in place of a number, next to plain numbers. The result is built with your operators: `value + g * (x - nominal(x))`, where `value` is the plain result and `g` is the gradient from the C library.

```r
# Plain call, as before.
rm_erf(0.5)

# The same function with an uncertain number `x` (nominal 0.5, std_dev 0.01), next to the plain call.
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

Not in this language yet: the Bessel functions of real order (`bessel_j_nu`, `bessel_y_nu`, `bessel_i_nu`, `bessel_k_nu`, `bessel_i_nu_scaled`, `bessel_k_nu_scaled`, `bessel_jy_nu`, `bessel_ik_nu`) and the Bessel zeros (`bessel_j_zero`, `bessel_y_zero`, `bessel_j_prime_zero`, `bessel_j_zeros`). The C library, C# and Java have them. This language has no wrapper for them yet, because the pair results and the two-integer calls need their own code and tests here. See docs/pages/functions.md.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
