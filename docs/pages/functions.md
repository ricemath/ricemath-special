# ricemath-special

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.
The library needs no other package. It allocates no memory and it works without the standard library.

## Words to know

- **Gamma function:** the smooth version of the factorial. Gamma(n + 1) is n factorial for whole numbers n.
- **Pole:** a point where a function has no finite value, for example gamma at 0.
- **Regularized:** divided by a total, so that the result runs from 0 to 1 and you can read it as a chance.
- **Incomplete:** summed or integrated over part of the range only, up to a limit `x`.
- **Tail:** the chance of a value beyond a limit. The lower tail is the chance below the limit. The upper tail is the chance above it.
- **Inverse:** the function that runs backward. It takes a result and gives the input that made it.
- **Shape:** a number that sets the form of a distribution. The letters `a` and `b` name shapes.
- **Logarithm (ln):** the power to which you raise the number e (about 2.718) to get the value. It turns huge numbers into small ones.
- **Series:** a sum of many terms. **Continued fraction:** a fraction that holds a fraction in its denominator, and so on. Both are ways to calculate a function.
- **Newton solver:** a method that finds an input by repeated better guesses.
- **Invalid input:** an input that the function does not accept, for example NaN (not a number) or a value out of range.

## Gamma family

Functions that extend the factorial.

### gamma

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

**Inputs:**
- `x`: a real number, no unit. It must be finite (not NaN and not infinite).

**Result:** The value of gamma at `x`. It is negative for some negative `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`.

**Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### ln_gamma

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

**Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### gamma_sign

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** `1` if gamma(x) is positive, `-1` if it is negative.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

**Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### digamma

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of digamma at `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

**Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### trigamma

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of trigamma at `x`. It is positive for `x > 0`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

**Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

## Beta function and ratios

Functions that combine two gamma values.

### beta

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).

**Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### ln_beta

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of ln(beta(a, b)).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value).

**Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### gamma_ratio

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

**Inputs:**
- `a`: no unit. It must be finite and greater than 0.
- `b`: no unit. It must be finite and greater than 0.

**Result:** The value of gamma(a) / gamma(b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).

**Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### pochhammer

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

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from -1 to 1. It is 0 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### erfc

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from 0 to 2.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### erfcx

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A positive value. It is 1 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence).

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### dawson

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.

**It fails when:** `x` is not finite (invalid input).

**Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### erf_inv

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

**Inputs:**
- `p`: a value of the error function, no unit. It must be finite and from -1 to 1.

**Result:** The `x` with `erf(x) = p`.

**It fails when:** `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).

**Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### erfc_inv

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

**Inputs:**
- `q`: a value of the complementary error function, no unit. It must be finite and from 0 to 2.

**Result:** The `x` with `erfc(x) = q`.

**It fails when:** `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).

**Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

## Incomplete gamma functions

Chances for the gamma distribution, and their inverses.

### gamma_p

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: upper limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1 (the regularized lower incomplete gamma function).

**It fails when:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value).

**Method:** A power series for small `x` and a continued fraction for large `x`.

### gamma_q

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: lower limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1. It is `1 - gamma_p(a, x)`.

**It fails when:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value).

**Method:** A power series for small `x` and a continued fraction for large `x`.

### gamma_p_inv

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1.

**Result:** The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.

**It fails when:** `a` or `p` is not valid (invalid input). `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge (no convergence).

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

### gamma_q_inv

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

**In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.
- `x`: upper limit, no unit. It must be finite and from 0 to 1.

**Result:** A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.

**It fails when:** `a`, `b` or `x` is not valid (invalid input). The continued fraction does not converge (no convergence). The result is not finite (no value).

**Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### beta_inc_inv

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1. Do not use percent.

**Result:** The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.

**It fails when:** `a`, `b` or `p` is not valid (invalid input). The solver does not converge (no convergence). A step has no finite value (no value).

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

## More functions

### erfi

**In plain words:** Gives the imaginary error function for a real input. Use it for growth integrals and in wave models.

**Inputs:**
- `x`: real input, no unit; finite.

**Result:** The value of 2 exp(x²) dawson(x) / sqrt(pi).

**It fails when:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value).

**Method:** A scaled Dawson integral.

### ln_erfc

**In plain words:** Gives the natural logarithm of the complementary error function. Use it when the upper tail is too small to store.

**Inputs:**
- `x`: real input, no unit; finite.

**Result:** The natural logarithm of erfc(x).

**It fails when:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). The series, fraction or solver reaches its step limit (no convergence). Positive infinity gives no value.

**Method:** The logarithm of the scaled complementary error function, minus x².

### normal_cdf

**In plain words:** Gives the chance that a standard normal random value is at most `x`. A standard normal value has mean 0 and variance 1.

**Inputs:**
- `x`: real input, no unit; finite.

**Result:** A chance from 0 to 1.

**It fails when:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence).

**Method:** The complementary error function at -x / sqrt(2), divided by 2.

### ln_normal_cdf

**In plain words:** Gives the natural logarithm of the chance that a standard normal random value is at most `x`. Use it for very small lower tails.

**Inputs:**
- `x`: real input, no unit; finite.

**Result:** The natural logarithm of the lower normal tail.

**It fails when:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). The series, fraction or solver reaches its step limit (no convergence).

**Method:** The log complementary error function at -x / sqrt(2), minus ln(2).

### normal_quantile

**In plain words:** Gives the standard normal limit with lower tail chance `p`. Use it to turn a chance into a distance from the mean.

**Inputs:**
- `p`: tail chance, no unit; finite, 0 < p < 1.

**Result:** The x with normal_cdf(x) = p.

**It fails when:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). p = 0 or 1 gives an infinite limit (no value).

**Method:** The inverse error functions with a scale change.

### normal_quantile_upper

**In plain words:** Gives the standard normal limit with upper tail chance `q`. Use it to keep a small upper tail accurate.

**Inputs:**
- `q`: tail chance, no unit; finite, 0 < q < 1.

**Result:** The x with 1 - normal_cdf(x) = q.

**It fails when:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). q = 0 or 1 gives an infinite limit (no value).

**Method:** Symmetry of the lower normal quantile.

### ln_normal_quantile

**In plain words:** Gives a standard normal limit from the natural logarithm of its lower tail chance. Use it when the chance itself is too small to store.

**Inputs:**
- `ln_p`: natural logarithm of the lower tail chance, no unit; finite and < 0.

**Result:** The x with ln_normal_cdf(x) = ln_p.

**It fails when:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). ln_p = 0 gives an infinite limit (no value).

**Method:** An inverse error function or a bracketed Newton solver in the log tail.

### binomial

**In plain words:** Gives the binomial coefficient. For whole numbers, it counts the ways to choose `k` items from `n` items. It also accepts real numbers in its domain.

**Inputs:**
- `n`: total, no unit; finite; n > -1, k > -1, n - k > -1.
- `k`: selected count, no unit; finite; n > -1, k > -1, n - k > -1.

**Result:** The value of gamma(n + 1) / (gamma(k + 1) gamma(n - k + 1)).

**It fails when:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value).

**Method:** The reciprocal of (n + 1) beta(n - k + 1, k + 1).

### ln_binomial

**In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store.

**Inputs:**
- `n`: total, no unit; finite; n > -1, k > -1, n - k > -1.
- `k`: selected count, no unit; finite; n > -1, k > -1, n - k > -1.

**Result:** The natural logarithm of the binomial coefficient.

**It fails when:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value).

**Method:** A log-beta formula.

### ln_pochhammer

**In plain words:** Gives the natural logarithm of the rising product. Use it when the product is too big to store. The count may be real.

**Inputs:**
- `x`: start of the product, no unit; finite and > 0.
- `n`: real count of factors, no unit; finite and >= 0.

**Result:** The natural logarithm of gamma(x + n) / gamma(x).

**It fails when:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value).

**Method:** A recurrence and a difference of log-gamma values.

### beta_inc_c

**In plain words:** Gives the chance that a beta-distributed random value is more than `x`. Use it to keep a small upper tail accurate.

**Inputs:**
- `a`: shape, no unit; finite and > 0.
- `b`: shape, no unit; finite and > 0.
- `x`: lower limit, no unit; finite, 0 <= x <= 1.

**Result:** A chance from 0 to 1; the complement of beta_inc(a, b, x).

**It fails when:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value).

**Method:** The incomplete beta continued fraction with the shapes swapped.

### student_t_cdf

**In plain words:** Gives the chance that a Student t random value is at most `t`. Use it in tests for a mean when the variance is estimated.

**Inputs:**
- `df`: degrees of freedom (shape count), no unit; finite and > 0.
- `t`: standardized test value, no unit; finite.

**Result:** A chance from 0 to 1.

**It fails when:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value).

**Method:** The regularized incomplete beta function.

### f_cdf

**In plain words:** Gives the chance that an F random value is at most `x`. Use it in tests that compare variances.

**Inputs:**
- `d1`: numerator degrees of freedom, no unit; finite and > 0.
- `d2`: denominator degrees of freedom, no unit; finite and > 0.
- `x`: ratio of scaled variances, no unit; finite and >= 0.

**Result:** A chance from 0 to 1.

**It fails when:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value).

**Method:** The regularized incomplete beta function with a scaled coordinate.

### f_sf

**In plain words:** Gives the chance that an F random value is more than `x`. Use it for a small upper tail in a variance test.

**Inputs:**
- `d1`: numerator degrees of freedom, no unit; finite and > 0.
- `d2`: denominator degrees of freedom, no unit; finite and > 0.
- `x`: ratio of scaled variances, no unit; finite and >= 0.

**Result:** A chance from 0 to 1.

**It fails when:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value).

**Method:** The complementary incomplete beta function with a scaled coordinate.

### binomial_cdf

**In plain words:** Gives the chance of at most `k` successes in `n` independent trials. Each trial has success chance `p`.

**Inputs:**
- `k`: maximum success count, no unit; finite whole number; tails outside 0..n are allowed.
- `n`: trial count, no unit; finite whole number >= 0.
- `p`: success chance, not percent, no unit; finite, 0 <= p <= 1.

**Result:** A chance from 0 to 1; zero below k = 0 and one at or above k = n.

**It fails when:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value).

**Method:** The complementary incomplete beta function.

### expint_en

**In plain words:** Gives the exponential integral of whole order `n`. Use it for models of transport and decay.

**Inputs:**
- `n`: integral order, no unit; whole number, 0 <= n <= 1000.
- `x`: decay input, no unit; finite and >= 0.

**Result:** The integral from 1 to infinity of exp(-x t) / t^n.

**It fails when:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). The series, fraction or solver reaches its step limit (no convergence). x = 0 with n <= 1 is a pole (no value).

**Method:** A power series for x <= 1 and a continued fraction otherwise.

### expint_e1

**In plain words:** Gives the exponential integral of order 1. Use it for decay integrals with a factor of 1 / t.

**Inputs:**
- `x`: decay input, no unit; finite and > 0.

**Result:** The integral from x to infinity of exp(-t) / t.

**It fails when:** An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). x = 0 is a pole (no value).

**Method:** The order-one case of expint_en.

### polygamma

**In plain words:** Gives a derivative of digamma. The whole order `n` selects the derivative; order 0 gives digamma and order 1 gives trigamma.

**Inputs:**
- `n`: derivative order, no unit; whole number, 0 <= n <= 64.
- `x`: evaluation point, no unit; finite; x > 0 for n >= 2; poles at nonpositive whole x.

**Result:** The order n derivative of digamma at x.

**It fails when:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Nonpositive whole x is a pole (no value).

**Method:** A recurrence and an asymptotic series, with digamma and trigamma for orders 0 and 1.

### hurwitz_zeta

**In plain words:** Gives a sum of reciprocal powers starting at `q`. Use it for power sums with a shifted starting point.

**Inputs:**
- `s`: power, no unit; finite and > 1.
- `q`: starting point, no unit; finite and > 0.

**Result:** The sum of (q + k)^(-s) for whole k from 0 to infinity.

**It fails when:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value).

**Method:** Euler-Maclaurin summation, which corrects a finite sum with a tail estimate.

### zeta

**In plain words:** Gives the Riemann zeta function. For `s` above 1, it sums 1 / n^s over the positive whole numbers. It extends this formula to other real inputs except 1.

**Inputs:**
- `s`: real input, no unit; finite.

**Result:** The real Riemann zeta value at s.

**It fails when:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). s = 1 is a pole (no value).

**Method:** Euler-Maclaurin summation and a reflection formula for negative s.

### zetac

**In plain words:** Gives the Riemann zeta function minus 1. Use it to keep a small tail accurate when zeta itself rounds to 1.

**Inputs:**
- `s`: real input, no unit; finite.

**Result:** The value of zeta(s) - 1.

**It fails when:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). s = 1 is a pole (no value).

**Method:** A power sum starting at 2, with zeta continuation for smaller s.

### dilog

**In plain words:** Gives the real dilogarithm. It is the integral of -ln(1 - t) / t from 0 to `x`. Use it in integral formulas.

**Inputs:**
- `x`: integration limit, no unit; finite and <= 1.

**Result:** The real value of Li_2(x).

**It fails when:** An input is not finite or outside the limits (invalid input).

**Method:** Functional equations and a power series for small arguments.

### dirichlet_eta

**In plain words:** Gives the alternating version of the zeta power sum. It extends the alternating sum to all finite real inputs.

**Inputs:**
- `s`: real input, no unit; finite.

**Result:** The value of (1 - 2^(1-s)) zeta(s), with ln(2) at s = 1.

**It fails when:** An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value).

**Method:** A scaled zeta value with a limit at s = 1.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
