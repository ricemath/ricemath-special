# special, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-special/blob/main/docs/pages/under-construction.md#vb)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/special.svg)](https://pkg.go.dev/ricemath.com/special)

Package `special` is the Go form of the library `ricemath-special`.

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.

Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.

An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.

A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.

The Go package has 44 functions. It works with `float32` and `float64`. It uses only the Go standard library. It needs no cgo and no other module.

## Install

The Go module is not in a registry today. `go get` does not work yet. Build from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-special.git
cd ricemath-special/go
go test ./...
```

To use the package in your own module, add a `replace` line to your `go.mod` that points to the `go/` folder of the checkout:

```text
require ricemath.com/special v0.0.0
replace ricemath.com/special => /path/to/ricemath-special/go
```

- Go version: 1.24 or later.
- Platforms: all that Go supports. The package is pure Go.
- Import line: `import special "ricemath.com/special"`.

## Quick start

A program that gets a result:

```go
package main

import (
	"fmt"

	special "ricemath.com/special"
)

func main() {
	value, err := special.Erf(-1e300)
	if err != nil {
		fmt.Printf("erf: %v\n", err)
		return
	}
	fmt.Printf("erf(-1e300) = %.10g\n", value)
}
```

```text
erf(-1e300) = -1
```

A program that shows an error:

```go
package main

import (
	"errors"
	"fmt"

	special "ricemath.com/special"
)

func main() {
	value, err := special.ErfInv(2.0)
	var bad *special.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Println("invalid input:", bad.Name, "-", bad.Reason)
	}
	fmt.Println(errors.Is(err, special.ErrInvalidInput), value)
}
```

```text
invalid input: p - must be finite and inside the domain of the function
true 0
```

## Functions

Every function returns `(T, error)`. `T` is `float32` or `float64`. Each name below links to its section.

| Rust name | Go function |
| --- | --- |
| `erf` | [`Erf`](#erf) |
| `erfc` | [`Erfc`](#erfc) |
| `erfcx` | [`Erfcx`](#erfcx) |
| `dawson` | [`Dawson`](#dawson) |
| `erfi` | [`Erfi`](#erfi) |
| `ln_erfc` | [`LnErfc`](#lnerfc) |
| `normal_cdf` | [`NormalCdf`](#normalcdf) |
| `ln_normal_cdf` | [`LnNormalCdf`](#lnnormalcdf) |
| `erf_inv` | [`ErfInv`](#erfinv) |
| `erfc_inv` | [`ErfcInv`](#erfcinv) |
| `normal_quantile` | [`NormalQuantile`](#normalquantile) |
| `normal_quantile_upper` | [`NormalQuantileUpper`](#normalquantileupper) |
| `ln_normal_quantile` | [`LnNormalQuantile`](#lnnormalquantile) |
| `gamma` | [`Gamma`](#gamma) |
| `ln_gamma` | [`LnGamma`](#lngamma) |
| `gamma_sign` | [`GammaSign`](#gammasign) |
| `beta` | [`Beta`](#beta) |
| `ln_beta` | [`LnBeta`](#lnbeta) |
| `gamma_ratio` | [`GammaRatio`](#gammaratio) |
| `pochhammer` | [`Pochhammer`](#pochhammer) |
| `binomial` | [`Binomial`](#binomial) |
| `ln_binomial` | [`LnBinomial`](#lnbinomial) |
| `ln_pochhammer` | [`LnPochhammer`](#lnpochhammer) |
| `beta_inc` | [`BetaInc`](#betainc) |
| `beta_inc_c` | [`BetaIncC`](#betaincc) |
| `student_t_cdf` | [`StudentTCdf`](#studenttcdf) |
| `f_cdf` | [`FCdf`](#fcdf) |
| `f_sf` | [`FSf`](#fsf) |
| `binomial_cdf` | [`BinomialCdf`](#binomialcdf) |
| `beta_inc_inv` | [`BetaIncInv`](#betaincinv) |
| `expint_en` | [`ExpintEn`](#expinten) |
| `expint_e1` | [`ExpintE1`](#expinte1) |
| `gamma_p` | [`GammaP`](#gammap) |
| `gamma_q` | [`GammaQ`](#gammaq) |
| `gamma_p_inv` | [`GammaPInv`](#gammapinv) |
| `gamma_q_inv` | [`GammaQInv`](#gammaqinv) |
| `digamma` | [`Digamma`](#digamma) |
| `trigamma` | [`Trigamma`](#trigamma) |
| `polygamma` | [`Polygamma`](#polygamma) |
| `hurwitz_zeta` | [`HurwitzZeta`](#hurwitzzeta) |
| `zeta` | [`Zeta`](#zeta) |
| `zetac` | [`Zetac`](#zetac) |
| `dilog` | [`Dilog`](#dilog) |
| `dirichlet_eta` | [`DirichletEta`](#dirichleteta) |

### `Erf`

- **In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

- **Call:** `special.Erf(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Erf[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a real number | It must be finite. |

- **Result:** A value from -1 to 1. It is 0 at `x = 0`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The continued fraction does not converge (no convergence); this is rare. Correct the input.

- **Example:**

```go
value, err := special.Erf(0.5)
fmt.Println(value, err)
```

```text
0.5204998778130465 <nil>
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `Erfc`

- **In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

- **Call:** `special.Erfc(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Erfc[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a real number | It must be finite. |

- **Result:** A value from 0 to 2. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The continued fraction does not converge (no convergence); this is rare. Correct the input.

- **Example:**

```go
value, err := special.Erfc(0.5)
fmt.Println(value, err)
```

```text
0.4795001221869535 <nil>
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `Erfcx`

- **In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

- **Call:** `special.Erfcx(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Erfcx[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a real number | It must be finite. |

- **Result:** A positive value. It is 1 at `x = 0`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The result is larger than the biggest number of the type, for a very negative `x`. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The continued fraction does not converge. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.Erfcx(1.0)
fmt.Println(value, err)
```

```text
0.4275835761558072 <nil>
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `Dawson`

- **In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

- **Call:** `special.Dawson(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Dawson[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a real number | It must be finite. |

- **Result:** The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- **Example:**

```go
value, err := special.Dawson(1.0)
fmt.Println(value, err)
```

```text
0.5380795069127683 <nil>
```

- **Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### `Erfi`

- **In plain words:** Gives the imaginary error function. It grows very fast for large `x`. Use it when a model has a growing exponential in place of the decaying one of `erf`.

- **Call:** `special.Erfi(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Erfi[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a real number | It must be finite. |

- **Result:** The value of erfi at `x`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The result overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.Erfi(1.0)
fmt.Println(value, err)
```

```text
1.6504257587975426 <nil>
```

- **Method:** A relation to the Dawson function: erfi(x) = 2 exp(x^2) dawson(x) / sqrt(pi).

### `LnErfc`

- **In plain words:** Gives the natural logarithm of `erfc(x)`. Use it when `erfc(x)` is too small to store, for example for a large `x`.

- **Call:** `special.LnErfc(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.LnErfc[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a real number | It must be finite. |

- **Result:** The value of ln(erfc(x)). The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is NaN or minus infinity. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `x` is plus infinity, or the result overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The iteration does not finish. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.LnErfc(2.0)
fmt.Println(value, err)
```

```text
-5.364941264616638 <nil>
```

- **Method:** The logarithm of `erfc`, with the scaled function `erfcx` for large `x` so that small tails stay exact.

### `NormalCdf`

- **In plain words:** Gives the chance that a standard normal variable is at most `x`. A standard normal variable is a random number from the bell curve with mean 0 and spread 1. Use it to turn a z-score into a chance.

- **Call:** `special.NormalCdf(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.NormalCdf[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a z-score | It must be finite. |

- **Result:** The chance, from 0 to 1. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The iteration does not finish. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.NormalCdf(1.96)
fmt.Println(value, err)
```

```text
0.9750021048517796 <nil>
```

- **Method:** The relation Phi(x) = erfc(-x / sqrt(2)) / 2.

### `LnNormalCdf`

- **In plain words:** Gives the natural logarithm of the standard normal chance of `normal_cdf`. Use it when the chance is too small to store, for example for a z-score of -40.

- **Call:** `special.LnNormalCdf(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.LnNormalCdf[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a z-score | It must be finite. |

- **Result:** The value of ln(Phi(x)). It is 0 or less. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The result overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The iteration does not finish. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.LnNormalCdf(-5.0)
fmt.Println(value, err)
```

```text
-15.064998393988724 <nil>
```

- **Method:** The relation ln(Phi(x)) = ln(erfc(-x / sqrt(2))) - ln(2), with `ln_erfc`.

### `ErfInv`

- **In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

- **Call:** `special.ErfInv(p)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.ErfInv[float32](p)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | T | none | a value of the error function | It must be finite and from -1 to 1. |

- **Result:** The `x` with `erf(x) = p`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `p` is not finite or is outside -1 to 1. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `p` is exactly -1 or 1 (no value, because the answer is infinite). Correct the input.

- The solver does not stop within 100 steps. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.ErfInv(0.5)
fmt.Println(value, err)
```

```text
0.4769362762044699 <nil>
```

- **Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### `ErfcInv`

- **In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

- **Call:** `special.ErfcInv(q)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.ErfcInv[float32](q)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | T | none | a value of the complementary error function | It must be finite and from 0 to 2. |

- **Result:** The `x` with `erfc(x) = q`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `q` is not finite or is outside 0 to 2. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `q` is exactly 0 or 2 (no value, because the answer is infinite). Correct the input.

- The solver does not stop within 100 steps. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.ErfcInv(0.5)
fmt.Println(value, err)
```

```text
0.4769362762044699 <nil>
```

- **Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### `NormalQuantile`

- **In plain words:** Gives the z-score for a lower-tail chance of the standard normal curve. It runs `normal_cdf` backward. For example, a chance of 0.975 gives about 1.96.

- **Call:** `special.NormalQuantile(p)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.NormalQuantile[float32](p)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | T | none | a chance | It must be finite and from 0 to 1. |

- **Result:** The z-score `x` such that `normal_cdf(x)` is `p`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `p` is not finite or is outside 0 to 1. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `p` is 0 or 1, where the answer is infinite. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The iteration does not finish. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.NormalQuantile(0.975)
fmt.Println(value, err)
```

```text
1.9599639845400538 <nil>
```

- **Method:** The inverse of `normal_cdf`, found with the inverse complementary error function.

### `NormalQuantileUpper`

- **In plain words:** Gives the z-score for an upper-tail chance of the standard normal curve. Use it when you know the chance above the limit, for example a p-value.

- **Call:** `special.NormalQuantileUpper(q)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.NormalQuantileUpper[float32](q)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | T | none | a chance | It must be finite and from 0 to 1. |

- **Result:** The z-score `x` such that the chance above `x` is `q`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `q` is not finite or is outside 0 to 1. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `q` is 0 or 1, where the answer is infinite. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The iteration does not finish. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.NormalQuantileUpper(0.025)
fmt.Println(value, err)
```

```text
1.9599639845400547 <nil>
```

- **Method:** The inverse of 1 - `normal_cdf`, found with the inverse complementary error function.

### `LnNormalQuantile`

- **In plain words:** Gives the z-score for a lower-tail chance that you give as a natural logarithm. Use it for chances that are too small to store.

- **Call:** `special.LnNormalQuantile(ln_p)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.LnNormalQuantile[float32](ln_p)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ln_p` | T | none | the natural logarithm of a chance | It must be finite and 0 or less. |

- **Result:** The z-score `x` such that ln(normal_cdf(x)) is `ln_p`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `ln_p` is not finite or is positive. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `ln_p` is minus infinity, where the answer is infinite. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The iteration does not finish. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.LnNormalQuantile(-1.0)
fmt.Println(value, err)
```

```text
-0.33747496376420244 <nil>
```

- **Method:** The inverse of `ln_normal_cdf`, found with a solver.

### `Gamma`

- **In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

- **Call:** `special.Gamma(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Gamma[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a real number | It must be finite (not NaN and not infinite). |

- **Result:** The value of gamma at `x`. It is negative for some negative `x`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `x` is 0 or a negative whole number. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`. Correct the input.

- **Example:**

```go
value, err := special.Gamma(5.0)
fmt.Println(value, err)
```

```text
24 <nil>
```

- **Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### `LnGamma`

- **In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

- **Call:** `special.LnGamma(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.LnGamma[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a real number | It must be finite. |

- **Result:** The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `x` is 0 or a negative whole number. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.LnGamma(100.0)
fmt.Println(value, err)
```

```text
359.1342053695754 <nil>
```

- **Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### `GammaSign`

- **In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

- **Call:** `special.GammaSign(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.GammaSign[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a real number | It must be finite. |

- **Result:** `1` if gamma(x) is positive, `-1` if it is negative. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `x` is 0 or a negative whole number. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.GammaSign(-1.5)
fmt.Println(value, err)
```

```text
1 <nil>
```

- **Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### `Beta`

- **In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

- **Call:** `special.Beta(a, b)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Beta[float32](a, b)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | T | none | shape | It must be finite and greater than 0. |
| `b` | T | none | shape | It must be finite and greater than 0. |

- **Result:** The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b). The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `a` or `b` is not finite or not above 0. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The result is larger than the biggest number of the type. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.Beta(2.0, 3.0)
fmt.Println(value, err)
```

```text
0.08333333333333333 <nil>
```

- **Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### `LnBeta`

- **In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

- **Call:** `special.LnBeta(a, b)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.LnBeta[float32](a, b)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | T | none | shape | It must be finite and greater than 0. |
| `b` | T | none | shape | It must be finite and greater than 0. |

- **Result:** The value of ln(beta(a, b)). The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `a` or `b` is not finite or not above 0. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The result is not finite in the type. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.LnBeta(2.0, 3.0)
fmt.Println(value, err)
```

```text
-2.4849066497880004 <nil>
```

- **Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### `GammaRatio`

- **In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

- **Call:** `special.GammaRatio(a, b)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.GammaRatio[float32](a, b)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | T | none | no unit | It must be finite and greater than 0. |
| `b` | T | none | no unit | It must be finite and greater than 0. |

- **Result:** The value of gamma(a) / gamma(b). The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `a` or `b` is not finite or not above 0. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The result is larger than the biggest number of the type. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.GammaRatio(5.0, 4.0)
fmt.Println(value, err)
```

```text
4 <nil>
```

- **Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### `Pochhammer`

- **In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

- **Call:** `special.Pochhammer(x, n)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Pochhammer[float32](x, n)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | start of the product | It must be finite and greater than 0. |
| `n` | T | none | count of factors | It must be finite and at least 0. |

- **Result:** The value of gamma(x + n) / gamma(x). The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite or not above 0. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `n` is not finite or below 0. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The result is larger than the biggest number of the type. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.Pochhammer(3.0, 2.0)
fmt.Println(value, err)
```

```text
11.999999999999993 <nil>
```

- **Method:** It uses the gamma ratio method.

### `Binomial`

- **In plain words:** Gives the binomial coefficient: the number of ways to pick `k` items out of `n`. It also works for real numbers. For example, 10 choose 3 is 120.

- **Call:** `special.Binomial(n, k)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Binomial[float32](n, k)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | T | none | the number of items | It must be finite and greater than -1. |
| `k` | T | none | the number to pick | It must be finite, greater than -1, with `n - k` greater than -1. |

- **Result:** The coefficient C(n, k). The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `n` or `k` is not finite or is out of range. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The result overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.Binomial(10.0, 3.0)
fmt.Println(value, err)
```

```text
120 <nil>
```

- **Method:** The relation C(n, k) = 1 / ((n + 1) B(n - k + 1, k + 1)) with the beta function.

### `LnBinomial`

- **In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store.

- **Call:** `special.LnBinomial(n, k)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.LnBinomial[float32](n, k)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | T | none | the number of items | It must be finite and greater than -1. |
| `k` | T | none | the number to pick | It must be finite, greater than -1, with `n - k` greater than -1. |

- **Result:** The value of ln C(n, k). The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `n` or `k` is not finite or is out of range. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The result is not finite. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.LnBinomial(10.0, 3.0)
fmt.Println(value, err)
```

```text
4.787491742782046 <nil>
```

- **Method:** The relation ln C(n, k) = -ln(n + 1) - ln B(n - k + 1, k + 1) with `ln_beta`.

### `LnPochhammer`

- **In plain words:** Gives the natural logarithm of the rising factorial of `pochhammer`. Use it when the product is too big to store.

- **Call:** `special.LnPochhammer(x, n)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.LnPochhammer[float32](x, n)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | start of the product | It must be finite and greater than 0. |
| `n` | T | none | count of factors | It must be finite and at least 0. |

- **Result:** The value of ln((x)_n). The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` or `n` is not finite or is out of range. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The result is not finite. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.LnPochhammer(3.0, 2.0)
fmt.Println(value, err)
```

```text
2.484906649788 <nil>
```

- **Method:** The difference ln gamma(x + n) - ln gamma(x).

### `BetaInc`

- **In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

- **Call:** `special.BetaInc(a, b, x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.BetaInc[float32](a, b, x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | T | none | shape | It must be finite and greater than 0. |
| `b` | T | none | shape | It must be finite and greater than 0. |
| `x` | T | none | upper limit | It must be finite and from 0 to 1. |

- **Result:** A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `a`, `b` or `x` is not valid. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The continued fraction does not converge. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- The result is not finite. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.BetaInc(2.0, 3.0, 0.4)
fmt.Println(value, err)
```

```text
0.5248 <nil>
```

- **Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### `BetaIncC`

- **In plain words:** Gives the upper tail of the regularized incomplete beta function: 1 minus `beta_inc`. Use it when the tail is very small, because the subtraction would lose it.

- **Call:** `special.BetaIncC(a, b, x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.BetaIncC[float32](a, b, x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | T | none | shape | It must be finite and greater than 0. |
| `b` | T | none | shape | It must be finite and greater than 0. |
| `x` | T | none | upper limit | It must be finite and from 0 to 1. |

- **Result:** The chance, from 0 to 1. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- An input is not finite or is out of range. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The evaluation overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The iteration does not finish. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.BetaIncC(2.0, 3.0, 0.4)
fmt.Println(value, err)
```

```text
0.47519999999999996 <nil>
```

- **Method:** The same continued fraction as `beta_inc`, taken from the other side so that small tails stay exact.

### `StudentTCdf`

- **In plain words:** Gives the chance that a Student t random variable is at most `t`. Use it for the p-value of a t-test.

- **Call:** `special.StudentTCdf(df, t)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.StudentTCdf[float32](df, t)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `df` | T | none | degrees of freedom | It must be finite and greater than 0. |
| `t` | T | none | the t value | It must be finite. |

- **Result:** The chance, from 0 to 1. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `df` or `t` is not finite, or `df` is not greater than 0. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The evaluation overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The iteration does not finish. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.StudentTCdf(5.0, 2.0)
fmt.Println(value, err)
```

```text
0.9490302605850708 <nil>
```

- **Method:** The incomplete beta function I(df / (df + t^2); df / 2, 1/2), used on the smaller tail.

### `FCdf`

- **In plain words:** Gives the chance that an F random variable is at most `x`. Use it for the p-value of an F-test, for example in an analysis of variance.

- **Call:** `special.FCdf(d1, d2, x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.FCdf[float32](d1, d2, x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | T | none | first degrees of freedom | It must be finite and greater than 0. |
| `d2` | T | none | second degrees of freedom | It must be finite and greater than 0. |
| `x` | T | none | the F value | It must be finite and at least 0. |

- **Result:** The chance, from 0 to 1. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- An input is not finite or is out of range. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The evaluation overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The iteration does not finish. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.FCdf(4.0, 6.0, 2.0)
fmt.Println(value, err)
```

```text
0.7863390254060808 <nil>
```

- **Method:** The incomplete beta function I(d1 x / (d2 + d1 x); d1 / 2, d2 / 2).

### `FSf`

- **In plain words:** Gives the chance that an F random variable is larger than `x`. It is the upper tail of `f_cdf`. Use it for the p-value of an F-test.

- **Call:** `special.FSf(d1, d2, x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.FSf[float32](d1, d2, x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d1` | T | none | first degrees of freedom | It must be finite and greater than 0. |
| `d2` | T | none | second degrees of freedom | It must be finite and greater than 0. |
| `x` | T | none | the F value | It must be finite and at least 0. |

- **Result:** The chance, from 0 to 1. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- An input is not finite or is out of range. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The evaluation overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The iteration does not finish. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.FSf(4.0, 6.0, 2.0)
fmt.Println(value, err)
```

```text
0.2136609745939192 <nil>
```

- **Method:** The upper tail 1 - I(d1 x / (d2 + d1 x); d1 / 2, d2 / 2) of the incomplete beta function, kept exact for small tails.

### `BinomialCdf`

- **In plain words:** Gives the chance of `k` or fewer successes in `n` tries, when each try succeeds with chance `p`. Use it to test a count, for example the number of faulty parts in a batch.

- **Call:** `special.BinomialCdf(k, n, p)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.BinomialCdf[float32](k, n, p)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | T | none | the number of successes | It must be a finite whole number. |
| `n` | T | none | the number of tries | It must be a finite whole number, 0 or more. |
| `p` | T | none | a chance | It must be finite and from 0 to 1. |

- **Result:** The chance, from 0 to 1. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- An input is not finite, `k` or `n` is not a whole number, or `n` or `p` is out of range. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The evaluation overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The iteration does not finish. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.BinomialCdf(3.0, 10.0, 0.5)
fmt.Println(value, err)
```

```text
0.17187500000000056 <nil>
```

- **Method:** The incomplete beta function: 1 - I(p; k + 1, n - k).

### `BetaIncInv`

- **In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

- **Call:** `special.BetaIncInv(a, b, p)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.BetaIncInv[float32](a, b, p)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | T | none | shape | It must be finite and greater than 0. |
| `b` | T | none | shape | It must be finite and greater than 0. |
| `p` | T | none | a chance | It must be finite and from 0 to 1. Do not use percent. |

- **Result:** The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `a`, `b` or `p` is not valid. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The solver does not converge. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- A step has no finite value. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.BetaIncInv(2.0, 3.0, 0.5)
fmt.Println(value, err)
```

```text
0.3857275681323895 <nil>
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails. ---.

### `ExpintEn`

- **In plain words:** Gives the exponential integral E_n(x). It appears in heat transfer and in radiation problems. For `n` of 1 it is the function `expint_e1`.

- **Call:** `special.ExpintEn(n, x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.ExpintEn[float32](n, x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | uint32 | none | the order, a whole number | It must be 1000 or less. |
| `x` | T | none | the argument | It must be finite and at least 0. |

- **Result:** The value of E_n(x). The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `n` is more than 1000, or `x` is negative or not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `x` is 0 for `n` of 0 or 1, a pole. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The result overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The iteration does not finish. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.ExpintEn(2, 1.5)
fmt.Println(value, err)
```

```text
0.07310078653848107 <nil>
```

- **Method:** A series for small `x` and a continued fraction for large `x`.

### `ExpintE1`

- **In plain words:** Gives the exponential integral E_1(x). Use it for well-function problems, for example the drawdown of a water well.

- **Call:** `special.ExpintE1(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.ExpintE1[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | the argument | It must be finite and at least 0. |

- **Result:** The value of E_1(x). The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is negative or not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `x` is 0, a pole. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The result overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The iteration does not finish. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.ExpintE1(1.0)
fmt.Println(value, err)
```

```text
0.2193839343955205 <nil>
```

- **Method:** The same method as `expint_en` with `n` set to 1.

### `GammaP`

- **In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

- **Call:** `special.GammaP(a, x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.GammaP[float32](a, x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | T | none | shape | It must be finite and greater than 0. |
| `x` | T | none | upper limit | It must be finite and at least 0. |

- **Result:** A value from 0 to 1 (the regularized lower incomplete gamma function). The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `a` is not finite or not above 0. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `x` is not finite or is negative. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- A series or fraction does not converge. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- The tail is not finite. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.GammaP(2.0, 1.0)
fmt.Println(value, err)
```

```text
0.2642411176571152 <nil>
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `GammaQ`

- **In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

- **Call:** `special.GammaQ(a, x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.GammaQ[float32](a, x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | T | none | shape | It must be finite and greater than 0. |
| `x` | T | none | lower limit | It must be finite and at least 0. |

- **Result:** A value from 0 to 1. It is `1 - gamma_p(a, x)`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `a` is not finite or not above 0. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `x` is not finite or is negative. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- A series or fraction does not converge. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- The tail is not finite. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.GammaQ(2.0, 1.0)
fmt.Println(value, err)
```

```text
0.7357588823428848 <nil>
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `GammaPInv`

- **In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

- **Call:** `special.GammaPInv(a, p)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.GammaPInv[float32](a, p)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | T | none | shape | It must be finite and greater than 0. |
| `p` | T | none | a chance | It must be finite and from 0 to 1. |

- **Result:** The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `a` or `p` is not valid. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `p` is exactly 1 (no value, because the answer is infinite). Correct the input.

- The solver does not converge. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.GammaPInv(2.0, 0.5)
fmt.Println(value, err)
```

```text
1.678346990016661 <nil>
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `GammaQInv`

- **In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

- **Call:** `special.GammaQInv(a, q)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.GammaQInv[float32](a, q)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | T | none | shape | It must be finite and greater than 0. |
| `q` | T | none | a chance | It must be finite and from 0 to 1. |

- **Result:** The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `a` or `q` is not valid. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `q` is exactly 0 (no value, because the answer is infinite). Correct the input.

- The solver does not converge. Then `errors.Is(err, special.ErrNoConvergence)` is true. Change the input. The iteration stopped before it was exact.

- **Example:**

```go
value, err := special.GammaQInv(2.0, 0.5)
fmt.Println(value, err)
```

```text
1.678346990016661 <nil>
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `Digamma`

- **In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

- **Call:** `special.Digamma(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Digamma[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a real number | It must be finite. |

- **Result:** The value of digamma at `x`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `x` is 0 or a negative whole number. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.Digamma(1.0)
fmt.Println(value, err)
```

```text
-0.5772156649015323 <nil>
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `Trigamma`

- **In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

- **Call:** `special.Trigamma(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Trigamma[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a real number | It must be finite. |

- **Result:** The value of trigamma at `x`. It is positive for `x > 0`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `x` is 0 or a negative whole number. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.Trigamma(1.0)
fmt.Println(value, err)
```

```text
1.6449340668482264 <nil>
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `Polygamma`

- **In plain words:** Gives the derivative of the digamma function of a chosen order. Order 0 is `digamma` and order 1 is `trigamma`. Use it for higher moments of the gamma family.

- **Call:** `special.Polygamma(n, x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Polygamma[float32](n, x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | uint32 | none | the order, a whole number | It must be 64 or less. |
| `x` | T | none | a real number | It must be finite. For `n` above 1 it must be greater than 0. |

- **Result:** The value of the derivative of order `n` of digamma at `x`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `n` is more than 64, or `x` is not finite or is out of range. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `x` is a pole. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- The result overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.Polygamma(2, 1.5)
fmt.Println(value, err)
```

```text
-0.82879664423432 <nil>
```

- **Method:** An asymptotic series after a recurrence that moves `x` up.

### `HurwitzZeta`

- **In plain words:** Gives the Hurwitz zeta function: the sum of (q + k) to the power -s for k from 0 up. Use it for sums of inverse powers that start at `q`.

- **Call:** `special.HurwitzZeta(s, q)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.HurwitzZeta[float32](s, q)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | T | none | the exponent | It must be finite and greater than 1. |
| `q` | T | none | the start offset | It must be finite and greater than 0. |

- **Result:** The value of the sum. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `s` or `q` is not finite or is out of range. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The result overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.HurwitzZeta(2.0, 1.0)
fmt.Println(value, err)
```

```text
1.6449340668482264 <nil>
```

- **Method:** The Euler-Maclaurin summation.

### `Zeta`

- **In plain words:** Gives the Riemann zeta function: the sum of k to the power -s for k from 1 up, extended to all real `s`. For example, zeta(2) is about 1.645.

- **Call:** `special.Zeta(s)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Zeta[float32](s)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | T | none | the exponent | It must be finite. |

- **Result:** The value of zeta at `s`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `s` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `s` is 1, the pole, or the result overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.Zeta(2.0)
fmt.Println(value, err)
```

```text
1.6449340668482264 <nil>
```

- **Method:** The Euler-Maclaurin summation, and a reflection formula for `s` below 0.

### `Zetac`

- **In plain words:** Gives zeta(s) minus 1. Use it when `s` is large and zeta(s) is close to 1, because the subtraction would lose the small part.

- **Call:** `special.Zetac(s)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Zetac[float32](s)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | T | none | the exponent | It must be finite. |

- **Result:** The value of zeta(s) - 1. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `s` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- `s` is 1, the pole, or the result overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.Zetac(2.0)
fmt.Println(value, err)
```

```text
0.6449340668482265 <nil>
```

- **Method:** The same method as `zeta`, with the leading 1 left out.

### `Dilog`

- **In plain words:** Gives the dilogarithm Li_2(x), the integral of -ln(1 - t) / t from 0 to x. It appears in physics and in number theory.

- **Call:** `special.Dilog(x)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.Dilog[float32](x)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | T | none | a real number | It must be finite and 1 or less. |

- **Result:** The value of Li_2(x). The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `x` is not finite or is greater than 1. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The result overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.Dilog(0.5)
fmt.Println(value, err)
```

```text
0.5822405264650125 <nil>
```

- **Method:** A series, with identities that map `x` into a range where the series converges.

### `DirichletEta`

- **In plain words:** Gives the Dirichlet eta function: the alternating sum 1 - 2^-s + 3^-s - and so on, extended to all real `s`. Eta(1) is the natural logarithm of 2.

- **Call:** `special.DirichletEta(s)` returns `(T, error)`. `T` is `float32` or `float64`. For single precision, select the type: `special.DirichletEta[float32](s)`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | T | none | the exponent | It must be finite. |

- **Result:** The value of eta at `s`. The type is `T` (`float32` or `float64`), no unit. The error is `nil` when the call works.

- **Errors:**

- `s` is not finite. Then `errors.Is(err, special.ErrInvalidInput)` is true. Correct the input: keep it inside the limits of the Inputs table.

- The factor or the result overflows. Then `errors.Is(err, special.ErrNoValue)` is true. Use another input. The function has no finite value there.

- **Example:**

```go
value, err := special.DirichletEta(2.0)
fmt.Println(value, err)
```

```text
0.8224670334241132 <nil>
```

- **Method:** The relation eta(s) = (1 - 2^(1 - s)) zeta(s).

## Errors

Every function returns an error as its second result. Do not use the value when the error is not `nil`.

- `ErrInvalidInput`, with the type `*InvalidInputError` (fields `Name` and `Reason`): an input is not finite or is out of range.
- `ErrNoValue`, with the type `*NoValueError` (field `Reason`): a pole, an endpoint at infinity, or a result that is too large.
- `ErrNoConvergence`, with the type `*NoConvergenceError` (field `Reason`): an iteration stopped at its step limit.

Test the category with `errors.Is(err, special.ErrInvalidInput)`. Read the fields with `errors.As`:

```go
var bad *special.InvalidInputError
if errors.As(err, &bad) {
	fmt.Println(bad.Name, bad.Reason)
}
```

## Number types

Every function is generic. The type parameter `T` is `float32` or `float64`. A named type that is based on one of them also works. `special.Erf(0.5)` uses `float64`, because an untyped constant is `float64`. `special.Gamma[float32](4.5)` uses `float32`. The order `n` of `ExpintEn` and `Polygamma` is a `uint32`. All values have no unit. Logarithms are natural logarithms. A `float32` call gives a `float32` result. Go computes `float32` steps in `float64` and rounds at the end.

## Accuracy

The Go results come from the same steps as the Rust results. They are not bit for bit the same: the last bits can differ, because Go and Rust compute `exp` and `log` in different ways.
The Rust results of the 21 core functions were compared with mpmath at 60 or more digits, in 7,196 rows. The largest error is 18.44 times `eps` times a scale that includes the sensitivity of the input. This is not an error bound in ulp.
The Go tests compare each tested result with the same reference rows and hold it within the tolerance of the row. These checks cover the tested inputs. They are not a bound over the whole domain.

## Release notes

Newest first. Only changes that a Go user can see are here. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.md).

- Unreleased: plain-language pages for the library and for each function.
- 0.1.1 (2026-12-08): the Go module has all 44 functions of the library. The module is not in a registry yet. Build it from a checkout.
- 0.1.0 (2026-12-08): the Rust crate has 21 functions. The Go module ports them.

## Help

Open an issue at [the issues page](https://github.com/ricemath/ricemath-special/issues).

## Technical notes

- Each release of the module is the git tag `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [the Go changelog](https://github.com/ricemath/ricemath-special/blob/main/go/CHANGELOG.md).
- A product that feeds a sum is written `T(x*y) + z`. The conversion forces rounding of the product, so that no processor joins the product and the sum into one step.
- More on how the package is made, the tests and the cgo package: [docs/go.md](https://github.com/ricemath/ricemath-special/blob/main/docs/go.md) and [pkg.go.dev](https://pkg.go.dev/ricemath.com/special).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
