# ricemath-special

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

## In plain words

This library calculates special functions. A [special function](https://en.wikipedia.org/wiki/Special_functions) is a named formula that many sciences need and that has no simple form.

**What you can do with it:**
- Turn a test statistic into a p-value. A chi-squared test is one call to [gamma_q](#gamma_q).
- Turn a chance into a limit. For a part with a gamma-distributed life, [gamma_q_inv](#gamma_q_inv) finds the life that 99 of 100 parts reach.
- Work with huge factorials without overflow. [ln_gamma](#ln_gamma) gives the logarithm of the factorial of a big number, for example of 1000.
- Find the chance that a normal random value lies within a set distance of its mean, with [erf](#erf) and [erfc](#erfc). Find the distance for a given chance with [erf_inv](#erf_inv).
- Compute chances for fractions and rates with [beta_inc](#beta_inc), and find the limit for a chance with [beta_inc_inv](#beta_inc_inv).
- Fit a gamma or beta model to data with [digamma](#digamma) and [trigamma](#trigamma).
- Divide two huge gamma values, or build a rising product, with [gamma_ratio](#gamma_ratio) and [pochhammer](#pochhammer).

**Who uses it:**
- Statisticians: they get p-values and confidence limits from the chi-squared, t, F, binomial and normal distributions.
- Reliability engineers: they turn a failure chance into a life limit for a gamma-distributed part life.
- Physicists: they use the error function, [erfcx](#erfcx) and [dawson](#dawson) for heat flow, plasma physics and spectral line shapes.
- Scientists who count things: they use ln_gamma, because the factorial of a large number is too big to store.

**Main topics:**
- [Gamma function](https://en.wikipedia.org/wiki/Gamma_function): the smooth version of the factorial, with its logarithm and its sign.
- [Digamma function](https://en.wikipedia.org/wiki/Digamma_function) and [trigamma function](https://en.wikipedia.org/wiki/Trigamma_function): the first two rates of change of the logarithm of gamma.
- [Beta function](https://en.wikipedia.org/wiki/Beta_function): the scale factor of the beta distribution, built from gamma.
- [Rising factorial](https://en.wikipedia.org/wiki/Falling_and_rising_factorials) (Pochhammer symbol): a product of consecutive terms, with a real count.
- [Error function](https://en.wikipedia.org/wiki/Error_function): the chance of a normal value near its mean, and its complement.
- [Dawson function](https://en.wikipedia.org/wiki/Dawson_function): a close relative of the error function for imaginary arguments.
- [Incomplete gamma function](https://en.wikipedia.org/wiki/Incomplete_gamma_function): the chance for the gamma distribution, which includes the chi-squared test.
- [Incomplete beta function](https://en.wikipedia.org/wiki/Beta_function#Incomplete_beta_function): the chance for the beta distribution, which includes the t, F and binomial tests.
- [Quantile function](https://en.wikipedia.org/wiki/Quantile_function) (inverse functions): the limit for a given chance. Each chance function has one.
- Also in the library, by module path and not on this page: the exponential integral, the Riemann zeta and dilogarithm functions, the Struve functions, the binomial coefficient and the normal distribution. See the documentation of each module.

**A small example.** A chi-squared test with 5 degrees of freedom and a statistic of 8 gives `gamma_q(2.5, 4.0)`. The result is `0.15623562757772244`. This is the p-value: about 16 in 100. In Rust:

```rust
use ricemath_special::gamma_q;
let p_value = gamma_q(2.5_f64, 4.0)?; // 0.15623562757772244
```

Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number. The library works on real numbers, for `f32` and `f64`. It needs no other package. It allocates no memory and it works without the standard library (<abbr title="Rust code that runs without the standard library, for example on a small chip">no_std</abbr>).

**Uncertain forms of the newer functions.** The C header `ricemath_special_uncertain.h` has `rm_special_<name>_u` for these functions: the cosine, sine, hyperbolic cosine and hyperbolic sine integrals, `expint_ei`, `expint_ei_scaled`, `expint_ein`, `log_integral`, `log_integral_offset`, `fresnel_c`, `fresnel_s`, `expit`, `logit`, `exprel`, `log1pexp`, `sinc`, `xlogy`, `bose_einstein`, `fermi_dirac`, `polylog`, `hyp1f1`, `hyperu`, `lambert_w0`, `lambert_wm1`, `wright_omega`, `voigt_profile` and the six real-order Bessel functions `bessel_j_nu`, `bessel_y_nu`, `bessel_i_nu`, `bessel_k_nu`, `bessel_i_nu_scaled` and `bessel_k_nu_scaled`. All of them also have `_propagate` except the last 12 (`hyp1f1`, `hyperu`, `lambert_w0`, `lambert_wm1`, `wright_omega`, `voigt_profile` and the six Bessel functions), which take uncertainty in `x` only. A language shows the uncertain form of a function only when its own page lists it; a function that a language does not have stays in that page's list of missing functions.

## Words to know

## Number types

For a function named `name`, `name` takes `f64`, `name_f32` takes `f32` and rounds inputs one time, `name_u` takes measured numbers, and `name_ratio` takes integers and exact ratios. The ratio result is exact for exact arithmetic formulas; other ratio forms return `f64`. An integer that `f64` cannot hold exactly, such as `9_007_199_254_740_993_i64`, is an error. For example, `stable::log1pexp(0.0_f64)` returns `0.6931471805599453`, `stable::log1pexp(0.0_f32)` returns about `0.6931472`, `stable::log1pexp_u(Measured::exact(0.0_f64))` gives a measured result, and `stable::log1pexp_ratio(0_i32)` returns `0.6931471805599453`. See [the complete list](../number-forms.tsv).

- **[Gamma function](https://en.wikipedia.org/wiki/Gamma_function):** the smooth version of the factorial. Gamma(n + 1) is n factorial for whole numbers n.
- **[Pole](https://en.wikipedia.org/wiki/Zeros_and_poles):** a point where a function has no finite value, for example gamma at 0.
- **[Regularized](https://en.wikipedia.org/wiki/Regularized_gamma_function):** divided by a total, so that the result runs from 0 to 1 and you can read it as a chance.
- **[Incomplete](https://en.wikipedia.org/wiki/Incomplete_gamma_function):** summed or integrated over part of the range only, up to a limit `x`.
- **[Tail](https://en.wikipedia.org/wiki/Survival_function):** the chance of a value beyond a limit. The lower tail is the chance below the limit. The upper tail is the chance above it.
- **[Inverse](https://en.wikipedia.org/wiki/Inverse_function):** the function that runs backward. It takes a result and gives the input that made it.
- **[Shape](https://en.wikipedia.org/wiki/Shape_parameter):** a number that sets the form of a distribution. The letters `a` and `b` name shapes.
- **[Logarithm (ln)](https://en.wikipedia.org/wiki/Natural_logarithm):** the power to which you raise the number e (about 2.718) to get the value. It turns huge numbers into small ones.
- **[Series](https://en.wikipedia.org/wiki/Series_(mathematics)):** a sum of many terms. **[Continued fraction](https://en.wikipedia.org/wiki/Continued_fraction):** a fraction that holds a fraction in its denominator, and so on. Both are ways to calculate a function.
- **[Newton solver](https://en.wikipedia.org/wiki/Newton%27s_method):** a method that finds an input by repeated better guesses.
- **[p-value](https://en.wikipedia.org/wiki/P-value):** the chance of a result at least as extreme as the one you saw, if the null hypothesis is true.
- **[Derivative](https://en.wikipedia.org/wiki/Derivative) (rate of change):** how fast a function changes when its input changes.
- **[Overflow](https://en.wikipedia.org/wiki/Arithmetic_overflow):** a result that is larger than the biggest number the type can hold.
- **[NaN](https://en.wikipedia.org/wiki/NaN):** "not a number", the value of a failed calculation such as 0 divided by 0.
- **Invalid input:** an input that the function does not accept, for example NaN or a value out of range.

## How the parts fit together

![Map of the function groups: the gamma family feeds the beta functions, the incomplete gamma functions and the incomplete beta functions; each incomplete function has an inverse; the error functions are a separate group.](../images/function-map.svg)

- **Gamma family** ([gamma](#gamma), [ln_gamma](#ln_gamma), [gamma_sign](#gamma_sign), [digamma](#digamma), [trigamma](#trigamma)): the base of the library. The other groups use its code. Call [ln_gamma](#ln_gamma) with [gamma_sign](#gamma_sign) when [gamma](#gamma) is too big.
- **Beta function and ratios** ([beta](#beta), [ln_beta](#ln_beta), [gamma_ratio](#gamma_ratio), [pochhammer](#pochhammer)): products and quotients of gamma values. Use these and not a quotient of two [gamma](#gamma) calls, which can overflow.
- **Error functions** ([erf](#erf), [erfc](#erfc), [erfcx](#erfcx), [dawson](#dawson), [erf_inv](#erf_inv), [erfc_inv](#erfc_inv)): chances for the normal curve. Use [erfc](#erfc) for a small tail and [erfcx](#erfcx) when even [erfc](#erfc) is too small to store.
- **Incomplete gamma** ([gamma_p](#gamma_p), [gamma_q](#gamma_q), [gamma_p_inv](#gamma_p_inv), [gamma_q_inv](#gamma_q_inv)): from a limit to a chance, and back. Use [gamma_q](#gamma_q) for a p-value.
- **Incomplete beta** ([beta_inc](#beta_inc), [beta_inc_inv](#beta_inc_inv)): the same for the beta distribution.

The usual order of calls: first check what your problem needs (a chance, a limit or a scale). Call the chance function to go from a limit to a chance. Call its inverse to go from a chance to a limit. Check each result for an error before you use it.

The next drawing shows the gamma function. It passes through the factorials.

![Curve of the gamma function from x = 0.2 to 5, with dots at 1, 1, 2, 6 and 24 for the factorials of 0 to 4.](../images/gamma-curve.svg)

The next drawing shows the two chances of the incomplete gamma function for shape 2. They always add up to 1.

![Two curves for shape 2: P rises from 0 to 1 and Q falls from 1 to 0, with a marked point at x = 3 where P is 0.8008517265285443.](../images/gamma-p-q.svg)

The last drawing shows the error function and its complement.

![The error function rises from -1 to 1. Its complement falls from 2 to 0. A dot marks erf(0.5) = 0.5205.](../images/erf-erfc.svg)

## Gamma family

Functions that extend the factorial.

### gamma

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

**Inputs:**
- `x`: a real number, no unit. It must be finite (not NaN and not infinite).

**Result:** The value of gamma at `x`. It is negative for some negative `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`.

**Uncertain form:** `gamma_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `gamma_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; exclude nonpositive integers; overflow near 171.62 (f64), 35.04 (f32); a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 1.0, 2.0, 3.0, 4.0, 5.0, 6.0 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

**More detail:** Gamma(n) is (n - 1)! for whole numbers n, so gamma(5) is 24. The curve passes between those points, and gamma(0.5) is the square root of pi. The code uses the [Stirling series](https://en.wikipedia.org/wiki/Stirling%27s_approximation) with 8 correction terms for `x` of 10 or more. For `x` from 0 up to 10 it moves `x` up with the recurrence Gamma(x) = Gamma(x + n) / (x (x + 1) ... (x + n - 1)), in at most 10 steps. For negative `x` it uses the [reflection formula](https://en.wikipedia.org/wiki/Gamma_function) Gamma(x) = pi / (sin(pi x) Gamma(1 - x)). The result overflows above about 171.62 for `f64` and 35.04 for `f32`.

**How it fits:** Call [ln_gamma](#ln_gamma) and [gamma_sign](#gamma_sign) instead when the value is too big to store. [beta](#beta), [gamma_ratio](#gamma_ratio) and [pochhammer](#pochhammer) build on it.

**Sources:** `spec/gamma.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### ln_gamma

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

**Uncertain form:** `ln_gamma_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `ln_gamma_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; exclude nonpositive integers; finite log result required; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 1.0, 2.0, 3.0, 4.0, 5.0, 6.0 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

**More detail:** The result is ln of the absolute value of gamma, so it stays small when gamma is huge. For example, `ln_gamma(100.0)` is 359.1342053695754, which is the logarithm of 99!. For `x` of 10 or more the code uses the [Stirling series](https://en.wikipedia.org/wiki/Stirling%27s_approximation). Near 1 and 2, where the logarithm is 0, it uses a special series so that the result keeps its relative accuracy. For negative `x` it uses the reflection formula. The `f64` result overflows only for `x` above about 2.5e305.

**How it fits:** Use it with [gamma_sign](#gamma_sign) to rebuild the signed value that [gamma](#gamma) would give. [ln_beta](#ln_beta) is the same idea for the beta function.

**Sources:** `spec/gamma.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### gamma_sign

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** `1` if gamma(x) is positive, `-1` if it is negative.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

**Uncertain form:** none. `gamma_sign` takes plain numbers only. Reason: exact sign function.

**Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

**More detail:** Gamma is positive for every positive `x`. For negative `x` that is not a whole number, gamma changes sign at each pole, so the sign alternates. For example `gamma_sign(-0.5)` is -1 and `gamma_sign(-1.5)` is 1. The code finds the sign from the sign of sin(pi x), which is exact at the whole numbers. It never computes the size of gamma, so it cannot overflow.

**How it fits:** Pair it with [ln_gamma](#ln_gamma): the sign from this function times exp of the logarithm gives gamma. [gamma](#gamma) gives both in one value when that value fits the type.

**Sources:** `spec/gamma.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### digamma

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of digamma at `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

**Uncertain form:** `digamma_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `digamma_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; exclude nonpositive integers; finite result required; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 1.0, 2.0, 3.0, 4.0, 5.0, 6.0 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

**More detail:** Digamma is the [derivative](https://en.wikipedia.org/wiki/Derivative) of ln(gamma). Its value at 1 is minus the [Euler-Mascheroni constant](https://en.wikipedia.org/wiki/Euler%E2%80%93Mascheroni_constant), -0.5772156649015323. The code adds the terms 1/x + 1/(x + 1) + ... to move `x` up to 10 or more. Then it uses an asymptotic series (a series that is accurate for large `x`). For negative `x` it uses a reflection formula with the cotangent. The name of the family is [polygamma function](https://en.wikipedia.org/wiki/Polygamma_function).

**How it fits:** [trigamma](#trigamma) is the next rate of change. Both use the recurrence of [gamma](#gamma). `polygamma` (module `polygamma`) covers higher orders.


### trigamma

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of trigamma at `x`. It is positive for `x > 0`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

**Uncertain form:** `trigamma_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `trigamma_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; exclude nonpositive integers; finite result required; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 1.0, 2.0, 3.0, 4.0, 5.0, 6.0 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

**More detail:** Trigamma is the derivative of [digamma](#digamma), so it is the second derivative of ln(gamma). Its value at 1 is pi squared over 6, 1.6449340668482264. It is positive for `x > 0`. The code uses the same plan as digamma: a recurrence up to 10 or more, then an asymptotic series, and a reflection formula for negative `x`. For a tiny `x` such as 1e-300 the value overflows and the function returns the no value error. See also the [polygamma function](https://en.wikipedia.org/wiki/Polygamma_function).

**How it fits:** Use it with [digamma](#digamma) to get the variance of an estimate in a gamma or beta model. `polygamma` (module `polygamma`) gives the higher orders.


## Beta function and ratios

Functions that combine two gamma values.

### beta

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).

**Uncertain form:** `beta_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `beta_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite a > 0, b > 0; finite result required; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 3.0, 1.0e+1, 3.1e+1, 1.67e+2 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

**More detail:** Beta(a, b) is the number that scales the beta distribution so that its total chance is 1. It equals gamma(a) times gamma(b) over gamma(a + b). For example `beta(2.0, 3.0)` is 1/12, 0.08333333333333333. When a + b is below 170 for `f64` (34 for `f32`) the code uses the gamma values. For larger values it takes exp of [ln_beta](#ln_beta), so that no part overflows. Read more in the article on the [beta function](https://en.wikipedia.org/wiki/Beta_function).

**How it fits:** It is built from [gamma](#gamma). Use [ln_beta](#ln_beta) when the value is very small or very large, and [beta_inc](#beta_inc) for the chance up to a limit.

**Sources:** `spec/beta.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### ln_beta

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of ln(beta(a, b)).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value).

**Uncertain form:** `ln_beta_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `ln_beta_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite a > 0, b > 0; finite result required; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 3.0, 1.0e+1, 3.1e+1, 1.67e+2 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

**More detail:** This is ln of [beta](#beta). For example `ln_beta(100.0, 200.0)` is -192.13419227497894, while beta itself is a tiny number. For large shapes the code adds three Stirling series (see [Stirling's approximation](https://en.wikipedia.org/wiki/Stirling%27s_approximation)) in one formula. This way it never subtracts two huge logarithms. A sum of three ln_gamma calls would lose all digits for `a = 1` and `b = 1e10`.

**How it fits:** [beta](#beta) gives the plain value. [ln_gamma](#ln_gamma) is the one-argument version of the same idea.

**Sources:** `spec/beta.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### gamma_ratio

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

**Inputs:**
- `a`: no unit. It must be finite and greater than 0.
- `b`: no unit. It must be finite and greater than 0.

**Result:** The value of gamma(a) / gamma(b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).

**Uncertain form:** `gamma_ratio_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `gamma_ratio_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite a > 0, b > 0; finite result required; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 3.0, 1.0e+1, 3.4e+1, 1.7e+2 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It takes the difference of two log-gamma values in a way that loses few digits.

**More detail:** The result is gamma(a) over gamma(b). For example `gamma_ratio(100.5, 100.0)` is 9.987507861262516, close to the square root of 100. When both `a` and `b` are below 170 for `f64` (34 for `f32`) the code divides the two gamma values. Otherwise it takes exp of the difference of two log-gamma values. Do not use `gamma_ratio(x + n, x)` for a rising product when `n` is small: use [pochhammer](#pochhammer).

**How it fits:** It uses the same code as [gamma](#gamma) and [ln_gamma](#ln_gamma). [pochhammer](#pochhammer) is the better choice for gamma(x + n) over gamma(x).

**Sources:** `spec/gamma_ratio.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### pochhammer

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

**Inputs:**
- `x`: start of the product, no unit. It must be finite and greater than 0.
- `n`: count of factors, no unit. It must be finite and at least 0.

**Result:** The value of gamma(x + n) / gamma(x).

**It fails when:** `x` is not finite or not above 0 (invalid input). `n` is not finite or below 0 (invalid input). The result is larger than the biggest number of the type (no value).

**Uncertain form:** `pochhammer_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `pochhammer_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x > 0, real n >= 0; finite result required; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 1.0, 2.0, 3.0, 4.0, 5.0, 6.0 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** It uses the gamma ratio method.

**More detail:** The [rising factorial](https://en.wikipedia.org/wiki/Falling_and_rising_factorials) (x)_n is x times (x + 1) and so on, for `n` factors. For example `pochhammer(3.0, 2.0)` is 3 times 4, which is 12 (the README shows 11.999999999999993, which is 12 up to rounding). The code allows a real `n`. It uses the identity with gamma(x + n) over gamma(x), and it keeps `n` as a number of its own in the difference of two log-gamma values, so the rounding of `x + n` costs no digits. For `n = 0` the result is exactly 1.

**How it fits:** It is a safer form of [gamma_ratio](#gamma_ratio) when `n` is small next to `x`. It also uses [gamma](#gamma) code.

**Sources:** `spec/gamma_ratio.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


## Confluent hypergeometric functions

Kummer's function M(a, b, x), also written 1F1. Many special cases are values of it: moments of the noncentral distributions, the Rice and Nakagami distributions, hydrogen-like wave functions, and Laguerre and Hermite functions of real degree. The functions are in the module `ricemath_special::hyp1f1` and take `f64` only. **In Go (native port):** `special.Hyp1F1(a, b, x)`, `Hyp1F1Regularized`, `LnHyp1F1` (returns the logarithm and the sign), `HyperU`, `Hyp2F1`, `Hyp2F1Regularized`, `Polylog`, `FermiDirac` (and `FermiDiracMinusHalf`, `FermiDiracHalf`, `FermiDiracThreeHalves`) and `BoseEinstein` take plain real numbers and return `(value, error)`; `special.Hyp1F1(1.0, 2.0, 1.0)` gives 1.718282 (checked by `ExampleHyp1F1` in `go/hypergeometric_example_test.go`). The `_u`, `_propagate` and `_f32` forms are not in Go yet. Ada, JavaScript and the Excel add-in do not have these functions yet (a later row); see docs/go.md.

### hyp1f1

**In plain words:** Gives Kummer's function M(a, b, x), the sum of the series (a)(a+1)... x^s / ((b)(b+1)... s!).

**Inputs:**
- `a`: a real number, no unit, with absolute value at most 50.
- `b`: a real number, no unit, with absolute value from 0.001 to 100, and not within 1e-9 of 0, -1, -2, ...
- `x`: a real number, no unit, with absolute value at most 700.

**Result:** M(a, b, x), no unit. The relative error is at most 1e-13 where the result is not within 1e-3 relative of a zero (the worst error measured is in the note `docs/expansion/kummer-hypergeometric-rs.md`).

**It fails when:** an input is not finite or is outside its range, or `b` is at a pole (invalid input for `a`, `b` or `x`). The series would lose too many digits (no value, reason "not supported"; the table of the sub-regions is in the note: about a at most -25 with x from 5 to 400, and a at least 20 with x from -400 to -5). The result is larger than the biggest `f64` (no value).

**Method:** The series, summed in double-double arithmetic (two `f64` per number). For negative `x` also Kummer's transformation M(a, b, x) = e^x M(b - a, b, -x); the sum that loses fewer digits is used.

**More detail:** For example `hyp1f1(1.0, 2.0, 1.0)` is 1.7182818284590452, and `hyp1f1(0.5, 1.5, -1.0)` is 0.74682413281242703. M(a, a, x) is e^x and M(0, b, x) is 1.

**Uncertain form:** [hyp1f1_u](#hyp1f1_u) (Rust, `x` only). **Limits that give a warning:** none are set for this function; the call fails when the value or the slope is not supported. **Corners and jumps:** none known; the slope is smooth in x inside the supported region. `f32` form: [hyp1f1_f32](#hyp1f1_f32).

**How it fits:** See [hyp1f1_regularized](#hyp1f1_regularized) for M divided by gamma(b) and [ln_hyp1f1](#ln_hyp1f1) for the logarithm.

### hyp1f1_regularized

**In plain words:** Gives M(a, b, x) divided by gamma(b). Unlike [hyp1f1](#hyp1f1) it has a finite value also when `b` is 0, -1, -2, ...

**Inputs:**
- `a`: a real number, no unit, with absolute value at most 50.
- `b`: a real number, no unit, with absolute value at most 100. Whole numbers at or below 0 are allowed.
- `x`: a real number, no unit, with absolute value at most 700.

**Result:** M(a, b, x) / gamma(b), no unit. The relative error is at most 1e-13.

**It fails when:** an input is not finite or is outside its range (invalid input), the series loses too many digits (no value, "not supported"), or the result is larger than the biggest `f64` (no value).

**Method:** As [hyp1f1](#hyp1f1), with a product in place of 1/(b)(b+1)... so that no term divides by zero at a pole of gamma.

**More detail:** For example `hyp1f1_regularized(1.0, 0.0, 1.0)` is e, 2.718281828459045: M(a, 0, x) / gamma(0) is a x M(a + 1, 2, x).

**Uncertain form:** `hyp1f1_regularized_u(a, b, x)` takes exact `a` and `b` and a measured `x` (value and standard deviation), and gives the plain value with a first-order standard deviation in `x`; see [the methods and validation](../methods/uncertain_rest.md#hyp1f1_regularized_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**How it fits:** See [hyp1f1](#hyp1f1).

### ln_hyp1f1

**In plain words:** Gives the natural logarithm of the absolute value of M(a, b, x), and the sign of M.

**Inputs:** As [hyp1f1](#hyp1f1).

**Result:** A pair: ln|M| and the sign (1.0, -1.0, or 0.0 when M is 0 and ln|M| is minus infinity). The absolute error of ln|M| is at most 1e-13 times the larger of 1 and |ln|M||.

**It fails when:** As [hyp1f1](#hyp1f1), but there is no overflow error.

**Method:** The same scaled sum as [hyp1f1](#hyp1f1); the logarithm is taken before the scale factor is applied.

**More detail:** For example `ln_hyp1f1(1.0, 2.0, 1.0)` is (0.5413248546129181, 1.0).

**Uncertain form:** none. `ln_hyp1f1` takes plain numbers only. Reason: the result has two outputs (value and sign) and the `_u` type has one. `f32` form: [ln_hyp1f1_f32](#ln_hyp1f1_f32).

**How it fits:** Use it when M is too big or too small to store.

## Error functions

Functions about the normal curve.

### hyperu

**In plain words:** Gives Tricomi's function U(a, b, x), the second solution of Kummer's equation, which decays like x^(-a) for large x.

**Inputs:**
- `a`: a real number, no unit, with absolute value at most 30.
- `b`: a real number, no unit, with absolute value at most 30.
- `x`: a real number, no unit, with 0 < x <= 700.

**Result:** U(a, b, x), no unit. The relative error is at most 1e-13 where the result is not within 1e-3 relative of a zero (the worst error measured is in the note `docs/expansion/kummer-hypergeometric-rs.md`).

**It fails when:** an input is not finite or is outside its range, or `x` is 0 or negative (invalid input for `a`, `b` or `x`). The two-term form loses more than a factor 50 (no value, reason "not supported"): `b` a whole number (when `a` and `a - b + 1` are not whole numbers <= 0), `b` near a whole number, and `x` from about 1 up (the table of a, b, x ranges is in the note). An honest smaller region is kept instead of a wrong digit.

**Method:** DLMF 13.2.7 (U(-m, b, x) is a polynomial), 13.2.40 (U(a, b, x) = x^(1-b) U(a - b + 1, 2 - b, x)) and 13.2.42 (a sum of two M terms with gamma factors), in double-double arithmetic.

**More detail:** For example `hyperu(0.5, 0.5, 1.0)` is 0.75787215614131211, and `hyperu(0.0, b, x)` is 1. `hyperu(1.0, 1.0, 1.0)` gives "not supported": b is a whole number and no confirmed method is in the crate.

**How it fits:** See [hyp1f1](#hyp1f1) for the other solution M.

**Uncertain form:** [hyperu_u](#hyperu_u) (Rust, `x` only). **Limits that give a warning:** none are set for this function; the call fails when the value or the slope is not supported. **Corners and jumps:** none known; the slope is smooth in x inside the supported region. `f32` form: [hyperu_f32](#hyperu_f32).

### hyp1f1_u

**In plain words:** Gives M(a, b, x) and its first-order standard deviation for an uncertain `x`.

**Inputs:** `a`, `b` as in [hyp1f1](#hyp1f1) (no unit, exact); `x` a measured number (value and standard deviation, no unit).

**Result:** The value of [hyp1f1](#hyp1f1) and |(a/b) M(a + 1, b + 1, x)| times the standard deviation. The value has the bits of the plain call; the deviation agrees with the reference to 1e-12 relative.

**It fails when:** an input of the plain call is invalid (error as [hyp1f1](#hyp1f1)), the standard deviation is negative or not finite, or M(a + 1, b + 1, x) is outside the region or not supported (error "not supported", for example a = 50). No uncertainty is made up.

**Method:** The plain function in `f64` (see [hyp1f1](#hyp1f1) and [hyperu](#hyperu)); the derivative is the term-by-term derivative of DLMF 13.2.2 for M and dU/dx = -a U(a + 1, b + 1, x) for U, both confirmed at 20 points or more by `tools/oracle/gen_kummer_forms.py`.

**More detail:** Example: `hyp1f1_u(1.0, 2.0, Measured::new(1.0, 0.01)?)` has value 1.7182818284590452 and std_dev 0.01 (dM/dx = 1 there).

**How it fits:** See [hyp1f1](#hyp1f1) and [hyperu](#hyperu).

**Uncertain form:** none (this is the form). This function takes plain numbers only.

### hyperu_u

**In plain words:** Gives U(a, b, x) and its first-order standard deviation for an uncertain `x`.

**Inputs:** `a`, `b` as in [hyperu](#hyperu) (no unit, exact); `x > 0` a measured number.

**Result:** The value of [hyperu](#hyperu) and |a U(a + 1, b + 1, x)| times the standard deviation, to 1e-11 relative.

**It fails when:** an input of the plain call is invalid, the standard deviation is negative or not finite, or U(a + 1, b + 1, x) is outside the region (a or b above 29) or "not supported" (it is for most a > 0 with x > 0.01).

**Method:** The plain function in `f64` (see [hyp1f1](#hyp1f1) and [hyperu](#hyperu)); the derivative is the term-by-term derivative of DLMF 13.2.2 for M and dU/dx = -a U(a + 1, b + 1, x) for U, both confirmed at 20 points or more by `tools/oracle/gen_kummer_forms.py`.

**More detail:** Example: `hyperu_u(0.0, 0.5, Measured::new(1.0, 0.1)?)` has value 1 and std_dev 0.

**How it fits:** See [hyp1f1](#hyp1f1) and [hyperu](#hyperu).

**Uncertain form:** none (this is the form). This function takes plain numbers only.

### hyp1f1_f32

**In plain words:** Gives M(a, b, x) for `f32` input, calculated in `f64` and rounded once.

**Inputs:** `f32` numbers a, b, x; ranges and units as [hyp1f1](#hyp1f1).

**Result:** M as `f32`, relative error at most 1e-6 where the result is not within 1e-3 relative of a zero.

**It fails when:** as [hyp1f1](#hyp1f1), and the result is above the largest `f32` (no value, reason "overflow").

**Method:** The plain function in `f64` (see [hyp1f1](#hyp1f1) and [hyperu](#hyperu)); the derivative is the term-by-term derivative of DLMF 13.2.2 for M and dU/dx = -a U(a + 1, b + 1, x) for U, both confirmed at 20 points or more by `tools/oracle/gen_kummer_forms.py`.

**More detail:** Example: `hyp1f1_f32(1.0, 2.0, 1.0)` is 1.7182819.

**How it fits:** See [hyp1f1](#hyp1f1) and [hyperu](#hyperu).

**Uncertain form:** none (this is the form). This function takes plain numbers only.

### hyp1f1_regularized_f32

**In plain words:** Gives M(a, b, x) / gamma(b) for `f32` input.

**Inputs:** `f32` numbers a, b, x; ranges and units as [hyp1f1_regularized](#hyp1f1_regularized).

**Result:** The regularized M as `f32`, relative error at most 1e-6 away from zeros.

**It fails when:** as [hyp1f1_regularized](#hyp1f1_regularized), and overflow of `f32`.

**Method:** The plain function in `f64` (see [hyp1f1](#hyp1f1) and [hyperu](#hyperu)); the derivative is the term-by-term derivative of DLMF 13.2.2 for M and dU/dx = -a U(a + 1, b + 1, x) for U, both confirmed at 20 points or more by `tools/oracle/gen_kummer_forms.py`.

**More detail:** Example: `hyp1f1_regularized_f32(1.0, 0.0, 1.0)` is 2.7182817.

**How it fits:** See [hyp1f1](#hyp1f1) and [hyperu](#hyperu).

**Uncertain form:** none (this is the form). This function takes plain numbers only.

### ln_hyp1f1_f32

**In plain words:** Gives (ln|M|, sign) for `f32` input.

**Inputs:** `f32` numbers a, b, x; ranges and units as [ln_hyp1f1](#ln_hyp1f1).

**Result:** Absolute error at most 1e-6 times max(1, |ln|M||).

**It fails when:** as [ln_hyp1f1](#ln_hyp1f1).

**Method:** The plain function in `f64` (see [hyp1f1](#hyp1f1) and [hyperu](#hyperu)); the derivative is the term-by-term derivative of DLMF 13.2.2 for M and dU/dx = -a U(a + 1, b + 1, x) for U, both confirmed at 20 points or more by `tools/oracle/gen_kummer_forms.py`.

**More detail:** Example: `ln_hyp1f1_f32(1.0, 2.0, 1.0)` is (0.5413249, 1.0).

**How it fits:** See [hyp1f1](#hyp1f1) and [hyperu](#hyperu).

**Uncertain form:** none (this is the form). This function takes plain numbers only.

### hyperu_f32

**In plain words:** Gives U(a, b, x) for `f32` input.

**Inputs:** `f32` numbers a, b, x; ranges and units as [hyperu](#hyperu).

**Result:** U as `f32`, relative error at most 1e-6 away from zeros.

**It fails when:** as [hyperu](#hyperu), and overflow of `f32`.

**Method:** The plain function in `f64` (see [hyp1f1](#hyp1f1) and [hyperu](#hyperu)); the derivative is the term-by-term derivative of DLMF 13.2.2 for M and dU/dx = -a U(a + 1, b + 1, x) for U, both confirmed at 20 points or more by `tools/oracle/gen_kummer_forms.py`.

**More detail:** Example: `hyperu_f32(0.5, 0.5, 1.0)` is 0.75787216.

**How it fits:** See [hyp1f1](#hyp1f1) and [hyperu](#hyperu).

**Uncertain form:** none (this is the form). This function takes plain numbers only.

### erf

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from -1 to 1. It is 0 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.

**Uncertain form:** `erf_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `erf_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at -1.0, 0.0, 1.0 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

**More detail:** For a normal random value with mean 0 and standard deviation s, the chance of a value within distance `x s sqrt(2)` of 0 is erf(x). The function is odd: erf(-x) is minus erf(x). For example `erf(0.5)` is 0.5204998778130465. For `|x|` up to 1 the code sums a power series (the [Maclaurin series](https://en.wikipedia.org/wiki/Taylor_series) of the integral). Above 1 it uses a [continued fraction](https://en.wikipedia.org/wiki/Continued_fraction) for the tail and subtracts it from 1. See the article on the [error function](https://en.wikipedia.org/wiki/Error_function).

**How it fits:** [erfc](#erfc) gives the tail. [erf_inv](#erf_inv) runs it backward. `normal_cdf` (module `erfcx`) is the same curve for the standard normal distribution.

**Sources:** `spec/erf.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### erfc

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from 0 to 2.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.

**Uncertain form:** `erfc_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `erfc_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at -1.0, 0.0, 1.0 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

**More detail:** This is 1 - erf(x). For a normal random value it is the chance of a value farther from the mean than `x s sqrt(2)`, on both sides. For example `erfc(3.0)` is 0.000022090496998585448. For `x` above 1 the code computes the tail directly with a continued fraction, so a small value keeps all its digits. The value underflows to 0 above about 26.5 for `f64` and 10 for `f32`. For `x` below -1 it returns 2 minus the tail.

**How it fits:** Use it in place of `1 - erf(x)` for large `x`. [erfcx](#erfcx) goes further when even [erfc](#erfc) underflows. [erfc_inv](#erfc_inv) runs it backward.

**Sources:** `spec/erf.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### erfcx

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A positive value. It is 1 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence).

**Uncertain form:** `erfcx_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `erfcx_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; overflow below about -26.6 (f64), -9.4 (f32); a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at -1.0, 0.0, 1.0 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

**More detail:** This is exp(x squared) times [erfc](#erfc)(x). The factor cancels the fast fall of erfc, so the result stays in range for large `x`. For example `erfcx(10.0)` is 0.056140992743822574. For large `x` it behaves like 1 over (x sqrt(pi)). For `x` above 1 the code uses a continued fraction. For very negative `x` the result overflows: below about -26.6 for `f64` and -9.4 for `f32`. See also the [Faddeeva function](https://en.wikipedia.org/wiki/Faddeeva_function), which extends it to complex numbers.

**How it fits:** It extends [erfc](#erfc) to a wider range. [erfc_inv](#erfc_inv) calls it inside its solver. `ln_erfc` (module `erfcx`) gives the logarithm.

**Sources:** `spec/erfcx.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### dawson

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.

**It fails when:** `x` is not finite (invalid input).

**Uncertain form:** `dawson_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `dawson_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at -6.5, 0.0, 6.5 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

**More detail:** Dawson's integral is F(x) = exp(-x squared) times the integral of exp(t squared) from 0 to x. For example `dawson(1.0)` is 0.5380795069127683. It is odd, and for large `x` it falls like 1 over (2x). For `|x|` below 6.5 the code sums a power series with positive terms. For larger `|x|` it sums an asymptotic series. The plain alternating series would lose all its digits above `|x| = 5`. See the article on the [Dawson function](https://en.wikipedia.org/wiki/Dawson_function).

**How it fits:** It is a relative of [erfcx](#erfcx): `erfi` (module `erfcx`) is 2 exp(x squared) dawson(x) over sqrt(pi).

**Sources:** `spec/dawson.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### erf_inv

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

**Inputs:**
- `p`: a value of the error function, no unit. It must be finite and from -1 to 1.

**Result:** The `x` with `erf(x) = p`.

**It fails when:** `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).

**Uncertain form:** `erf_inv_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `erf_inv_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite -1 < p < 1; endpoints return NoValue; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at -5.0e-1, 0.0, 5.0e-1 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

**More detail:** The result is the `x` with erf(x) = p. For example `erf_inv(0.5)` is 0.4769362762044699. For `p` of -1 or 1 the answer is infinite, so the function returns the no value error. The code uses the symmetry erf_inv(-p) = -erf_inv(p). For `|p|` up to 1/2 it solves erf(x) = |p|, and above that it calls [erfc_inv](#erfc_inv) of 1 - |p|. The solver is [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) inside a bracket, with bisection as a fall back. It stops when a step is below 4 times the machine epsilon times `|x|`, or after 100 steps.

**How it fits:** It is the inverse of [erf](#erf). For a tail chance that you know with full accuracy, call [erfc_inv](#erfc_inv). `normal_quantile` (module `erf_inv`) works with the normal curve directly.

**Sources:** `spec/erf_inv.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### erfc_inv

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

**Inputs:**
- `q`: a value of the complementary error function, no unit. It must be finite and from 0 to 2.

**Result:** The `x` with `erfc(x) = q`.

**It fails when:** `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).

**Uncertain form:** `erfc_inv_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `erfc_inv_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite 0 < q < 2; endpoints return NoValue; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 5.0e-1, 1.0, 1.5 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

**More detail:** The result is the `x` with erfc(x) = q. For example `erfc_inv(0.5)` is 0.4769362762044699, the same as `erf_inv(0.5)`. For `q` of 0 or 2 the answer is infinite and the function returns the no value error. For `q` above 1 it uses erfc_inv(q) = -erfc_inv(2 - q). For `q` below 1/2 it solves a scaled form with [erfcx](#erfcx), so that a tiny `q` does not underflow. The solver is [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) inside a bracket, with at most 100 steps.

**How it fits:** It is the inverse of [erfc](#erfc). [erf_inv](#erf_inv) calls it for `p` near 1. `normal_quantile_upper` (module `erf_inv`) works with the normal curve directly.

**Sources:** `spec/erf_inv.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


## Incomplete gamma functions

Chances for the gamma distribution, and their inverses.

### gamma_p

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: upper limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1 (the regularized lower incomplete gamma function).

**It fails when:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value).

**Uncertain form:** `gamma_p_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `gamma_p_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite a > 0, x >= 0; negative signed zero x is rejected; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 3.0 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A power series for small `x` and a continued fraction for large `x`.

**More detail:** P(a, x) is the chance that a value of the [gamma distribution](https://en.wikipedia.org/wiki/Gamma_distribution) with shape `a` is at most `x`. For example `gamma_p(2.0, 3.0)` is 0.8008517265285443. For `x` of a + 1 or more the code finds the upper tail with a continued fraction and subtracts it from 1. For smaller `x` and `a` of 1 or more it sums a power series. For `a` below 1 it computes both tails without cancellation, also for a tiny `a`. See the article on the [incomplete gamma function](https://en.wikipedia.org/wiki/Incomplete_gamma_function).

**How it fits:** [gamma_q](#gamma_q) is the other tail, and the two add up to 1. [gamma_p_inv](#gamma_p_inv) runs it backward. It builds on the code of [ln_gamma](#ln_gamma).

**Sources:** `spec/incomplete_gamma.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### gamma_q

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: lower limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1. It is `1 - gamma_p(a, x)`.

**It fails when:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value).

**Uncertain form:** `gamma_q_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `gamma_q_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite a > 0, x >= 0; negative signed zero x is rejected; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 3.0 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A power series for small `x` and a continued fraction for large `x`.

**More detail:** Q(a, x) is the chance that a gamma-distributed value is above `x`. A chi-squared test with k degrees of freedom and statistic s has the p-value Q(k/2, s/2). For example `gamma_q(2.5, 4.0)` is 0.15623562757772244, the p-value for 5 degrees of freedom and a statistic of 8. The code uses the same method as [gamma_p](#gamma_p), and it takes the complement only where the other value is at most about 1/2. A small tail therefore keeps its digits. See the [chi-squared distribution](https://en.wikipedia.org/wiki/Chi-squared_distribution).

**How it fits:** Use it when you need the upper tail and [gamma_p](#gamma_p) when you need the lower tail. [gamma_q_inv](#gamma_q_inv) runs it backward.

**Sources:** `spec/incomplete_gamma.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### gamma_p_inv

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1.

**Result:** The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.

**It fails when:** `a` or `p` is not valid (invalid input). `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge (no convergence).

**Uncertain form:** `gamma_p_inv_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `gamma_p_inv_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite a > 0, 0 <= p < 1; p=1 returns NoValue; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 5.0e-1 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

**More detail:** The result is the `x` with P(a, x) = p. For example `gamma_p_inv(2.0, 0.5)` is 1.678346990016661, the median of the gamma distribution with shape 2. The code works with the smaller of the two tails and solves for ln(x), so that a tail value such as 1e-300 keeps its relative accuracy. It first finds a bracket: it starts at `x = a` (or 1 for `a` below 1) and multiplies or divides by 4, in at most 2000 steps. Then it runs [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) with bisection as a fall back, in at most 200 steps.

**How it fits:** It is the inverse of [gamma_p](#gamma_p). Use [gamma_q_inv](#gamma_q_inv) when you know the upper tail.

**Sources:** `spec/gamma_inv.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### gamma_q_inv

**In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `q`: a chance, no unit. It must be finite and from 0 to 1.

**Result:** The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.

**It fails when:** `a` or `q` is not valid (invalid input). `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge (no convergence).

**Uncertain form:** `gamma_q_inv_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `gamma_q_inv_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite a > 0, 0 < q <= 1; q=0 returns NoValue; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 5.0e-1 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

**More detail:** The result is the `x` with Q(a, x) = q. For example `gamma_q_inv(3.0, 0.99)` is 0.4360451650782934: only 1 value in 100 is below it. For the life example above, 99 in 100 parts last at least this long after you scale the result to the units of the life. The method is the same as for [gamma_p_inv](#gamma_p_inv): the smaller tail, a bracket, and [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) in ln(x). For `q` of 0 the answer is infinite, so the function returns the no value error.

**How it fits:** It is the inverse of [gamma_q](#gamma_q). [gamma_p_inv](#gamma_p_inv) takes the lower tail instead.

**Sources:** `spec/gamma_inv.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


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

**Uncertain form:** `beta_inc_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `beta_inc_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite a > 0, b > 0, 0 <= x <= 1; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 4.28571429e-1 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A continued fraction, with a swap of the two shapes when `x` is large.

**More detail:** I_x(a, b) is the chance that a value of the [beta distribution](https://en.wikipedia.org/wiki/Beta_distribution) with shapes `a` and `b` is at most `x`. For example `beta_inc(2.0, 3.0, 0.4)` is 0.5248. The code evaluates a continued fraction. When `x` is at or above (a + 1) / (a + b + 2) it swaps the two shapes, using I_x(a, b) = 1 - I_(1-x)(b, a), so that the fraction is always evaluated where it converges well. See the article on the [incomplete beta function](https://en.wikipedia.org/wiki/Beta_function#Incomplete_beta_function).

**How it fits:** [beta_inc_inv](#beta_inc_inv) runs it backward. It uses the code of [ln_gamma](#ln_gamma) for the factor in front. `student_t_cdf`, `f_cdf` and `binomial_cdf` (module `incomplete_beta`) are built on it.


### beta_inc_inv

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1. Do not use percent.

**Result:** The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.

**It fails when:** `a`, `b` or `p` is not valid (invalid input). The solver does not converge (no convergence). A step has no finite value (no value).

**Uncertain form:** `beta_inc_inv_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `beta_inc_inv_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite a > 0, b > 0, 0 <= p <= 1; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at 5.0e-1 of the first input; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

**More detail:** The result is the `x` from 0 to 1 with I_x(a, b) = p. For example `beta_inc_inv(2.0, 3.0, 0.5)` is 0.38572756813238956, the median of the beta distribution with shapes 2 and 3. For `p` above 1/2 the code solves for the other tail and returns 1 minus the answer, so that `p` near 1 keeps its accuracy. The solver is [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) on the interval from 0 to 1, with bisection as a fall back. It stops when a step is below 4 times the machine epsilon times `x`, or after 300 steps.

**How it fits:** It is the inverse of [beta_inc](#beta_inc). There is no upper-tail inverse in this library. For a known upper tail `q`, swap the shapes: `1 - beta_inc_inv(b, a, q)` keeps a small `q` accurate.

## Exponential integral Ei, Ein and the logarithmic integral

`Ei(x)` is the exponential integral of a real argument: the principal value of the integral of `e^t / t` from minus infinity to `x`. It appears in well-test analysis in hydrology and petroleum work, in plasma physics, and, as `li(x) = Ei(ln x)`, in the count of primes. `Ein(x)` is the entire function `integral from 0 to x of (1 - e^-t) / t dt`. All five functions are in `ricemath_special::expint_ei` and take `f32` or `f64`. Each has a `_u` form for a measured argument and a `_propagate` form with arrays.

### expint_ei

**In plain words:** Gives the exponential integral `Ei(x)` for a real `x`. For negative `x` it is minus the function `E1` of `-x`.

**Inputs:**
- `x`: a real number, no unit, finite. `x = 0` gives minus infinity.

**Result:** The value `Ei(x)`, no unit. It is 0 at `x = 0.3725074107813666`.

**It fails when:** `x` is not finite (invalid input). `x` is above about 709.7 and the result does not fit in the type (no value).

**Uncertain form:** `expint_ei_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for the input. `expint_ei_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x, x != 0; x below about 709.7; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** x=0 pole; x=0.3725 zero; x=40 method switch; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A power series for `x` up to 40, a Taylor step from the zero of `Ei` for `x` between 0.25 and 0.5, an asymptotic series above 40, and `-E1(-x)` for negative `x`.

**More detail:** The error is below 8 eps in the tests, and below 4 eps of the distance to the zero within 1e-6 of it. For example `expint_ei(1.0_f64)` is 1.895117816355937.

**How it fits:** [expint_ei_scaled](#expint_ei_scaled) avoids the overflow, [log_integral](#log_integral) is `Ei(ln x)`, and [expint_ein](#expint_ein) is the entire companion.


### expint_ein

**In plain words:** Gives the entire function `Ein(x)`, the integral of `(1 - e^-t) / t` from 0 to `x`, for every real `x`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ein(x)`, no unit. `Ein(0)` is 0.

**It fails when:** `x` is not finite (invalid input). `x` is below about -710 and the result does not fit in the type (no value).

**Uncertain form:** `expint_ein_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for the input. `expint_ein_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** x=2 method switch; x=0 slope 1; no jump is known inside the range. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** The alternating series for `x` up to 2, `E1(x) + ln x + gamma` above 2, and a series or the asymptotic form of `Ei` for negative `x`.

**More detail:** The error is below 4 eps in the tests. For example `expint_ein(1.0_f64)` is 0.7965995992970531.

**How it fits:** [expint_ei](#expint_ei) is `-Ein(-x) + ln x + gamma`.


### expint_ei_scaled

**In plain words:** Gives `e^-x Ei(x)`. Use it for large `x`, where `Ei(x)` itself does not fit in the type.

**Inputs:**
- `x`: a real number, no unit, finite. `x = 0` gives minus infinity.

**Result:** The value `e^-x Ei(x)`, no unit. For large `|x|` it is close to `1/x`.

**It fails when:** `x` is not finite (invalid input).

**Uncertain form:** `expint_ei_scaled_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for the input. `expint_ei_scaled_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x, x != 0; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** x=0 pole; x=40 method switch; no jump is known inside the range. An output with no finite slope (a pole) is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** The asymptotic series above 40, `Ei(x)` times `e^-x` for 0 to 40, and a continued fraction for negative `x`.

**More detail:** The error is below 8 eps in the tests. For example `expint_ei_scaled(1000.0_f64)` is close to 0.001001.

**How it fits:** [expint_ei](#expint_ei) is the unscaled function.


### log_integral

**In plain words:** Gives the logarithmic integral `li(x)`, the integral of `1 / ln t` from 0 to `x`. It estimates the number of primes up to `x`.

**Inputs:**
- `x`: a real number, no unit, finite, at least 0. `x = 1` gives minus infinity.

**Result:** The value `li(x) = Ei(ln x)`, no unit. `li(0)` is 0. The zero of `li` is at `1.4513692348833811`.

**It fails when:** `x` is not finite or is negative (invalid input). The result does not fit in the type (no value).

**Uncertain form:** `log_integral_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for the input. `log_integral_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x >= 0, x != 1; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** x=1 pole; x=1.4514 zero; no jump is known inside the range. An output with no finite slope (a pole) is unavailable and the reason is given. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** `Ei(ln x)`; for `x` above 1.7 the form `x e^-t Ei(t)` with `t = ln x`, so that the rounding of `ln x` does not grow; a Taylor step near the zero.

**More detail:** The error is below 8 eps in the tests. For example `log_integral(2.0_f64)` is 1.0451637801174928.

**How it fits:** [log_integral_offset](#log_integral_offset) gives `li(x) - li(2)`; [expint_ei](#expint_ei) is the base function.


### log_integral_offset

**In plain words:** Gives `li(x) - li(2)` for `x` of at least 2. Use it as the estimate of the number of primes up to `x`.

**Inputs:**
- `x`: a real number, no unit, finite, at least 2.

**Result:** The value of the integral of `1 / ln t` from 2 to `x`, no unit. `x = 2` gives 0.

**It fails when:** `x` is below 2 or not finite (invalid input).

**Uncertain form:** `log_integral_offset_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for the input. `log_integral_offset_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x >= 2; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** x=2.6 method switch; no jump is known inside the range. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A Taylor step at `ln 2` for `x` up to 2.6, so that the subtraction does not lose digits, and `li(x) - li(2)` above.

**More detail:** The error is below 8 eps in the tests. For example `log_integral_offset(1.0e6_f64)` is 78626.50399568206.

**How it fits:** [log_integral](#log_integral) gives `li(x)`.


## Bessel functions
These functions solve the equations of round shapes: drums, pipes, wires, spheres. `J` and `Y` oscillate; `I` and `K` grow and fall. The order `n` is a whole number (real order is not in the library yet). Each function has a form for order 0 and a form for order 1 with the names `bessel_j0`, `bessel_j1` and so on; they give the same results as the call with `n = 0` or `n = 1`.
### bessel_jn

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna.

**Inputs:**
- `n`: the order, a whole number with `-100000 <= n <= 100000`.
- `x`: a real number, no unit, finite.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

**Uncertain form:** none. `bessel_jn` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** A power series for `|x| <= 25`, the Hankel asymptotic series for large `x`, and a recurrence in the stable direction for large orders.

**More detail:** Near a zero of J only the absolute error is small (about 1e-15 times the size of the wave); elsewhere the relative error is small. For example `bessel_jn(2, 1.0_f64)` is 0.11490348493190046.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

### bessel_j0

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 0 form of [bessel_jn](#bessel_jn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_jn](#bessel_jn) for the limits.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

**Uncertain form:** none. `bessel_j0` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** A power series for `|x| <= 25`, the Hankel asymptotic series for large `x`, and a recurrence in the stable direction for large orders.

**More detail:** Near a zero of J only the absolute error is small (about 1e-15 times the size of the wave); elsewhere the relative error is small. For example `bessel_j0(1.0_f64)` is 0.7651976865579666.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

**Sources:** `spec/bessel.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_j1

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 1 form of [bessel_jn](#bessel_jn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_jn](#bessel_jn) for the limits.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

**Uncertain form:** none. `bessel_j1` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** A power series for `|x| <= 25`, the Hankel asymptotic series for large `x`, and a recurrence in the stable direction for large orders.

**More detail:** Near a zero of J only the absolute error is small (about 1e-15 times the size of the wave); elsewhere the relative error is small. For example `bessel_j1(1.0_f64)` is 0.4400505857449335.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

**Sources:** `spec/bessel.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_yn

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, greater than 0.

**Result:** The value of Y.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

**Uncertain form:** none. `bessel_yn` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** The logarithmic series for `x <= 25`, the Hankel series for large `x`, and the forward recurrence for the order.

**More detail:** Near a zero of Y only the absolute error is small. For example `bessel_yn(2, 1.0_f64)` is -1.650682606816254.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

### bessel_y0

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 0 form of [bessel_yn](#bessel_yn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_yn](#bessel_yn) for the limits.

**Result:** The value of Y.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

**Uncertain form:** none. `bessel_y0` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** The logarithmic series for `x <= 25`, the Hankel series for large `x`, and the forward recurrence for the order.

**More detail:** Near a zero of Y only the absolute error is small. For example `bessel_y0(1.0_f64)` is 0.08825696421567696.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

**Sources:** `spec/bessel.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_y1

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 1 form of [bessel_yn](#bessel_yn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_yn](#bessel_yn) for the limits.

**Result:** The value of Y.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

**Uncertain form:** none. `bessel_y1` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** The logarithmic series for `x <= 25`, the Hankel series for large `x`, and the forward recurrence for the order.

**More detail:** Near a zero of Y only the absolute error is small. For example `bessel_y1(1.0_f64)` is -0.7812128213002887.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

**Sources:** `spec/bessel.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_in

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, finite.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there.

**Uncertain form:** none. `bessel_in` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** A power series for `|x| <= 25`, the asymptotic series for large `x`, and the backward recurrence for large orders.

**More detail:** The relative error is small everywhere (all terms have the same sign). For example `bessel_in(2, 1.0_f64)` is 0.1357476697670383.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

### bessel_i0

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 0 form of [bessel_in](#bessel_in) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_in](#bessel_in) for the limits.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there.

**Uncertain form:** none. `bessel_i0` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** A power series for `|x| <= 25`, the asymptotic series for large `x`, and the backward recurrence for large orders.

**More detail:** The relative error is small everywhere (all terms have the same sign). For example `bessel_i0(1.0_f64)` is 1.2660658777520084.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

**Sources:** `spec/bessel.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_i1

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 1 form of [bessel_in](#bessel_in) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_in](#bessel_in) for the limits.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there.

**Uncertain form:** none. `bessel_i1` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** A power series for `|x| <= 25`, the asymptotic series for large `x`, and the backward recurrence for large orders.

**More detail:** The relative error is small everywhere (all terms have the same sign). For example `bessel_i1(1.0_f64)` is 0.565159103992485.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

**Sources:** `spec/bessel.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_ine

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, finite.

**Result:** The scaled value of I.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

**Uncertain form:** none. `bessel_ine` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** The same methods as [bessel_in](#bessel_in), without the final factor.

**More detail:** The relative error is small everywhere. For example `bessel_ine(0, 1000.0_f64)` is 0.01261724045589126.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

### bessel_i0e

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 0 form of [bessel_ine](#bessel_ine) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_ine](#bessel_ine) for the limits.

**Result:** The scaled value of I.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

**Uncertain form:** none. `bessel_i0e` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** The same methods as [bessel_in](#bessel_in), without the final factor.

**More detail:** The relative error is small everywhere. For example `bessel_i0e(1.0_f64)` is 0.4657596075936404.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

**Sources:** `spec/bessel.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_i1e

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 1 form of [bessel_ine](#bessel_ine) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_ine](#bessel_ine) for the limits.

**Result:** The scaled value of I.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

**Uncertain form:** none. `bessel_i1e` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** The same methods as [bessel_in](#bessel_in), without the final factor.

**More detail:** The relative error is small everywhere. For example `bessel_i1e(1.0_f64)` is 0.20791041534970845.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

**Sources:** `spec/bessel.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_kn

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, greater than 0.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

**Uncertain form:** none. `bessel_kn` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** The trapezoid rule on the integral of exp(-x cosh t) cosh(n t) for the orders 0 and 1, then the forward recurrence.

**More detail:** The relative error is small everywhere. For example `bessel_kn(2, 1.0_f64)` is 1.624838898635177.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

### bessel_k0

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 0 form of [bessel_kn](#bessel_kn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kn](#bessel_kn) for the limits.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

**Uncertain form:** none. `bessel_k0` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** The trapezoid rule on the integral of exp(-x cosh t) cosh(n t) for the orders 0 and 1, then the forward recurrence.

**More detail:** The relative error is small everywhere. For example `bessel_k0(1.0_f64)` is 0.4210244382407083.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

**Sources:** `spec/bessel.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_k1

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 1 form of [bessel_kn](#bessel_kn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kn](#bessel_kn) for the limits.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

**Uncertain form:** none. `bessel_k1` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** The trapezoid rule on the integral of exp(-x cosh t) cosh(n t) for the orders 0 and 1, then the forward recurrence.

**More detail:** The relative error is small everywhere. For example `bessel_k1(1.0_f64)` is 0.6019072301972346.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

**Sources:** `spec/bessel.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_kne

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, greater than 0.

**Result:** The scaled value of K.

**It fails when:** As [bessel_kn](#bessel_kn), but it does not fall to 0.

**Uncertain form:** none. `bessel_kne` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** The same methods as [bessel_kn](#bessel_kn), without the final factor.

**More detail:** The relative error is small everywhere. For example `bessel_kne(0, 1000.0_f64)` is 0.03962832160075422.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

### bessel_k0e

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 0 form of [bessel_kne](#bessel_kne) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kne](#bessel_kne) for the limits.

**Result:** The scaled value of K.

**It fails when:** As [bessel_kn](#bessel_kn), but it does not fall to 0.

**Uncertain form:** none. `bessel_k0e` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** The same methods as [bessel_kn](#bessel_kn), without the final factor.

**More detail:** The relative error is small everywhere. For example `bessel_k0e(1.0_f64)` is 1.1444630798068948.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

**Sources:** `spec/bessel.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_k1e

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 1 form of [bessel_kne](#bessel_kne) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kne](#bessel_kne) for the limits.

**Result:** The scaled value of K.

**It fails when:** As [bessel_kn](#bessel_kn), but it does not fall to 0.

**Uncertain form:** none. `bessel_k1e` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** The same methods as [bessel_kn](#bessel_kn), without the final factor.

**More detail:** The relative error is small everywhere. For example `bessel_k1e(1.0_f64)` is 1.636153486263258.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

**Sources:** `spec/bessel.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### spherical_bessel_j

**In plain words:** Gives the spherical Bessel function j of integer order `n`. Use it for waves in three dimensions and for scattering.

**Inputs:**
- `n`: the order, a whole number from 0 to 100000.
- `x`: a real number, no unit, finite.

**Result:** The value of j. `j(n, -x) = (-1)^n j(n, x)`.

**It fails when:** `x` is not finite or `n` is above 100000 (invalid input).

**Uncertain form:** none. `spherical_bessel_j` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** Closed forms with sine and cosine for the orders 0 and 1, a power series for `|x| <= 2`, then a recurrence in the stable direction.

**More detail:** Near a zero only the absolute error is small. For example `spherical_bessel_j(2, 1.0_f64)` is 0.06203505201137384.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

### spherical_bessel_y

**In plain words:** Gives the spherical Bessel function y of integer order `n`; the second solution, which grows at 0.

**Inputs:**
- `n`: the order, a whole number from 0 to 100000.
- `x`: a real number, no unit, greater than 0.

**Result:** The value of y.

**It fails when:** `x` is negative or not finite, or `n` is above 100000 (invalid input). `x` is 0 or the result is too large (no value).

**Uncertain form:** none. `spherical_bessel_y` takes plain numbers only. Reason: the first-order `_u` form is not yet available; the derivative follows from the recurrence.

**Method:** Closed forms for the orders 0 and 1, then the forward recurrence.

**More detail:** Near a zero only the absolute error is small. For example `spherical_bessel_y(2, 1.0_f64)` is -3.605017566159969.

**How it fits:** Part of the Bessel family; [bessel_j_fill](#bessel_j_fill) and the other fill functions give all orders from 0 to n in one call.

### bessel_j_fill

**In plain words:** Fills a caller-owned slice `out` with J of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_jn](#bessel_jn) with `n = k`. The recurrence runs in the stable direction (stable direction: backward for large orders).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

**Uncertain form:** none. `bessel_j_fill` takes plain numbers only. Reason: fills a slice of orders; no single output.

**Method:** Series or asymptotic series for the start values, then the recurrence.

**More detail:** An empty slice is allowed. For example `bessel_j_fill(1.0, &mut out)?; // out[3] is J(3, 1.0)=0.0195633539826684` with `out` of length 4 sets `out[0]` to `out[3]`.

**How it fits:** Same values as [bessel_jn](#bessel_jn).

### bessel_y_fill

**In plain words:** Fills a caller-owned slice `out` with Y of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_yn](#bessel_yn) with `n = k`. The recurrence runs in the stable direction (forward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

**Uncertain form:** none. `bessel_y_fill` takes plain numbers only. Reason: fills a slice of orders; no single output.

**Method:** Series or asymptotic series for the start values, then the recurrence.

**More detail:** An empty slice is allowed. For example `bessel_y_fill(1.0, &mut out)?;` with `out` of length 4 sets `out[0]` to `out[3]`.

**How it fits:** Same values as [bessel_yn](#bessel_yn).

### bessel_i_fill

**In plain words:** Fills a caller-owned slice `out` with I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_in](#bessel_in) with `n = k`. The recurrence runs in the stable direction (backward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

**Uncertain form:** none. `bessel_i_fill` takes plain numbers only. Reason: fills a slice of orders; no single output.

**Method:** Series or asymptotic series for the start values, then the recurrence.

**More detail:** An empty slice is allowed. For example `bessel_i_fill(1.0, &mut out)?;` with `out` of length 4 sets `out[0]` to `out[3]`.

**How it fits:** Same values as [bessel_in](#bessel_in).

### bessel_ie_fill

**In plain words:** Fills a caller-owned slice `out` with the scaled I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_ine](#bessel_ine) with `n = k`. The recurrence runs in the stable direction (backward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

**Uncertain form:** none. `bessel_ie_fill` takes plain numbers only. Reason: fills a slice of orders; no single output.

**Method:** Series or asymptotic series for the start values, then the recurrence.

**More detail:** An empty slice is allowed. For example `bessel_ie_fill(1000.0, &mut out)?;` with `out` of length 4 sets `out[0]` to `out[3]`.

**How it fits:** Same values as [bessel_ine](#bessel_ine).

### bessel_k_fill

**In plain words:** Fills a caller-owned slice `out` with K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_kn](#bessel_kn) with `n = k`. The recurrence runs in the stable direction (forward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

**Uncertain form:** none. `bessel_k_fill` takes plain numbers only. Reason: fills a slice of orders; no single output.

**Method:** Series or asymptotic series for the start values, then the recurrence.

**More detail:** An empty slice is allowed. For example `bessel_k_fill(1.0, &mut out)?;` with `out` of length 4 sets `out[0]` to `out[3]`.

**How it fits:** Same values as [bessel_kn](#bessel_kn).

### bessel_ke_fill

**In plain words:** Fills a caller-owned slice `out` with the scaled K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_kne](#bessel_kne) with `n = k`. The recurrence runs in the stable direction (forward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

**Uncertain form:** none. `bessel_ke_fill` takes plain numbers only. Reason: fills a slice of orders; no single output.

**Method:** Series or asymptotic series for the start values, then the recurrence.

**More detail:** An empty slice is allowed. For example `bessel_ke_fill(1000.0, &mut out)?;` with `out` of length 4 sets `out[0]` to `out[3]`.

**How it fits:** Same values as [bessel_kne](#bessel_kne).


**Bessel functions of real order**
In module `bessel_real`. `nu` and `x` have no unit. Valid range: `|nu| <= 200`, `0 <= x <= 1e5`; other input is an invalid-input error. Some non-whole `nu` with large `x` give "not supported" for J and Y (see docs/expansion/bessel-real-order-rs.md). The `_u` forms take an exact `nu` and a `Measured` `x`.

### bessel_j_nu_u

**In plain words:** Gives J of real order with a standard uncertainty in `x`. The order has no uncertainty.

**Inputs:**
- `nu`: exact order, `-199 <= nu <= 200`.
- `x`: a `Measured` number, `0 < x <= 1e5`.

**Result:** the value of `bessel_j_nu` and `|slope| * std_dev`; the slope is from a recurrence (derived and confirmed with mpmath).

**It fails when:** the plain call fails (invalid input), `std_dev` is invalid, or the slope needs `x = 0` or an order below -200 (not supported).

**Example:** `bessel_j_nu_u(0.5_f64, Measured::new(1.0, 0.01).unwrap())` has the value of `bessel_j_nu(0.5, 1.0)`.

**Uncertain form:** `bessel_j_nu_u` is this form; `nu` is exact and `x` is one measured number. **Limits that give a warning:** none; a slope that needs `x = 0` or an order below -200 is an error. **Corners and jumps:** the slope is the exact derivative, so the standard deviation drops to 0 at a zero of the derivative of J or Y.

### bessel_y_nu_u

**In plain words:** Gives Y of real order with a standard uncertainty in `x`. The order has no uncertainty.

**Inputs:**
- `nu`: exact order, `-199 <= nu <= 200`.
- `x`: a `Measured` number, `0 < x <= 1e5`.

**Result:** the value of `bessel_y_nu` and `|slope| * std_dev`; the slope is from a recurrence (derived and confirmed with mpmath).

**It fails when:** the plain call fails (invalid input), `std_dev` is invalid, or the slope needs `x = 0` or an order below -200 (not supported).

**Example:** `bessel_y_nu_u(0.5_f64, Measured::new(1.0, 0.01).unwrap())` has the value of `bessel_y_nu(0.5, 1.0)`.

**Uncertain form:** `bessel_y_nu_u` is this form; `nu` is exact and `x` is one measured number. **Limits that give a warning:** none; a slope that needs `x = 0` or an order below -200 is an error. **Corners and jumps:** the slope is the exact derivative, so the standard deviation drops to 0 at a zero of the derivative of J or Y.

### bessel_i_nu_u

**In plain words:** Gives I of real order with a standard uncertainty in `x`. The order has no uncertainty.

**Inputs:**
- `nu`: exact order, `-199 <= nu <= 200`.
- `x`: a `Measured` number, `0 < x <= 1e5`.

**Result:** the value of `bessel_i_nu` and `|slope| * std_dev`; the slope is from a recurrence (derived and confirmed with mpmath).

**It fails when:** the plain call fails (invalid input), `std_dev` is invalid, or the slope needs `x = 0` or an order below -200 (not supported).

**Example:** `bessel_i_nu_u(0.5_f64, Measured::new(1.0, 0.01).unwrap())` has the value of `bessel_i_nu(0.5, 1.0)`.

**Uncertain form:** `bessel_i_nu_u` is this form; `nu` is exact and `x` is one measured number. **Limits that give a warning:** none; a slope that needs `x = 0` or an order below -200 is an error. **Corners and jumps:** the slope is the exact derivative, so the standard deviation drops to 0 at a zero of the derivative of J or Y.

### bessel_k_nu_u

**In plain words:** Gives K of real order with a standard uncertainty in `x`. The order has no uncertainty.

**Inputs:**
- `nu`: exact order, `-199 <= nu <= 200`.
- `x`: a `Measured` number, `0 < x <= 1e5`.

**Result:** the value of `bessel_k_nu` and `|slope| * std_dev`; the slope is from a recurrence (derived and confirmed with mpmath).

**It fails when:** the plain call fails (invalid input), `std_dev` is invalid, or the slope needs `x = 0` or an order below -200 (not supported).

**Example:** `bessel_k_nu_u(0.5_f64, Measured::new(1.0, 0.01).unwrap())` has the value of `bessel_k_nu(0.5, 1.0)`.

**Uncertain form:** `bessel_k_nu_u` is this form; `nu` is exact and `x` is one measured number. **Limits that give a warning:** none; a slope that needs `x = 0` or an order below -200 is an error. **Corners and jumps:** the slope is the exact derivative, so the standard deviation drops to 0 at a zero of the derivative of J or Y.

### bessel_i_nu_scaled_u

**In plain words:** Gives e^-x I of real order with a standard uncertainty in `x`. The order has no uncertainty.

**Inputs:**
- `nu`: exact order, `-199 <= nu <= 200`.
- `x`: a `Measured` number, `0 < x <= 1e5`.

**Result:** the value of `bessel_i_nu_scaled` and `|slope| * std_dev`; the slope is from a recurrence (derived and confirmed with mpmath).

**It fails when:** the plain call fails (invalid input), `std_dev` is invalid, or the slope needs `x = 0` or an order below -200 (not supported).

**Example:** `bessel_i_nu_scaled_u(0.5_f64, Measured::new(1.0, 0.01).unwrap())` has the value of `bessel_i_nu_scaled(0.5, 1.0)`.

**Uncertain form:** `bessel_i_nu_scaled_u` is this form; `nu` is exact and `x` is one measured number. **Limits that give a warning:** none; a slope that needs `x = 0` or an order below -200 is an error. **Corners and jumps:** the slope is the exact derivative, so the standard deviation drops to 0 at a zero of the derivative of J or Y.

### bessel_k_nu_scaled_u

**In plain words:** Gives e^x K of real order with a standard uncertainty in `x`. The order has no uncertainty.

**Inputs:**
- `nu`: exact order, `-199 <= nu <= 200`.
- `x`: a `Measured` number, `0 < x <= 1e5`.

**Result:** the value of `bessel_k_nu_scaled` and `|slope| * std_dev`; the slope is from a recurrence (derived and confirmed with mpmath).

**It fails when:** the plain call fails (invalid input), `std_dev` is invalid, or the slope needs `x = 0` or an order below -200 (not supported).

**Example:** `bessel_k_nu_scaled_u(0.5_f64, Measured::new(1.0, 0.01).unwrap())` has the value of `bessel_k_nu_scaled(0.5, 1.0)`.

The `f32` calls are the same generic functions: `bessel_j_nu(0.5_f32, 1.0_f32)`. There are no separate `_f32` names.

## Airy functions
These functions solve `y'' = x y`. They describe a wave near a turning point: light near a rainbow, a quantum particle in a linear field. `Ai` falls for positive `x` and `Bi` grows; both oscillate for negative `x`. Each function has a scaled form for `x >= 0` that does not underflow or overflow, and a function that gives the first zeros.

**Uncertain form:** `bessel_k_nu_scaled_u` is this form; `nu` is exact and `x` is one measured number. **Limits that give a warning:** none; a slope that needs `x = 0` or an order below -200 is an error. **Corners and jumps:** the slope is the exact derivative, so the standard deviation drops to 0 at a zero of the derivative of J or Y.

### airy_ai

**In plain words:** Gives the Airy function `Ai(x)`, the solution that goes to 0 for large positive `x`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ai(x)`. It underflows to 0 above about `x = 105`; use [airy_aie](#airy_aie) there.

**It fails when:** `x` is not finite (invalid input).

**Uncertain form:** none. `airy_ai` takes plain numbers only. Reason: the first-order `_u` form is not yet available; Ai'' = x Ai gives the rule.

**Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

**More detail:** For `x < 0` only the absolute error is small near a zero. For example `airy_ai(1.0_f64)` is 0.13529241631288141.

**How it fits:** Part of the Airy family; [airy](#airy) gives all four values in one call.

### airy_aip

**In plain words:** Gives the derivative `Ai'(x)` of the Airy function `Ai`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ai'(x)`.

**It fails when:** `x` is not finite (invalid input).

**Uncertain form:** none. `airy_aip` takes plain numbers only. Reason: the first-order `_u` form is not yet available; Ai'' = x Ai gives the rule.

**Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

**More detail:** For example `airy_aip(1.0_f64)` is -0.1591474412967932.

**How it fits:** Part of the Airy family; [airy](#airy) gives all four values in one call.

### airy_bi

**In plain words:** Gives the Airy function `Bi(x)`, the solution that grows for large positive `x`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Bi(x)`.

**It fails when:** `x` is not finite (invalid input), or `Bi` does not fit in the type (above about `x = 104` for `f64`; no value).

**Uncertain form:** none. `airy_bi` takes plain numbers only. Reason: the first-order `_u` form is not yet available; Bi'' = x Bi gives the rule.

**Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

**More detail:** For example `airy_bi(1.0_f64)` is 1.2074235949528713.

**How it fits:** Part of the Airy family; [airy](#airy) gives all four values in one call.

### airy_bip

**In plain words:** Gives the derivative `Bi'(x)` of the Airy function `Bi`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Bi'(x)`.

**It fails when:** `x` is not finite (invalid input), or the result does not fit in the type (no value).

**Uncertain form:** none. `airy_bip` takes plain numbers only. Reason: the first-order `_u` form is not yet available; Bi'' = x Bi gives the rule.

**Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

**More detail:** For example `airy_bip(1.0_f64)` is 0.9324359333927756.

**How it fits:** Part of the Airy family; [airy](#airy) gives all four values in one call.

### airy_aie

**In plain words:** Gives `exp(2/3 x^(3/2)) Ai(x)`, the scaled `Ai`, so that it does not underflow.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value; it is near `1 / (2 sqrt(pi) x^(1/4))` for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

**Uncertain form:** none. `airy_aie` takes plain numbers only. Reason: the first-order `_u` form is not yet available.

**Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

**More detail:** For example `airy_aie(2.0_f64)` is 0.2301649186525116.

**How it fits:** Part of the Airy family; [airy](#airy) gives all four values in one call.

### airy_aipe

**In plain words:** Gives `exp(2/3 x^(3/2)) Ai'(x)`, the scaled derivative of `Ai`.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value.

**It fails when:** `x` is negative or not finite (invalid input).

**Uncertain form:** none. `airy_aipe` takes plain numbers only. Reason: the first-order `_u` form is not yet available.

**Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

**More detail:** For example `airy_aipe(0.0_f64)` is -0.2588194037928068.

**How it fits:** Part of the Airy family; [airy](#airy) gives all four values in one call.

### airy_bie

**In plain words:** Gives `exp(-2/3 x^(3/2)) Bi(x)`, the scaled `Bi`, so that it does not overflow.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value; it is near `1 / (sqrt(pi) x^(1/4))` for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

**Uncertain form:** none. `airy_bie` takes plain numbers only. Reason: the first-order `_u` form is not yet available.

**Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

**More detail:** For example `airy_bie(2.0_f64)` is 0.5004372543040949.

**How it fits:** Part of the Airy family; [airy](#airy) gives all four values in one call.

### airy_bipe

**In plain words:** Gives `exp(-2/3 x^(3/2)) Bi'(x)`, the scaled derivative of `Bi`.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value.

**It fails when:** `x` is negative or not finite (invalid input).

**Uncertain form:** none. `airy_bipe` takes plain numbers only. Reason: the first-order `_u` form is not yet available.

**Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

**More detail:** For example `airy_bipe(0.0_f64)` is 0.4482883573538264.

**How it fits:** Part of the Airy family; [airy](#airy) gives all four values in one call.

### airy

**In plain words:** Gives `Ai(x)`, `Ai'(x)`, `Bi(x)` and `Bi'(x)` in one call.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** A tuple `(Ai, Ai', Bi, Bi')`.

**It fails when:** `x` is not finite (invalid input), or `Bi` or `Bi'` does not fit in the type (no value).

**Uncertain form:** none. `airy` takes plain numbers only. Reason: returns four values; no single output.

**Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

**More detail:** One call costs about the same as one single function. The values satisfy `Ai Bi' - Ai' Bi = 1/pi`. For example `airy(1.0_f64)` gives `(0.13529241631288141, -0.1591474412967932, 1.2074235949528713, 0.9324359333927756)`.

**How it fits:** Part of the Airy family; [airy_scaled](#airy_scaled) gives the scaled values.

### airy_scaled

**In plain words:** Gives the four scaled values `(exp(z) Ai, exp(z) Ai', exp(-z) Bi, exp(-z) Bi')`, `z = 2/3 x^(3/2)`, in one call.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** A tuple of the four scaled values.

**It fails when:** `x` is negative or not finite (invalid input).

**Uncertain form:** none. `airy_scaled` takes plain numbers only. Reason: returns four values; no single output.

**Method:** A power series in double-double for `|x| <= 9`, then asymptotic series in `2/3 |x|^(3/2)`.

**More detail:** For example `airy_scaled(2.0_f64)` starts with 0.2301649186525116.

**How it fits:** Part of the Airy family; [airy](#airy) gives the unscaled values.

### airy_ai_zeros

**In plain words:** Fills a slice with the first zeros of `Ai`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

**Uncertain form:** none. `airy_ai_zeros` takes plain numbers only. Reason: fills a slice of zeros; no single output.

**Method:** A first guess from the leading term of the oscillating series, then Newton's method.

**More detail:** For example the first zero of `Ai` is -2.338107410459767. The zeros agree with mpmath to about 8 eps relative.

**How it fits:** Part of the Airy family; [airy](#airy) gives the function values.

### airy_aip_zeros

**In plain words:** Fills a slice with the first zeros of `Ai'`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

**Uncertain form:** none. `airy_aip_zeros` takes plain numbers only. Reason: fills a slice of zeros; no single output.

**Method:** A first guess from the leading term of the oscillating series, then Newton's method.

**More detail:** For example the first zero of `Ai'` is -1.018792971647471. The zeros agree with mpmath to about 8 eps relative.

**How it fits:** Part of the Airy family; [airy](#airy) gives the function values.

### airy_bi_zeros

**In plain words:** Fills a slice with the first zeros of `Bi`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

**Uncertain form:** none. `airy_bi_zeros` takes plain numbers only. Reason: fills a slice of zeros; no single output.

**Method:** A first guess from the leading term of the oscillating series, then Newton's method.

**More detail:** For example the first zero of `Bi` is -1.173713222709128. The zeros agree with mpmath to about 8 eps relative.

**How it fits:** Part of the Airy family; [airy](#airy) gives the function values.

### airy_bip_zeros

**In plain words:** Fills a slice with the first zeros of `Bi'`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

**Uncertain form:** none. `airy_bip_zeros` takes plain numbers only. Reason: fills a slice of zeros; no single output.

**Method:** A first guess from the leading term of the oscillating series, then Newton's method.

**More detail:** For example the first zero of `Bi'` is -2.294439682614123. The zeros agree with mpmath to about 8 eps relative.

**How it fits:** Part of the Airy family; [airy](#airy) gives the function values.

## Lambert W and Wright omega functions

The Lambert W function `W(x)` is the inverse of `w exp(w)`: it solves `w exp(w) = x`. It appears where an unknown is both in an exponent and outside it (delay equations, the time of a decay with a drag term, the jump of a diode). A real `x` has two solutions between `-1/e` and 0: branch 0 (`W >= -1`) and branch -1 (`W <= -1`). The Wright omega function `omega(x) = W0(exp(x))` is the same function with an argument that can be very large. The point `x = -1/e` is the branch point where both branches meet and the slope is infinite; the `_branch` functions take the distance `p = x + 1/e` as the argument, which keeps all digits close to that point.

### lambert_w0

**In plain words:** Gives the Lambert W function of branch 0: the solution `w >= -1` of `w exp(w) = x`.

**Inputs:**
- `x`: a real number, no unit, finite, at least `-1/e` (about -0.3679)

**Result:** The value `W0(x)`, no unit. `W0(0) = 0` and `W0(e) = 1`.

**It fails when:** `x` is not finite, or `x < -1/e` (invalid input).

**Uncertain form:** `lambert_w0_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `lambert_w0_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x >= -1/e; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** no corner; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** Halley's method on `w exp(w) = x`, or on `w + ln w = ln x` for `x > 3`; near `x = -1/e` a series in `u = 1 + W`.

**More detail:** The relative error is below 3 eps in the tests. For example `lambert_w0(1.0_f64)` is 0.5671432904097838.

**How it fits:** Part of the Lambert W family; [lambert_w0_branch](#lambert_w0_branch) takes the distance from `-1/e`, [lambert_w0_prime](#lambert_w0_prime) gives the slope.


### lambert_wm1

**In plain words:** Gives the Lambert W function of branch -1: the solution `w <= -1` of `w exp(w) = x`.

**Inputs:**
- `x`: a real number, no unit, finite, from `-1/e` up to but not including 0

**Result:** The value `W-1(x)`, no unit. It falls from -1 at `x = -1/e` to minus infinity at `x = 0`.

**It fails when:** `x` is not finite, below `-1/e` or above 0 (invalid input). `x` is 0 (no value).

**Uncertain form:** `lambert_wm1_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `lambert_wm1_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x in [-1/e, 0); a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** no corner; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** Halley's method on `w + ln(-w) = ln(-x)`; near `x = -1/e` a series in `u = 1 + W`.

**More detail:** For example `lambert_wm1(-0.25_f64)` is -2.15329236411035.

**How it fits:** Part of the Lambert W family; [lambert_w0](#lambert_w0) is branch 0.


### wright_omega

**In plain words:** Gives the Wright omega function `omega(x) = W0(exp(x))`, with no overflow of `exp(x)`.

**Inputs:**
- `x`: a real number, no unit, finite

**Result:** The positive value `omega(x)`. It solves `omega + ln omega = x`. It is 0 for `x` below about -745.

**It fails when:** `x` is not finite (invalid input).

**Uncertain form:** `wright_omega_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `wright_omega_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; underflow to 0 below about -745; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** no corner; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** Halley's method on `w + ln w = x` for `x > 1`; else Newton's method on `w = exp(x - w)` with a double-double `x - w`.

**More detail:** For example `wright_omega(1000.0_f64)` is 993.0991694723891 and `wright_omega(1.0_f64)` is 1.

**How it fits:** Part of the Lambert W family; `wright_omega(ln x)` equals [lambert_w0](#lambert_w0)`(x)`.


### lambert_w0_prime

**In plain words:** Gives the slope `W0'(x) = 1 / (exp(W) (1 + W))` of branch 0.

**Inputs:**
- `x`: a real number, no unit, finite, at least `-1/e`

**Result:** The slope, no unit. It is 1 at `x = 0`.

**It fails when:** `x` is not finite or below `-1/e` (invalid input). `x` is `-1/e` (no value: the slope is infinite).

**Uncertain form:** `lambert_w0_prime_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#lambert_w0_prime_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** The same solver as [lambert_w0](#lambert_w0); near `-1/e` the slope is formed from `u = 1 + W`, not from the rounded `W`.

**More detail:** For example `lambert_w0_prime(2.0_f64)` is 0.23010983749291725.

**How it fits:** Part of the Lambert W family.


### lambert_wm1_prime

**In plain words:** Gives the slope `W-1'(x) = 1 / (exp(W) (1 + W))` of branch -1.

**Inputs:**
- `x`: a real number, no unit, finite, from `-1/e` up to but not including 0

**Result:** The slope, no unit. It is negative.

**It fails when:** `x` is not finite, below `-1/e` or above 0 (invalid input). `x` is `-1/e` or 0, or the slope is larger than the biggest number of the type (no value).

**Uncertain form:** `lambert_wm1_prime_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#lambert_wm1_prime_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** The same solver as [lambert_wm1](#lambert_wm1).

**More detail:** For example `lambert_wm1_prime(-0.25_f64)` is -7.46833129610253.

**How it fits:** Part of the Lambert W family.


### wright_omega_prime

**In plain words:** Gives the slope `omega'(x) = omega / (1 + omega)` of the Wright omega function.

**Inputs:**
- `x`: a real number, no unit, finite

**Result:** The slope, between 0 and 1.

**It fails when:** `x` is not finite (invalid input).

**Uncertain form:** `wright_omega_prime_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#wright_omega_prime_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** Computed from [wright_omega](#wright_omega).

**More detail:** For example `wright_omega_prime(1.0_f64)` is 0.5.

**How it fits:** Part of the Lambert W family.


### lambert_w0_branch

**In plain words:** Gives `W0(p - 1/e)` for the distance `p` from the branch point `-1/e`: all digits are kept for very small `p`.

**Inputs:**
- `p`: a real number, no unit, finite, at least 0. It is `x + 1/e`

**Result:** The value `W0(p - 1/e)`. At `p = 0` it is -1.

**It fails when:** `p` is not finite or negative (invalid input, named `p`).

**Uncertain form:** `lambert_w0_branch_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#lambert_w0_branch_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** A series in `u = 1 + W` for `p < 0.3`, else [lambert_w0](#lambert_w0).

**More detail:** For `p = 1e-10`, `lambert_w0_branch(1e-10_f64)` is -0.9999766837414009. A float `x` near `-1/e` cannot say `p` this exactly.

**How it fits:** Part of the Lambert W family; [lambert_w0](#lambert_w0) takes `x`.


### lambert_wm1_branch

**In plain words:** Gives `W-1(p - 1/e)` for the distance `p` from the branch point `-1/e`.

**Inputs:**
- `p`: a real number, no unit, finite, from 0 up to `1/e` (that is `x <= 0`)

**Result:** The value `W-1(p - 1/e)`. At `p = 0` it is -1.

**It fails when:** `p` is not finite, negative or above `1/e` (invalid input, named `p`). `p = 1/e` is the pole at `x = 0` (no value).

**Uncertain form:** `lambert_wm1_branch_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#lambert_wm1_branch_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** A series in `u = 1 + W` for `p < 0.1`, else [lambert_wm1](#lambert_wm1).

**More detail:** For example `lambert_wm1_branch(1e-10_f64)` is -1.0000233166210366.

**How it fits:** Part of the Lambert W family; [lambert_wm1](#lambert_wm1) takes `x`.


### lambert_w0_prime_branch

**In plain words:** Gives the slope of branch 0 at `x = p - 1/e`.

**Inputs:**
- `p`: a real number, no unit, finite, at least 0

**Result:** The slope, no unit.

**It fails when:** `p` is not finite or negative (invalid input). `p` is 0 (no value: the slope is infinite).

**Uncertain form:** `lambert_w0_prime_branch_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#lambert_w0_prime_branch_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** From `u = 1 + W`: `1 / (exp(W) u)`.

**More detail:** For example `lambert_w0_prime_branch(1e-10_f64)` is 116580.38692101957.

**How it fits:** Part of the Lambert W family.


### lambert_wm1_prime_branch

**In plain words:** Gives the slope of branch -1 at `x = p - 1/e`.

**Inputs:**
- `p`: a real number, no unit, finite, from 0 up to `1/e`

**Result:** The slope, no unit. It is negative.

**It fails when:** `p` is not finite, negative or above `1/e` (invalid input). `p` is 0 or `1/e`, or the slope overflows (no value).

**Uncertain form:** `lambert_wm1_prime_branch_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#lambert_wm1_prime_branch_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** From `u = 1 + W`: `1 / (exp(W) u)`.

**More detail:** For example `lambert_wm1_prime_branch(1e-10_f64)` is -116584.01129679178.

**How it fits:** Part of the Lambert W family.


### lambert_w0_u

**In plain words:** Gives `W0(x)` for a measured `x` (a value and a standard deviation) with the standard deviation of the result.

**Inputs:**
- `x`: a measured real number (value and standard deviation), the value at least `-1/e`

**Result:** The same value as [lambert_w0](#lambert_w0) and the standard deviation `|W0'(x)| * std_dev`.

**It fails when:** The plain errors of `lambert_w0`. The slope is infinite at `-1/e` (unavailable).

**Uncertain form:** `lambert_w0_u_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `lambert_w0_u_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x >= -1/e; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** no corner; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** First-order propagation with the exact slope.

**More detail:** For example the value 1.0 with standard deviation 0.01 gives a standard deviation of 0.00361896...

**How it fits:** Part of the Lambert W family; the first-order rule is the one of the other `_u` functions.


### lambert_wm1_u

**In plain words:** Gives `W-1(x)` for a measured `x` with the standard deviation of the result.

**Inputs:**
- `x`: a measured real number, the value in `[-1/e, 0)`

**Result:** The same value as [lambert_wm1](#lambert_wm1) and the standard deviation `|W-1'(x)| * std_dev`.

**It fails when:** The plain errors of `lambert_wm1`. The slope is infinite at `-1/e` (unavailable).

**Uncertain form:** `lambert_wm1_u_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `lambert_wm1_u_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x in [-1/e, 0); a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** no corner; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** First-order propagation with the exact slope.

**More detail:** For example the value -0.25 with standard deviation 0.001 gives a standard deviation of about 0.00747.

**How it fits:** Part of the Lambert W family.


### wright_omega_u

**In plain words:** Gives `omega(x)` for a measured `x` with the standard deviation of the result.

**Inputs:**
- `x`: a measured real number, finite

**Result:** The same value as [wright_omega](#wright_omega) and the standard deviation `omega / (1 + omega) * std_dev`.

**It fails when:** The plain errors of `wright_omega`.

**Uncertain form:** `wright_omega_u_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `wright_omega_u_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** no corner; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** First-order propagation with the exact slope.

**More detail:** For example the value 1.0 with standard deviation 0.01 gives a standard deviation of 0.005.

**How it fits:** Part of the Lambert W family.

## Python: functions added from the C library

**What it is:** The Python package `pyrmathspecial` now has 22 more functions of the C library, each with an `_f32` form and a form for measured arguments (objects with `nominal` and `std_dev`): `beta_inc_c`, `binomial`, `binomial_cdf`, `dilog`, `dirichlet_eta`, `expint_e1`, `expint_en`, `f_cdf`, `f_sf`, `hurwitz_zeta`, `ln_binomial`, `ln_erfc`, `ln_normal_cdf`, `ln_normal_quantile`, `ln_pochhammer`, `normal_cdf`, `normal_quantile`, `normal_quantile_upper`, `polygamma`, `student_t_cdf`, `zeta`, `zetac`.

**Inputs and result:** All inputs and the result are plain numbers without a unit. A chance is from 0 to 1, not in percent. The integer orders `n` of `expint_en` and `polygamma` are whole numbers.

**Errors:** An input outside its limits raises `InvalidInputError` (also `ValueError`). A result that is not finite raises `NoValueError`. A solver that does not converge raises `NoConvergenceError`.

**Example:** `pyrmathspecial.zetac(10.0)` gives `0.0009945751278180855`.

**More detail:** Each function has its own section with the inputs table in the Python README.

**How it fits:** These functions use the same C export as the other languages.

## Ada: functions added from the C library

**What it is:** The Ada package `Ricemath_Special.Erf_Inv` now has `Erf_Inv`, `Erfc_Inv`, `Normal_Quantile`, `Normal_Quantile_Upper` and `Ln_Normal_Quantile`. All inputs and results have no unit. Errors: `Invalid_Input` for an input outside its domain, `No_Value` at the infinite ends, `No_Convergence` after 100 solver steps. Example: `Normal_Quantile (0.975)` gives 1.95996398454005 in `Long_Float`. See [the Ada page](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md).

## Ada: Bessel and Airy functions

**What it is:** The Ada packages `Ricemath_Special.Bessel` and `Ricemath_Special.Airy` now have these 33 functions of the C library: `airy`, `airy_ai`, `airy_ai_zeros`, `airy_aie`, `airy_aip`, `airy_aip_zeros`, `airy_aipe`, `airy_bi`, `airy_bi_zeros`, `airy_bie`, `airy_bip`, `airy_bip_zeros`, `airy_bipe`, `bessel_j0`, `bessel_j1`, `bessel_y0`, `bessel_y1`, `bessel_i0`, `bessel_i0e`, `bessel_i1`, `bessel_i1e`, `bessel_k0`, `bessel_k0e`, `bessel_k1`, `bessel_k1e`, `bessel_j_fill`, `bessel_y_fill`, `bessel_i_fill`, `bessel_ie_fill`, `bessel_k_fill`, `bessel_ke_fill`, `spherical_bessel_j` and `spherical_bessel_y`. All inputs and results have no unit. The fill and zeros functions are procedures that write into an array and give a `Status`. Errors: `Invalid_Input` for an input that is not finite or outside its domain, `No_Value` for a pole or an overflow. Example: `Airy_Ai (0.0)` gives 0.355028053887817 in `Long_Float`. See [the Ada page](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md).

## JavaScript: Bessel and Airy functions

**What it is:** The JavaScript wrapper in `wasm/` now has the 34 Airy and Bessel functions that it did not have: `airy`, `airy_ai`, `airy_ai_zeros`, `airy_aie`, `airy_aip`, `airy_aip_zeros`, `airy_aipe`, `airy_bi`, `airy_bi_zeros`, `airy_bie`, `airy_bip`, `airy_bip_zeros`, `airy_bipe`, `airy_scaled`, `bessel_i0`, `bessel_i0e`, `bessel_i1`, `bessel_i1e`, `bessel_i_fill`, `bessel_ie_fill`, `bessel_j0`, `bessel_j1`, `bessel_j_fill`, `bessel_k0`, `bessel_k0e`, `bessel_k1`, `bessel_k1e`, `bessel_k_fill`, `bessel_ke_fill`, `bessel_y0`, `bessel_y1`, `bessel_y_fill`, `spherical_bessel_j` and `spherical_bessel_y`. It also has `bessel_jn`, `bessel_yn`, `bessel_in`, `bessel_ine`, `bessel_kn` and `bessel_kne`. The member names are in camel case (`airyAi`, `besselJ0`, `besselJFill`). `airy` and `airy_scaled` return a `Float64Array` of four values; the fill and zeros functions return a `Float64Array` of `len` values. An invalid input throws `SpecialError` with kind `INVALID_INPUT`. These functions have no uncertain form in the C library, so JavaScript has none. See docs/wasm.md.

## Fortran: Airy, Bessel and stable helper functions

**What it is:** The Fortran module `ricemath_special` now has these 42 functions of the C library: `airy`, `airy_ai`, `airy_ai_zeros`, `airy_aie`, `airy_aip`, `airy_aip_zeros`, `airy_aipe`, `airy_bi`, `airy_bi_zeros`, `airy_bie`, `airy_bip`, `airy_bip_zeros`, `airy_bipe`, `airy_scaled`, `bessel_i0`, `bessel_i0e`, `bessel_i1`, `bessel_i1e`, `bessel_i_fill`, `bessel_ie_fill`, `bessel_j0`, `bessel_j1`, `bessel_j_fill`, `bessel_k0`, `bessel_k0e`, `bessel_k1`, `bessel_k1e`, `bessel_k_fill`, `bessel_ke_fill`, `bessel_y0`, `bessel_y1`, `bessel_y_fill`, `cosm1`, `expit`, `exprel`, `hypot3`, `log1mexp`, `log1pexp`, `log1pmx`, `log_expit`, `logaddexp`, `logit`. Each is a generic subroutine `rm_<name>` with a double and a single precision form, for example `call rm_airy_ai(x, result, status)`. `rm_airy` and `rm_airy_scaled` write four values (Ai, Ai', Bi, Bi') to `result(4)`. The fill and zeros subroutines fill the array `result(:)`; its size is the count. All inputs and results have no unit.

**Errors:** an input that is not finite or is outside the domain gives the status `rm_invalid_input`; a pole or an overflow gives `rm_no_value`. The optional argument `detail` names the input. Example: `call rm_logit(2.0_c_double, r, status, det)` gives `rm_invalid_input` and `rm_detail_field(det)` is `p`.

**Not in Fortran:** these functions have no uncertain form in the C library, so Fortran has none. The remaining families that the module does not have are listed in `fortran/test/coverage.f90`, which fails when a C header function is neither in the module nor in its list. See [the Fortran page](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md).

## Fortran: additional special functions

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

## COBOL: Airy, Bessel and stable helper functions

**What it is:** A COBOL program calls these 54 functions of the C library with `CALL "rm_special_<name>"`, with no wrapper (the last 12 are `logsubexp`, `logsumexp`, `logsumexp_weighted`, `powm1`, `rel_entr`, `sinc`, `sinc_pi`, `spherical_bessel_j`, `spherical_bessel_y`, `sqrt1pm1`, `xlog1py` and `xlogy`): `airy`, `airy_ai`, `airy_ai_zeros`, `airy_aie`, `airy_aip`, `airy_aip_zeros`, `airy_aipe`, `airy_bi`, `airy_bi_zeros`, `airy_bie`, `airy_bip`, `airy_bip_zeros`, `airy_bipe`, `airy_scaled`, `bessel_i0`, `bessel_i0e`, `bessel_i1`, `bessel_i1e`, `bessel_i_fill`, `bessel_ie_fill`, `bessel_j0`, `bessel_j1`, `bessel_j_fill`, `bessel_k0`, `bessel_k0e`, `bessel_k1`, `bessel_k1e`, `bessel_k_fill`, `bessel_ke_fill`, `bessel_y0`, `bessel_y1`, `bessel_y_fill`, `cosm1`, `expit`, `exprel`, `hypot3`, `log1mexp`, `log1pexp`, `log1pmx`, `log_expit`, `logaddexp`, `logit`. Each takes its inputs by value, and gives the result and the detail record by reference. The return value is the status. `rm_special_airy` and `rm_special_airy_scaled` write four values (Ai, Ai', Bi, Bi'). The `_fill` and `_zeros` functions write a table of the length that the caller gives. Example: `CALL "rm_special_bessel_j0" USING BY VALUE WS-X BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC`.

**Errors:** an input that is not finite or is outside the domain gives the status kind `RM-INVALID-INPUT`; a pole or an overflow gives `RM-NO-VALUE`. `RM-DETAIL` names the input. Example: `rm_special_logit` with `p` = 2 gives `RM-INVALID-INPUT`.

**Not in COBOL:** these functions have no uncertain form in the C library, so COBOL has none. `cobol/tests/special_extra.cob` replays the reference files `tests/data/airy/airy.tsv`, `tests/data/bessel/bessel.tsv` and `tests/data/stable.dat`. `tests/cobol_special_coverage.rs` fails when one of the 54 functions is not called in `cobol/`. See [the COBOL page](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md).

## Excel and R: Bessel, Airy and weighted log-sum functions

**What it is:** The Excel add-in `excel/` now has the 40 Airy and Bessel functions of the C library, in `excel/src/airy_bessel.ts`: `SPECIAL.AIRY`, `SPECIAL.AIRY_SCALED`, `SPECIAL.AIRY_AI`, `SPECIAL.AIRY_AIP`, `SPECIAL.AIRY_BI`, `SPECIAL.AIRY_BIP`, `SPECIAL.AIRY_AIE`, `SPECIAL.AIRY_AIPE`, `SPECIAL.AIRY_BIE`, `SPECIAL.AIRY_BIPE`, the four `_ZEROS` functions, `SPECIAL.BESSEL_J0` and the other Bessel functions of order 0 and 1, `SPECIAL.BESSEL_JN`, `SPECIAL.BESSEL_YN`, `SPECIAL.BESSEL_IN`, `SPECIAL.BESSEL_INE`, `SPECIAL.BESSEL_KN`, `SPECIAL.BESSEL_KNE`, the six `_FILL` functions and `SPECIAL.SPHERICAL_BESSEL_J` and `SPECIAL.SPHERICAL_BESSEL_Y`. A function that gives a list (`AIRY`, `AIRY_SCALED`, the `_FILL` and `_ZEROS` functions) gives one row that spills into the cells to its right. None of these functions has a `_U` form, because the C library has no measured form for them. R now has `rm_logsumexp_weighted(x, w)`, which gives the named vector `c(value, sign)`; it was the only function of the C header that R did not have.

**Errors:** an invalid input gives `#NUM!` in Excel and a condition of class `ricemath_invalid_input` in R.

## Excel XLL: Airy, Bessel and stable helper functions

**What it is:** The Excel XLL add-in `excel-xll/` now has 42 more functions of the C library, and the two spherical Bessel functions. Each has the name `SPECIAL.<NAME>` in capital letters. Scalar functions: `SPECIAL.AIRY_AI`, `SPECIAL.AIRY_AIP`, `SPECIAL.AIRY_BI`, `SPECIAL.AIRY_BIP`, `SPECIAL.AIRY_AIE`, `SPECIAL.AIRY_AIPE`, `SPECIAL.AIRY_BIE`, `SPECIAL.AIRY_BIPE`, `SPECIAL.BESSEL_J0`, `SPECIAL.BESSEL_J1`, `SPECIAL.BESSEL_Y0`, `SPECIAL.BESSEL_Y1`, `SPECIAL.BESSEL_I0`, `SPECIAL.BESSEL_I1`, `SPECIAL.BESSEL_I0E`, `SPECIAL.BESSEL_I1E`, `SPECIAL.BESSEL_K0`, `SPECIAL.BESSEL_K1`, `SPECIAL.BESSEL_K0E`, `SPECIAL.BESSEL_K1E`, `SPECIAL.SPHERICAL_BESSEL_J`, `SPECIAL.SPHERICAL_BESSEL_Y`, `SPECIAL.COSM1`, `SPECIAL.ENTR`, `SPECIAL.EXPIT`, `SPECIAL.EXPREL`, `SPECIAL.HYPOT3`, `SPECIAL.LOG1MEXP`, `SPECIAL.LOG1PEXP`, `SPECIAL.LOG1PMX`, `SPECIAL.LOG_EXPIT`, `SPECIAL.LOGADDEXP` and `SPECIAL.LOGIT`. List functions, which Excel spills: `SPECIAL.AIRY` and `SPECIAL.AIRY_SCALED` give one row of 4 cells (Ai, Ai', Bi, Bi'); `SPECIAL.AIRY_AI_ZEROS`, `SPECIAL.AIRY_AIP_ZEROS`, `SPECIAL.AIRY_BI_ZEROS` and `SPECIAL.AIRY_BIP_ZEROS` give one column of the first `len` zeros; `SPECIAL.BESSEL_J_FILL`, `SPECIAL.BESSEL_Y_FILL`, `SPECIAL.BESSEL_I_FILL`, `SPECIAL.BESSEL_IE_FILL`, `SPECIAL.BESSEL_K_FILL` and `SPECIAL.BESSEL_KE_FILL` give one column of the orders 0 to `len` - 1. The number `len` is a whole number from 1 to 4096.

**Errors:** an input that is not finite or is outside the domain gives `#NUM!`; a length that is not valid gives `#NUM!`. Example: `SPECIAL.LOGIT(2)` gives `#NUM!`.

**Not in the XLL:** these functions have no uncertain form in the C library, so they have no `_U` form. The Bessel functions of whole signed order (`bessel_jn`, `bessel_yn`, `bessel_in`, `bessel_ine`, `bessel_kn`, `bessel_kne`) are not in the XLL: the XLL order argument is unsigned, and the `_FILL` functions give the orders 0 and above. `tests/xll_coverage.rs` fails when a C header function of these families is neither in the XLL nor in its list of exceptions. `excel-xll/tests/reference.inc` replays the reference files `tests/data/airy/airy.tsv` and `tests/data/bessel/bessel.tsv`. See [the Excel XLL page](https://github.com/ricemath/ricemath-special/blob/main/docs/excel-xll.md).

**Added later:** the XLL has 8 more stable helper functions: `SPECIAL.LOGSUBEXP`, `SPECIAL.POWM1`, `SPECIAL.REL_ENTR`, `SPECIAL.SINC`, `SPECIAL.SINC_PI`, `SPECIAL.SQRT1PM1`, `SPECIAL.XLOG1PY` and `SPECIAL.XLOGY`. An input outside the domain gives `#NUM!`. `logsumexp` and `logsumexp_weighted` are not in the XLL, because they take a vector and each XLL row takes scalar numbers; use `SPECIAL.LOGADDEXP` for two values.

## Faddeeva function, complex error functions and Voigt profile

The Faddeeva function `w(z) = exp(-z^2) erfc(-i z)` is the complex error function in the scaled form that does not overflow in the upper half plane. The crate has no complex type: a complex number is a pair `(re, im)`. Its real part is the Voigt line profile, the shape of a spectral line that has both Gaussian (Doppler) and Lorentz (collision, natural) broadening. The profile has unit area; `sigma = 0` gives the Lorentz profile and `gamma = 0` the Gaussian profile. These functions are in the Rust module `ricemath_special::faddeeva`; no other language has them yet.

### faddeeva_w

**In plain words:** Gives the Faddeeva function `w(z) = exp(-z^2) erfc(-i z)` for a complex `z = re + i im`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `z`, no unit, finite

**Result:** The pair `(Re w, Im w)`, no unit. `w(0) = 1`, and `w(-conj(z)) = conj(w(z))`.

**It fails when:** `re` or `im` is not finite (invalid input), or `exp(-z^2)` is above the largest finite value (no value; about `im^2 - re^2 > 709`).

**Method:** For `im > 0` the trapezoidal rule with step 0.3 and the pole correction near the real axis; the Laplace continued fraction for `im >= 1` and `|z| >= 5`; `w(z) = 2 exp(-z^2) - w(-z)` for `im < 0`; `exp(-x^2) + 2 i dawson(x) / sqrt(pi)` on the real axis.

**More detail:** The error is below 8 eps times `|w|` in the tests (f64 table). For example `faddeeva_w(0.0_f64, 0.0)` is `(1.0, 0.0)`.

**How it fits:** The real part is [voigt_profile](#voigt_profile); [erf_complex](#erf_complex) is built from it.

**Uncertain form:** `faddeeva_w_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#faddeeva_w_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

### erf_complex

**In plain words:** Gives the error function `erf(z)` for a complex `z`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `z`, no unit, finite

**Result:** The pair `(Re, Im)`, no unit. `erf(-z) = -erf(z)`.

**It fails when:** `re` or `im` is not finite (invalid input), or `exp(-z^2)` is above the largest finite value (no value; about `im^2 - re^2 > 709`).

**Method:** The Maclaurin series for `|z| < 1`, else `1 - exp(-z^2) w(i z)` for `re >= 0` and the odd symmetry for `re < 0`.

**More detail:** The absolute error is below 4 eps times `max(1, |erf z|)` in the tests. For example `erf_complex(1.0_f64, 0.0)` is `(0.8427007929497149, 0.0)`.

**How it fits:** [erfc_complex](#erfc_complex) is the complement and [erfi_complex](#erfi_complex) the imaginary error function; [erf](#erf) takes a real argument.

**Uncertain form:** `erf_complex_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#erf_complex_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

### erfc_complex

**In plain words:** Gives the complementary error function `erfc(z) = 1 - erf(z)` for a complex `z`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `z`, no unit, finite

**Result:** The pair `(Re, Im)`, no unit.

**It fails when:** `re` or `im` is not finite (invalid input), or `exp(-z^2)` is above the largest finite value (no value; about `im^2 - re^2 > 709`).

**Method:** `exp(-z^2) w(i z)` for `re >= 0` and `|z| >= 1`, which keeps the relative accuracy where `erfc` is small; `2 - erfc(-z)` for `re < 0`.

**More detail:** For example `erfc_complex(0.0_f64, 0.0)` is `(1.0, 0.0)`.

**How it fits:** See [erf_complex](#erf_complex).

**Uncertain form:** `erfc_complex_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#erfc_complex_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

### erfi_complex

**In plain words:** Gives the imaginary error function `erfi(z) = -i erf(i z)` for a complex `z`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `z`, no unit, finite

**Result:** The pair `(Re, Im)`, no unit. `erfi(-z) = -erfi(z)`.

**It fails when:** `re` or `im` is not finite (invalid input), or `exp(-z^2)` is above the largest finite value (no value; about `im^2 - re^2 > 709`). The overflow rule is the one of `erf(i z)`.

**Method:** `-i erf(i z)` with the method of [erf_complex](#erf_complex).

**More detail:** For example `erfi_complex(0.0_f64, 0.0)` is `(0.0, 0.0)`.

**How it fits:** [erfi](#erfi) takes a real argument.

**Uncertain form:** `erfi_complex_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#erfi_complex_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

### voigt_profile

**In plain words:** Gives the Voigt line profile `V(x; sigma, gamma)`: a Gaussian of standard deviation `sigma` convolved with a Lorentz profile of half width `gamma`, with area 1.

**Inputs:**
- `x`: the distance from the line centre, finite
- `sigma`: the Gaussian standard deviation, at least 0, finite
- `gamma`: the Lorentz half width at half maximum, at least 0, finite
- `x`, `sigma` and `gamma` share one unit

**Result:** The value `V` in the inverse of the unit of `x`. At `sigma = 0` it is `gamma / (pi (x^2 + gamma^2))`; at `gamma = 0` it is the Gaussian density.

**It fails when:** `x` is not finite, or `sigma` or `gamma` is negative or not finite (invalid input), or `sigma` and `gamma` are both 0 (no value: a delta function).

**Method:** `V = Re w((x + i gamma) / (sigma sqrt 2)) / (sigma sqrt(2 pi))` with [faddeeva_w](#faddeeva_w); the Lorentz formula for `sigma = 0` and for `|z| >= 1e9`.

**More detail:** The error is below 3 eps times the condition of the profile in the tests. For example `voigt_profile(0.0_f64, 0.0, 1.0)` is `1/pi`.

**How it fits:** The derivatives are [voigt_profile_dx](#voigt_profile_dx), [voigt_profile_dsigma](#voigt_profile_dsigma) and [voigt_profile_dgamma](#voigt_profile_dgamma); [voigt_profile_u](#voigt_profile_u) takes measured inputs.

**Uncertain form:** none. `voigt_profile` takes plain numbers only. Reason: use `voigt_profile_u` for measured inputs.

### voigt_profile_dx

**In plain words:** Gives the derivative of the Voigt profile with respect to `x`.

**Inputs:**
- `x`: the distance from the line centre, finite
- `sigma`: the Gaussian standard deviation, at least 0, finite
- `gamma`: the Lorentz half width at half maximum, at least 0, finite
- `x`, `sigma` and `gamma` share one unit

**Result:** The derivative, in the unit of `V` divided by the unit of `x`. At `sigma = 0` the profile is even in `sigma`, so its derivative in `sigma` is 0; at `gamma = 0` the derivative in `gamma` is one-sided.

**It fails when:** `x` is not finite, or `sigma` or `gamma` is negative or not finite (invalid input), or `sigma` and `gamma` are both 0 (no value: a delta function).

**Method:** From `w'(z) = -2 z w(z) + 2 i / sqrt(pi)`; far from the origin the derivative of the continued fraction, or of the asymptotic series near the real axis, so that no digits cancel.

**More detail:** For example `voigt_profile_dx(0.0_f64, 1.0, 1.0)` is 0.

**How it fits:** See [voigt_profile](#voigt_profile).

**Uncertain form:** `voigt_profile_dx_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#voigt_profile_dx_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

### voigt_profile_dsigma

**In plain words:** Gives the derivative of the Voigt profile with respect to `sigma`.

**Inputs:**
- `x`: the distance from the line centre, finite
- `sigma`: the Gaussian standard deviation, at least 0, finite
- `gamma`: the Lorentz half width at half maximum, at least 0, finite
- `x`, `sigma` and `gamma` share one unit

**Result:** The derivative, in the unit of `V` divided by the unit of `sigma`. At `sigma = 0` the profile is even in `sigma`, so its derivative in `sigma` is 0; at `gamma = 0` the derivative in `gamma` is one-sided.

**It fails when:** `x` is not finite, or `sigma` or `gamma` is negative or not finite (invalid input), or `sigma` and `gamma` are both 0 (no value: a delta function).

**Method:** From `w'(z) = -2 z w(z) + 2 i / sqrt(pi)`; far from the origin the derivative of the continued fraction, or of the asymptotic series near the real axis, so that no digits cancel.

**More detail:** For example `voigt_profile_dsigma(0.0_f64, 0.0, 1.0)` is 0.

**How it fits:** See [voigt_profile](#voigt_profile).

**Uncertain form:** `voigt_profile_dsigma_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#voigt_profile_dsigma_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

### voigt_profile_dgamma

**In plain words:** Gives the derivative of the Voigt profile with respect to `gamma`.

**Inputs:**
- `x`: the distance from the line centre, finite
- `sigma`: the Gaussian standard deviation, at least 0, finite
- `gamma`: the Lorentz half width at half maximum, at least 0, finite
- `x`, `sigma` and `gamma` share one unit

**Result:** The derivative, in the unit of `V` divided by the unit of `gamma`. At `sigma = 0` the profile is even in `sigma`, so its derivative in `sigma` is 0; at `gamma = 0` the derivative in `gamma` is one-sided.

**It fails when:** `x` is not finite, or `sigma` or `gamma` is negative or not finite (invalid input), or `sigma` and `gamma` are both 0 (no value: a delta function).

**Method:** From `w'(z) = -2 z w(z) + 2 i / sqrt(pi)`; far from the origin the derivative of the continued fraction, or of the asymptotic series near the real axis, so that no digits cancel.

**More detail:** For example `voigt_profile_dgamma(0.0_f64, 0.0, 1.0)` is `-1/pi`.

**How it fits:** See [voigt_profile](#voigt_profile).

**Uncertain form:** `voigt_profile_dgamma_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#voigt_profile_dgamma_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

### voigt_profile_u

**In plain words:** Gives the Voigt profile for measured inputs, with its standard deviation.

**Inputs:**
- `x`, `sigma`, `gamma`: measured numbers (a value and a standard deviation), not correlated

**Result:** The value of [voigt_profile](#voigt_profile) and a standard deviation from the three derivatives.

**It fails when:** As [voigt_profile](#voigt_profile), a bad standard deviation, or a slope that is not finite.

**Method:** First-order propagation with the derivatives of the profile. The other new functions have no `_u` form: the complex-valued ones have no real standard deviation in this crate.

**More detail:** For example `x = 0.5 +- 0.01`, `sigma = 1`, `gamma = 0.5` gives a positive standard deviation.

**How it fits:** See [voigt_profile](#voigt_profile).

**Uncertain form:** `voigt_profile_u` (Rust) takes one measured number (value, std_dev) for each input, in the order of the plain call `voigt_profile`. **Limits that give a warning:** x finite; sigma and gamma finite and at least 0, not both 0; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (the result is given with a near_limit warning and the larger std_dev) at sigma=0 (Lorentz formula), gamma=0 (one-sided slope in gamma) and where the method of the Faddeeva function switches at |z|=5 and Im z=1; no jump is known inside the range. An output with no finite slope is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

## Gauss hypergeometric function

The Gauss hypergeometric function `F(a, b; c; x) = sum (a)_s (b)_s x^s / ((c)_s s!)` has real arguments here. Many distribution functions and Legendre functions are special cases of it. These functions are in the Rust module `ricemath_special::hyp2f1`; no other language has them yet. The direct series is used near 0, and two transformations reach `-1 <= x < 0` and `0.3 <= x <= 0.9`: where no method gives a relative error of 1e-13, the answer is the error "not supported".

### hyp2f1

**In plain words:** Gives the Gauss hypergeometric function `F(a, b; c; x)`.

**Inputs:**
- `a`, `b`, `c`, `x`: real numbers, no unit, finite; `c` is not within 1e-9 of `0, -1, -2, ...`

**Result:** The value `F(a, b; c; x)`, no unit. `F(a, b; c; 0) = 1`.

**It fails when:** an argument is not finite, or `c` is within 1e-9 of `0, -1, -2, ...` (invalid input); or no method gives the tolerance, for example for `x` above 0.9 or below -1, when `c - a - b` is a whole number and the direct series is too slow (the limit form is not done), or for large `a` and `b` of opposite sign near `x = 0.9` (no value, "not supported"). When `a` or `b` is a whole number `<= 0`, the sum is finite and is done for every `x`.

**Uncertain form:** `hyp2f1_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#hyp2f1_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** The series, with the terms made by their ratio and summed in double-double arithmetic. For `-1 <= x < 0` the transformation `x -> x/(x - 1)` is used, and for `0.3 <= x <= 0.9` the transformation with `1 - x` (two terms with gamma functions); both were confirmed with the generator, source not read. The method with the smallest bound of lost digits is taken; a bound above 1e-15 (direct) or 2e-14 (transformation) gives "not supported".

**More detail:** Valid range: `-1 <= x <= 0.9`, `|a|, |b| <= 30`, `1e-3 <= |c| <= 60`, with the refused sub-regions in `docs/expansion/gauss-hypergeometric-rs.md`. The error is below 1e-13 relative in the tests (worst 3.2e-15 on 3263 points). For example `hyp2f1(1.0_f64, 1.0, 2.0, 0.5)` is `2 ln 2 = 1.3862943611198906`, and `hyp2f1(1.0_f64, 2.0, 3.0, -1.0)` is `0.6137056388801094`.

**How it fits:** [hyp2f1_regularized](#hyp2f1_regularized) divides it by `Gamma(c)`.

### hyp2f1_regularized

**In plain words:** Gives the regularized Gauss hypergeometric function `F(a, b; c; x) / Gamma(c)`.

**Inputs:**
- `a`, `b`, `c`, `x`: as for [hyp2f1](#hyp2f1)

**Result:** The value `F(a, b; c; x) / Gamma(c)`, no unit.

**It fails when:** as [hyp2f1](#hyp2f1); in this stage `c` at `0, -1, -2, ...` is also an invalid input, and `Gamma(c)` with no finite value gives "not supported".

**Uncertain form:** `hyp2f1_regularized_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#hyp2f1_regularized_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** [hyp2f1](#hyp2f1) divided by [gamma](#gamma) of `c`.

**More detail:** For example `hyp2f1_regularized(1.0_f64, 1.0, 2.0, 0.5)` is `1.3862943611198906`, because `Gamma(2) = 1`.

**How it fits:** Built on [hyp2f1](#hyp2f1).

## Zeros of Bessel functions

### bessel_j_zero

**In plain words:** Gives the k-th positive zero of the Bessel function J of order `n`. Use it for the vibration modes of a round membrane.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `k`: the index of the zero, from 1 to 1000.

**Result:** A real number, no unit (the zero, as the argument `x` of the Bessel function).

**It fails when:** `n` is above 100, `k` is 0 or above 1000 (not supported).

**Method:** The first zero comes from a table; the next zeros are bracketed by the sign change of the function and refined by Newton steps kept inside the bracket. See `docs/expansion/bessel-zeros-rs.md`.

**More detail:** The relative error is at most 4 ulp (8.9e-16). A zero is a constant, so there is no uncertainty form. For example `bessel_j_zero::<f64>(0, 1)` is 2.404825557695773 and `bessel_j_zero::<f64>(0, 5)` is 14.930917708487786.

**Uncertain form:** none. `bessel_j_zero` takes plain numbers only. Reason: a zero is a constant.

**How it fits:** Companion of [bessel_jn](#bessel_jn) and [bessel_yn](#bessel_yn); the zeros give the modes of a round drum and the cut-off of a round waveguide.

### bessel_y_zero

**In plain words:** Gives the k-th positive zero of the Bessel function Y of order `n`.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `k`: the index of the zero, from 1 to 1000.

**Result:** A real number, no unit (the zero, as the argument `x` of the Bessel function).

**It fails when:** `n` is above 100, `k` is 0 or above 1000 (not supported).

**Method:** The first zero comes from a table; the next zeros are bracketed by the sign change of the function and refined by Newton steps kept inside the bracket. See `docs/expansion/bessel-zeros-rs.md`.

**More detail:** The relative error is at most 4 ulp (8.9e-16). A zero is a constant, so there is no uncertainty form. For example `bessel_y_zero::<f64>(0, 1)` is 0.8935769662791675.

**Uncertain form:** none. `bessel_y_zero` takes plain numbers only. Reason: a zero is a constant.

**How it fits:** Companion of [bessel_jn](#bessel_jn) and [bessel_yn](#bessel_yn); the zeros give the modes of a round drum and the cut-off of a round waveguide.

### bessel_j_prime_zero

**In plain words:** Gives the k-th positive zero of the derivative of J of order `n`. Use it for the cut-off of the TE modes of a round waveguide.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `k`: the index of the zero, from 1 to 1000.

**Result:** A real number, no unit (the zero, as the argument `x` of the Bessel function).

**It fails when:** `n` is above 100, `k` is 0 or above 1000 (not supported).

**Method:** The first zero comes from a table; the next zeros are bracketed by the sign change of the function and refined by Newton steps kept inside the bracket. See `docs/expansion/bessel-zeros-rs.md`.

**More detail:** The relative error is at most 4 ulp (8.9e-16). A zero is a constant, so there is no uncertainty form. For `n = 0` the zero at `x = 0` is not counted, so the first zero is 3.8317059702075123; other libraries differ. For example `bessel_j_prime_zero::<f64>(1, 1)` is 1.8411837813406593.

**Uncertain form:** none. `bessel_j_prime_zero` takes plain numbers only. Reason: a zero is a constant.

**How it fits:** Companion of [bessel_jn](#bessel_jn) and [bessel_yn](#bessel_yn); the zeros give the modes of a round drum and the cut-off of a round waveguide.

### bessel_j_zeros

**In plain words:** Fills a slice with the first zeros of J of order `n`, in one pass.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `out`: the slice to fill; its length (at most 1000) is the number of zeros.

**Result:** Nothing; the slice `out` holds the first zeros in rising order.

**It fails when:** `n` is above 100, `k` is 0 or above 1000, or `out` has more than 1000 places (not supported).

**Method:** The first zero comes from a table; the next zeros are bracketed by the sign change of the function and refined by Newton steps kept inside the bracket. See `docs/expansion/bessel-zeros-rs.md`.

**More detail:** The relative error is at most 4 ulp (8.9e-16). A zero is a constant, so there is no uncertainty form. For example with a slice of 3 places and `n = 0` the third zero is 8.653727912911012.

**Uncertain form:** none. `bessel_j_zeros` takes plain numbers only. Reason: fills a slice of zeros; no single output.

**How it fits:** Companion of [bessel_jn](#bessel_jn) and [bessel_yn](#bessel_yn); the zeros give the modes of a round drum and the cut-off of a round waveguide.

## C calls for Bessel functions of real order and zeros

C offers `bessel_j_nu`, `bessel_y_nu`, `bessel_i_nu`, `bessel_k_nu`,
`bessel_i_nu_scaled`, `bessel_k_nu_scaled`, `bessel_jy_nu`, `bessel_ik_nu`,
`bessel_j_zero`, `bessel_y_zero`, `bessel_j_prime_zero` and `bessel_j_zeros`.
Add the `rm_special_` prefix to each name. Every call has a `_f32` form.
The six scalar real-order calls also have `_u` and `_u_f32` forms for uncertainty in x.
Order uncertainty is not supported. Inputs and results have no units. Results use
caller-owned output storage; errors use a status and caller-owned detail with a message.
See [C examples and domains](../c-api.md#bessel-functions-of-real-order-and-positive-zeros).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->


### bessel_i_nu

**In plain words:** Gives the modified Bessel function I of real order `nu`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** I_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

**Uncertain form:** none. `bessel_i_nu` takes plain numbers only. Reason: the first-order `_u` form is not yet available for real-order Bessel functions.

**Method:** Trapezoid rule for K and the recurrence in the order; series or continued fraction with the Wronskian for I. See `docs/expansion/bessel-real-order-rs.md`.

**More detail:** The relative error is at most 5e-15 (1e-13 near `x` = `nu`). For example `bessel_i_nu(0.5_f64, 1.0)` is 0.9376748882454877.

**How it fits:** Real-order companion of [bessel_in](#bessel_in) and [bessel_kn](#bessel_kn).

**Sources:** `spec/bessel_real.yaml`: a citation of the spec was read. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_j_nu

**In plain words:** Gives the Bessel function J of real order `nu`. Use it for heat conduction in wedges and Airy-type solutions.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** J_nu(x). At `x = 0`: 1 for `nu = 0`, 0 for `nu > 0`.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported". 

**Uncertain form:** none. `bessel_j_nu` takes plain numbers only. Reason: the first-order `_u` form is not yet available for real-order Bessel functions.

**Method:** Whole `nu`: the integer functions. Other `nu`: the power series of J (DLMF 10.2.2) and, for Y, the formula DLMF 10.2.3. See `docs/expansion/bessel-real-order-rs.md`.

**More detail:** For example `bessel_j_nu(0.5_f64, 1.0)` is 0.6713967071418031; the relative error is at most 2.2e-15 where the function answers.

**How it fits:** Real-order companion of [bessel_jn](#bessel_jn) and [bessel_yn](#bessel_yn).

**Uncertain form:** none. `bessel_j_nu` takes plain numbers only. The form with an uncertainty in `x` is `bessel_j_nu_u`.

**Sources:** `spec/bessel_real_jy.yaml`: a citation of the spec was read. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_y_nu

**In plain words:** Gives the Bessel function Y of real order `nu`; it gives `-infinity` at `x = 0` for `nu >= 0`.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** Y_nu(x).

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported". The result outside the range of `f64` (small `x`, large `nu`) is an error, as for `bessel_yn`.

**Uncertain form:** none. `bessel_y_nu` takes plain numbers only. Reason: the first-order `_u` form is not yet available for real-order Bessel functions.

**Method:** Whole `nu`: the integer functions. Other `nu`: the power series of J (DLMF 10.2.2) and, for Y, the formula DLMF 10.2.3. See `docs/expansion/bessel-real-order-rs.md`.

**More detail:** For example `bessel_y_nu(0.5_f64, 1.0)` is -0.4310988680183761.

**How it fits:** Real-order companion of [bessel_jn](#bessel_jn) and [bessel_yn](#bessel_yn).

**Uncertain form:** none. `bessel_y_nu` takes plain numbers only. The form with an uncertainty in `x` is `bessel_y_nu_u`.

**Sources:** `spec/bessel_real_jy.yaml`: a citation of the spec was read. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_jy_nu

**In plain words:** Gives J and Y of real order `nu` in one call.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** The pair `(J_nu(x), Y_nu(x))`.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported". 

**Uncertain form:** none. `bessel_jy_nu` takes plain numbers only. Reason: the first-order `_u` form is not yet available for real-order Bessel functions.

**Method:** Whole `nu`: the integer functions. Other `nu`: the power series of J (DLMF 10.2.2) and, for Y, the formula DLMF 10.2.3. See `docs/expansion/bessel-real-order-rs.md`.

**More detail:** For example `bessel_jy_nu(0.5_f64, 1.0)` is (0.6713967071418031, -0.4310988680183761).

**How it fits:** Real-order companion of [bessel_jn](#bessel_jn) and [bessel_yn](#bessel_yn).

**Uncertain form:** none. `bessel_jy_nu` takes plain numbers only. Reason: a pair call; use the single `_u` forms.

### bessel_k_nu

**In plain words:** Gives the modified Bessel function K of real order `nu`; it gives `+infinity` at `x = 0`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** K_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

**Uncertain form:** none. `bessel_k_nu` takes plain numbers only. Reason: the first-order `_u` form is not yet available for real-order Bessel functions.

**Method:** Trapezoid rule for K and the recurrence in the order; series or continued fraction with the Wronskian for I. See `docs/expansion/bessel-real-order-rs.md`.

**More detail:** The relative error is at most 5e-15 (1e-13 near `x` = `nu`). For example `bessel_k_nu(0.5_f64, 1.0)` is 0.46106850444789456.

**How it fits:** Real-order companion of [bessel_in](#bessel_in) and [bessel_kn](#bessel_kn).

**Sources:** `spec/bessel_real.yaml`: a citation of the spec was read. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_i_nu_scaled

**In plain words:** Gives `exp(-x)` times [bessel_i_nu](#bessel_i_nu); it does not overflow for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** exp(-x) I_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

**Uncertain form:** none. `bessel_i_nu_scaled` takes plain numbers only. Reason: the first-order `_u` form is not yet available for real-order Bessel functions.

**Method:** Trapezoid rule for K and the recurrence in the order; series or continued fraction with the Wronskian for I. See `docs/expansion/bessel-real-order-rs.md`.

**More detail:** The relative error is at most 5e-15 (1e-13 near `x` = `nu`). For example `bessel_i_nu_scaled(0.5_f64, 1.0)` is 0.3449513138882446.

**How it fits:** Real-order companion of [bessel_in](#bessel_in) and [bessel_kn](#bessel_kn).

**Sources:** `spec/bessel_real.yaml`: a citation of the spec was read. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_k_nu_scaled

**In plain words:** Gives `exp(x)` times [bessel_k_nu](#bessel_k_nu); it does not fall to 0 for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** exp(x) K_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

**Uncertain form:** none. `bessel_k_nu_scaled` takes plain numbers only. Reason: the first-order `_u` form is not yet available for real-order Bessel functions.

**Method:** Trapezoid rule for K and the recurrence in the order; series or continued fraction with the Wronskian for I. See `docs/expansion/bessel-real-order-rs.md`.

**More detail:** The relative error is at most 5e-15 (1e-13 near `x` = `nu`). For example `bessel_k_nu_scaled(0.5_f64, 1.0)` is 1.2533141373155003.

**How it fits:** Real-order companion of [bessel_in](#bessel_in) and [bessel_kn](#bessel_kn).

**Sources:** `spec/bessel_real.yaml`: a citation of the spec was read. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


### bessel_ik_nu

**In plain words:** Gives `I` and `K` of real order in one call. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** (I_nu(x), K_nu(x)); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

**Uncertain form:** none. `bessel_ik_nu` takes plain numbers only. Reason: the first-order `_u` form is not yet available for real-order Bessel functions.

**Method:** Trapezoid rule for K and the recurrence in the order; series or continued fraction with the Wronskian for I. See `docs/expansion/bessel-real-order-rs.md`.

**More detail:** The relative error is at most 5e-15 (1e-13 near `x` = `nu`). For example `bessel_ik_nu(0.5_f64, 1.0)` is (0.9376748882454877, 0.46106850444789456).

**How it fits:** Real-order companion of [bessel_in](#bessel_in) and [bessel_kn](#bessel_kn).

## Distribution functions

Probability, tail and quantile functions of common distributions (module `distributions`). They are thin calls of the incomplete gamma and beta functions. The beta distribution has no new name: use [beta_inc](#beta_inc) (cdf), `beta_inc_c` (upper tail) and [beta_inc_inv](#beta_inc_inv) (quantile). The tolerance is 1e-13 relative for the cdf and sf functions and 1e-12 for the quantiles, in the range of the reference table. An invalid input gives an invalid input error that names the argument. No `_u` form exists yet.

**In Go, Ada, JavaScript and Excel:** the plain call comes first. Go: `special.Chi2Cdf(2.0, 2.0)` gives `(0.6321205588, nil)`; the other names are `Chi2Sf`, `ChiSquareQuantile`, `ChiSquareQuantileUpper`, `GammaDistCdf`, `GammaDistSf`, `GammaDistQuantile`, `PoissonCdf`, `PoissonSf`, `StudentTSf`, `StudentTPpf`, `StudentTTwoSidedQuantile`, `FQuantile`, `FQuantileUpper`, `BinomialSf` and `NegBinomialCdf` (checked by `ExampleChi2Cdf` in `go/example_test.go`). Ada: the generic package `Ricemath_Special.Distributions`, `D.Chi2_Cdf (2.0, 2.0)` gives a `Result` with the value; the names are the Rust names with capitals (`Student_T_Ppf`, `Neg_Binomial_Cdf`). JavaScript: `m.f64.chi2Cdf(2, 2)` gives 0.6321205588285577; the names are the Rust names in camel case (`studentTPpf`, `negBinomialCdf`). Excel: `=SPECIAL.CHI2_CDF(2,2)`; the names are the Rust names in capitals (`SPECIAL.STUDENT_T_PPF`); the page `docs/excel.md` has an example for each one, replayed by the gate. In every language an invalid input is an error that names the argument, and an infinite quantile or an overflow is a no-value error. All 16 functions are in these four languages; none is left out. Each language page has a section named "Distribution functions" (Excel: one section for each function). The tests replay `tests/data/distributions/distributions.tsv` in place.

### chi2_cdf

**In plain words:** Chance that a chi-square value with `k` degrees of freedom is at most `x`.

**Inputs:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, no unit, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** P(k/2, x/2) with `gamma_p`.

**Example:** `chi2_cdf(2.0, 2.0)` gives 0.6321205588285577 (1 - e^-1).

**How it fits:** Module `distributions`, signature `chi2_cdf(x, k)`.

**Uncertain form:** none. `chi2_cdf` takes plain numbers only. Reason: the first-order `_u` form is a later row; quantiles have no first-order rule here.

### chi2_sf

**In plain words:** Chance that a chi-square value is above `x`: the p-value of a chi-square test.

**Inputs:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** Q(k/2, x/2) with `gamma_q`; a tiny tail keeps its digits.

**Example:** `chi2_sf(100.0, 3.0)` gives 1.5541594313896049e-21.

**How it fits:** Module `distributions`, signature `chi2_sf(x, k)`.

**Uncertain form:** none. `chi2_sf` takes plain numbers only. Reason: the first-order `_u` form is a later row; quantiles have no first-order rule here.

### chi_square_quantile

**In plain words:** The `x` where the chi-square chance of at most `x` is `p`.

**Inputs:** `p`: chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** 2 times `gamma_p_inv(k/2, p)`.

**Example:** `chi_square_quantile(0.95, 9.0)` gives 16.918977604620447.

**How it fits:** Module `distributions`, signature `chi_square_quantile(p, k)`.

**Uncertain form:** none. `chi_square_quantile` takes plain numbers only. Reason: the first-order `_u` form is a later row; quantiles have no first-order rule here.

### chi_square_quantile_upper

**In plain words:** The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value.

**Inputs:** `q`: upper-tail chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** 2 times `gamma_q_inv(k/2, q)`.

**Example:** `chi_square_quantile_upper(0.05, 9.0)` gives 16.918977604620447.

**How it fits:** Module `distributions`, signature `chi_square_quantile_upper(q, k)`.

**Uncertain form:** none. `chi_square_quantile_upper` takes plain numbers only. Reason: the first-order `_u` form is a later row; quantiles have no first-order rule here.

### gamma_dist_cdf

**In plain words:** Chance that a gamma value is at most `x`.

**Inputs:** `x`: value in the unit of `scale`, finite and at least 0. `shape` and `scale`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** P(shape, x/scale).

**Example:** `gamma_dist_cdf(4.0, 2.0, 3.0)` gives 0.3849400110633042.

**How it fits:** Module `distributions`, signature `gamma_dist_cdf(x, shape, scale)`.

**Uncertain form:** none. `gamma_dist_cdf` takes plain numbers only. Reason: the first-order `_u` form is a later row; quantiles have no first-order rule here.

### gamma_dist_sf

**In plain words:** Chance that a gamma value is above `x`.

**Inputs:** As `gamma_dist_cdf`.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** Q(shape, x/scale).

**Example:** `gamma_dist_sf(4.0, 2.0, 3.0)` gives 0.6150599889366958.

**How it fits:** Module `distributions`, signature `gamma_dist_sf(x, shape, scale)`.

**Uncertain form:** none. `gamma_dist_sf` takes plain numbers only. Reason: the first-order `_u` form is a later row; quantiles have no first-order rule here.

### gamma_dist_quantile

**In plain words:** The `x` where the gamma chance of at most `x` is `p`.

**Inputs:** `p`: chance from 0 to 1. `shape` and `scale`: finite and greater than 0; the result has the unit of `scale`.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** scale times `gamma_p_inv(shape, p)`.

**Example:** `gamma_dist_quantile(0.3849400110633042, 2.0, 3.0)` gives 4.0.

**How it fits:** Module `distributions`, signature `gamma_dist_quantile(p, shape, scale)`.

**Uncertain form:** none. `gamma_dist_quantile` takes plain numbers only. Reason: the first-order `_u` form is a later row; quantiles have no first-order rule here.

### poisson_cdf

**In plain words:** Chance of at most `k` events when `mean` events are expected.

**Inputs:** `k`: whole number of events, 0 or more. `mean`: expected count, finite and at least 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** Q(k + 1, mean).

**Example:** `poisson_cdf(3.0, 2.5)` gives 0.757576133133066.

**How it fits:** Module `distributions`, signature `poisson_cdf(k, mean)`.

**Uncertain form:** none. `poisson_cdf` takes plain numbers only. Reason: the first-order `_u` form is a later row; quantiles have no first-order rule here.

### poisson_sf

**In plain words:** Chance of more than `k` events when `mean` events are expected.

**Inputs:** As `poisson_cdf`.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** P(k + 1, mean).

**Example:** `poisson_sf(3.0, 2.5)` gives 0.242423866866934.

**How it fits:** Module `distributions`, signature `poisson_sf(k, mean)`.

**Uncertain form:** none. `poisson_sf` takes plain numbers only. Reason: the first-order `_u` form is a later row; quantiles have no first-order rule here.

### student_t_sf

**In plain words:** Chance that a Student t value is above `t`.

**Inputs:** `t`: finite, no unit. `df`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** Built on `student_t_cdf` with the symmetry of the distribution.

**Example:** `student_t_sf(0.0, 5.0)` gives 0.5.

**How it fits:** Module `distributions`, signature `student_t_sf(t, df)`.

**Uncertain form:** none. `student_t_sf` takes plain numbers only. Reason: the first-order `_u` form is a later row; quantiles have no first-order rule here.

### student_t_ppf

**In plain words:** The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text).

**Inputs:** `p`: chance, greater than 0 and less than 1. `df`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** The smaller tail goes through `beta_inc_inv`; closed forms for `df` = 1 and 2. It fails with no value at `p` = 0 and 1.

**Example:** `student_t_ppf(0.975, 326.0)` gives 1.9672675222597707.

**How it fits:** Module `distributions`, signature `student_t_ppf(p, df)`.

**Uncertain form:** none. `student_t_ppf` takes plain numbers only. Reason: the first-order `_u` form is a later row; quantiles have no first-order rule here.

### student_t_two_sided_quantile

**In plain words:** Critical value of a two-sided Student t interval.

**Inputs:** `confidence`: from 0 to 1. `df`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** `student_t_ppf((1 + confidence)/2, df)`.

**Example:** `student_t_two_sided_quantile(0.95, 326.0)` gives 1.9672675222597707.

**How it fits:** Module `distributions`, signature `student_t_two_sided_quantile(confidence, df)`.

**Uncertain form:** none. `student_t_two_sided_quantile` takes plain numbers only. Reason: the first-order `_u` form is a later row; quantiles have no first-order rule here.

### f_quantile

**In plain words:** The `x` where the F chance of at most `x` is `p`.

**Inputs:** `p`: from 0 to 1. `d1`, `d2`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** `x = d2 y / (d1 (1 - y))` with `y` from `beta_inc_inv`.

**Example:** `f_quantile(0.95, 2.0, 12.0)` gives 3.8852938346523928.

**How it fits:** Module `distributions`, signature `f_quantile(p, d1, d2)`.

**Uncertain form:** none. `f_quantile` takes plain numbers only. Reason: the first-order `_u` form is a later row; quantiles have no first-order rule here.

### f_quantile_upper

**In plain words:** The `x` where the F chance of more than `x` is `q` (an F critical value).

**Inputs:** `q`: from 0 to 1. `d1`, `d2`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** The complement inverse keeps the digits of a small `q`.

**Example:** `f_quantile_upper(0.05, 2.0, 12.0)` gives 3.8852938346523928.

**How it fits:** Module `distributions`, signature `f_quantile_upper(q, d1, d2)`.

**Uncertain form:** `f_quantile_upper_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#f_quantile_upper_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

### binomial_sf

**In plain words:** Chance of more than `k` successes in `n` trials.

**Inputs:** `k`, `n`: whole numbers, `n` at least 0. `p`: success chance from 0 to 1.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** I_p(k + 1, n - k) with `beta_inc`; no 1 - cdf cancellation.

**Example:** `binomial_sf(7.0, 10.0, 0.5)` gives 0.0546875.

**How it fits:** Module `distributions`, signature `binomial_sf(k, n, p)`.

**Uncertain form:** `binomial_sf_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#binomial_sf_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

### neg_binomial_cdf

**In plain words:** Chance of at most `k` failures before the `r`-th success.

**Inputs:** `k`: whole number, 0 or more. `r`: finite and greater than 0. `p`: success chance from 0 to 1.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

**Method:** I_p(r, k + 1) with `beta_inc`.

**Example:** `neg_binomial_cdf(2.0, 3.0, 0.5)` gives 0.5.

**How it fits:** Module `distributions`, signature `neg_binomial_cdf(k, r, p)`.

## Stable helper functions

Small functions that avoid the loss of digits of plain `exp` and `ln`. They are in the module `ricemath_special::stable`, generic over `f32` and `f64`, and allocate nothing. Accuracy: 2 ulp.

**In the C library:** each function is `rm_special_<name>(args, &out, &detail)` for `double` and `rm_special_<name>_f32` for `float`; the result code is 0 on success. `rm_special_logsumexp(x, len, &out, &detail)` takes a pointer and a length. `rm_special_logsumexp_weighted` also writes the sign of the sum. Python (`pyrmathspecial`), C# (`SpecialFunctions`), Java (`Special`) and Perl (`Math::RiceMath::Special::Stable`) have them too; `logsumexp` takes a sequence or array there. R has `rm_logsumexp(x)` and `rm_logsumexp_weighted(x, w)`; the second gives a named vector `c(value, sign)`. **In Go:** `special.Log1pExp(x)`, `special.LogSumExp(xs)` and the others are generic over `float32` and `float64`; a function with a limited input returns `(value, error)`; `LogSumExpWeighted` returns a struct with `Log` and `Sign`. Example: `special.Log1pExp(0.0)` prints `0.693147` (checked by `go/example_test.go`). **In Ada:** the generic package `Ricemath_Special.Stable` (`Log1p_Exp`, `Log_Sum_Exp (Xs)`, `Logit` and the others) works for any float type, so it gives both 32-bit and 64-bit forms; a limited input returns a `Result`. **In JavaScript and WebAssembly:** `special.f64.log1pexp(x)` and `special.f32.log1pexp(x)`; `logsumexp` takes an array and `logsumexpWeighted` returns `{log, sign}`. **In Excel:** `LOG1PEXP(x)`, `LOGSUMEXP(range)` (one range), `LOGSUMEXP_WEIGHTED(xs, weights)` (one row: ln|s| and the sign) and the others. Every function of the Rust note is in these four languages; none is left out. **In Fortran:** `call rm_logsumexp(x, result, status)` and `call rm_logsumexp_weighted(x, w, result, sign, status)` take arrays; all 20 stable helpers have a `double` and a `single` form under one generic name. **In MATLAB and Octave:** `ricemath.special.logsumexp(x)` and `[y, sign] = ricemath.special.logsumexp_weighted(x, w)` take vectors. COBOL has them (see its page). The Excel XLL has the stable helpers that are not sums over a list, but not `logsumexp` and `logsumexp_weighted`: a range is not one number.

#### log1pexp

**In plain words:** Gives ln(1 + e^x). Use it where the plain formula loses digits.

**Inputs:**
- `x`: a real number, no unit.

**Result:** A positive number.

**It fails when:** Never. NaN gives NaN.

**Method:** `ln_1p(e^x)` for `x <= 0` and `x + ln_1p(e^-x)` above 0.

**More detail:** It does not overflow for large `x`. For example `log1pexp(-40.0)` is 4.248354255291589e-18. Slope: `expit(x)` (`log1pexp_u`).

**How it fits:** Next to [expit](#expit), [log_expit](#log_expit).

#### log1mexp

**In plain words:** Gives ln(1 - e^x) for x at most 0. Use it where the plain formula loses digits.

**Inputs:**
- `x`: a real number, no unit, at most 0.

**Result:** A value at most 0; `-infinity` at `x = 0`.

**It fails when:** `x` above 0 or NaN (invalid input).

**Method:** `ln(-expm1(x))` for `x` above -ln 2, else `ln_1p(-e^x)`.

**More detail:** For example `log1mexp(-1e-10)` is -23.025850929990457.

**How it fits:** Next to [log1pexp](#log1pexp), [logsubexp](#logsubexp).

#### logaddexp

**In plain words:** Gives ln(e^a + e^b). Use it where the plain formula loses digits.

**Inputs:**
- `a`, `b`: real numbers, no unit.

**Result:** A real number.

**It fails when:** Never. NaN gives NaN.

**Method:** The larger argument plus `log1pexp(-|a - b|)`.

**More detail:** For example `logaddexp(1000.0, 1000.0)` is 1000.6931471805599.

**How it fits:** Next to [logsumexp](#logsumexp).

#### logsubexp

**In plain words:** Gives ln(e^a - e^b) for a at least b. Use it where the plain formula loses digits.

**Inputs:**
- `a`, `b`: real numbers, no unit, `a >= b`.

**Result:** A real number; `-infinity` when `a = b`.

**It fails when:** `a` below `b`, NaN, or `a = b = +infinity` (invalid input).

**Method:** `a + log1mexp(b - a)`.

**More detail:** For example `logsubexp(ln 2, 0)` is 0 (to rounding).

**How it fits:** Next to [log1mexp](#log1mexp), [logaddexp](#logaddexp).

#### logsumexp

**In plain words:** Gives ln of the sum of e^x_i over a slice. Use it where the plain formula loses digits.

**Inputs:**
- `xs`: a slice of real numbers, no unit.

**Result:** A real number. The empty slice gives `-infinity`; a `+infinity` member gives `+infinity`; a NaN member gives NaN.

**It fails when:** Never.

**Method:** The largest member `m` plus `ln_1p` of the sum of `e^(x_i - m)` over the other members.

**More detail:** `logsumexp_weighted(xs, weights)` returns `(ln|s|, sign)` for `s = sum w_i e^(x_i)`; slices of different length are an invalid input. For example `logsumexp(&[1000.0, 1000.0, 1000.0])` is 1001.0986122886682.

**How it fits:** Next to [logaddexp](#logaddexp).

#### logit

**In plain words:** Gives ln(p / (1 - p)). Use it where the plain formula loses digits.

**Inputs:**
- `p`: a real number, no unit, from 0 to 1.

**Result:** A real number; `-infinity` at 0 and `+infinity` at 1.

**It fails when:** `p` outside 0 to 1, or NaN (invalid input).

**Method:** `ln_1p((2p - 1)/(1 - p))` for `p` from 1/4 to 3/4, else `ln(p/(1 - p))`.

**More detail:** For example `logit(0.5)` is 0. Slope: `1/(p (1 - p))` (`logit_u`).

**How it fits:** Next to [expit](#expit).

#### expit

**In plain words:** Gives 1 / (1 + e^-x), the logistic function. Use it where the plain formula loses digits.

**Inputs:**
- `x`: a real number, no unit.

**Result:** A number from 0 to 1.

**It fails when:** Never. NaN gives NaN.

**Method:** One formula for each sign of `x`, so `e^x` never overflows.

**More detail:** For example `expit(0.0)` is 0.5. Slope: `expit(x) (1 - expit(x))` (`expit_u`).

**How it fits:** Next to [logit](#logit), [log_expit](#log_expit).

#### log_expit

**In plain words:** Gives ln(expit(x)). Use it where the plain formula loses digits.

**Inputs:**
- `x`: a real number, no unit.

**Result:** A number at most 0.

**It fails when:** Never. NaN gives NaN.

**Method:** `-log1pexp(-x)`.

**More detail:** For example `log_expit(-1000.0)` is -1000.

**How it fits:** Next to [expit](#expit), [log1pexp](#log1pexp).

#### xlogy

**In plain words:** Gives x ln y, with 0 when x = 0. Use it where the plain formula loses digits.

**Inputs:**
- `x`, `y`: real numbers, no unit.

**Result:** A real number.

**It fails when:** Never. A negative `y` gives NaN.

**Method:** The product, with the case `x = 0` first (also for `y = 0`).

**More detail:** For example `xlogy(0.0, 0.0)` is 0. Slopes: `ln y` and `x/y` (`xlogy_u`).

**How it fits:** Next to [xlog1py](#xlog1py).

#### xlog1py

**In plain words:** Gives x ln(1 + y), with 0 when x = 0. Use it where the plain formula loses digits.

**Inputs:**
- `x`, `y`: real numbers, no unit.

**Result:** A real number.

**It fails when:** Never.

**Method:** The product with `ln_1p(y)`.

**More detail:** For example `xlog1py(2.0, 1e-10)` is 2e-10 to full precision.

**How it fits:** Next to [xlogy](#xlogy).

#### entr

**In plain words:** Gives -x ln x. Use it where the plain formula loses digits.

**Inputs:**
- `x`: a real number, no unit.

**Result:** `-x ln x` for `x > 0`, 0 at 0, `-infinity` below 0.

**It fails when:** Never.

**Method:** The product.

**More detail:** For example `entr(1.0)` is 0.

**How it fits:** Next to [rel_entr](#rel_entr).

#### rel_entr

**In plain words:** Gives x ln(x / y). Use it where the plain formula loses digits.

**Inputs:**
- `x`, `y`: real numbers, no unit.

**Result:** `x ln(x/y)` for both above 0; 0 for `x = 0` and `y >= 0`; else `+infinity`.

**It fails when:** Never.

**Method:** `ln_1p((x - y)/y)` when `x/y` is between 1/2 and 2, else `ln(x/y)` (a difference of logs when the ratio leaves the range).

**More detail:** For example `rel_entr(1.0, 2.0)` is -0.6931471805599453.

**How it fits:** Next to [entr](#entr).

#### sinc

**In plain words:** Gives sin(x) / x. Use it where the plain formula loses digits.

**Inputs:**
- `x`: a real number in radian.

**Result:** A number from about -0.22 to 1; 1 at 0; 0 for infinite `x`.

**It fails when:** Never.

**Method:** `sin(x)/x`.

**More detail:** This is not the NumPy `sinc`: that one is [sinc_pi](#sinc_pi). Slope: `(cos x - sinc x)/x` (`sinc_u`). For example `sinc(1.0)` is 0.8414709848078965.

**How it fits:** Next to [sinc_pi](#sinc_pi).

#### sinc_pi

**In plain words:** Gives sin(pi x) / (pi x), the NumPy sinc. Use it where the plain formula loses digits.

**Inputs:**
- `x`: a real number in half turns.

**Result:** A number from about -0.22 to 1; exact 0 at the whole numbers other than 0.

**It fails when:** Never.

**Method:** `x` is reduced modulo 2 before the multiplication by pi.

**More detail:** For example `sinc_pi(3.0)` is exactly 0 and `sinc_pi(0.5)` is 0.6366197723675814.

**How it fits:** Next to [sinc](#sinc).

#### cosm1

**In plain words:** Gives cos(x) - 1. Use it where the plain formula loses digits.

**Inputs:**
- `x`: a real number in radian.

**Result:** A number from -2 to 0.

**It fails when:** Never.

**Method:** `-2 sin^2(x/2)`.

**More detail:** For example `cosm1(1e-5)` is -4.9999999999583333e-11.

**How it fits:** Next to [exprel](#exprel).

#### exprel

**In plain words:** Gives (e^x - 1) / x. Use it where the plain formula loses digits.

**Inputs:**
- `x`: a real number, no unit.

**Result:** A positive number; 1 at 0.

**It fails when:** Never.

**Method:** `expm1(x)/x`; for large `x` the exponential is split in two halves.

**More detail:** For example `exprel(1e-10)` is 1.00000000005. Slope: `(e^x - exprel)/x` (`exprel_u`).

**How it fits:** Next to [powm1](#powm1).

#### powm1

**In plain words:** Gives x^y - 1. Use it where the plain formula loses digits.

**Inputs:**
- `x`, `y`: real numbers, no unit. `x` below 0 needs a whole number `y`.

**Result:** A real number.

**It fails when:** NaN, or `x` below 0 with a non-whole `y` (invalid input).

**Method:** `expm1(y ln x)` when `|y ln x|` is below 1/2, else the plain power minus 1.

**More detail:** For example `powm1(2.0, 0.5)` is 0.41421356237309503.

**How it fits:** Next to [exprel](#exprel).

#### sqrt1pm1

**In plain words:** Gives sqrt(1 + x) - 1. Use it where the plain formula loses digits.

**Inputs:**
- `x`: a real number, no unit, at least -1.

**Result:** A number at least -1.

**It fails when:** `x` below -1 or NaN (invalid input).

**Method:** `x/(sqrt(1 + x) + 1)`.

**More detail:** For example `sqrt1pm1(1e-10)` is 4.9999999998750e-11 (to full precision).

**How it fits:** Next to [log1pmx](#log1pmx).

#### log1pmx

**In plain words:** Gives ln(1 + x) - x. Use it where the plain formula loses digits.

**Inputs:**
- `x`: a real number, no unit, above -1.

**Result:** A number at most 0; `-infinity` for `x = +infinity`.

**It fails when:** `x` at most -1 or NaN (invalid input).

**Method:** The series `-x^2/2 + x^3/3 - ...` (Horner's rule) for `|x|` below 1/2, else `ln_1p(x) - x`.

**More detail:** For example `log1pmx(1e-4)` is -4.9996666916646668e-9.

**How it fits:** Next to [sqrt1pm1](#sqrt1pm1).

#### hypot3

**In plain words:** Gives sqrt(x^2 + y^2 + z^2). Use it where the plain formula loses digits.

**Inputs:**
- `x`, `y`, `z`: real numbers, same unit.

**Result:** A number at least 0, in the unit of the inputs.

**It fails when:** Never. An infinite input gives `+infinity`, else NaN gives NaN.

**Method:** The direct root, or the arguments divided by the largest magnitude when a square could overflow or underflow.

**More detail:** For example `hypot3(2.0, 3.0, 6.0)` is 7 and `hypot3(1e200, 1e200, 1e200)` is finite.

**How it fits:** Next to [logsumexp](#logsumexp).

## Polylogarithm, Fermi-Dirac and Bose-Einstein integrals

The polylogarithm `Li_s(x)` is the sum of `x^n / n^s` for `n = 1, 2, ...`. The Fermi-Dirac integral `F_s(x)` gives the carrier density of a degenerate gas; the Bose-Einstein integral `G_s(x)` gives the density of a Bose gas. They are linked by `F_s(x) = -Li_{s+1}(-e^x)` and `G_s(x) = Li_{s+1}(e^x)`. Both integrals include the factor `1/Gamma(s+1)`: some physics texts leave it out, so multiply by `Gamma(s+1)` to get their integral. The functions work for `f32` and `f64`. See `docs/expansion/polylog-and-fermi-dirac-rs.md`.

**Uncertain form:** `neg_binomial_cdf_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#neg_binomial_cdf_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

### polylog

**In plain words:** Gives the polylogarithm `Li_s(x)` of real order `s` for real `x` up to 1.

**Inputs:**
- `s`: the order, a real number, no unit, finite (guaranteed from -10 to 30)
- `x`: a real number, no unit, finite, at most 1 (at 1 the order must be above 1)

**Result:** The value `Li_s(x)`, no unit. `Li_s(1)` is `zeta(s)`.

**It fails when:** `s` or `x` is not finite, `x > 1` (the value is complex), or `x = 1` with `s <= 1` (invalid input). The text "not supported" (no value) means that no method reaches 1e-13 there: non-whole `s < 0` with `x < -1`, and non-whole `s` within 0.01 of a whole number for `1/2 < x < 1`.

**Uncertain form:** `polylog_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `polylog_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite s, finite x at most 1; x = 1 needs s > 1; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at the method switches of the plain call; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** Series for `|x| <= 1/2`; closed forms for whole `s <= 1`; `dilog` for `s = 2`; an expansion in `ln x` with `zeta` for `1/2 < x < 1`; the Fermi-Dirac integral for `x < -1/2`.

**More detail:** The relative error is at most 3.2e-14 in the tests. For example `polylog(3.0_f64, 0.5)` is 0.5372131936080402.

**How it fits:** [fermi_dirac](#fermi_dirac) and [bose_einstein](#bose_einstein) are `Li` at `-e^x` and `e^x`; [zeta](#zeta) is the value at `x = 1`.


### fermi_dirac

**In plain words:** Gives the Fermi-Dirac integral `F_s(x)` of order `s`: the integral of `t^s / (e^(t-x) + 1)` from 0 to infinity, divided by `Gamma(s+1)`.

**Inputs:**
- `s`: the order, a real number, no unit, above -1 (guaranteed up to 30)
- `x`: a real number, no unit, finite: the chemical potential in units of `kT` (guaranteed from -700 to 100000)

**Result:** The value `F_s(x)`, no unit. For `x` far below 0 it is `e^x`; for large `x` it is about `x^(s+1) / Gamma(s+2)`.

**It fails when:** `s` or `x` is not finite, or `s <= -1` (invalid input). The result is above the largest number (no value).

**Uncertain form:** `fermi_dirac_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `fermi_dirac_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite s above -1 and finite x; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at the method switches of the plain call; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** Series for `x <= -ln 2`; otherwise a fixed tanh-sinh quadrature of the integral, split at the knee `t = x`.

**More detail:** The relative error is at most 3.2e-14 in the tests. For example `fermi_dirac(0.5_f64, 0.0)` is 0.765147024625408.

**How it fits:** [fermi_dirac_half](#fermi_dirac_half) and the two other named orders call it; `dF_s/dx = F_{s-1}(x)`.


### fermi_dirac_minus_half

**In plain words:** Gives the Fermi-Dirac integral of order -1/2, with the factor `1/Gamma(1/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

**Inputs:**
- `x`: a real number, no unit, finite (guaranteed from -700 to 100000)

**Result:** The value `F_(-1/2)(x)`, no unit.

**It fails when:** `x` is not finite (invalid input). The result is above the largest number (no value).

**Uncertain form:** `fermi_dirac_minus_half_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#fermi_dirac_minus_half_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** The same as [fermi_dirac](#fermi_dirac) with the fixed order.

**More detail:** The relative error is at most 3.2e-14 in the tests. For example `fermi_dirac_minus_half(0.0_f64)` is the same as `fermi_dirac(-0.5_f64, 0.0)`.

**How it fits:** A named order of [fermi_dirac](#fermi_dirac).


### fermi_dirac_half

**In plain words:** Gives the Fermi-Dirac integral of order 1/2, with the factor `1/Gamma(3/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

**Inputs:**
- `x`: a real number, no unit, finite (guaranteed from -700 to 100000)

**Result:** The value `F_(1/2)(x)`, no unit.

**It fails when:** `x` is not finite (invalid input). The result is above the largest number (no value).

**Uncertain form:** `fermi_dirac_half_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#fermi_dirac_half_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** The same as [fermi_dirac](#fermi_dirac) with the fixed order.

**More detail:** The relative error is at most 3.2e-14 in the tests. For example `fermi_dirac_half(5.0_f64)` is 8.844208895242954`.

**How it fits:** A named order of [fermi_dirac](#fermi_dirac).


### fermi_dirac_three_halves

**In plain words:** Gives the Fermi-Dirac integral of order 3/2, with the factor `1/Gamma(5/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

**Inputs:**
- `x`: a real number, no unit, finite (guaranteed from -700 to 100000)

**Result:** The value `F_(3/2)(x)`, no unit.

**It fails when:** `x` is not finite (invalid input). The result is above the largest number (no value).

**Uncertain form:** `fermi_dirac_three_halves_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#fermi_dirac_three_halves_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** The same as [fermi_dirac](#fermi_dirac) with the fixed order.

**More detail:** The relative error is at most 3.2e-14 in the tests. For example `fermi_dirac_three_halves(0.0_f64)` is the same as `fermi_dirac(1.5_f64, 0.0)`.

**How it fits:** A named order of [fermi_dirac](#fermi_dirac).


### bose_einstein

**In plain words:** Gives the Bose-Einstein integral `G_s(x)` of order `s`: the integral of `t^s / (e^(t-x) - 1)` from 0 to infinity, divided by `Gamma(s+1)`.

**Inputs:**
- `s`: the order, a real number, no unit, above -1 (above 0 when `x = 0`)
- `x`: a real number, no unit, at most 0

**Result:** The value `G_s(x)`, no unit. `G_s(0)` is `zeta(s+1)`.

**It fails when:** `s` or `x` is not finite, `s <= -1`, `x > 0`, or `x = 0` with `s <= 0` (invalid input). The text "not supported" (no value) means a non-whole `s + 1` within 0.01 of a whole number for `-ln 2 < x < 0`.

**Uncertain form:** `bose_einstein_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `bose_einstein_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite s above -1 and x at most 0; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** corners (a formula change that the full gradient covers: the result is given with a near_limit warning and the larger std_dev) at the method switches of the plain call; no jump is known inside the range. An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** Series for `x <= -ln 2`; otherwise the expansion in `x` with `zeta` and `Gamma`.

**More detail:** The relative error is at most 3.2e-14 in the tests. For example `bose_einstein(0.5_f64, -1.0)` is 0.428440734599838.

**How it fits:** `G_s(x) = Li_{s+1}(e^x)`; [polylog](#polylog) and [fermi_dirac](#fermi_dirac) are the related functions.

## Hypergeometric functions and polylogarithm in other languages

The functions `hyp1f1`, `hyp1f1_regularized`, `hyperu`, `ln_hyp1f1`, `hyp2f1`, `hyp2f1_regularized`, `polylog`, `fermi_dirac`, `fermi_dirac_minus_half`, `fermi_dirac_half`, `fermi_dirac_three_halves` and `bose_einstein` are also in the C library (`rm_special_<name>` and `rm_special_<name>_f32`), C#, Java, Python (ctypes and pyo3) and MATLAB and Octave. The plain call comes first: the inputs are real numbers with no unit, the result is one real number.

**Errors:** an input outside the region of the function gives the usual invalid-input error of the language. A point where the library cannot reach the stated accuracy gives the no-value error with the reason "not supported". It is never a NaN without a message.

**Pair result:** `ln_hyp1f1` gives two numbers: the natural logarithm of the absolute value of M, and the sign of M. C writes both into a buffer of two values; Java and C# give an array of two; Python gives a tuple.

**Guaranteed region:** see the table of each Rust note: `docs/expansion/kummer-hypergeometric-rs.md`, `docs/expansion/gauss-hypergeometric-rs.md` and `docs/expansion/polylog-and-fermi-dirac-rs.md`.

**Not yet in these languages:** Perl, R, Fortran, COBOL, Excel (XLL) and the other bindings. The `_u` and `_propagate` forms are not in the C library for these functions yet.

## Fresnel and trigonometric integrals

These functions are in the modules `ricemath_special::fresnel` and `ricemath_special::trig_integrals`. They take `f32` or `f64`. The arguments are plain real numbers with no unit. The values are within 4 ulp of the exact value, except near a zero of `Ci` or `Chi`, where the error is absolute and below 2e-16. The measured error and the method are in `docs/expansion/fresnel-and-trig-integrals-rs.md`. The forms for measured arguments (`_u` and `_propagate`) exist for `fresnel_c`, `fresnel_s`, `sin_integral`, `cos_integral`, `sinh_integral` and `cosh_integral`. Languages: C, Python, R and MATLAB (single results), Go and JavaScript (all functions; Go `Fresnel` and `SinCosIntegral` return a struct, JavaScript `fresnel` and `sinCosIntegral` return an array). Ada and the Excel add-in do not have them yet: see docs/ada.md and docs/excel.md.

### fresnel_c

**In plain words:** Gives the Fresnel cosine integral C(x), the integral of cos(pi t squared / 2) from 0 to x. Use it for diffraction, antenna work and transition curves (clothoids) of roads and rails.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** It is odd, and it goes to 1/2 for large `x`.

**It fails when:** `x` is not finite (invalid input).

**Uncertain form:** `fresnel_c_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `fresnel_c_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** no corner and no jump is known inside the range; the change point between the series and the fit is covered by the same slope An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** `fresnel_c(1.0)` is 0.7798934003768228. It is odd, and for `x` of 1e17 or more the result is exactly 1/2 (with sign). It is within 4 ulp of the exact value. Example in Rust: `use ricemath_special::fresnel::fresnel_c; let y = fresnel_c(1.0_f64).unwrap();` gives 0.7798934003768228.

**How it fits:** It is one of the functions of the module `fresnel`; see the other functions in this section.

### fresnel_s

**In plain words:** Gives the Fresnel sine integral S(x), the integral of sin(pi t squared / 2) from 0 to x. Use it with `fresnel_c` for diffraction and clothoid curves.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** It is odd, and it goes to 1/2 for large `x`.

**It fails when:** `x` is not finite (invalid input).

**Uncertain form:** `fresnel_s_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `fresnel_s_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** no corner and no jump is known inside the range; the change point between the series and the fit is covered by the same slope An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** `fresnel_s(1.0)` is 0.43825914739035477, and `fresnel_s(2.5)` is 0.6191817558195929. Example in Rust: `use ricemath_special::fresnel::fresnel_s; let y = fresnel_s(1.0_f64).unwrap();` gives 0.43825914739035477.

**How it fits:** It is one of the functions of the module `fresnel`; see the other functions in this section.

### fresnel

**In plain words:** Gives the pair (S(x), C(x)) of the two Fresnel integrals in one call.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The pair `(S, C)`, both odd in `x`.

**It fails when:** `x` is not finite (invalid input).

**Uncertain form:** `fresnel_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#fresnel_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** `fresnel(2.5)` is (0.6191817558195929, 0.45741300964177705). The two values have the bits of `fresnel_s` and `fresnel_c`. Example in Rust: `use ricemath_special::fresnel::fresnel; let y = fresnel(2.5_f64).unwrap();` gives (0.6191817558195929, 0.45741300964177705).

**How it fits:** It is one of the functions of the module `fresnel`; see the other functions in this section.

### fresnel_f

**In plain words:** Gives the Fresnel auxiliary function f(x). It is smooth, and `fresnel_c` and `fresnel_s` for large `x` are made from it.

**Inputs:**
- `x`: a real number, no unit. It must be finite and 0 or more.

**Result:** f(x) for `x` of 0 or more. `f(0)` is 1/2, and `f(x)` goes to 1/(pi x) for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

**Uncertain form:** `fresnel_f_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#fresnel_f_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** `fresnel_f(0.0)` is 0.5. For `x` of 1 or more the code uses a fit made with a high-precision reference. Example in Rust: `use ricemath_special::fresnel::fresnel_f; let y = fresnel_f(0.0_f64).unwrap();` gives 0.5.

**How it fits:** It is one of the functions of the module `fresnel`; see the other functions in this section.

### fresnel_g

**In plain words:** Gives the Fresnel auxiliary function g(x), the companion of `fresnel_f`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and 0 or more.

**Result:** g(x) for `x` of 0 or more. `g(0)` is 1/2, and `g(x)` goes to 1/(pi squared x cubed) for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

**Uncertain form:** `fresnel_g_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#fresnel_g_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** `fresnel_g(0.0)` is 0.5. Example in Rust: `use ricemath_special::fresnel::fresnel_g; let y = fresnel_g(0.0_f64).unwrap();` gives 0.5.

**How it fits:** It is one of the functions of the module `fresnel`; see the other functions in this section.

### sin_integral

**In plain words:** Gives the sine integral Si(x), the integral of sin(t)/t from 0 to x. Use it in signal processing (the Gibbs effect) and in diffraction.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** Si(x). It is odd, and it goes to pi/2 for large `x`.

**It fails when:** `x` is not finite (invalid input).

**Uncertain form:** `sin_integral_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `sin_integral_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** no corner and no jump is known inside the range; the change point between the series and the fit is covered by the same slope An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** `sin_integral(1.0)` is 0.946083070367183 and `sin_integral(10.0)` is 1.658347594218874. Example in Rust: `use ricemath_special::trig_integrals::sin_integral; let y = sin_integral(1.0_f64).unwrap();` gives 0.946083070367183.

**How it fits:** It is one of the functions of the module `trig_integrals`; see the other functions in this section.

### sin_integral_si

**In plain words:** Gives si(x), which is Si(x) minus pi/2, without the loss of digits that the subtraction has for large `x`.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** si(x) = Si(x) - pi/2. For negative `x`, si(-x) = -si(x) - pi.

**It fails when:** `x` is not finite (invalid input).

**Uncertain form:** `sin_integral_si_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#sin_integral_si_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** `sin_integral_si(10.0)` is 0.08755126742397743. Example in Rust: `use ricemath_special::trig_integrals::sin_integral_si; let y = sin_integral_si(10.0_f64).unwrap();` gives 0.08755126742397743.

**How it fits:** It is one of the functions of the module `trig_integrals`; see the other functions in this section.

### cos_integral

**In plain words:** Gives the cosine integral Ci(x) for positive `x`. Use it in signal processing and in the study of oscillating integrals.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** Ci(x), which goes to 0 for large `x` and is 0 near 0.6165. Near a zero the error is absolute, below 2e-16.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

**Uncertain form:** `cos_integral_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `cos_integral_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; x greater than 0; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** no corner and no jump is known inside the range; the change point between the series and the fit is covered by the same slope An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** `cos_integral(1.0)` is 0.33740392290096813 and `cos_integral(10.0)` is -0.045456433004455373. Example in Rust: `use ricemath_special::trig_integrals::cos_integral; let y = cos_integral(1.0_f64).unwrap();` gives 0.33740392290096813.

**How it fits:** It is one of the functions of the module `trig_integrals`; see the other functions in this section.

### cos_integral_cin

**In plain words:** Gives the entire cosine integral Cin(x), the integral of (1 - cos t)/t from 0 to x. It is defined for all `x`, also at 0 and below.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** Cin(x). It is even, and Cin(x) = ln|x| + gamma - Ci(|x|).

**It fails when:** `x` is not finite (invalid input).

**Uncertain form:** `cos_integral_cin_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#cos_integral_cin_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** `cos_integral_cin(2.0)` equals `cos_integral_cin(-2.0)`, and `cos_integral_cin(0.0)` is 0. Example in Rust: `use ricemath_special::trig_integrals::cos_integral_cin; let y = cos_integral_cin(0.0_f64).unwrap();` gives 0.0.

**How it fits:** It is one of the functions of the module `trig_integrals`; see the other functions in this section.

### sinh_integral

**In plain words:** Gives the hyperbolic sine integral Shi(x), the integral of sinh(t)/t from 0 to x.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** Shi(x). It is odd, and it grows like exp(x)/(2x).

**It fails when:** `x` is not finite (invalid input), or the result is above the largest finite number (no value, for `|x|` above about 713).

**Uncertain form:** `sinh_integral_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `sinh_integral_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** no corner and no jump is known inside the range; the change point between the series and the fit is covered by the same slope An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** `sinh_integral(1.0)` is 1.0572508753757285. Example in Rust: `use ricemath_special::trig_integrals::sinh_integral; let y = sinh_integral(1.0_f64).unwrap();` gives 1.0572508753757285.

**How it fits:** It is one of the functions of the module `trig_integrals`; see the other functions in this section.

### cosh_integral

**In plain words:** Gives the hyperbolic cosine integral Chi(x) for positive `x`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** Chi(x) = gamma + ln x + the integral of (cosh t - 1)/t from 0 to x. It is 0 near 0.5238, where the error is absolute, below 2e-16.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input), or the result is above the largest finite number (no value).

**Uncertain form:** `cosh_integral_u` (Rust) and the same name with measured inputs in the other languages take one measured number (value, std_dev) for each input, in the order of the plain call. `cosh_integral_propagate` takes arrays and an optional correlation matrix. **Limits that give a warning:** finite x; x greater than 0; a value within 2 std_dev of a limit gives a near_limit warning that names the input. **Corners and jumps:** no corner and no jump is known inside the range; the change point between the series and the fit is covered by the same slope An output with no finite slope (a pole or an overflow) is unavailable and the reason is given; a function with one output then gives an error. See [numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** `cosh_integral(1.0)` is 0.8378669409802082. Example in Rust: `use ricemath_special::trig_integrals::cosh_integral; let y = cosh_integral(1.0_f64).unwrap();` gives 0.8378669409802082.

**How it fits:** It is one of the functions of the module `trig_integrals`; see the other functions in this section.

### sin_cos_integral

**In plain words:** Gives the pair (Si(x), Ci(x)) in one call, for positive `x`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** The pair `(Si, Ci)`.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

**Uncertain form:** `sin_cos_integral_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#sin_cos_integral_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** `sin_cos_integral(1.0)` is (0.946083070367183, 0.33740392290096813). Example in Rust: `use ricemath_special::trig_integrals::sin_cos_integral; let y = sin_cos_integral(1.0_f64).unwrap();` gives (0.946083070367183, 0.33740392290096813).

**How it fits:** It is one of the functions of the module `trig_integrals`; see the other functions in this section.

### trig_integral_f

**In plain words:** Gives the auxiliary function f(x) = Ci(x) sin x - si(x) cos x for positive `x`. It is smooth, and it is the base of the large-`x` values of Si and Ci.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** f(x), which goes to 1/x for large `x`.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

**Uncertain form:** `trig_integral_f_u` takes measured inputs (value and standard deviation) in the order of the plain call and gives the plain value with a first-order standard deviation for independent inputs; see [the methods and validation](../methods/uncertain_rest.md#trig_integral_f_u). **Limits that give a warning:** a near_limit warning names the measured input when a shift of two standard deviations leaves the supported domain. **Corners and jumps:** the call is unavailable when the measured input has no single finite slope, including at a corner or jump.

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** For large `x` the value is within a few ulp of 1/x times a series in 1/x squared. Example in Rust: `use ricemath_special::trig_integrals::trig_integral_f; let y = trig_integral_f(100.0_f64).unwrap();` gives 0.009998002392839962.

**How it fits:** It is one of the functions of the module `trig_integrals`; see the other functions in this section.

### trig_integral_g

**In plain words:** Gives the auxiliary function g(x) = -Ci(x) cos x - si(x) sin x for positive `x`, the companion of `trig_integral_f`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** g(x), which goes to 1/x squared for large `x`.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

**Uncertain form:** `trig_integral_g_u` takes independent measured inputs and returns the plain value bit for bit with a first-order standard deviation. The derivative is `f(x) - 1/x`. See [methods and validation](../methods/uncertain_rest.md#trig_integral_g_u). **Limits that give a warning:** `x` near 0. **Corners and jumps:** none inside the positive domain; the pole at 0 is excluded.

**Method:** A power series for small `x` and Chebyshev fits of smooth helper functions for large `x`.

**More detail:** For large `x` the value is close to 1/x squared. Example in Rust: `use ricemath_special::trig_integrals::trig_integral_g; let y = trig_integral_g(100.0_f64).unwrap();` gives 9.994011949958949e-5.

**How it fits:** It is one of the functions of the module `trig_integrals`; see the other functions in this section.

## Fresnel, trigonometric and Ei integrals in other languages

**What it is:** The Rust functions of the sections "Fresnel and trigonometric integrals" and "Exponential integral Ei and logarithmic integral" are now in the C library and in some languages over it. Each function takes one real `x` with no unit.

**Which languages have them:**
- C: all 19 functions, each with an `_f32` form. These are `fresnel_c`, `fresnel_s`, `fresnel_f`, `fresnel_g`, `sin_integral`, `sin_integral_si`, `cos_integral`, `cos_integral_cin`, `sinh_integral`, `cosh_integral`, `trig_integral_f`, `trig_integral_g`, `expint_ein`, `expint_ei`, `expint_ei_scaled`, `log_integral`, `log_integral_offset`, and the pairs `fresnel` and `sin_cos_integral`. A pair has two out-pointers `out_a` and `out_b`: `(S, C)` for `fresnel` and `(Si, Ci)` for `sin_cos_integral`. Call `rm_special_fresnel_c(1.0, &y, NULL)` first; it gives `0.7798934003768228`.
- Python: all 19 functions with `_f32` forms, through ctypes and pyo3. A pair is a tuple of two floats, for example `special.fresnel(1.0)`.
- R and MATLAB and Octave: the 17 single-result functions. They are not offered for the two pairs `fresnel` and `sin_cos_integral`: the generators of these two languages read only functions with one result pointer.
- Excel XLL: `SPECIAL.COS_INTEGRAL`, `COS_INTEGRAL_CIN`, `COSH_INTEGRAL`, `EXPINT_EI`, `EXPINT_EI_SCALED` and `EXPINT_EIN`; all except `COS_INTEGRAL_CIN` have `_U` forms taking `x,x_sd`.
- Not yet added: C#, Java, Fortran and COBOL. Their generators or hand-written wrappers do not yet know the new C functions.
- Perl: the 34 Airy and Bessel functions of the C library are in `Math::RiceMath::Special`, each with an `_f32` form: the single-result functions return one number; `airy`, `airy_scaled`, the `*_zeros` functions and the `*_fill` functions return a list. The C library has no uncertain form for them, so a `{ value, std_dev }` record gives `InvalidInput`. See docs/perl.md.
- Perl: part 2 adds `log_integral`, `fresnel_c`, `fresnel_s`, `fresnel_f`, `fresnel_g`, `fresnel`, the Lambert W value, slope and branch helpers, `hardy_z` and `gram_point` in `Math::RiceMath::Special`; `faddeeva_w` and `hurwitz_zeta_complex` in `Math::RiceMath::Special::Complex`; and `function_count`, `function_name`, `function_id` and `function_arity` in `Math::RiceMath::Special::Bulk`. Measured inputs to `log_integral`, `fresnel_c` and `fresnel_s` return the value, standard deviation and gradient. Replay tests are in `perl/t/13-language-gaps.t`.

**Errors:** An input outside the limits gives the status `invalid_input`; a result that overflows gives `no_value`. A null out-pointer gives `null_pointer` and writes nothing. A panic never crosses the C call.

**Example:** In Python `pyrmathspecial.expint_ei(1.0)` gives `1.895117816355937`.

**How it fits:** The values are the same as in Rust; the reference files in `tests/data` are replayed by the tests of the C library, Python, R and Octave.

## Bessel functions of real order and Bessel zeros in other languages

**What it is:** The Rust functions of the modules `bessel_real` and `bessel_zeros` are now in the C library and in some languages over it. `bessel_j_nu`, `bessel_y_nu`, `bessel_i_nu`, `bessel_k_nu`, `bessel_i_nu_scaled` and `bessel_k_nu_scaled` take the order `nu` and `x`, both real numbers with no unit (`|nu| <= 200`, `0 <= x <= 100000`). The result has no unit. `bessel_jy_nu` and `bessel_ik_nu` give a pair. `bessel_j_zero`, `bessel_y_zero` and `bessel_j_prime_zero` take the order `n` and the index `k` (both whole numbers, `n <= 100`, `1 <= k <= 1000`) and give the k-th positive zero. `bessel_j_zeros` fills a buffer with the first zeros of `J_n`.

**Which languages have them:**
- C: all 8 real-order functions and the 4 zero functions, each with an `_f32` form. Call `rm_special_bessel_j_zero(0, 1, &y, NULL)` first; it gives `2.404825557695773`. A pair has two out-pointers `out_a` and `out_b`: `(J, Y)` for `bessel_jy_nu` and `(I, K)` for `bessel_ik_nu`. `bessel_j_zeros` takes `n`, a buffer `out` and its length `len`.
- C#: the same functions, through the generated bindings.
- MATLAB and Octave: the 6 single-result real-order functions and `bessel_j_zero`, `bessel_y_zero` and `bessel_j_prime_zero`. They are not offered for the two pairs and for `bessel_j_zeros`: the generator reads only functions with one result pointer.
- R: the 6 single-result real-order functions. R does not offer the two pairs, `bessel_j_zero`, `bessel_y_zero`, `bessel_j_prime_zero` and `bessel_j_zeros`: its generator reads one result pointer, and the zero functions take two whole numbers or a buffer.
- Java: all 8 real-order functions and the 4 zero functions, each with a `float` form (the name ends in `F32` when the call has no `float` argument). A failure throws `SpecialException`.
- Python: all 8 real-order functions and the 4 zero functions, each with an `_f32` form, through the C library. The compiled module of the wheel does not have them yet: `pyrmathspecial.bessel_j_zero(0, 1)` gives `2.404825557695773`. A failure raises `InvalidInputError` or `NoValueError`; "not supported" is a `NoValueError` with that text.
- Perl: the same functions through `Math::RiceMath::Special::Bessel` (`perl/t/12-bessel.t`).
- Fortran: `rm_bessel_j_nu`, `rm_bessel_y_nu`, `rm_bessel_i_nu`, `rm_bessel_k_nu`, `rm_bessel_i_nu_scaled`, `rm_bessel_k_nu_scaled`, `rm_bessel_jy_nu`, `rm_bessel_ik_nu`, `rm_bessel_j_zero`, `rm_bessel_y_zero`, `rm_bessel_j_prime_zero` and `rm_bessel_j_zeros`, each with a `real(c_double)` and a `real(c_float)` form under one generic name. `call rm_bessel_j_zero(0, 1, r, status)` gives `r = 2.404825557695773`. A failure is a non-zero `status`; "not supported" is `rm_no_value` or `rm_invalid_input` with the text in `detail`.
- COBOL: all 12 functions by `CALL "rm_special_bessel_j_zero" USING BY VALUE WS-N BY VALUE WS-K BY REFERENCE WS-R BY REFERENCE RM-DETAIL RETURNING WS-RC` (and the same for the others, in the `_f32` form through the shim of `cobol/tools/gen_dispatch.py`). The return value is the status.
- Excel XLL: `SPECIAL.BESSEL_J_NU`, `BESSEL_Y_NU`, `BESSEL_I_NU`, `BESSEL_K_NU`, `BESSEL_I_NU_SCALED`, `BESSEL_K_NU_SCALED`, `BESSEL_J_ZERO`, `BESSEL_Y_ZERO` and `BESSEL_J_PRIME_ZERO`. A refused input, including "not supported", gives `#NUM!`. The pairs `bessel_jy_nu` and `bessel_ik_nu` and the fill `bessel_j_zeros` are not offered: a worksheet cell holds one value, and the single functions give the same numbers.
- Not yet added: the compiled module of the Python wheel (pyo3). Its wrappers are written by hand and were not changed in this step; only the C-library layer of Python has these functions.
- Go: Go has all eight real-order functions and the four zero functions as pure Go code, not over the C library: `BesselJNu`, `BesselYNu`, `BesselINu`, `BesselKNu`, `BesselINuScaled`, `BesselKNuScaled`, the pairs `BesselJYNu` and `BesselIKNu` (they give a `JYPair` or an `IKPair` struct), and `BesselJZero`, `BesselYZero`, `BesselJPrimeZero`, `BesselJZeros`. The inputs, units, results and limits are the same as above. A failure is an `InvalidInputError` or a `NoValueError`. Example: `z, _ := special.BesselJZero[float64](0, 1)` gives `2.404825557695773` (checked by `ExampleBesselJZero` in `go/bessel_real_test.go`).
- WebAssembly and JavaScript: All twelve functions are there (module `wasm/src/real_order.rs`, wrapper `wasm/js/special.js`): `besselJNu`, `besselYNu`, `besselINu`, `besselKNu`, `besselINuScaled`, `besselKNuScaled`, `besselJyNu`, `besselIkNu` (two numbers), `besselJZero`, `besselYZero`, `besselJPrimeZero` and `besselJZeros` (a list). Call the plain form first, for example `f64.besselJZero(0, 1)` gives `2.4048255577`. An error is a `SpecialError`. The tests are `wasm/tests/airy-bessel.mjs` and the Rust test of the module. The `_u` forms are not offered, because the measured adapter is not ported there (Go, JavaScript and Excel take plain numbers).
- Excel add-in: `excel/src/airy_bessel.ts` has all twelve functions (`SPECIAL.BESSEL_J_NU` and the others; a pair or a list spills as a row). Example: `=SPECIAL.BESSEL_J_ZERO(0, 1)` shows `2.4048255577`. An invalid input shows `#NUM!`. The `_U` forms are not offered. The tests are `excel/tests/airy-bessel.test.ts`.
- Ada: the generic packages `Ricemath_Special.Bessel_Real` (`Bessel_J_Nu`, `Bessel_Y_Nu`, `Bessel_I_Nu`, `Bessel_K_Nu`, `Bessel_I_Nu_Scaled`, `Bessel_K_Nu_Scaled` and the procedures `Bessel_JY_Nu` and `Bessel_IK_Nu`) and `Ricemath_Special.Bessel_Zeros` (`Bessel_J_Zero`, `Bessel_Y_Zero`, `Bessel_J_Prime_Zero` and the procedure `Bessel_J_Zeros`) have all twelve plain functions as native Ada code. The six scalar functions also have measured forms in `Ricemath_Special.Uncertain` (`Bessel_J_Nu`, `Bessel_Y_Nu`, `Bessel_I_Nu`, `Bessel_K_Nu`, `Bessel_I_Nu_Scaled` and `Bessel_K_Nu_Scaled`): `Nu` has zero deviation and `X` is measured. The pairs and the zero functions have no measured form. The tests are `ada/tests/bessel_real_tests.adb`.
- The six real-order `_u` forms are in C. The order is a measured value whose standard deviation must be 0, and `x` carries the uncertainty. Java (`besselJNu` and the five siblings), C# (`BesselJNu` and the five siblings), MATLAB (the same names, with structs `value` and `std_dev`) and Ada (`Ricemath_Special.Uncertain`) expose them. R accepts an uncertain input only when the C header has a `_propagate` partner, and these six have `_u` only, so R does not expose them. Go, JavaScript, Excel and the Excel XLL take plain numbers for this family.

**Errors:** An input outside the limits gives the status `invalid_input`. A region that the Rust code does not answer ("not supported", for example `J` at `x = 0` with a negative order that is not whole) gives the status `no_value` and the text "not supported" in the detail; in R it is the condition `ricemath_no_value`. An order `n` above 100 or an index outside 1 to 1000 gives `invalid_input` with the text "not supported". A null out-pointer gives `null_pointer` and writes nothing. A panic never crosses the C call.

**Example:** In C, `rm_special_bessel_j_zero(0, 1, &y, NULL)` gives `y = 2.404825557695773`; the tests of C, Python, Perl, Fortran and COBOL check this value.

**How it fits:** The values are the same as in Rust; the reference files `tests/data/bessel_real/ik.tsv`, `jy.tsv` and `tests/data/bessel_zeros/zeros.tsv` are replayed in place by `python/tests/test_bessel_real.py` (Python) and `capi/tests/bessel_real_zeros.rs` (C library, with the zero table) and `r/tests/testthat/test-bessel-real.R` (R, the J and Y table), `fortran/test/bessel_real.f90` (Fortran) and `cobol/tests/bessel_real.cob` (COBOL), which replay all three files.

## Zeta function of complex argument, Hardy Z, zeros of zeta and Dirichlet L-functions

These functions compute the Riemann zeta function and the Dirichlet L-functions for a complex number `s`, the real function `Z(t)` whose zeros are the zeros of zeta on the line `Re s = 1/2`, and the places of these zeros. Plots of the zeros of zeta, studies of the distribution of primes and checks of number theory results need them. They are in the Rust module `zeta_complex`, in the C library (`rm_special_zeta_complex` and the names of the same pattern, with `_f32` forms), in C#, Go, Ada and JavaScript (`ZetaComplex`, `HurwitzZetaComplex`, `RiemannSiegelTheta`, `HardyZ`, `GramPoint`, `ZetaZero`, `StieltjesGamma`, `DirichletL` and the character type). Excel does not have them, because a pair or a character record does not fit one cell. Ada has all but `riemann_siegel_theta_u` and `hardy_z_u`. The other languages do not have them yet. In C and C# a complex result is a pair of two values, and a Dirichlet character is given by its Conrey label `q`, `n`. A complex number is a pair `(re, im)`.

### zeta_complex

**In plain words:** Gives the Riemann zeta function `zeta(s)` for a complex `s = re + i im`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `s`, no unit, `|re| <= 200`, `|im| <= 10000`

**Result:** The pair `(Re zeta, Im zeta)`, no unit. The negative even integers give exactly `(0, 0)`.

**It fails when:** an input is not finite or outside the range (invalid input), `s = 1` (no value, the pole), or the result is above the largest finite value (no value).

**Method:** The Euler-Maclaurin sum for `re >= 0`; the functional equation, computed with logarithms so that sine and Gamma do not overflow, for `re < 0`.

**More detail:** The relative error is below 6e-14 for `|im| <= 100` and below 3e-11 up to `|im| = 10000` in the tests. For example `zeta_complex(2.0_f64, 0.0)` is `(1.6449340668482264, 0.0)`.

**How it fits:** [hurwitz_zeta_complex](#hurwitz_zeta_complex) is the general case; [hardy_z](#hardy_z) is `zeta` on the critical line as a real function.

**Uncertain form:** `zeta_complex_u` takes independent measured inputs and returns the plain value bit for bit with a first-order standard deviation. The real and imaginary results have marginal standard deviations and can be correlated; the Dirichlet character is exact. See [methods and validation](../methods/uncertain_rest.md#zeta_complex_u). **Limits that give a warning:** an input spread reaches outside `|re| <= 200` or `|im| <= 10000`, or reaches the pole at `s = 1`. **Corners and jumps:** no single finite slope at a pole; propagation is unavailable when the slope checks fail.

### hurwitz_zeta_complex

**In plain words:** Gives the Hurwitz zeta function `zeta(s, a)` for a complex `s` and a real `a > 0`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `s`, no unit, `0 <= re <= 200`, `|im| <= 10000`
- `a`: the shift, no unit, `0 < a <= 1000`

**Result:** The pair `(Re, Im)`, no unit.

**It fails when:** an input is not finite or outside the range (invalid input), or `s = 1` (no value).

**Method:** The Euler-Maclaurin sum with 14 correction terms.

**More detail:** The relative error is below 4e-12 in the tests. For example `hurwitz_zeta_complex(2.0_f64, 0.0, 0.5)` is `pi^2 / 2`.

**How it fits:** [dirichlet_l](#dirichlet_l) is a sum of these values.

**Uncertain form:** `hurwitz_zeta_complex_u` takes independent measured inputs and returns the plain value bit for bit with a first-order standard deviation. The real and imaginary results have marginal standard deviations and can be correlated; the Dirichlet character is exact. See [methods and validation](../methods/uncertain_rest.md#hurwitz_zeta_complex_u). **Limits that give a warning:** an input spread reaches outside `0 <= re <= 200`, `|im| <= 10000` or `0 < a <= 1000`, or reaches the pole at `s = 1`. **Corners and jumps:** no single finite slope at a pole; propagation is unavailable when the slope checks fail.

### riemann_siegel_theta

**In plain words:** Gives the phase `theta(t)` that turns `zeta(1/2 + i t)` into a real number.

**Inputs:**
- `t`: height on the critical line, no unit, `|t| <= 1000000`

**Result:** `theta(t)` in radians. It is odd in `t`.

**It fails when:** `t` is not finite or `|t| > 10^6` (invalid input).

**Method:** `Im ln Gamma(1/4 + i t/2) - (t/2) ln pi`; for `|t| >= 50` the asymptotic series.

**More detail:** The error is below 1e-15 times `max(1, |theta|)` in the tests.

**How it fits:** [hardy_z](#hardy_z) and [gram_point](#gram_point) use it.

**Uncertain form:** `riemann_siegel_theta_u`, with a central-difference slope (first order rule). **Limits that give a warning:** finite t; a value within 2 std_dev of a limit gives a near_limit warning. **Corners and jumps:** none.

### hardy_z

**In plain words:** Gives the real function `Z(t) = exp(i theta(t)) zeta(1/2 + i t)`, which is zero where zeta has a zero on the critical line.

**Inputs:**
- `t`: height on the critical line, no unit, `|t| <= 1000000`

**Result:** `Z(t)`, no unit. It is real and even.

**It fails when:** `t` is not finite or `|t| > 10^6` (invalid input).

**Method:** The Euler-Maclaurin sum below `t = 10000`; the Riemann-Siegel sum with three correction terms from there on.

**More detail:** The absolute error is below 3e-13 for `t <= 1000`, below 3e-10 at `t = 10000` and below 6e-10 up to `t = 10^6`. In `f64` the phase `t ln n` has an absolute error of about `1e-16 t ln n`; at `t = 10^6` about 7 of its 16 digits are lost.

**How it fits:** [zeta_zero](#zeta_zero) finds the zeros of this function.

**Uncertain form:** `hardy_z_u`, with a central-difference slope (first order rule). **Limits that give a warning:** finite t within the measured range; a value within 2 std_dev of a limit gives a near_limit warning. **Corners and jumps:** none.

### gram_point

**In plain words:** Gives the Gram point `g_n`, where `theta(t) = n pi`.

**Inputs:**
- `n`: the index, no unit, `-1 <= n <= 10001`

**Result:** The height `g_n`, no unit. `g_0` is 17.8456.

**It fails when:** `n` is outside the range (invalid input).

**Method:** A safeguarded Newton iteration on `theta`.

**More detail:** The values agree with mpmath to 1e-8 or better in the tests.

**How it fits:** [zeta_zero](#zeta_zero) brackets the zeros by Gram points.

**Uncertain form:** none. This function takes plain numbers only. Reason: `n` is an integer.

### zeta_zero

**In plain words:** Gives the height `t` of the `n`-th zero of zeta on the line `Re s = 1/2`.

**Inputs:**
- `n`: the number of the zero, no unit, `1 <= n <= 10000`

**Result:** The height `t` of the zero `1/2 + i t`. `zeta_zero(1)` is 14.134725141734694.

**It fails when:** `n` is 0 or above 10000 (invalid input), or the count of sign changes of `Z` in the Gram block does not agree with `n` (no convergence). It never returns a wrong index.

**Method:** The zero is bracketed by good Gram points; a block with fewer sign changes than expected is scanned again with smaller steps; the zero is refined on `Z`.

**More detail:** The 200 zeros of the tests, among them the zeros near `n = 127` where the law of Gram fails, agree with mpmath to 1e-7.

**How it fits:** It uses [hardy_z](#hardy_z) and [gram_point](#gram_point).

**Uncertain form:** none. This function takes plain numbers only. Reason: `n` is an integer.

### stieltjes_gamma

**In plain words:** Gives the Stieltjes constant `gamma_k`, a coefficient of the series of zeta at its pole `s = 1`.

**Inputs:**
- `k`: the index, no unit, `0 <= k <= 20`

**Result:** `gamma_k`, no unit. `gamma_0` is 0.5772156649015329.

**It fails when:** `k > 20` (invalid input).

**Method:** A table that the generator in `tools/oracle` makes with mpmath.

**More detail:** Each value is the nearest `f64`.

**How it fits:** It describes the behaviour of [zeta_complex](#zeta_complex) near `s = 1`.

**Uncertain form:** none. This function takes plain numbers only. Reason: `k` is an integer.

### dirichlet_l

**In plain words:** Gives the Dirichlet L-function `L(s, chi)` of a character `chi` for a complex `s`.

**Inputs:**
- `re`, `im`: the real and imaginary part of `s`, no unit, `0 <= re <= 100`, `|im| <= 1000`
- `chi`: a `DirichletCharacter::new(q, n)` with the label of Conrey, `1 <= q <= 1000`, `gcd(n, q) = 1`

**Result:** The pair `(Re L, Im L)`, no unit. `L(2, chi_4)` is Catalan's constant 0.915965594177219; `L(1, chi_4)` is `pi/4`.

**It fails when:** an input is not finite or outside the range (invalid input), or `s = 1` for the principal character (no value, the pole).

**Method:** `q^-s Sum chi(a) zeta(s, a/q)`; at `s = 1` for a character that is not principal `-(1/q) Sum chi(a) digamma(a/q)`. The character has the methods `value`, `is_principal`, `is_even`, `order` and `conductor`.

**More detail:** The relative error is below 1e-9 in the tests. The functional equation for `re < 0` is not implemented.

**How it fits:** It sums [hurwitz_zeta_complex](#hurwitz_zeta_complex).

**Uncertain form:** `dirichlet_l_u` takes independent measured inputs and returns the plain value bit for bit with a first-order standard deviation. The real and imaginary results have marginal standard deviations and can be correlated; the Dirichlet character is exact. See [methods and validation](../methods/uncertain_rest.md#dirichlet_l_u). **Limits that give a warning:** an input spread reaches outside `0 <= re <= 100` or `|im| <= 1000`, or reaches the pole at `s = 1` for a principal character. **Corners and jumps:** no single finite slope at a pole; propagation is unavailable when the slope checks fail.

**When not to use this:** Use another tool for more than 15 digits, for zeros at great height and for formal proofs: PARI/GP, mpmath, FLINT or SageMath.


## Bulk table functions without a longer section

These functions of the bulk table have a short section here: a plain-words line, the inputs and the sources. Their long description is in the Rust docs of the function.

#### binomial

**In plain words:** Gives the binomial coefficient: the number of ways to choose `k` items from `n`, for real `n` and `k`.

**Inputs:** `n`, `k`. The value and the failures are those of the plain function `binomial`.

**Sources:** `spec/binomial.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


#### ln_binomial

**In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store.

**Inputs:** `n`, `k`. The value and the failures are those of the plain function `ln_binomial`.

**Sources:** `spec/binomial.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


#### ln_pochhammer

**In plain words:** Gives the natural logarithm of the rising product `x (x+1) ... (x+n-1)`. Use it when the product is too big to store.

**Inputs:** `x`, `n`. The value and the failures are those of the plain function `ln_pochhammer`.

**Sources:** `spec/binomial.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


#### expint_e1

**In plain words:** Gives the exponential integral E1 of `x`, the integral from `x` to infinity of exp(-t)/t.

**Inputs:** `x`. The value and the failures are those of the plain function `expint_e1`.

**Sources:** `spec/expint.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


#### student_t_cdf

**In plain words:** Gives the chance that a Student t variable with `df` degrees of freedom is at or below `t`.

**Inputs:** `df`, `t`. The value and the failures are those of the plain function `student_t_cdf`.

**Sources:** `spec/beta_distributions.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


#### normal_quantile

**In plain words:** Gives the value `x` where the normal distribution has the lower chance `p`. It is the inverse of `normal_cdf`.

**Inputs:** `p`. The value and the failures are those of the plain function `normal_quantile`.

**Sources:** `spec/normal_quantile.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


#### normal_quantile_upper

**In plain words:** Gives the value `x` where the normal distribution has the upper chance `q`. Use it for a small upper tail.

**Inputs:** `q`. The value and the failures are those of the plain function `normal_quantile_upper`.

**Sources:** `spec/normal_quantile.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


#### ln_normal_quantile

**In plain words:** Gives the value `x` where the logarithm of the normal lower chance is `ln_p`. Use it when the chance is too small to store.

**Inputs:** `ln_p`. The value and the failures are those of the plain function `ln_normal_quantile`.

**Sources:** `spec/normal_quantile.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


#### erfi

**In plain words:** Gives the imaginary error function: erf of an imaginary argument, divided by i.

**Inputs:** `x`. The value and the failures are those of the plain function `erfi`.

**Sources:** `spec/erfi_normal.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


#### ln_erfc

**In plain words:** Gives the natural logarithm of erfc(x) without underflow in the tail.

**Inputs:** `x`. The value and the failures are those of the plain function `ln_erfc`.

**Sources:** `spec/erfi_normal.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


#### normal_cdf

**In plain words:** Gives the chance that a standard normal variable is at or below `x`.

**Inputs:** `x`. The value and the failures are those of the plain function `normal_cdf`.

**Sources:** `spec/erfi_normal.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).


#### ln_normal_cdf

**In plain words:** Gives the natural logarithm of the standard normal chance at or below `x`. It does not underflow in the tail.

**Inputs:** `x`. The value and the failures are those of the plain function `ln_normal_cdf`.

**Sources:** `spec/erfi_normal.yaml`: the spec has no citation that was read, so the function is on `docs/missing-citations.txt`. A bulk call (`call_batch`, `call_array`, `rm_call_array`, `ricemath.special.call_array`, `CallArray`, `callArray`, `Special.callArray`, `SpecialFunctions.CallArray`, `rm_call_array` in Fortran) uses this plain function for each row, so its sources are these. See [bulk data](../guide/bulk-data.md).



## Statistics of a bulk call (Rust)

#### call_batch_stats

**In plain words:** Calls one table function for a whole column of real numbers, like `call_batch`, and gives statistics of the results in the same pass: a summary (count, failed rows, mean, standard deviation, smallest and largest with their row), rows below and above limits, a histogram and a summary for each group. The result column can be left out, and then nothing is allocated. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out. A percentile from a histogram is a range between two bin edges.

**Inputs:** the function id, the input columns, the number of rows, the number of the first row, an optional result column, an optional status column and the `BulkStatistics` to fill. The values are those of the plain function of the table.

**Sources:** `spec/bulk.yaml`: Welford (1962), Technometrics 4(3), 419-420, doi:10.1080/00401706.1962.10490022, for the running mean and variance; Chan, Golub and LeVeque (1983), The American Statistician 37(3), 242-247, doi:10.1080/00031305.1983.10483115, for the merge of two summaries. Neither text was read for this row (`locator: "missing"`, `read: none`). Each row uses the plain function, so its sources are those of that function. See [bulk data](../guide/bulk-data.md).

#### call_batch_stats_f32

**In plain words:** The `f32` form of `call_batch_stats`. The statistics are made from the `f32` results converted to `f64`.

**Inputs:** as `call_batch_stats`, with `f32` columns.

**Sources:** `spec/bulk.yaml`: the same as `call_batch_stats` (Welford 1962; Chan, Golub and LeVeque 1983). See [bulk data](../guide/bulk-data.md).

## Statistics of a bulk call (C)

#### rm_special_call_batch_stats

**In plain words:** The C form of `call_batch_stats`: a second function next to `rm_special_call_batch` with a first row number, an optional result column and a pointer to a structure `rm_special_bulk_stats` whose first field is its own size. NULL means no statistics. `rm_special_summary_init`, `rm_special_summary_values_get`, `rm_special_summary_merge` and `rm_special_bulk_stats_merge` set, read and join the statistics. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out. A percentile from a histogram is a range between two bin edges. A size that the library does not support returns code 1.

**Inputs:** as `call_batch_stats`, with C pointers; see [the C page](../c-api.md).

**Sources:** these C functions are bindings: their sources are the "Sources" line of `call_batch_stats` above (`spec/bulk.yaml`: Welford 1962; Chan, Golub and LeVeque 1983; `locator: "missing"`, `read: none`).

## Statistics of a bulk call (Python)

**In plain words:** The Python form of `call_batch_stats`: `call_array` and `call_batch` take the optional keyword parameters `summary`, `limits`, `histogram`, `groups`, `values`, `first_row` and `stats`, and then return a `BulkStatistics` with the fields `summary`, `limits`, `histogram` and `groups` and the method `merge`. The library calculates the statistics through `rm_special_call_batch_stats`, never in a Python loop. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out. A percentile from a histogram is a range between two bin edges. With no such parameter the return value is the same as before.

**Inputs:** as `call_batch_stats`; see [the Python page](../python.md#bulk-calls).

**Sources:** these Python functions are bindings: their sources are the "Sources" line of `call_batch_stats` above (`spec/bulk.yaml`: Welford 1962; Chan, Golub and LeVeque 1983; `locator: "missing"`, `read: none`).

## Statistics of a bulk call (R, MATLAB, Go, JavaScript, Java, C#, Fortran)

**In plain words:** The forms of `call_batch_stats` in the other languages. R: `rm_call_array(name, ..., stats = rm_bulk_stats(...))` and `rm_bulk_stats_merge`. MATLAB: `ricemath.special.call_array` with `ricemath.special.bulk_stats`, and `bulk_stats_merge`. C#: `SpecialFunctions.CallArray(name, columns, statistics)` with `BulkStatistics.Merge`. JavaScript (wasm): `callArray(name, ...columns, options)` and `mergeStats`. Fortran: `rm_call_array` with optional arguments and `rm_bulk_stats_merge`. Go and Java have no optional parameters, so they have a second function: Go `specialcgo.CallArrayStats` and Java `Special.callArrayStats`, each with a statistics object that has named fields and a merge function. The present bulk function does not change. The library calculates the statistics through `rm_special_call_batch_stats`, never in a loop of the language. Ada, Perl, COBOL and Excel list `call_array_stats` as missing.

**Inputs:** as `call_batch_stats`; see [bulk data](../guide/bulk-data.md).

**Sources:** these functions are bindings: their sources are the "Sources" line of `call_batch_stats` above (`spec/bulk.yaml`: Welford 1962; Chan, Golub and LeVeque 1983; `locator: "missing"`, `read: none`).

## Forms with standard deviations

These forms propagate independent measured inputs to a value and standard deviation.
See [the methods and validation](../methods/uncertain_rest.md).

- `airy_ai_u`: `ricemath_special::uncertain_rest::airy_ai_u`.
- `airy_aip_u`: `ricemath_special::uncertain_rest::airy_aip_u`.
- `airy_bi_u`: `ricemath_special::uncertain_rest::airy_bi_u`.
- `airy_bip_u`: `ricemath_special::uncertain_rest::airy_bip_u`.
- `airy_aie_u`: `ricemath_special::uncertain_rest::airy_aie_u`.
- `airy_aipe_u`: `ricemath_special::uncertain_rest::airy_aipe_u`.
- `airy_bie_u`: `ricemath_special::uncertain_rest::airy_bie_u`.
- `airy_bipe_u`: `ricemath_special::uncertain_rest::airy_bipe_u`.
- `airy_u`: `ricemath_special::airy::airy_u`.
- `airy_scaled_u`: `ricemath_special::airy::airy_scaled_u`.
- `bessel_jn_u`: `ricemath_special::uncertain_rest::bessel_jn_u`.
- `bessel_j0_u`: `ricemath_special::uncertain_rest::bessel_j0_u`.
- `bessel_j1_u`: `ricemath_special::uncertain_rest::bessel_j1_u`.
- `bessel_yn_u`: `ricemath_special::uncertain_rest::bessel_yn_u`.
- `bessel_y0_u`: `ricemath_special::uncertain_rest::bessel_y0_u`.
- `bessel_y1_u`: `ricemath_special::uncertain_rest::bessel_y1_u`.
- `bessel_in_u`: `ricemath_special::uncertain_rest::bessel_in_u`.
- `bessel_ine_u`: `ricemath_special::uncertain_rest::bessel_ine_u`.
- `bessel_i0_u`: `ricemath_special::uncertain_rest::bessel_i0_u`.
- `bessel_i1_u`: `ricemath_special::uncertain_rest::bessel_i1_u`.
- `bessel_i0e_u`: `ricemath_special::uncertain_rest::bessel_i0e_u`.
- `bessel_i1e_u`: `ricemath_special::uncertain_rest::bessel_i1e_u`.
- `bessel_kn_u`: `ricemath_special::uncertain_rest::bessel_kn_u`.
- `bessel_kne_u`: `ricemath_special::uncertain_rest::bessel_kne_u`.
- `bessel_k0_u`: `ricemath_special::uncertain_rest::bessel_k0_u`.
- `bessel_k1_u`: `ricemath_special::uncertain_rest::bessel_k1_u`.
- `bessel_k0e_u`: `ricemath_special::uncertain_rest::bessel_k0e_u`.
- `bessel_k1e_u`: `ricemath_special::uncertain_rest::bessel_k1e_u`.
- `spherical_bessel_j_u`: `ricemath_special::uncertain_rest::spherical_bessel_j_u`.
- `spherical_bessel_y_u`: `ricemath_special::uncertain_rest::spherical_bessel_y_u`.
- `bessel_ik_nu_u`: `ricemath_special::bessel_real::bessel_ik_nu_u`.
- `bessel_jy_nu_u`: `ricemath_special::bessel_real::bessel_jy_nu_u`.
- `chi2_cdf_u`: `ricemath_special::uncertain_rest::chi2_cdf_u`.
- `chi2_sf_u`: `ricemath_special::uncertain_rest::chi2_sf_u`.
- `chi_square_quantile_u`: `ricemath_special::uncertain_rest::chi_square_quantile_u`.
- `chi_square_quantile_upper_u`: `ricemath_special::uncertain_rest::chi_square_quantile_upper_u`.
- `gamma_dist_cdf_u`: `ricemath_special::uncertain_rest::gamma_dist_cdf_u`.
- `gamma_dist_sf_u`: `ricemath_special::uncertain_rest::gamma_dist_sf_u`.
- `gamma_dist_quantile_u`: `ricemath_special::uncertain_rest::gamma_dist_quantile_u`.
- `poisson_cdf_u`: `ricemath_special::uncertain_rest::poisson_cdf_u`.
- `poisson_sf_u`: `ricemath_special::uncertain_rest::poisson_sf_u`.
- `student_t_sf_u`: `ricemath_special::uncertain_rest::student_t_sf_u`.
- `student_t_ppf_u`: `ricemath_special::uncertain_rest::student_t_ppf_u`.
- `student_t_two_sided_quantile_u`: `ricemath_special::uncertain_rest::student_t_two_sided_quantile_u`.
- `f_quantile_u`: `ricemath_special::uncertain_rest::f_quantile_u`.
- `f_quantile_upper_u`: `ricemath_special::uncertain_rest::f_quantile_upper_u`.
- `binomial_sf_u`: `ricemath_special::uncertain_rest::binomial_sf_u`.
- `neg_binomial_cdf_u`: `ricemath_special::uncertain_rest::neg_binomial_cdf_u`.
- `voigt_profile_dx_u`: `ricemath_special::uncertain_rest::voigt_profile_dx_u`.
- `voigt_profile_dsigma_u`: `ricemath_special::uncertain_rest::voigt_profile_dsigma_u`.
- `voigt_profile_dgamma_u`: `ricemath_special::uncertain_rest::voigt_profile_dgamma_u`.
- `fresnel_f_u`: `ricemath_special::uncertain_rest::fresnel_f_u`.
- `fresnel_g_u`: `ricemath_special::uncertain_rest::fresnel_g_u`.
- `hyp2f1_u`: `ricemath_special::uncertain_rest::hyp2f1_u`.
- `hyp2f1_regularized_u`: `ricemath_special::uncertain_rest::hyp2f1_regularized_u`.
- `lambert_w0_branch_u`: `ricemath_special::uncertain_rest::lambert_w0_branch_u`.
- `lambert_wm1_branch_u`: `ricemath_special::uncertain_rest::lambert_wm1_branch_u`.
- `lambert_w0_prime_u`: `ricemath_special::uncertain_rest::lambert_w0_prime_u`.
- `lambert_wm1_prime_u`: `ricemath_special::uncertain_rest::lambert_wm1_prime_u`.
- `lambert_w0_prime_branch_u`: `ricemath_special::uncertain_rest::lambert_w0_prime_branch_u`.
- `lambert_wm1_prime_branch_u`: `ricemath_special::uncertain_rest::lambert_wm1_prime_branch_u`.
- `wright_omega_prime_u`: `ricemath_special::uncertain_rest::wright_omega_prime_u`.
- `fermi_dirac_minus_half_u`: `ricemath_special::uncertain_rest::fermi_dirac_minus_half_u`.
- `fermi_dirac_half_u`: `ricemath_special::uncertain_rest::fermi_dirac_half_u`.
- `fermi_dirac_three_halves_u`: `ricemath_special::uncertain_rest::fermi_dirac_three_halves_u`.
- `log1mexp_u`: `ricemath_special::uncertain_rest::log1mexp_u`.
- `logaddexp_u`: `ricemath_special::uncertain_rest::logaddexp_u`.
- `logsubexp_u`: `ricemath_special::uncertain_rest::logsubexp_u`.
- `log_expit_u`: `ricemath_special::uncertain_rest::log_expit_u`.
- `xlog1py_u`: `ricemath_special::uncertain_rest::xlog1py_u`.
- `entr_u`: `ricemath_special::uncertain_rest::entr_u`.
- `rel_entr_u`: `ricemath_special::uncertain_rest::rel_entr_u`.
- `sinc_pi_u`: `ricemath_special::uncertain_rest::sinc_pi_u`.
- `cosm1_u`: `ricemath_special::uncertain_rest::cosm1_u`.
- `powm1_u`: `ricemath_special::uncertain_rest::powm1_u`.
- `sqrt1pm1_u`: `ricemath_special::uncertain_rest::sqrt1pm1_u`.
- `log1pmx_u`: `ricemath_special::uncertain_rest::log1pmx_u`.
- `hypot3_u`: `ricemath_special::uncertain_rest::hypot3_u`.
- `sin_integral_si_u`: `ricemath_special::uncertain_rest::sin_integral_si_u`.
- `cos_integral_cin_u`: `ricemath_special::uncertain_rest::cos_integral_cin_u`.
- `trig_integral_f_u`: `ricemath_special::uncertain_rest::trig_integral_f_u`.
- `faddeeva_w_u`: `ricemath_special::faddeeva::faddeeva_w_u`.
- `erf_complex_u`: `ricemath_special::faddeeva::erf_complex_u`.
- `erfc_complex_u`: `ricemath_special::faddeeva::erfc_complex_u`.
- `erfi_complex_u`: `ricemath_special::faddeeva::erfi_complex_u`.
- `fresnel_u`: `ricemath_special::fresnel::fresnel_u`.
- `sin_cos_integral_u`: `ricemath_special::trig_integrals::sin_cos_integral_u`.
- `hyp1f1_regularized_u`: `ricemath_special::hyp1f1::hyp1f1_regularized_u`.
- `trig_integral_g_u`: `ricemath_special::uncertain_rest::trig_integral_g_u`.
- `zeta_complex_u`: `ricemath_special::zeta_complex::zeta_complex_u`.
- `hurwitz_zeta_complex_u`: `ricemath_special::zeta_complex::hurwitz_zeta_complex_u`.
- `dirichlet_l_u`: `ricemath_special::zeta_complex::dirichlet_l_u`.
- `logsumexp_u`: `ricemath_special::stable::logsumexp_u` (dimensionless).
- `logsumexp_weighted_u`: `ricemath_special::stable::logsumexp_weighted_u` (dimensionless).


## Ada: integer orders, integral and complex functions, and bulk calls

Ada now offers `Bessel_Jn`, `Bessel_Yn`, `Bessel_In`, `Bessel_Ine`, `Bessel_Kn`
and `Bessel_Kne` in `Ricemath_Special.Bessel`. The C-backed generic package
`Ricemath_Special.Extended` offers `Fermi_Dirac`, `Bose_Einstein`,
`Fermi_Dirac_Half`, `Fermi_Dirac_Minus_Half`, `Fermi_Dirac_Three_Halves`,
`Hyp1f1`, `Hyp1f1_Regularized`, `Faddeeva_W`, `Erf_Complex`, `Erfc_Complex`
and `Erfi_Complex`. Arguments and results have no unit. Errors are values.
The `Uncertain` measured overloads of `Fermi_Dirac` and `Bose_Einstein` cover
both `_u` and `_propagate`; the measured `Hyp1f1` covers `_u` without a gradient.
`Dirichlet_Character_Value` is named `Zeta_Complex.Value` after
`Make_Character`; character information comes from `Is_Principal`, `Is_Even`,
`Order` and `Conductor`.

`Ricemath_Special.Bulk` offers `Function_Count`, `Function_Arity`,
`Function_Name`, `Call_Batch`, `Call_Batch_Stats` and `Bulk_Stats_Merge`.
It uses caller-owned arrays and statistics storage over the C double ABI.
For signatures, linking, errors and replay tests, see the
[Ada package README](https://github.com/ricemath/ricemath-special/blob/main/ada/README.md).

The Excel XLL also offers `SPECIAL.BOSE_EINSTEIN(s,x)` and
`SPECIAL.BOSE_EINSTEIN_U(s,x,s_sd,x_sd)`. Its measured forms spill value, std_dev
and note, with independent inputs. Correlation matrices, gradient buffers, complex
pairs, character records and bulk-statistics records do not fit the supported
XLL call shapes; see [language coverage](../language-coverage.md).

## Excel XLL: Fermi, Fresnel, hypergeometric and Lambert calls

The XLL offers `SPECIAL.FERMI_DIRAC`, `SPECIAL.FERMI_DIRAC_HALF`,
`SPECIAL.FERMI_DIRAC_MINUS_HALF`, `SPECIAL.FERMI_DIRAC_THREE_HALVES`,
`SPECIAL.FRESNEL_C`, `SPECIAL.FRESNEL_S`, `SPECIAL.FRESNEL_F`, `SPECIAL.FRESNEL_G`,
`SPECIAL.HARDY_Z`, `SPECIAL.GRAM_POINT`, `SPECIAL.HYP1F1`,
`SPECIAL.HYP1F1_REGULARIZED`, `SPECIAL.HYP2F1`, `SPECIAL.HYP2F1_REGULARIZED`,
`SPECIAL.HYPERU`, `SPECIAL.LAMBERT_W0`, `SPECIAL.LAMBERT_WM1`,
`SPECIAL.LAMBERT_W0_BRANCH`, `SPECIAL.LAMBERT_WM1_BRANCH`,
`SPECIAL.LAMBERT_W0_PRIME`, `SPECIAL.LAMBERT_WM1_PRIME`,
`SPECIAL.LAMBERT_W0_PRIME_BRANCH` and `SPECIAL.LAMBERT_WM1_PRIME_BRANCH`.
The Fermi integral, Fresnel C and S, Kummer M, Tricomi U and both Lambert W
branches also have `_U` forms that spill value, standard deviation and note.
See [the XLL function list](../../excel-xll/README.md) for argument order and
[language coverage](../language-coverage.md) for paired, complex, registry and
correlation-buffer exclusions.

## Additional Perl bindings

The optional exports of `Math::RiceMath::Special` include `bessel_in`, `bessel_ine`,
`bessel_jn`, `bessel_kn`, `bessel_kne`, `bessel_yn`, `cos_integral`,
`cos_integral_cin`, `cosh_integral`, `expint_ei`, `expint_ei_scaled`, and `expint_ein`.
Each has an `_f32` form. The five integrals other than Cin also take measured
records, exposing the C `_u` and `_propagate` forms through the plain name.

`Math::RiceMath::Special::Complex` exports `erf_complex`, `erfc_complex`,
`erfi_complex`, `dirichlet_l`, `dirichlet_character_value`, and
`dirichlet_character_info`. Complex outputs are lists of real and imaginary
parts. Character info returns principal, even, order, conductor. Each complex
output function has an `_f32` form.

`Math::RiceMath::Special::Bulk` exports `call_batch`, `call_batch_stats`, and
`bulk_stats_merge`. Statistics, including limits, histogram bins and groups,
are calculated by C. See [the package README](../../perl/README.md),
the module POD, and `perl/t/13-language-gaps.t` for signatures and replay tests.

## Excel Office.js: complex zeta and Dirichlet calls

The add-in exposes `SPECIAL.HURWITZ_ZETA_COMPLEX(re, im, a)`,
`SPECIAL.HARDY_Z(t)`, `SPECIAL.GRAM_POINT(n)`,
`SPECIAL.DIRICHLET_CHARACTER_VALUE(q, n, m)`,
`SPECIAL.DIRICHLET_L(re, im, q, n)` and `SPECIAL.DIRICHLET_CHARACTER_INFO(q, n)`.
Complex results spill as one row containing real and imaginary parts. Character
information spills as order, conductor, even flag and principal flag, with flags
encoded as 0 or 1. The scalar Hardy and Gram calls return one number.
See [the Office.js function list](../../excel/README.md) for domains and errors,
and [language coverage](../language-coverage.md) for the mutable statistics-record exclusions.

The Office.js function list also includes `SPECIAL.BOSE_EINSTEIN`,
`SPECIAL.FERMI_DIRAC`, `SPECIAL.FERMI_DIRAC_HALF`, `SPECIAL.FERMI_DIRAC_MINUS_HALF`,
`SPECIAL.FERMI_DIRAC_THREE_HALVES`, `SPECIAL.HYP1F1`, `SPECIAL.HYP1F1_REGULARIZED`,
`SPECIAL.HYP2F1`, `SPECIAL.HYP2F1_REGULARIZED`, `SPECIAL.FADDEEVA_W`,
`SPECIAL.ERF_COMPLEX`, `SPECIAL.ERFC_COMPLEX` and `SPECIAL.ERFI_COMPLEX`.
The Bose and Fermi calls have `_U` and `_PROPAGATE` forms, and Kummer has `_U`.
`SPECIAL.FUNCTION_COUNT`, `SPECIAL.FUNCTION_ID`, `SPECIAL.FUNCTION_NAME` and
`SPECIAL.FUNCTION_ARITY` query the C bulk registry; `SPECIAL.CALL_BATCH` accepts
a worksheet range and spills value and status columns. See the Office.js README
for argument order, uncertainty rows, domains and errors.
