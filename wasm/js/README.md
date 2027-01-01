# @ricemath/special

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.
The library needs no other package. It allocates no memory and it works without the standard library.

This package gives these functions to JavaScript and TypeScript, for `f64` and `f32`. Every number comes from a packaged WebAssembly file (.wasm), which is built from the Rust crate `ricemath-special`. The JavaScript wrapper does no calculation. The package has type declarations for TypeScript.

## Install

```sh
npm install @ricemath/special
```

If the registry does not have this version, build it from the source; see the [source build steps](https://github.com/ricemath/ricemath-special/blob/main/docs/wasm.md).

The package `@ricemath/special` is on npm. Use Node 22 or later, or a current browser with WebAssembly. The package is an ES module only. It has no dependencies.

Import it with this line:

```js
import { load, SpecialError } from '@ricemath/special';
```

## Quick start

### Node: get a result

```js
import { load, SpecialError } from '@ricemath/special';

const special = await load();
console.log(special.f64.gamma(4.5)); // 11.63172839656745
console.log(special.f64.erf(0.5)); // 0.5204998778130465
console.log(special.f32.gamma(4.5).toPrecision(9)); // 11.6317282
```

### Node: show an error

```js
import { load, SpecialError } from '@ricemath/special';

const special = await load();
try {
  special.f64.gamma(-3);
} catch (error) {
  if (error instanceof SpecialError) console.log(error.kindName, error.code); // no_value 2
}
```

### Browser

`load()` with no argument finds `ricemath_special_wasm.wasm` next to `special.js`.
In Node, it reads the file with `node:fs`.
In a browser, it uses `fetch`.
A bundler can move the .wasm file.
Then give the bytes to `load(bytes)`.
Or give a compiled `WebAssembly.Module` to `load(module)`.

```js
import { load } from '@ricemath/special';

const response = await fetch('/assets/ricemath_special_wasm.wasm');
const special = await load(await response.arrayBuffer());
console.log(special.f64.gamma(4.5));
```

## Functions

Call each function as `special.f64.<name>(...)` for `f64` or `special.f32.<name>(...)` for `f32`. Every argument is a JavaScript `number`. Every result is a `number`. An `f32` result is an `f32` value widened to a `number`; the examples print it with `toPrecision(9)`. In each example, `special` comes from `await load()`. Each function also has the generic call `special.f64.call(name, args)`, with the snake_case name and an array of numbers. It returns a `Float64Array`. The package also exports `load`, `SpecialError`, `KIND` and `WASM_FILE`. `special.version` is the version of the core crate.

| Function | In plain words (short) |
|---|---|
| [`gamma`](#gamma) | Gives the gamma function. |
| [`lnGamma`](#lngamma) | Gives the natural logarithm of the absolute value of gamma. |
| [`gammaSign`](#gammasign) | Tells you if gamma is positive or negative at a point. |
| [`digamma`](#digamma) | Gives the rate of change of ln(gamma) at a point. |
| [`trigamma`](#trigamma) | Gives the rate of change of digamma at a point. |
| [`beta`](#beta) | Gives the beta function. |
| [`lnBeta`](#lnbeta) | Gives the natural logarithm of the beta function. |
| [`gammaRatio`](#gammaratio) | Gives gamma(a) divided by gamma(b) without storing the two big numbers. |
| [`pochhammer`](#pochhammer) | Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. |
| [`erf`](#erf) | Gives the error function. |
| [`erfc`](#erfc) | Gives 1 minus the error function. |
| [`erfcx`](#erfcx) | Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. |
| [`dawson`](#dawson) | Gives Dawson's integral. |
| [`erfInv`](#erfinv) | Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean. |
| [`erfcInv`](#erfcinv) | Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy. |
| [`gammaP`](#gammap) | Gives the chance that a gamma-distributed random value is at most `x`. |
| [`gammaQ`](#gammaq) | Gives the chance that a gamma-distributed random value is more than `x`. |
| [`gammaPInv`](#gammapinv) | Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance. |
| [`gammaQInv`](#gammaqinv) | Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit. |
| [`betaInc`](#betainc) | Gives the chance that a beta-distributed random value is at most `x`. |
| [`betaIncInv`](#betaincinv) | Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance. |
| [`erfi`](#erfi) | Gives the imaginary error function, erfi(x) = -i erf(ix). |
| [`lnErfc`](#lnerfc) | Gives the natural logarithm of erfc(x). |
| [`normalCdf`](#normalcdf) | Gives the chance that a standard normal random value is at most `x`. |
| [`lnNormalCdf`](#lnnormalcdf) | Gives the natural logarithm of normal_cdf(x). |
| [`normalQuantile`](#normalquantile) | Gives the `x` for which normal_cdf(x) is `p`. |
| [`normalQuantileUpper`](#normalquantileupper) | Gives the `x` for which the upper tail of the standard normal curve is `q`. |
| [`lnNormalQuantile`](#lnnormalquantile) | Gives the `x` for which ln(normal_cdf(x)) is `ln_p`. |
| [`binomial`](#binomial) | Gives the binomial coefficient: the number of ways to choose `k` items from `n`. |
| [`lnBinomial`](#lnbinomial) | Gives the natural logarithm of the binomial coefficient. |
| [`lnPochhammer`](#lnpochhammer) | Gives the natural logarithm of pochhammer(x, n). |
| [`betaIncC`](#betaincc) | Gives 1 minus the regularized incomplete beta function, with full accuracy for small results. |
| [`studentTCdf`](#studenttcdf) | Gives the lower-tail chance of Student's t distribution with `df` degrees of freedom. |
| [`fCdf`](#fcdf) | Gives the lower-tail chance of the F distribution with `d1` and `d2` degrees of freedom. |
| [`fSf`](#fsf) | Gives the upper-tail chance of the F distribution with `d1` and `d2` degrees of freedom. |
| [`binomialCdf`](#binomialcdf) | Gives the chance of `k` successes or fewer in `n` tries, when each try succeeds with chance `p`. |
| [`expintEn`](#expinten) | Gives the exponential integral E_n(x), the integral of exp(-x t) / t^n for t from 1 to infinity. |
| [`expintE1`](#expinte1) | Gives the exponential integral E_1(x). |
| [`polygamma`](#polygamma) | Gives the n-th derivative of the digamma function. |
| [`hurwitzZeta`](#hurwitzzeta) | Gives the Hurwitz zeta function, the sum of (k + q)^-s for k from 0 up. |
| [`zeta`](#zeta) | Gives the Riemann zeta function. |
| [`zetac`](#zetac) | Gives zeta(s) - 1, with full accuracy when zeta(s) is close to 1. |
| [`dilog`](#dilog) | Gives the dilogarithm Li2(x), the sum of x^k / k^2 for k from 1 up. |
| [`dirichletEta`](#dirichleteta) | Gives the Dirichlet eta function, eta(s) = (1 - 2^(1-s)) zeta(s). |

### `gamma`

- **In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

- **Call:** `special.f64.gamma(x): number` and `special.f32.gamma(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | A real number | It must be finite (not NaN and not infinite). |

- **Result:** `number`, no unit. The value of gamma at `x`. It is negative for some negative `x`.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`. The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.gamma(4.5));
  console.log(special.f32.gamma(4.5).toPrecision(9));
  ```

  Output:

  ```text
  11.63172839656745
  11.6317282
  ```

- **Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### `lnGamma`

- **In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

- **Call:** `special.f64.lnGamma(x): number` and `special.f32.lnGamma(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | A real number | It must be finite. |

- **Result:** `number`, no unit. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.lnGamma(100));
  console.log(special.f32.lnGamma(100).toPrecision(9));
  ```

  Output:

  ```text
  359.1342053695754
  359.134216
  ```

- **Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### `gammaSign`

- **In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

- **Call:** `special.f64.gammaSign(x): number` and `special.f32.gammaSign(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | A real number | It must be finite. |

- **Result:** `number`, no unit. `1` if gamma(x) is positive, `-1` if it is negative.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.gammaSign(-2.5));
  console.log(special.f32.gammaSign(-2.5).toPrecision(9));
  ```

  Output:

  ```text
  -1
  -1.00000000
  ```

- **Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### `digamma`

- **In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

- **Call:** `special.f64.digamma(x): number` and `special.f32.digamma(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | A real number | It must be finite. |

- **Result:** `number`, no unit. The value of digamma at `x`.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.digamma(1));
  console.log(special.f32.digamma(1).toPrecision(9));
  ```

  Output:

  ```text
  -0.5772156649015323
  -0.577215910
  ```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `trigamma`

- **In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

- **Call:** `special.f64.trigamma(x): number` and `special.f32.trigamma(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | A real number | It must be finite. |

- **Result:** `number`, no unit. The value of trigamma at `x`. It is positive for `x > 0`.
- **Errors:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.trigamma(1));
  console.log(special.f32.trigamma(1).toPrecision(9));
  ```

  Output:

  ```text
  1.6449340668482264
  1.64493406
  ```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `beta`

- **In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

- **Call:** `special.f64.beta(a, b): number` and `special.f32.beta(a, b): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `number` | none | Shape | It must be finite and greater than 0. |
  | `b` | `number` | none | Shape | It must be finite and greater than 0. |

- **Result:** `number`, no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).
- **Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.beta(2.5, 3.5));
  console.log(special.f32.beta(2.5, 3.5).toPrecision(9));
  ```

  Output:

  ```text
  0.03681553890925539
  0.0368155353
  ```

- **Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### `lnBeta`

- **In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

- **Call:** `special.f64.lnBeta(a, b): number` and `special.f32.lnBeta(a, b): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `number` | none | Shape | It must be finite and greater than 0. |
  | `b` | `number` | none | Shape | It must be finite and greater than 0. |

- **Result:** `number`, no unit. The value of ln(beta(a, b)).
- **Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.lnBeta(2.5, 3.5));
  console.log(special.f32.lnBeta(2.5, 3.5).toPrecision(9));
  ```

  Output:

  ```text
  -3.301835269962053
  -3.30183530
  ```

- **Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### `gammaRatio`

- **In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

- **Call:** `special.f64.gammaRatio(a, b): number` and `special.f32.gammaRatio(a, b): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `number` | none | No unit. It must be finite and greater than 0. | It must be finite and greater than 0. |
  | `b` | `number` | none | No unit. It must be finite and greater than 0. | It must be finite and greater than 0. |

- **Result:** `number`, no unit. The value of gamma(a) / gamma(b).
- **Errors:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.gammaRatio(5, 3));
  console.log(special.f32.gammaRatio(5, 3).toPrecision(9));
  ```

  Output:

  ```text
  12
  12.0000000
  ```

- **Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### `pochhammer`

- **In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

- **Call:** `special.f64.pochhammer(x, n): number` and `special.f32.pochhammer(x, n): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | Start of the product | It must be finite and greater than 0. |
  | `n` | `number` | none | Count of factors | It must be finite and at least 0. |

- **Result:** `number`, no unit. The value of gamma(x + n) / gamma(x).
- **Errors:** `x` is not finite or not above 0 (invalid input). `n` is not finite or below 0 (invalid input). The result is larger than the biggest number of the type (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.pochhammer(3, 4));
  console.log(special.f32.pochhammer(3, 4).toPrecision(9));
  ```

  Output:

  ```text
  360.0000000000007
  360.000153
  ```

- **Method:** It uses the gamma ratio method.

### `erf`

- **In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

- **Call:** `special.f64.erf(x): number` and `special.f32.erf(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | A real number | It must be finite. |

- **Result:** `number`, no unit. A value from -1 to 1. It is 0 at `x = 0`.
- **Errors:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.erf(0.5));
  console.log(special.f32.erf(0.5).toPrecision(9));
  ```

  Output:

  ```text
  0.5204998778130465
  0.520499885
  ```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfc`

- **In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

- **Call:** `special.f64.erfc(x): number` and `special.f32.erfc(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | A real number | It must be finite. |

- **Result:** `number`, no unit. A value from 0 to 2.
- **Errors:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.erfc(2));
  console.log(special.f32.erfc(2).toPrecision(9));
  ```

  Output:

  ```text
  0.004677734981047263
  0.00467773573
  ```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfcx`

- **In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

- **Call:** `special.f64.erfcx(x): number` and `special.f32.erfcx(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | A real number | It must be finite. |

- **Result:** `number`, no unit. A positive value. It is 1 at `x = 0`.
- **Errors:** `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.erfcx(3));
  console.log(special.f32.erfcx(3).toPrecision(9));
  ```

  Output:

  ```text
  0.17900115118138998
  0.179001108
  ```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `dawson`

- **In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

- **Call:** `special.f64.dawson(x): number` and `special.f32.dawson(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | A real number | It must be finite. |

- **Result:** `number`, no unit. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.
- **Errors:** `x` is not finite (invalid input). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.dawson(1));
  console.log(special.f32.dawson(1).toPrecision(9));
  ```

  Output:

  ```text
  0.5380795069127683
  0.538079500
  ```

- **Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### `erfInv`

- **In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

- **Call:** `special.f64.erfInv(p): number` and `special.f32.erfInv(p): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | none | A value of the error function | It must be finite and from -1 to 1. |

- **Result:** `number`, no unit. The `x` with `erf(x) = p`.
- **Errors:** `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.erfInv(0.5));
  console.log(special.f32.erfInv(0.5).toPrecision(9));
  ```

  Output:

  ```text
  0.4769362762044699
  0.476936251
  ```

- **Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### `erfcInv`

- **In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

- **Call:** `special.f64.erfcInv(q): number` and `special.f32.erfcInv(q): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `number` | none | A value of the complementary error function | It must be finite and from 0 to 2. |

- **Result:** `number`, no unit. The `x` with `erfc(x) = q`.
- **Errors:** `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.erfcInv(0.5));
  console.log(special.f32.erfcInv(0.5).toPrecision(9));
  ```

  Output:

  ```text
  0.4769362762044699
  0.476936251
  ```

- **Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### `gammaP`

- **In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

- **Call:** `special.f64.gammaP(a, x): number` and `special.f32.gammaP(a, x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `number` | none | Shape | It must be finite and greater than 0. |
  | `x` | `number` | none | Upper limit | It must be finite and at least 0. |

- **Result:** `number`, no unit. A value from 0 to 1 (the regularized lower incomplete gamma function).
- **Errors:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.gammaP(2.5, 1.5));
  console.log(special.f32.gammaP(2.5, 1.5).toPrecision(9));
  ```

  Output:

  ```text
  0.30001416412137244
  0.300014108
  ```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gammaQ`

- **In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

- **Call:** `special.f64.gammaQ(a, x): number` and `special.f32.gammaQ(a, x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `number` | none | Shape | It must be finite and greater than 0. |
  | `x` | `number` | none | Lower limit | It must be finite and at least 0. |

- **Result:** `number`, no unit. A value from 0 to 1. It is `1 - gamma_p(a, x)`.
- **Errors:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.gammaQ(2.5, 1.5));
  console.log(special.f32.gammaQ(2.5, 1.5).toPrecision(9));
  ```

  Output:

  ```text
  0.6999858358786275
  0.699985862
  ```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gammaPInv`

- **In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

- **Call:** `special.f64.gammaPInv(a, p): number` and `special.f32.gammaPInv(a, p): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `number` | none | Shape | It must be finite and greater than 0. |
  | `p` | `number` | none | A chance | It must be finite and from 0 to 1. |

- **Result:** `number`, no unit. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.
- **Errors:** `a` or `p` is not valid (invalid input). `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge (no convergence). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.gammaPInv(2.5, 0.3));
  console.log(special.f32.gammaPInv(2.5, 0.3).toPrecision(9));
  ```

  Output:

  ```text
  1.4999540663799529
  1.49995410
  ```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gammaQInv`

- **In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

- **Call:** `special.f64.gammaQInv(a, q): number` and `special.f32.gammaQInv(a, q): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `number` | none | Shape | It must be finite and greater than 0. |
  | `q` | `number` | none | A chance | It must be finite and from 0 to 1. |

- **Result:** `number`, no unit. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.
- **Errors:** `a` or `q` is not valid (invalid input). `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge (no convergence). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.gammaQInv(2.5, 0.7));
  console.log(special.f32.gammaQInv(2.5, 0.7).toPrecision(9));
  ```

  Output:

  ```text
  1.4999540663799533
  1.49995410
  ```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `betaInc`

- **In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

- **Call:** `special.f64.betaInc(a, b, x): number` and `special.f32.betaInc(a, b, x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `number` | none | Shape | It must be finite and greater than 0. |
  | `b` | `number` | none | Shape | It must be finite and greater than 0. |
  | `x` | `number` | none | Upper limit | It must be finite and from 0 to 1. |

- **Result:** `number`, no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.
- **Errors:** `a`, `b` or `x` is not valid (invalid input). The continued fraction does not converge (no convergence). The result is not finite (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.betaInc(2.5, 3.5, 0.4));
  console.log(special.f32.betaInc(2.5, 3.5, 0.4).toPrecision(9));
  ```

  Output:

  ```text
  0.48690419152611697
  0.486904502
  ```

- **Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### `betaIncInv`

- **In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

- **Call:** `special.f64.betaIncInv(a, b, p): number` and `special.f32.betaIncInv(a, b, p): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `number` | none | Shape | It must be finite and greater than 0. |
  | `b` | `number` | none | Shape | It must be finite and greater than 0. |
  | `p` | `number` | none | A chance | It must be finite and from 0 to 1. Do not use percent. |

- **Result:** `number`, no unit. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.
- **Errors:** `a`, `b` or `p` is not valid (invalid input). The solver does not converge (no convergence). A step has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.betaIncInv(2.5, 3.5, 0.5));
  console.log(special.f32.betaIncInv(2.5, 3.5, 0.5).toPrecision(9));
  ```

  Output:

  ```text
  0.40684494089319395
  0.406844854
  ```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `erfi`

- **In plain words:** Gives the imaginary error function, erfi(x) = -i erf(ix).

- **Call:** `special.f64.erfi(x): number` and `special.f32.erfi(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | Argument of the function. | finite |

- **Result:** `number`, no unit. The value of erfi at `x`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.erfi(0.5));
  console.log(special.f32.erfi(0.5).toPrecision(9));
  ```

  Output:

  ```text
  0.614952094696511
  0.614952147
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `lnErfc`

- **In plain words:** Gives the natural logarithm of erfc(x). Use it when erfc(x) is too small to store.

- **Call:** `special.f64.lnErfc(x): number` and `special.f32.lnErfc(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | Argument of the function. | finite |

- **Result:** `number`, no unit. The value of ln(erfc(x)).
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.lnErfc(2));
  console.log(special.f32.lnErfc(2).toPrecision(9));
  ```

  Output:

  ```text
  -5.364941264616638
  -5.36494112
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `normalCdf`

- **In plain words:** Gives the chance that a standard normal random value is at most `x`.

- **Call:** `special.f64.normalCdf(x): number` and `special.f32.normalCdf(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | Argument of the function. | finite |

- **Result:** `number`, no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.normalCdf(1.96));
  console.log(special.f32.normalCdf(1.96).toPrecision(9));
  ```

  Output:

  ```text
  0.9750021048517796
  0.975002110
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `lnNormalCdf`

- **In plain words:** Gives the natural logarithm of normal_cdf(x). Use it for the far lower tail.

- **Call:** `special.f64.lnNormalCdf(x): number` and `special.f32.lnNormalCdf(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | Argument of the function. | finite |

- **Result:** `number`, no unit. The value of ln(normal_cdf(x)), at most 0.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.lnNormalCdf(-5));
  console.log(special.f32.lnNormalCdf(-5).toPrecision(9));
  ```

  Output:

  ```text
  -15.064998393988724
  -15.0649986
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `normalQuantile`

- **In plain words:** Gives the `x` for which normal_cdf(x) is `p`. It is the inverse of normal_cdf.

- **Call:** `special.f64.normalQuantile(p): number` and `special.f32.normalQuantile(p): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | none | Argument of the function. | finite, from 0 to 1; 0 and 1 give no value |

- **Result:** `number`, no unit. The value `x` with normal_cdf(x) = `p`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.normalQuantile(0.975));
  console.log(special.f32.normalQuantile(0.975).toPrecision(9));
  ```

  Output:

  ```text
  1.9599639845400538
  1.95996451
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `normalQuantileUpper`

- **In plain words:** Gives the `x` for which the upper tail of the standard normal curve is `q`.

- **Call:** `special.f64.normalQuantileUpper(q): number` and `special.f32.normalQuantileUpper(q): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `number` | none | Argument of the function. | finite, from 0 to 1; 0 and 1 give no value |

- **Result:** `number`, no unit. The value `x` with 1 - normal_cdf(x) = `q`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.normalQuantileUpper(0.025));
  console.log(special.f32.normalQuantileUpper(0.025).toPrecision(9));
  ```

  Output:

  ```text
  1.9599639845400547
  1.95996416
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `lnNormalQuantile`

- **In plain words:** Gives the `x` for which ln(normal_cdf(x)) is `ln_p`. Use it for chances too small to store.

- **Call:** `special.f64.lnNormalQuantile(ln_p): number` and `special.f32.lnNormalQuantile(ln_p): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ln_p` | `number` | none | Argument of the function. | finite and not above 0; 0 gives no value |

- **Result:** `number`, no unit. The value `x` with ln(normal_cdf(x)) = `ln_p`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.lnNormalQuantile(-1));
  console.log(special.f32.lnNormalQuantile(-1).toPrecision(9));
  ```

  Output:

  ```text
  -0.33747496376420244
  -0.337474883
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `binomial`

- **In plain words:** Gives the binomial coefficient: the number of ways to choose `k` items from `n`. It works for real `n` and `k`.

- **Call:** `special.f64.binomial(n, k): number` and `special.f32.binomial(n, k): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | Argument of the function. | finite, above -1 |
  | `k` | `number` | none | Argument of the function. | finite, above -1; n - k above -1 |

- **Result:** `number`, no unit. The value gamma(n + 1) / (gamma(k + 1) gamma(n - k + 1)).
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.binomial(10, 3));
  console.log(special.f32.binomial(10, 3).toPrecision(9));
  ```

  Output:

  ```text
  120
  120.000000
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `lnBinomial`

- **In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store.

- **Call:** `special.f64.lnBinomial(n, k): number` and `special.f32.lnBinomial(n, k): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | Argument of the function. | finite, above -1 |
  | `k` | `number` | none | Argument of the function. | finite, above -1; n - k above -1 |

- **Result:** `number`, no unit. The value of ln(binomial(n, k)).
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.lnBinomial(10, 3));
  console.log(special.f32.lnBinomial(10, 3).toPrecision(9));
  ```

  Output:

  ```text
  4.787491742782046
  4.78749180
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `lnPochhammer`

- **In plain words:** Gives the natural logarithm of pochhammer(x, n).

- **Call:** `special.f64.lnPochhammer(x, n): number` and `special.f32.lnPochhammer(x, n): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | Argument of the function. | finite, above 0 |
  | `n` | `number` | none | Argument of the function. | finite, at least 0 |

- **Result:** `number`, no unit. The value of ln(gamma(x + n) / gamma(x)).
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.lnPochhammer(3, 4));
  console.log(special.f32.lnPochhammer(3, 4).toPrecision(9));
  ```

  Output:

  ```text
  5.886104031450158
  5.88610506
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `betaIncC`

- **In plain words:** Gives 1 minus the regularized incomplete beta function, with full accuracy for small results.

- **Call:** `special.f64.betaIncC(a, b, x): number` and `special.f32.betaIncC(a, b, x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `number` | none | Argument of the function. | finite, above 0 |
  | `b` | `number` | none | Argument of the function. | finite, above 0 |
  | `x` | `number` | none | Argument of the function. | finite, from 0 to 1 |

- **Result:** `number`, no unit. A value from 0 to 1: 1 - beta_inc(a, b, x).
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.betaIncC(2.5, 3.5, 0.4));
  console.log(special.f32.betaIncC(2.5, 3.5, 0.4).toPrecision(9));
  ```

  Output:

  ```text
  0.513095808473883
  0.513095498
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `studentTCdf`

- **In plain words:** Gives the lower-tail chance of Student's t distribution with `df` degrees of freedom.

- **Call:** `special.f64.studentTCdf(df, t): number` and `special.f32.studentTCdf(df, t): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `df` | `number` | none | Argument of the function. | finite, above 0 |
  | `t` | `number` | none | Argument of the function. | finite |

- **Result:** `number`, no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.studentTCdf(5, 2));
  console.log(special.f32.studentTCdf(5, 2).toPrecision(9));
  ```

  Output:

  ```text
  0.9490302605850708
  0.949030221
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `fCdf`

- **In plain words:** Gives the lower-tail chance of the F distribution with `d1` and `d2` degrees of freedom.

- **Call:** `special.f64.fCdf(d1, d2, x): number` and `special.f32.fCdf(d1, d2, x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | `number` | none | Argument of the function. | finite, above 0 |
  | `d2` | `number` | none | Argument of the function. | finite, above 0 |
  | `x` | `number` | none | Argument of the function. | finite, at least 0 |

- **Result:** `number`, no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.fCdf(3, 5, 2));
  console.log(special.f32.fCdf(3, 5, 2).toPrecision(9));
  ```

  Output:

  ```text
  0.7673760819999214
  0.767376065
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `fSf`

- **In plain words:** Gives the upper-tail chance of the F distribution with `d1` and `d2` degrees of freedom.

- **Call:** `special.f64.fSf(d1, d2, x): number` and `special.f32.fSf(d1, d2, x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d1` | `number` | none | Argument of the function. | finite, above 0 |
  | `d2` | `number` | none | Argument of the function. | finite, above 0 |
  | `x` | `number` | none | Argument of the function. | finite, at least 0 |

- **Result:** `number`, no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.fSf(3, 5, 2));
  console.log(special.f32.fSf(3, 5, 2).toPrecision(9));
  ```

  Output:

  ```text
  0.23262391800007862
  0.232623905
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `binomialCdf`

- **In plain words:** Gives the chance of `k` successes or fewer in `n` tries, when each try succeeds with chance `p`. A `k` outside 0 to `n` is allowed.

- **Call:** `special.f64.binomialCdf(k, n, p): number` and `special.f32.binomialCdf(k, n, p): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | `number` | none | Argument of the function. | a whole number |
  | `n` | `number` | none | Argument of the function. | a whole number, at least 0 |
  | `p` | `number` | none | Argument of the function. | finite, from 0 to 1 |

- **Result:** `number`, no unit. A value from 0 to 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.binomialCdf(3, 10, 0.5));
  console.log(special.f32.binomialCdf(3, 10, 0.5).toPrecision(9));
  ```

  Output:

  ```text
  0.17187500000000056
  0.171875060
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `expintEn`

- **In plain words:** Gives the exponential integral E_n(x), the integral of exp(-x t) / t^n for t from 1 to infinity.

- **Call:** `special.f64.expintEn(n, x): number` and `special.f32.expintEn(n, x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | Argument of the function. | a whole number, at most 1000 |
  | `x` | `number` | none | Argument of the function. | finite, at least 0 |

- **Result:** `number`, no unit. The value of E_n(x). It is no value at `x = 0` for `n` of 0 or 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.expintEn(2, 1.5));
  console.log(special.f32.expintEn(2, 1.5).toPrecision(9));
  ```

  Output:

  ```text
  0.07310078653848107
  0.0731008202
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `expintE1`

- **In plain words:** Gives the exponential integral E_1(x).

- **Call:** `special.f64.expintE1(x): number` and `special.f32.expintE1(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | Argument of the function. | finite, at least 0 |

- **Result:** `number`, no unit. The value of E_1(x). It is no value at `x = 0`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.expintE1(1));
  console.log(special.f32.expintE1(1).toPrecision(9));
  ```

  Output:

  ```text
  0.2193839343955205
  0.219383955
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `polygamma`

- **In plain words:** Gives the n-th derivative of the digamma function. `n = 0` is digamma and `n = 1` is trigamma.

- **Call:** `special.f64.polygamma(n, x): number` and `special.f32.polygamma(n, x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | `number` | none | Argument of the function. | a whole number, at most 64 |
  | `x` | `number` | none | Argument of the function. | finite; above 0 when n is 2 or more |

- **Result:** `number`, no unit. The value of the n-th polygamma function at `x`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.polygamma(2, 1.5));
  console.log(special.f32.polygamma(2, 1.5).toPrecision(9));
  ```

  Output:

  ```text
  -0.82879664423432
  -0.828796804
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `hurwitzZeta`

- **In plain words:** Gives the Hurwitz zeta function, the sum of (k + q)^-s for k from 0 up.

- **Call:** `special.f64.hurwitzZeta(s, q): number` and `special.f32.hurwitzZeta(s, q): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `number` | none | Argument of the function. | finite, above 1 |
  | `q` | `number` | none | Argument of the function. | finite, above 0 |

- **Result:** `number`, no unit. The value of the sum.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.hurwitzZeta(2, 1.5));
  console.log(special.f32.hurwitzZeta(2, 1.5).toPrecision(9));
  ```

  Output:

  ```text
  0.9348022005446791
  0.934802234
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `zeta`

- **In plain words:** Gives the Riemann zeta function.

- **Call:** `special.f64.zeta(s): number` and `special.f32.zeta(s): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `number` | none | Argument of the function. | finite; 1 gives no value |

- **Result:** `number`, no unit. The value of zeta at `s`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.zeta(2));
  console.log(special.f32.zeta(2).toPrecision(9));
  ```

  Output:

  ```text
  1.6449340668482264
  1.64493406
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `zetac`

- **In plain words:** Gives zeta(s) - 1, with full accuracy when zeta(s) is close to 1.

- **Call:** `special.f64.zetac(s): number` and `special.f32.zetac(s): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `number` | none | Argument of the function. | finite; 1 gives no value |

- **Result:** `number`, no unit. The value of zeta(s) - 1.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.zetac(2));
  console.log(special.f32.zetac(2).toPrecision(9));
  ```

  Output:

  ```text
  0.6449340668482265
  0.644934118
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `dilog`

- **In plain words:** Gives the dilogarithm Li2(x), the sum of x^k / k^2 for k from 1 up.

- **Call:** `special.f64.dilog(x): number` and `special.f32.dilog(x): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `number` | none | Argument of the function. | finite, at most 1 |

- **Result:** `number`, no unit. The value of Li2(x).
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.dilog(0.5));
  console.log(special.f32.dilog(0.5).toPrecision(9));
  ```

  Output:

  ```text
  0.5822405264650125
  0.582240522
  ```

- **Method:** The library calculates the function as the Result line defines it.

### `dirichletEta`

- **In plain words:** Gives the Dirichlet eta function, eta(s) = (1 - 2^(1-s)) zeta(s).

- **Call:** `special.f64.dirichletEta(s): number` and `special.f32.dirichletEta(s): number`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `number` | none | Argument of the function. | finite |

- **Result:** `number`, no unit. The value of eta at `s`.
- **Errors:** An argument is outside its limits (invalid input), or the result has no finite value (no value). The call throws `SpecialError`. Correct the argument. The `code` of an argument error is `kind + 256 * (position + 1)`; the first argument has position 0.
- **Example:**

  ```js
  console.log(special.f64.dirichletEta(2));
  console.log(special.f32.dirichletEta(2).toPrecision(9));
  ```

  Output:

  ```text
  0.8224670334241132
  0.822467029
  ```

- **Method:** The library calculates the function as the Result line defines it.

## Bulk call

`callArray(name, ...columns)` of `m.f64` takes one `Float64Array` for each input and gives
`{ value: Float64Array, status: Int32Array }`. It makes one call across the wasm boundary for the whole
column; the loop is inside the module. A bad row has NaN and its code in `status` (0 value, 1 invalid
input, 2 no value, 3 no convergence). A column of length 1 is used for every row.

```js
const { value, status } = m.f64.callArray('gamma_p', Float64Array.of(2.5), Float64Array.of(0.5, 1, 2, 4));
```

## Measured inputs

A guide for all languages: [numbers with an uncertainty](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Every function above also accepts a measured input. A measured input is a record `{ value, stdDev }`, with
`stdDev` in the units of the input. Pass records in the same positions as plain numbers. A call with plain
numbers does not change: it has the same signature, errors, return type and result bits as before.

| Plain call | Measured call |
|---|---|
| `special.f64.erf(0.5)` | `special.f64.erf({ value: 0.5, stdDev: 0.01 })` |
| `special.f64.beta(2, 3)` | `special.f64.beta({ value: 2, stdDev: 0.1 }, 3)` |

A measured call returns `{ value, stdDev, gradient, warnings, unavailable }`. `value` has the bits of the plain
result. `gradient` holds the partial derivative for each argument, in argument order.

```js
const r = special.f64.erf({ value: 0.5, stdDev: 0.01 });
console.log(r.value, r.stdDev); // 0.5204998778130465 0.008787825789354447
```

Notice: the library treats each measured input as independent of the others. A plain input is exact.
For correlated inputs, use the gradient and combine it with your own covariance matrix: the standard
deviation is the square root of `g' C g`, where `g` is `gradient` and `C` is the covariance of the inputs.

```js
const { gradient } = special.f64.beta({ value: 2, stdDev: 1 }, { value: 3, stdDev: 1 });
const c = [[0.01, 0.005], [0.005, 0.04]]; // your covariance matrix
const variance = gradient.reduce((s, gi, i) => s + gi * gradient.reduce((t, gj, j) => t + c[i][j] * gj, 0), 0);
console.log(Math.sqrt(variance));
```

A record with a negative, infinite or NaN `stdDev` throws a `SpecialError` with `field` `std_dev`. An object that
a RiceMath Uncertain value made is rejected, because its correlations would be lost. When the nominal value plus
or minus two standard deviations leaves the range of an input, the result is complete and `warnings` holds
`{ kind: "near_limit", input }`; the wrapper also calls `console.warn`.

## Errors

A function that cannot give a result throws `SpecialError`. It is a subclass of `Error`.
The error has these fields: `code`, `kind`, `kindName`, `position`, `field` and `reason`.
- `code` is a number. It is `kind + 256 * (position + 1)` for a named argument, with a zero-based position. Without a named argument, it is the kind.
- `kind` is the number of the kind. `kindName` is its name. `KIND` lists them: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NO_CONVERGENCE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100.
- `position` is the zero-based position of the argument. `field` is its name. `reason` is a short text.

What each kind means, and what to correct:
- `INVALID_INPUT` (1): an argument is NaN, infinite or outside its limits. Change the argument.
- `NO_VALUE` (2): the function has no finite value there, for example at a pole or on overflow. Use another point, or a logarithm function.
- `NO_CONVERGENCE` (3): an iteration stopped before it converged. This is rare. Change the argument a little.
- `BAD_CALL` (100): an unknown function name or a wrong argument count in `call(name, args)`. Correct the call.

A Rust panic traps as a `WebAssembly.RuntimeError`, not as a `SpecialError`.

## Number types

The plain functions take JavaScript numbers and return numbers. For example,
`special.f64.gamma(5)` returns `24`. Values are dimensionless and must be finite.
The existing `special.f32` namespace keeps its single precision calculations.

Each available `nameF32` form rounds real inputs with `Math.fround` and returns
single precision values widened to JavaScript numbers. For example,
`special.f64.gammaF32(5)` returns `24`.

Use `nameI64` for signed 64-bit `bigint` inputs: `special.f64.gammaI64(5n)`
returns `24`. Use `nameRatio` for a mix of bigints and ratios with bigint parts:
`special.f64.betaRatio(2n, { num: 3n, den: 1n })` returns `0.08333333333333333`.
Whole order parameters keep their existing `number` type. An out-of-range bigint,
a zero denominator, or an integer that cannot convert to double without rounding
throws `SpecialError`; in particular, `9007199254740993n` is refused.
Ratios are normalized by the C boundary before this check.
The current index has rounded ratio results, all returned as numbers (or the
plain function's list of numbers); an exact result would use `{ num, den }`.
The plain `gammaRatio(a, b)` remains the gamma quotient; the ratio form of
`gamma` is `gammaAsRatio`.

List inputs keep their existing single precision path; exact-input forms would
need temporary conversion storage. Forms marked `-` in the shared index do not
exist here. The other omissions are:

<!-- BEGIN generated number form exceptions -->
| Function | Omitted forms | Reason |
| --- | --- | --- |
| `logsumexp` | Ratio, I64 | The present binding cannot convert input lists to exact inputs without temporary storage. |
| `logsumexp_weighted` | Ratio, I64 | The present binding cannot convert input lists to exact inputs without temporary storage. |
<!-- END generated number form exceptions -->

## Accuracy

The library was compared with mpmath, a Python package that calculates with 60 or more digits. The 21 first functions were checked on 7,196 test rows, for `f64` and `f32`.
The error of a row is measured in units of `eps * scale`. `eps` is the smallest relative step of the type. `scale` includes how much the function changes with its input.
The largest error for `f64` is 6.3 units (`beta`). The largest error for `f32` is 18.4 units (`beta_inc_inv`).
These results are for the tested points. They do not promise the same error over the whole domain.
The 23 added functions have their own tests, but this page gives no largest error for them.
The module gives the same bits as the native Rust build, for both `f64` and `f32`.

## Release notes

Newest first. [The full CHANGELOG.md](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.d/_frame.md) has all notes.

- This page has a section for each function.
- The package `@ricemath/special` has the WebAssembly module and JavaScript wrapper. Each function works in `f64` and `f32`, and the results match the Rust results bit for bit.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-special/issues).

## Technical notes

The module interface and the tests are in [docs/wasm.md](https://github.com/ricemath/ricemath-special/blob/main/docs/wasm.md).
The repository test replays every fixture row against native Rust and compares the bits.
The test `wasm/tests/readme.mjs` runs each example of this page and compares its output with the text block after it.
The wrapper in `wasm/js/special.js` copies arguments into the module memory and reads the result back; it adds no calculation.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
