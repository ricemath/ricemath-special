# @ricemath/special, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb)

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.


## Install

```sh
npm install @ricemath/special
```

Use Node 22 or later. The package is an ES module only. It has no dependencies.
The browser must support WebAssembly and ES modules. Serve the files over HTTP or HTTPS.
Type declarations are included. JavaScript and TypeScript use the same import:
`import { load, SpecialError } from '@ricemath/special';`.

## Quick start

Node: save this program as `example.mjs` and run `node example.mjs`.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.gamma(4.5));
console.log(special.f64.erf(0.5));
console.log(special.f32.gamma(4.5).toPrecision(9));
```

```text
11.63172839656745
0.5204998778130465
11.6317282
```

This complete program shows a pole error:

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
try {
  special.f64.gamma(-3);
} catch (error) {
  if (!(error instanceof SpecialError)) throw error;
  console.log(error.kindName, error.code);
}
```

```text
no_value 2
```

Browser: a bundler must resolve the package import. Copy the packaged `.wasm` file to
`/assets/ricemath_special_wasm.wasm`. Run this as a module script.

```js
import { load, SpecialError } from '@ricemath/special';
const response = await fetch('/assets/ricemath_special_wasm.wasm');
const special = await load(await response.arrayBuffer());
console.log(special.f64.gamma(4.5));
```

```text
11.63172839656745
```

With no argument, `load()` finds the `.wasm` file next to `special.js`.
Node reads that file. A browser fetches it. A bundler can move the file; then pass its bytes to `load`.

## Functions

Both `special.f64` and `special.f32` have all the mathematical functions below.
All their numeric inputs and outputs have no unit. Divide measured inputs by their scale first.
A chance is a fraction from 0 to 1, not a percent.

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

| Function | Meaning |
|---|---|
| [gamma](#gamma) | The value of gamma at `x`. It is negative for some negative `x`. |
| [lnGamma](#lngamma) | The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign. |
| [gammaSign](#gammasign) | `1` if gamma(x) is positive, `-1` if it is negative. |
| [digamma](#digamma) | The value of digamma at `x`. |
| [trigamma](#trigamma) | The value of trigamma at `x`. It is positive for `x > 0`. |
| [beta](#beta) | The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b). |
| [lnBeta](#lnbeta) | The value of ln(beta(a, b)). |
| [gammaRatio](#gammaratio) | The value of gamma(a) / gamma(b). |
| [pochhammer](#pochhammer) | The value of gamma(x + n) / gamma(x). |
| [erf](#erf) | A value from -1 to 1. It is 0 at `x = 0`. |
| [erfc](#erfc) | A value from 0 to 2. |
| [erfcx](#erfcx) | A positive value. It is 1 at `x = 0`. |
| [dawson](#dawson) | The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`. |
| [erfInv](#erfinv) | The `x` with `erf(x) = p`. |
| [erfcInv](#erfcinv) | The `x` with `erfc(x) = q`. |
| [gammaP](#gammap) | A value from 0 to 1 (the regularized lower incomplete gamma function). |
| [gammaQ](#gammaq) | A value from 0 to 1. It is `1 - gamma_p(a, x)`. |
| [gammaPInv](#gammapinv) | The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0. |
| [gammaQInv](#gammaqinv) | The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1. |
| [betaInc](#betainc) | A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`. |
| [betaIncInv](#betaincinv) | The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`. |
| [erfi](#erfi) | The value of 2 exp(x²) dawson(x) / sqrt(pi). |
| [lnErfc](#lnerfc) | The natural logarithm of erfc(x). |
| [normalCdf](#normalcdf) | A chance from 0 to 1. |
| [lnNormalCdf](#lnnormalcdf) | The natural logarithm of the lower normal tail. |
| [normalQuantile](#normalquantile) | The x with normal_cdf(x) = p. |
| [normalQuantileUpper](#normalquantileupper) | The x with 1 - normal_cdf(x) = q. |
| [lnNormalQuantile](#lnnormalquantile) | The x with ln_normal_cdf(x) = ln_p. |
| [binomial](#binomial) | The value of gamma(n + 1) / (gamma(k + 1) gamma(n - k + 1)). |
| [lnBinomial](#lnbinomial) | The natural logarithm of the binomial coefficient. |
| [lnPochhammer](#lnpochhammer) | The natural logarithm of gamma(x + n) / gamma(x). |
| [betaIncC](#betaincc) | A chance from 0 to 1; the complement of beta_inc(a, b, x). |
| [studentTCdf](#studenttcdf) | A chance from 0 to 1. |
| [fCdf](#fcdf) | A chance from 0 to 1. |
| [fSf](#fsf) | A chance from 0 to 1. |
| [binomialCdf](#binomialcdf) | A chance from 0 to 1; zero below k = 0 and one at or above k = n. |
| [expintEn](#expinten) | The integral from 1 to infinity of exp(-x t) / t^n. |
| [expintE1](#expinte1) | The integral from x to infinity of exp(-t) / t. |
| [polygamma](#polygamma) | The order n derivative of digamma at x. |
| [hurwitzZeta](#hurwitzzeta) | The sum of (q + k)^(-s) for whole k from 0 to infinity. |
| [zeta](#zeta) | The real Riemann zeta value at s. |
| [zetac](#zetac) | The value of zeta(s) - 1. |
| [dilog](#dilog) | The real value of Li_2(x). |
| [dirichletEta](#dirichleteta) | The value of (1 - 2^(1-s)) zeta(s), with ln(2) at s = 1. |
| [load](#load) | Load a separate module instance |
| [call](#call) | Call a function by its snake_case name |

### gamma

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

**Call:** `special.f64.gamma(x): number`. Use `special.f32.gamma(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | a real number | finite (not NaN and not infinite) |

**Result:** `number`, no unit. The value of gamma at `x`. It is negative for some negative `x`. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for double precision this starts at about `x = 171.62`. Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.gamma(4.5));
console.log(special.f32.gamma(4.5).toPrecision(9));
```

```text
11.63172839656745
11.6317282
```

**Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### lnGamma

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

**Call:** `special.f64.lnGamma(x): number`. Use `special.f32.lnGamma(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | a real number | finite |

**Result:** `number`, no unit. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.lnGamma(100));
console.log(special.f32.lnGamma(100).toPrecision(9));
```

```text
359.1342053695754
359.134216
```

**Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### gammaSign

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

**Call:** `special.f64.gammaSign(x): number`. Use `special.f32.gammaSign(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | a real number | finite |

**Result:** `number`, no unit. `1` if gamma(x) is positive, `-1` if it is negative. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.gammaSign(-0.5));
console.log(special.f32.gammaSign(-0.5).toPrecision(9));
```

```text
-1
-1.00000000
```

**Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### digamma

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

**Call:** `special.f64.digamma(x): number`. Use `special.f32.digamma(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | a real number | finite |

**Result:** `number`, no unit. The value of digamma at `x`. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.digamma(2.5));
console.log(special.f32.digamma(2.5).toPrecision(9));
```

```text
0.7031566406452434
0.703156829
```

**Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### trigamma

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

**Call:** `special.f64.trigamma(x): number`. Use `special.f32.trigamma(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | a real number | finite |

**Result:** `number`, no unit. The value of trigamma at `x`. It is positive for `x > 0`. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.trigamma(2.5));
console.log(special.f32.trigamma(2.5).toPrecision(9));
```

```text
0.49035775610023485
0.490357786
```

**Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### beta

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

**Call:** `special.f64.beta(a, b): number`. Use `special.f32.beta(a, b)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | none | shape | finite and greater than 0 |
| `b` | `number` | none | shape | finite and greater than 0 |

**Result:** `number`, no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b). Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.beta(2.5, 3.5));
console.log(special.f32.beta(2.5, 3.5).toPrecision(9));
```

```text
0.03681553890925539
0.0368155353
```

**Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### lnBeta

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

**Call:** `special.f64.lnBeta(a, b): number`. Use `special.f32.lnBeta(a, b)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | none | shape | finite and greater than 0 |
| `b` | `number` | none | shape | finite and greater than 0 |

**Result:** `number`, no unit. The value of ln(beta(a, b)). Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.lnBeta(2.5, 3.5));
console.log(special.f32.lnBeta(2.5, 3.5).toPrecision(9));
```

```text
-3.301835269962053
-3.30183530
```

**Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### gammaRatio

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

**Call:** `special.f64.gammaRatio(a, b): number`. Use `special.f32.gammaRatio(a, b)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | none | real input | finite and greater than 0 |
| `b` | `number` | none | real input | finite and greater than 0 |

**Result:** `number`, no unit. The value of gamma(a) / gamma(b). Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.gammaRatio(101, 100));
console.log(special.f32.gammaRatio(101, 100).toPrecision(9));
```

```text
99.99999999999999
99.9999542
```

**Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### pochhammer

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

**Call:** `special.f64.pochhammer(x, n): number`. Use `special.f32.pochhammer(x, n)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | start of the product | finite and greater than 0 |
| `n` | `number` | none | count of factors | finite and at least 0 |

**Result:** `number`, no unit. The value of gamma(x + n) / gamma(x). Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `x` is not finite or not above 0 (invalid input). `n` is not finite or below 0 (invalid input). The result is larger than the biggest number of the type (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.pochhammer(2.5, 3));
console.log(special.f32.pochhammer(2.5, 3).toPrecision(9));
```

```text
39.37499999999998
39.3750267
```

**Method:** It uses the gamma ratio method.

### erf

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

**Call:** `special.f64.erf(x): number`. Use `special.f32.erf(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | a real number | finite |

**Result:** `number`, no unit. A value from -1 to 1. It is 0 at `x = 0`. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.erf(0.5));
console.log(special.f32.erf(0.5).toPrecision(9));
```

```text
0.5204998778130465
0.520499885
```

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### erfc

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

**Call:** `special.f64.erfc(x): number`. Use `special.f32.erfc(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | a real number | finite |

**Result:** `number`, no unit. A value from 0 to 2. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare. Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.erfc(0.5));
console.log(special.f32.erfc(0.5).toPrecision(9));
```

```text
0.4795001221869535
0.479500115
```

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### erfcx

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

**Call:** `special.f64.erfcx(x): number`. Use `special.f32.erfcx(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | a real number | finite |

**Result:** `number`, no unit. A positive value. It is 1 at `x = 0`. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.erfcx(8));
console.log(special.f32.erfcx(8).toPrecision(9));
```

```text
0.06998516620088095
0.0699851736
```

**Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### dawson

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

**Call:** `special.f64.dawson(x): number`. Use `special.f32.dawson(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | a real number | finite |

**Result:** `number`, no unit. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `x` is not finite (invalid input). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.dawson(0.5));
console.log(special.f32.dawson(0.5).toPrecision(9));
```

```text
0.4244363835020223
0.424436420
```

**Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### erfInv

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

**Call:** `special.f64.erfInv(p): number`. Use `special.f32.erfInv(p)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | none | a value of the error function | finite and from -1 to 1 |

**Result:** `number`, no unit. The `x` with `erf(x) = p`. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.erfInv(0.9));
console.log(special.f32.erfInv(0.9).toPrecision(9));
```

```text
1.1630871536766736
1.16308689
```

**Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### erfcInv

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

**Call:** `special.f64.erfcInv(q): number`. Use `special.f32.erfcInv(q)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `number` | none | a value of the complementary error function | finite and from 0 to 2 |

**Result:** `number`, no unit. The `x` with `erfc(x) = q`. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.erfcInv(0.05));
console.log(special.f32.erfcInv(0.05).toPrecision(9));
```

```text
1.3859038243496782
1.38590395
```

**Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### gammaP

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

**Call:** `special.f64.gammaP(a, x): number`. Use `special.f32.gammaP(a, x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | none | shape | finite and greater than 0 |
| `x` | `number` | none | upper limit | finite and at least 0; negative zero is invalid |

**Result:** `number`, no unit. A value from 0 to 1 (the regularized lower incomplete gamma function). Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.gammaP(2.5, 1.5));
console.log(special.f32.gammaP(2.5, 1.5).toPrecision(9));
```

```text
0.30001416412137244
0.300014108
```

**Method:** A power series for small `x` and a continued fraction for large `x`.

### gammaQ

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

**Call:** `special.f64.gammaQ(a, x): number`. Use `special.f32.gammaQ(a, x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | none | shape | finite and greater than 0 |
| `x` | `number` | none | lower limit | finite and at least 0; negative zero is invalid |

**Result:** `number`, no unit. A value from 0 to 1. It is `1 - gamma_p(a, x)`. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.gammaQ(2.5, 1.5));
console.log(special.f32.gammaQ(2.5, 1.5).toPrecision(9));
```

```text
0.6999858358786275
0.699985862
```

**Method:** A power series for small `x` and a continued fraction for large `x`.

### gammaPInv

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

**Call:** `special.f64.gammaPInv(a, p): number`. Use `special.f32.gammaPInv(a, p)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | none | shape | finite and greater than 0 |
| `p` | `number` | none | a chance | finite and from 0 to 1 |

**Result:** `number`, no unit. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `a` or `p` is not valid (invalid input). `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge (no convergence). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.gammaPInv(2.5, 0.95));
console.log(special.f32.gammaPInv(2.5, 0.95).toPrecision(9));
```

```text
5.535248846758175
5.53524876
```

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

### gammaQInv

**In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

**Call:** `special.f64.gammaQInv(a, q): number`. Use `special.f32.gammaQInv(a, q)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | none | shape | finite and greater than 0 |
| `q` | `number` | none | a chance | finite and from 0 to 1 |

**Result:** `number`, no unit. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `a` or `q` is not valid (invalid input). `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge (no convergence). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.gammaQInv(2.5, 0.05));
console.log(special.f32.gammaQInv(2.5, 0.05).toPrecision(9));
```

```text
5.535248846758177
5.53524876
```

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

### betaInc

**In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

**Call:** `special.f64.betaInc(a, b, x): number`. Use `special.f32.betaInc(a, b, x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | none | shape | finite and greater than 0 |
| `b` | `number` | none | shape | finite and greater than 0 |
| `x` | `number` | none | upper limit | finite and from 0 to 1 |

**Result:** `number`, no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `a`, `b` or `x` is not valid (invalid input). The continued fraction does not converge (no convergence). The result is not finite (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.betaInc(2.5, 3.5, 0.4));
console.log(special.f32.betaInc(2.5, 3.5, 0.4).toPrecision(9));
```

```text
0.48690419152611697
0.486904502
```

**Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### betaIncInv

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

**Call:** `special.f64.betaIncInv(a, b, p): number`. Use `special.f32.betaIncInv(a, b, p)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | none | shape | finite and greater than 0 |
| `b` | `number` | none | shape | finite and greater than 0 |
| `p` | `number` | none | a chance | finite and from 0 to 1. Do not use percent |

**Result:** `number`, no unit. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: `a`, `b` or `p` is not valid (invalid input). The solver does not converge (no convergence). A step has no finite value (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.betaIncInv(2.5, 3.5, 0.95));
console.log(special.f32.betaIncInv(2.5, 3.5, 0.95).toPrecision(9));
```

```text
0.7393662913208028
0.739366293
```

**Method:** A bracketed Newton solver that works with the smaller of the two tails.

### erfi

**In plain words:** Gives the imaginary error function for a real input. Use it for growth integrals and in wave models.

**Call:** `special.f64.erfi(x): number`. Use `special.f32.erfi(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | real input | finite |

**Result:** `number`, no unit. The value of 2 exp(x²) dawson(x) / sqrt(pi). Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.erfi(0.5));
console.log(special.f32.erfi(0.5).toPrecision(9));
```

```text
0.614952094696511
0.614952147
```

**Method:** A scaled Dawson integral.

### lnErfc

**In plain words:** Gives the natural logarithm of the complementary error function. Use it when the upper tail is too small to store.

**Call:** `special.f64.lnErfc(x): number`. Use `special.f32.lnErfc(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | real input | finite |

**Result:** `number`, no unit. The natural logarithm of erfc(x). Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). The series, fraction or solver reaches its step limit (no convergence). Positive infinity gives no value. Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.lnErfc(40));
console.log(special.f32.lnErfc(40).toPrecision(9));
```

```text
-1604.2615566532736
-1604.26160
```

**Method:** The logarithm of the scaled complementary error function, minus x².

### normalCdf

**In plain words:** Gives the chance that a standard normal random value is at most `x`. A standard normal value has mean 0 and variance 1.

**Call:** `special.f64.normalCdf(x): number`. Use `special.f32.normalCdf(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | real input | finite |

**Result:** `number`, no unit. A chance from 0 to 1. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.normalCdf(1.96));
console.log(special.f32.normalCdf(1.96).toPrecision(9));
```

```text
0.9750021048517796
0.975002110
```

**Method:** The complementary error function at -x / sqrt(2), divided by 2.

### lnNormalCdf

**In plain words:** Gives the natural logarithm of the chance that a standard normal random value is at most `x`. Use it for very small lower tails.

**Call:** `special.f64.lnNormalCdf(x): number`. Use `special.f32.lnNormalCdf(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | real input | finite |

**Result:** `number`, no unit. The natural logarithm of the lower normal tail. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). The series, fraction or solver reaches its step limit (no convergence). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.lnNormalCdf(-40));
console.log(special.f32.lnNormalCdf(-40).toPrecision(9));
```

```text
-804.6084420137536
-804.608459
```

**Method:** The log complementary error function at -x / sqrt(2), minus ln(2).

### normalQuantile

**In plain words:** Gives the standard normal limit with lower tail chance `p`. Use it to turn a chance into a distance from the mean.

**Call:** `special.f64.normalQuantile(p): number`. Use `special.f32.normalQuantile(p)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | none | tail chance | finite, 0 < p < 1 |

**Result:** `number`, no unit. The x with normal_cdf(x) = p. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). p = 0 or 1 gives an infinite limit (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.normalQuantile(0.975));
console.log(special.f32.normalQuantile(0.975).toPrecision(9));
```

```text
1.9599639845400538
1.95996451
```

**Method:** The inverse error functions with a scale change.

### normalQuantileUpper

**In plain words:** Gives the standard normal limit with upper tail chance `q`. Use it to keep a small upper tail accurate.

**Call:** `special.f64.normalQuantileUpper(q): number`. Use `special.f32.normalQuantileUpper(q)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `number` | none | tail chance | finite, 0 < q < 1 |

**Result:** `number`, no unit. The x with 1 - normal_cdf(x) = q. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). q = 0 or 1 gives an infinite limit (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.normalQuantileUpper(0.025));
console.log(special.f32.normalQuantileUpper(0.025).toPrecision(9));
```

```text
1.9599639845400547
1.95996416
```

**Method:** Symmetry of the lower normal quantile.

### lnNormalQuantile

**In plain words:** Gives a standard normal limit from the natural logarithm of its lower tail chance. Use it when the chance itself is too small to store.

**Call:** `special.f64.lnNormalQuantile(ln_p): number`. Use `special.f32.lnNormalQuantile(ln_p)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ln_p` | `number` | none | natural logarithm of the lower tail chance | finite and < 0 |

**Result:** `number`, no unit. The x with ln_normal_cdf(x) = ln_p. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). ln_p = 0 gives an infinite limit (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.lnNormalQuantile(-1000));
console.log(special.f32.lnNormalQuantile(-1000).toPrecision(9));
```

```text
-44.61574773196941
-44.6157455
```

**Method:** An inverse error function or a bracketed Newton solver in the log tail.

### binomial

**In plain words:** Gives the binomial coefficient. For whole numbers, it counts the ways to choose `k` items from `n` items. It also accepts real numbers in its domain.

**Call:** `special.f64.binomial(n, k): number`. Use `special.f32.binomial(n, k)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | total | finite; n > -1, k > -1, n - k > -1 |
| `k` | `number` | none | selected count | finite; n > -1, k > -1, n - k > -1 |

**Result:** `number`, no unit. The value of gamma(n + 1) / (gamma(k + 1) gamma(n - k + 1)). Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.binomial(20, 6));
console.log(special.f32.binomial(20, 6).toPrecision(9));
```

```text
38760
38760.0000
```

**Method:** The reciprocal of (n + 1) beta(n - k + 1, k + 1).

### lnBinomial

**In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store.

**Call:** `special.f64.lnBinomial(n, k): number`. Use `special.f32.lnBinomial(n, k)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | total | finite; n > -1, k > -1, n - k > -1 |
| `k` | `number` | none | selected count | finite; n > -1, k > -1, n - k > -1 |

**Result:** `number`, no unit. The natural logarithm of the binomial coefficient. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.lnBinomial(1000, 500));
console.log(special.f32.lnBinomial(1000, 500).toPrecision(9));
```

```text
689.467261567851
689.467224
```

**Method:** A log-beta formula.

### lnPochhammer

**In plain words:** Gives the natural logarithm of the rising product. Use it when the product is too big to store. The count may be real.

**Call:** `special.f64.lnPochhammer(x, n): number`. Use `special.f32.lnPochhammer(x, n)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | start of the product | finite and > 0 |
| `n` | `number` | none | real count of factors | finite and >= 0 |

**Result:** `number`, no unit. The natural logarithm of gamma(x + n) / gamma(x). Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.lnPochhammer(100, 20));
console.log(special.f32.lnPochhammer(100, 20).toPrecision(9));
```

```text
93.89069086892071
93.8906860
```

**Method:** A recurrence and a difference of log-gamma values.

### betaIncC

**In plain words:** Gives the chance that a beta-distributed random value is more than `x`. Use it to keep a small upper tail accurate.

**Call:** `special.f64.betaIncC(a, b, x): number`. Use `special.f32.betaIncC(a, b, x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `number` | none | shape | finite and > 0 |
| `b` | `number` | none | shape | finite and > 0 |
| `x` | `number` | none | lower limit | finite, 0 <= x <= 1 |

**Result:** `number`, no unit. A chance from 0 to 1; the complement of beta_inc(a, b, x). Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.betaIncC(2.5, 3.5, 0.9));
console.log(special.f32.betaIncC(2.5, 3.5, 0.9).toPrecision(9));
```

```text
0.002173772842727076
0.00217377557
```

**Method:** The incomplete beta continued fraction with the shapes swapped.

### studentTCdf

**In plain words:** Gives the chance that a Student t random value is at most `t`. Use it in tests for a mean when the variance is estimated.

**Call:** `special.f64.studentTCdf(df, t): number`. Use `special.f32.studentTCdf(df, t)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `df` | `number` | none | degrees of freedom (shape count) | finite and > 0 |
| `t` | `number` | none | standardized test value | finite |

**Result:** `number`, no unit. A chance from 0 to 1. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.studentTCdf(10, 2));
console.log(special.f32.studentTCdf(10, 2).toPrecision(9));
```

```text
0.9633059826146299
0.963305950
```

**Method:** The regularized incomplete beta function.

### fCdf

**In plain words:** Gives the chance that an F random value is at most `x`. Use it in tests that compare variances.

**Call:** `special.f64.fCdf(d1, d2, x): number`. Use `special.f32.fCdf(d1, d2, x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `number` | none | numerator degrees of freedom | finite and > 0 |
| `d2` | `number` | none | denominator degrees of freedom | finite and > 0 |
| `x` | `number` | none | ratio of scaled variances | finite and >= 0 |

**Result:** `number`, no unit. A chance from 0 to 1. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.fCdf(5, 10, 2));
console.log(special.f32.fCdf(5, 10, 2).toPrecision(9));
```

```text
0.8358050491002613
0.835804999
```

**Method:** The regularized incomplete beta function with a scaled coordinate.

### fSf

**In plain words:** Gives the chance that an F random value is more than `x`. Use it for a small upper tail in a variance test.

**Call:** `special.f64.fSf(d1, d2, x): number`. Use `special.f32.fSf(d1, d2, x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `number` | none | numerator degrees of freedom | finite and > 0 |
| `d2` | `number` | none | denominator degrees of freedom | finite and > 0 |
| `x` | `number` | none | ratio of scaled variances | finite and >= 0 |

**Result:** `number`, no unit. A chance from 0 to 1. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.fSf(5, 10, 2));
console.log(special.f32.fSf(5, 10, 2).toPrecision(9));
```

```text
0.16419495089973865
0.164195001
```

**Method:** The complementary incomplete beta function with a scaled coordinate.

### binomialCdf

**In plain words:** Gives the chance of at most `k` successes in `n` independent trials. Each trial has success chance `p`.

**Call:** `special.f64.binomialCdf(k, n, p): number`. Use `special.f32.binomialCdf(k, n, p)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `number` | none | maximum success count | finite whole number; tails outside 0..n are allowed |
| `n` | `number` | none | trial count | finite whole number >= 0 |
| `p` | `number` | none | success chance, not percent | finite, 0 <= p <= 1 |

**Result:** `number`, no unit. A chance from 0 to 1; zero below k = 0 and one at or above k = n. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). An intermediate result is not finite (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.binomialCdf(3, 10, 0.2));
console.log(special.f32.binomialCdf(3, 10, 0.2).toPrecision(9));
```

```text
0.8791261183999995
0.879126132
```

**Method:** The complementary incomplete beta function.

### expintEn

**In plain words:** Gives the exponential integral of whole order `n`. Use it for models of transport and decay.

**Call:** `special.f64.expintEn(n, x): number`. Use `special.f32.expintEn(n, x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | integral order | whole number, 0 <= n <= 1000 |
| `x` | `number` | none | decay input | finite and >= 0 |

**Result:** `number`, no unit. The integral from 1 to infinity of exp(-x t) / t^n. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). The series, fraction or solver reaches its step limit (no convergence). x = 0 with n <= 1 is a pole (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.expintEn(3, 2));
console.log(special.f32.expintEn(3, 2).toPrecision(9));
```

```text
0.03013337979781586
0.0301333796
```

**Method:** A power series for x <= 1 and a continued fraction otherwise.

### expintE1

**In plain words:** Gives the exponential integral of order 1. Use it for decay integrals with a factor of 1 / t.

**Call:** `special.f64.expintE1(x): number`. Use `special.f32.expintE1(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | decay input | finite and > 0 |

**Result:** `number`, no unit. The integral from x to infinity of exp(-t) / t. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The series, fraction or solver reaches its step limit (no convergence). x = 0 is a pole (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.expintE1(2));
console.log(special.f32.expintE1(2).toPrecision(9));
```

```text
0.04890051070806105
0.0489004888
```

**Method:** The order-one case of expint_en.

### polygamma

**In plain words:** Gives a derivative of digamma. The whole order `n` selects the derivative; order 0 gives digamma and order 1 gives trigamma.

**Call:** `special.f64.polygamma(n, x): number`. Use `special.f32.polygamma(n, x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `number` | none | derivative order | whole number, 0 <= n <= 64 |
| `x` | `number` | none | evaluation point | finite; x > 0 for n >= 2; poles at nonpositive whole x |

**Result:** `number`, no unit. The order n derivative of digamma at x. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Nonpositive whole x is a pole (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.polygamma(2, 1.5));
console.log(special.f32.polygamma(2, 1.5).toPrecision(9));
```

```text
-0.82879664423432
-0.828796804
```

**Method:** A recurrence and an asymptotic series, with digamma and trigamma for orders 0 and 1.

### hurwitzZeta

**In plain words:** Gives a sum of reciprocal powers starting at `q`. Use it for power sums with a shifted starting point.

**Call:** `special.f64.hurwitzZeta(s, q): number`. Use `special.f32.hurwitzZeta(s, q)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | none | power | finite and > 1 |
| `q` | `number` | none | starting point | finite and > 0 |

**Result:** `number`, no unit. The sum of (q + k)^(-s) for whole k from 0 to infinity. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.hurwitzZeta(2, 1.5));
console.log(special.f32.hurwitzZeta(2, 1.5).toPrecision(9));
```

```text
0.9348022005446791
0.934802234
```

**Method:** Euler-Maclaurin summation, which corrects a finite sum with a tail estimate.

### zeta

**In plain words:** Gives the Riemann zeta function. For `s` above 1, it sums 1 / n^s over the positive whole numbers. It extends this formula to other real inputs except 1.

**Call:** `special.f64.zeta(s): number`. Use `special.f32.zeta(s)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | none | real input | finite |

**Result:** `number`, no unit. The real Riemann zeta value at s. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). s = 1 is a pole (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.zeta(2));
console.log(special.f32.zeta(2).toPrecision(9));
```

```text
1.6449340668482264
1.64493406
```

**Method:** Euler-Maclaurin summation and a reflection formula for negative s.

### zetac

**In plain words:** Gives the Riemann zeta function minus 1. Use it to keep a small tail accurate when zeta itself rounds to 1.

**Call:** `special.f64.zetac(s): number`. Use `special.f32.zetac(s)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | none | real input | finite |

**Result:** `number`, no unit. The value of zeta(s) - 1. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). s = 1 is a pole (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.zetac(20));
console.log(special.f32.zetac(20).toPrecision(9));
```

```text
9.53962033872796e-7
9.53962058e-7
```

**Method:** A power sum starting at 2, with zeta continuation for smaller s.

### dilog

**In plain words:** Gives the real dilogarithm. It is the integral of -ln(1 - t) / t from 0 to `x`. Use it in integral formulas.

**Call:** `special.f64.dilog(x): number`. Use `special.f32.dilog(x)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `number` | none | integration limit | finite and <= 1 |

**Result:** `number`, no unit. The real value of Li_2(x). Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.dilog(0.5));
console.log(special.f32.dilog(0.5).toPrecision(9));
```

```text
0.5822405264650125
0.582240522
```

**Method:** Functional equations and a power series for small arguments.

### dirichletEta

**In plain words:** Gives the alternating version of the zeta power sum. It extends the alternating sum to all finite real inputs.

**Call:** `special.f64.dirichletEta(s): number`. Use `special.f32.dirichletEta(s)` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `number` | none | real input | finite |

**Result:** `number`, no unit. The value of (1 - 2^(1-s)) zeta(s), with ln(2) at s = 1. Single precision rounds inputs to f32 and widens the f32 result to `number`.

**Errors:** `SpecialError`: An input is not finite or outside the limits (invalid input). The result is not finite in the selected type (no value). Use finite inputs within the table limits. For no value, avoid poles and infinite endpoints or use a logarithmic form for overflow. For no convergence, try less extreme inputs. A wrong argument count gives `bad_call` (100); pass the listed arguments. See [Errors](#errors) for `code`.

**Example:** Prints double precision, then single precision.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.dirichletEta(1));
console.log(special.f32.dirichletEta(1).toPrecision(9));
```

```text
0.6931471805599453
0.693147182
```

**Method:** A scaled zeta value with a limit at s = 1.

### load

**In plain words:** Loads the WebAssembly file and gives you a separate set of functions.

**Call:** `await load(source?)`, a `Promise<Special>`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `source` | `BufferSource` or `WebAssembly.Module` | none | bytes (ArrayBuffer or typed array) or a compiled module | optional; must be this package's module |

**Result:** A `Special` object. `version: string` is the core version. `f64: Functions` and `f32: Functions` hold the calls. `functionNames: readonly string[]` lists snake_case names. `exports` holds the raw WebAssembly exports, including memory.

**Errors:** File and network errors come from the host. A failed browser request throws `Error`. Invalid module bytes can throw `WebAssembly.CompileError`; incompatible exports can give `TypeError`. Supply the packaged module and a reachable path.

**Example:** Prints the core version.

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.version);
```

```text
0.1.1
```

**Method:** WebAssembly instantiation with no imports.

### call

**In plain words:** Calls one of the functions above by its snake_case name.

**Call:** `special.f64.call(name, args): Float64Array`. Use `special.f32.call` for single precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `string` | none | name from `functionNames` | a listed snake_case name |
| `args` | `number[]` | none | arguments in signature order | same count and limits as the named function |

**Result:** A new `Float64Array` with one value, with the meaning of the named function. The copy survives later calls and memory growth. Single precision widens its result to f64.

**Errors:** `SpecialError` with code 100 for an unknown name or wrong count. Correct the name and count. The named function's errors also apply; correct its inputs as its section explains.

**Example:**

```js
import { load, SpecialError } from '@ricemath/special';
const special = await load();
console.log(special.f64.call('gamma_p', [2.5, 1.5])[0]);
```

```text
0.30001416412137244
```

**Method:** Dispatch to the named WebAssembly function.

## Errors

A module error throws `SpecialError`.
The error has these fields: `code`, `kind`, `kindName`, `position`, `field` and `reason`.
The code is `kind + 256 * (position + 1)` for a named argument, with a zero-based position.
Without a named argument, the code is the kind.
The kinds in `KIND` are `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NO_CONVERGENCE` 3, `NULL_POINTER` 4, `PANIC` 5, `UNKNOWN_ERROR` 6 and `BAD_CALL` 100.
An unknown function name or a wrong argument count gives `BAD_CALL`.
A Rust panic traps as a `WebAssembly.RuntimeError`.

`SpecialError` extends `Error`. `name` is `SpecialError`; `kind` is `code & 255`.
`position` is `(code >> 8) - 1`: -1 means that no argument is named.
`field` names the core input; `reason` explains the failure. Both are strings.
`KIND` is a frozen object of the constants above. `WASM_FILE` is the packaged file name.
Use a separate module instance per thread. The wrapper copies the error before another call can clear it.

## Number types

All arguments and results are JavaScript `number` values (64-bit binary floating point).
TypeScript uses `number` for both precisions, including whole orders.
`f32` rounds floating inputs to 32 bits before calculation and widens the result to 64 bits.
Integer orders must still be whole and in range before dispatch.
A value that rounds to infinity or an excluded endpoint can give an error in `f32`.
All values have no unit. Every numeric input must be finite, except that positive infinity to `lnErfc` gives no value.
Results too small to store can round to zero. Use log functions or direct upper tails to retain small chances.

## Accuracy

The mathematical results were compared with mpmath at 60 decimal digits or more.
They were also checked against SciPy and mathematical identities.
The original 21 functions have a largest double precision error of 6.312 times `epsilon * scale`.
The largest single precision error is 18.44 times `epsilon * scale`, for the inverse incomplete beta.
`epsilon` is the spacing from 1 to the next number: 2^-52 for double precision and 2^-23 for single precision.
`scale` includes the result size and how much input rounding can change the result.
These are measured errors over tested inputs, not a bound for every possible input.
The report covers those 21 functions; it does not give a maximum for the 23 additional functions.
See the [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json).
The binding tests compare result bits with the native Rust calculation in both precisions.

## Release notes

### Unreleased

- Plain-language function sections and runnable examples.

### 0.1.1 (2026-12-11, npm)

- `@ricemath/special` provides the WebAssembly module and JavaScript wrapper.
- Double and single precision results match the Rust results bit for bit.

See the full [changelog](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.md).

## Help

Report problems on the [issues page](https://github.com/ricemath/ricemath-special/issues).

## Technical notes

Every result comes from the packaged `.wasm` file built from the Rust crate.
The JavaScript wrapper does no special-function calculation.
The repository test replays every fixture row against native Rust and compares the bits.
The module interface and tests are in [docs/wasm.md](https://github.com/ricemath/ricemath-special/blob/main/docs/wasm.md).
Package licence files are LICENSE-MIT, LICENSE-APACHE and NOTICE.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
