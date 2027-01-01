# special, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/special.svg)](https://pkg.go.dev/ricemath.com/special)

Package `special` is the Go version of `ricemath-special`. It has 44 functions, for `float32` and `float64`.

This library calculates special functions. A special function is a named formula that many sciences need and that has no simple form. The library works on real numbers, for `f32` and `f64`.
Many tests in statistics use these functions. For example, a p-value of a chi-squared test is one call to `gamma_q`.
An engineer can use the library to turn a chance into a limit. For example: a part fails with a gamma-distributed life. Which life do 99 of 100 parts reach? Call `gamma_q_inv(a, 0.99)` and scale the result.
A scientist can use it to scale a very large factorial, for example `ln_gamma(1000.0)`.
Each function checks its inputs. When an input is not valid, the function returns an error and not a wrong number.
The library needs no other package. It allocates no memory and it works without the standard library.

## Bulk catalogue

With the `ricemath_capi` build tag, `specialcgo.FunctionCount()` returns the number of bulk functions.
`specialcgo.FunctionName(id)` returns the C name for an id from zero through count minus one;
an invalid id returns an error wrapping `special.ErrBulkCall`.
`specialcgo.Statistics.Merge` joins summaries when both objects request only a summary.
The pure Go character API uses `NewDirichletCharacter`, its `IsPrincipal`, `IsEven`, `Order` and
`Conductor` methods, and `DirichletValue` to evaluate the character.

## Install

Install the Go module with `go get ricemath.com/special@v0.1.2`. To build it from a checkout of the repository instead:

```sh
git clone https://github.com/ricemath/ricemath-special.git
cd your-project
go mod edit -require=ricemath.com/special@v0.1.2 -replace=ricemath.com/special=../ricemath-special/go
```

- Go 1.24 or later is needed.
- The package is pure Go. It needs no cgo, no C compiler and no other module.
- It runs on every platform that Go supports.

Import it with the line `import special "ricemath.com/special"`.

## Quick start

This program gets a result:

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

This program shows an error. `ErfInv` accepts only values from -1 to 1:

```go
package main

import (
	"errors"
	"fmt"

	special "ricemath.com/special"
)

func main() {
	_, err := special.ErfInv(2.0)
	var invalid *special.InvalidInputError
	switch {
	case errors.As(err, &invalid):
		fmt.Printf("invalid input %s: %s\n", invalid.Name, invalid.Reason)
	case errors.Is(err, special.ErrNoValue):
		fmt.Println("no value")
	}
}
```

```text
invalid input p: must be finite and inside the domain of the function
```

## Bulk call

`special.CallArray(name, columns ...[]float64)` calls one function of the bulk table for every row of the
input columns. The loop is inside the library. It gives `value []float64`, `status []int32` and an error.
A bad row has NaN and its code in the status (0 value, 1 invalid input, 2 no value, 3 no convergence). A
column of length 1 is used for every row. A mistake in the call itself (unknown name, wrong column count,
columns of other lengths) gives an error that wraps `special.ErrBulkCall`. This module has 41 of the 47
functions of the table; the six real-order Bessel functions are not in it. The package `specialcgo` has the
same call and makes one C call for the whole column. See [bulk data](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/bulk-data.md).

```go
value, status, err := special.CallArray("gamma_p", []float64{2.5}, []float64{0.5, 1, 2, 4})
```

## Functions

Every function returns `(T, error)`. `T` is `float32` or `float64`. The type of the inputs sets `T`. Do not use the value when the error is not nil.

| Rust function | Go function |
|---|---|
| `beta` | [`Beta`](#beta) |
| `ln_beta` | [`LnBeta`](#ln_beta) |
| `beta_inc_inv` | [`BetaIncInv`](#beta_inc_inv) |
| `erf` | [`Erf`](#erf) |
| `erfc` | [`Erfc`](#erfc) |
| `erf_inv` | [`ErfInv`](#erf_inv) |
| `erfc_inv` | [`ErfcInv`](#erfc_inv) |
| `normal_quantile` | [`NormalQuantile`](#normal_quantile) |
| `normal_quantile_upper` | [`NormalQuantileUpper`](#normal_quantile_upper) |
| `ln_normal_quantile` | [`LnNormalQuantile`](#ln_normal_quantile) |
| `erfcx` | [`Erfcx`](#erfcx) |
| `dawson` | [`Dawson`](#dawson) |
| `erfi` | [`Erfi`](#erfi) |
| `ln_erfc` | [`LnErfc`](#ln_erfc) |
| `normal_cdf` | [`NormalCdf`](#normal_cdf) |
| `ln_normal_cdf` | [`LnNormalCdf`](#ln_normal_cdf) |
| `gamma` | [`Gamma`](#gamma) |
| `ln_gamma` | [`LnGamma`](#ln_gamma) |
| `gamma_sign` | [`GammaSign`](#gamma_sign) |
| `gamma_p_inv` | [`GammaPInv`](#gamma_p_inv) |
| `gamma_q_inv` | [`GammaQInv`](#gamma_q_inv) |
| `gamma_ratio` | [`GammaRatio`](#gamma_ratio) |
| `pochhammer` | [`Pochhammer`](#pochhammer) |
| `binomial` | [`Binomial`](#binomial) |
| `ln_binomial` | [`LnBinomial`](#ln_binomial) |
| `ln_pochhammer` | [`LnPochhammer`](#ln_pochhammer) |
| `beta_inc` | [`BetaInc`](#beta_inc) |
| `beta_inc_c` | [`BetaIncC`](#beta_inc_c) |
| `student_t_cdf` | [`StudentTCdf`](#student_t_cdf) |
| `f_cdf` | [`FCdf`](#f_cdf) |
| `f_sf` | [`FSf`](#f_sf) |
| `binomial_cdf` | [`BinomialCdf`](#binomial_cdf) |
| `expint_en` | [`ExpintEn`](#expint_en) |
| `expint_e1` | [`ExpintE1`](#expint_e1) |
| `gamma_p` | [`GammaP`](#gamma_p) |
| `gamma_q` | [`GammaQ`](#gamma_q) |
| `digamma` | [`Digamma`](#digamma) |
| `trigamma` | [`Trigamma`](#trigamma) |
| `polygamma` | [`Polygamma`](#polygamma) |
| `hurwitz_zeta` | [`HurwitzZeta`](#hurwitz_zeta) |
| `zeta` | [`Zeta`](#zeta) |
| `zetac` | [`Zetac`](#zetac) |
| `dilog` | [`Dilog`](#dilog) |
| `dirichlet_eta` | [`DirichletEta`](#dirichlet_eta) |

### `beta`

- **In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

- **Call:** `func Beta[T Float](a, b T) (T, error)`. Call `special.Beta(a, b)` for `float64`. Call `special.Beta[float32](a, b)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |
| `b` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b). The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `a` or `b` is not finite or not above 0. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The result is larger than the biggest number of the type. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.Beta(2.0, 3.0)
fmt.Printf("%.10g\n", value)
```

```text
0.08333333333
```

- **Method:** It uses the gamma method, in a form that does not overflow for large `a` and `b`.

### `ln_beta`

- **In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

- **Call:** `func LnBeta[T Float](a, b T) (T, error)`. Call `special.LnBeta(a, b)` for `float64`. Call `special.LnBeta[float32](a, b)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |
| `b` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of ln(beta(a, b)). The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `a` or `b` is not finite or not above 0. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The result is not finite in the type. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.LnBeta(2.0, 3.0)
fmt.Printf("%.10g\n", value)
```

```text
-2.48490665
```

- **Method:** It uses the log-gamma method, in a form that keeps its accuracy for large `a` and `b`.

### `beta_inc_inv`

- **In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

- **Call:** `func BetaIncInv[T Float](a, b, p T) (T, error)`. Call `special.BetaIncInv(a, b, p)` for `float64`. Call `special.BetaIncInv[float32](a, b, p)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |
| `b` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |
| `p` | `T` (`float32` or `float64`) | no unit | A chance | It must be finite and from 0 to 1. Do not use percent. |

- **Result:** `T`, the same type as the inputs. It has no unit. The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `a`, `b` or `p` is not valid. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The solver does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `special.ErrNoValue` (type `*NoValueError`): A step has no finite value. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.BetaIncInv(2.0, 3.0, 0.5248)
fmt.Printf("%.10g\n", value)
```

```text
0.4
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `erf`

- **In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

- **Call:** `func Erf[T Float](x T) (T, error)`. Call `special.Erf(x)` for `float64`. Call `special.Erf[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | A real number | It must be finite. |

- **Result:** `T`, the same type as the inputs. It has no unit. A value from -1 to 1. It is 0 at `x = 0`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite. Give a finite input inside the limits above.
- **Example:**

```go
value, _ := special.Erf(0.5)
fmt.Printf("%.10g\n", value)
```

```text
0.5204998778
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erfc`

- **In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

- **Call:** `func Erfc[T Float](x T) (T, error)`. Call `special.Erfc(x)` for `float64`. Call `special.Erfc[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | A real number | It must be finite. |

- **Result:** `T`, the same type as the inputs. It has no unit. A value from 0 to 2. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite. Give a finite input inside the limits above.
- **Example:**

```go
value, _ := special.Erfc(0.5)
fmt.Printf("%.10g\n", value)
```

```text
0.4795001222
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `erf_inv`

- **In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

- **Call:** `func ErfInv[T Float](p T) (T, error)`. Call `special.ErfInv(p)` for `float64`. Call `special.ErfInv[float32](p)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` (`float32` or `float64`) | no unit | A value of the error function | It must be finite and from -1 to 1. |

- **Result:** `T`, the same type as the inputs. It has no unit. The `x` with `erf(x) = p`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `p` is not finite or is outside -1 to 1. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps. Try a less extreme input. If the input is valid, report the case on the issues page.
- **Example:**

```go
value, _ := special.ErfInv(0.5)
fmt.Printf("%.10g\n", value)
```

```text
0.4769362762
```

- **Method:** A bracketed Newton solver on `erf` or `erfc`, with a symmetry rule for negative `p`.

### `erfc_inv`

- **In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

- **Call:** `func ErfcInv[T Float](q T) (T, error)`. Call `special.ErfcInv(q)` for `float64`. Call `special.ErfcInv[float32](q)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` (`float32` or `float64`) | no unit | A value of the complementary error function | It must be finite and from 0 to 2. |

- **Result:** `T`, the same type as the inputs. It has no unit. The `x` with `erfc(x) = q`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `q` is not finite or is outside 0 to 2. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps. Try a less extreme input. If the input is valid, report the case on the issues page.
- **Example:**

```go
value, _ := special.ErfcInv(0.5)
fmt.Printf("%.10g\n", value)
```

```text
0.4769362762
```

- **Method:** A bracketed Newton solver on `erfc`, with a symmetry rule for `q` above 1.

### `normal_quantile`

- **In plain words:** Gives the value `x` where the standard normal curve has a lower tail of `p`. Use it to turn a chance into a z-score.

- **Call:** `func NormalQuantile[T Float](p T) (T, error)`. Call `special.NormalQuantile(p)` for `float64`. Call `special.NormalQuantile[float32](p)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` (`float32` or `float64`) | no unit | A chance | It must be finite and from 0 to 1. |

- **Result:** `T`, the same type as the inputs. It has no unit. The `x` with Phi(x) = p. Phi is the standard normal distribution function. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `p` is not finite or is outside 0 to 1. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): `p` is 0 or 1 (the answer is infinite). Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
- **Example:**

```go
value, _ := special.NormalQuantile(0.975)
fmt.Printf("%.10g\n", value)
```

```text
1.959963985
```

- **Method:** The inverse of the error function, scaled by the square root of 2.

### `normal_quantile_upper`

- **In plain words:** Gives the value `x` where the standard normal curve has an upper tail of `q`. Use it for one-sided limits from a small chance.

- **Call:** `func NormalQuantileUpper[T Float](q T) (T, error)`. Call `special.NormalQuantileUpper(q)` for `float64`. Call `special.NormalQuantileUpper[float32](q)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` (`float32` or `float64`) | no unit | An upper-tail chance | It must be finite and from 0 to 1. |

- **Result:** `T`, the same type as the inputs. It has no unit. The `x` with 1 - Phi(x) = q. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `q` is not finite or is outside 0 to 1. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): `q` is 0 or 1. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
- **Example:**

```go
value, _ := special.NormalQuantileUpper(0.025)
fmt.Printf("%.10g\n", value)
```

```text
1.959963985
```

- **Method:** The inverse of the complementary error function, scaled by the square root of 2.

### `ln_normal_quantile`

- **In plain words:** Gives the value `x` where the natural logarithm of the lower tail of the standard normal curve is `ln_p`. Use it when the chance is too small to store.

- **Call:** `func LnNormalQuantile[T Float](ln_p T) (T, error)`. Call `special.LnNormalQuantile(ln_p)` for `float64`. Call `special.LnNormalQuantile[float32](ln_p)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ln_p` | `T` (`float32` or `float64`) | no unit | The natural logarithm of a chance | It must be finite and not positive. |

- **Result:** `T`, the same type as the inputs. It has no unit. The `x` with ln(Phi(x)) = ln_p. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `ln_p` is not finite or is positive. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): `ln_p` is 0. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
- **Example:**

```go
value, _ := special.LnNormalQuantile(-0.05)
fmt.Printf("%.10g\n", value)
```

```text
1.656892797
```

- **Method:** An inverse of the logarithm of the normal distribution function.

### `erfcx`

- **In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

- **Call:** `func Erfcx[T Float](x T) (T, error)`. Call `special.Erfcx(x)` for `float64`. Call `special.Erfcx[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | A real number | It must be finite. |

- **Result:** `T`, the same type as the inputs. It has no unit. A positive value. It is 1 at `x = 0`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The result is larger than the biggest number of the type, for a very negative `x`. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The continued fraction does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
- **Example:**

```go
value, _ := special.Erfcx(2.0)
fmt.Printf("%.10g\n", value)
```

```text
0.2553956763
```

- **Method:** A power series for small `|x|` and a continued fraction for large `|x|`.

### `dawson`

- **In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

- **Call:** `func Dawson[T Float](x T) (T, error)`. Call `special.Dawson(x)` for `float64`. Call `special.Dawson[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | A real number | It must be finite. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite. Give a finite input inside the limits above.
- **Example:**

```go
value, _ := special.Dawson(1.0)
fmt.Printf("%.10g\n", value)
```

```text
0.5380795069
```

- **Method:** A power series for small `|x|` and an asymptotic series for large `|x|`.

### `erfi`

- **In plain words:** Gives the imaginary error function, erfi(x) = 2 exp(x^2) Dawson(x) / sqrt(pi). It grows fast with `x`.

- **Call:** `func Erfi[T Float](x T) (T, error)`. Call `special.Erfi(x)` for `float64`. Call `special.Erfi[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | A real number | It must be finite. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of erfi at `x`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The result is larger than the biggest number of the type. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.Erfi(1.0)
fmt.Printf("%.10g\n", value)
```

```text
1.650425759
```

- **Method:** The relation to the Dawson function.

### `ln_erfc`

- **In plain words:** Gives the natural logarithm of erfc(x). It keeps the answer exact for large `x`, where erfc is too small to store.

- **Call:** `func LnErfc[T Float](x T) (T, error)`. Call `special.LnErfc(x)` for `float64`. Call `special.LnErfc[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | A real number | It must not be NaN and not minus infinity. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of ln(erfc(x)). The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is NaN or minus infinity. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): `x` is plus infinity or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
- **Example:**

```go
value, _ := special.LnErfc(3.0)
fmt.Printf("%.10g\n", value)
```

```text
-10.72036304
```

- **Method:** A direct calculation for small `x` and the scaled function erfcx for large `x`.

### `normal_cdf`

- **In plain words:** Gives the chance that a standard normal random value is at most `x`. Use it for z-score tests.

- **Call:** `func NormalCdf[T Float](x T) (T, error)`. Call `special.NormalCdf(x)` for `float64`. Call `special.NormalCdf[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | A real number | It must be finite. |

- **Result:** `T`, the same type as the inputs. It has no unit. A value from 0 to 1: Phi(x) = erfc(-x / sqrt(2)) / 2. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
- **Example:**

```go
value, _ := special.NormalCdf(1.96)
fmt.Printf("%.10g\n", value)
```

```text
0.9750021049
```

- **Method:** The relation Phi(x) = erfc(-x / sqrt(2)) / 2.

### `ln_normal_cdf`

- **In plain words:** Gives the natural logarithm of the standard normal distribution function. Use it when the chance is too small to store.

- **Call:** `func LnNormalCdf[T Float](x T) (T, error)`. Call `special.LnNormalCdf(x)` for `float64`. Call `special.LnNormalCdf[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | A real number | It must be finite. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of ln(Phi(x)). The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
- **Example:**

```go
value, _ := special.LnNormalCdf(-10.0)
fmt.Printf("%.10g\n", value)
```

```text
-53.23128515
```

- **Method:** The relation ln(Phi(x)) = ln(erfc(-x / sqrt(2))) - ln(2).

### `gamma`

- **In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

- **Call:** `func Gamma[T Float](x T) (T, error)`. Call `special.Gamma(x)` for `float64`. Call `special.Gamma[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | A real number | It must be finite (not NaN and not infinite). |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of gamma at `x`. It is negative for some negative `x`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): `x` is 0 or a negative whole number. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.Gamma(5.0)
fmt.Printf("%.10g\n", value)
```

```text
24
```

- **Method:** Stirling series for large `x`, a reflection formula for negative `x`, and a recurrence to move small `x` up.

### `ln_gamma`

- **In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

- **Call:** `func LnGamma[T Float](x T) (T, error)`. Call `special.LnGamma(x)` for `float64`. Call `special.LnGamma[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | A real number | It must be finite. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): `x` is 0 or a negative whole number. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.LnGamma(1000.0)
fmt.Printf("%.10g\n", value)
```

```text
5905.220423
```

- **Method:** Stirling series for large `x`, and a reflection formula and a recurrence for the other values.

### `gamma_sign`

- **In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

- **Call:** `func GammaSign[T Float](x T) (T, error)`. Call `special.GammaSign(x)` for `float64`. Call `special.GammaSign[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | A real number | It must be finite. |

- **Result:** `T`, the same type as the inputs. It has no unit. `1` if gamma(x) is positive, `-1` if it is negative. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): `x` is 0 or a negative whole number. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.GammaSign(-1.5)
fmt.Printf("%.10g\n", value)
```

```text
1
```

- **Method:** It looks at the sign of `x` and at the integer part of `x`, because gamma changes sign between each pair of negative whole numbers.

### `gamma_p_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

- **Call:** `func GammaPInv[T Float](a, p T) (T, error)`. Call `special.GammaPInv(a, p)` for `float64`. Call `special.GammaPInv[float32](a, p)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |
| `p` | `T` (`float32` or `float64`) | no unit | A chance | It must be finite and from 0 to 1. |

- **Result:** `T`, the same type as the inputs. It has no unit. The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `a` or `p` is not valid. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
- **Example:**

```go
value, _ := special.GammaPInv(2.0, 0.5)
fmt.Printf("%.10g\n", value)
```

```text
1.67834699
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_q_inv`

- **In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

- **Call:** `func GammaQInv[T Float](a, q T) (T, error)`. Call `special.GammaQInv(a, q)` for `float64`. Call `special.GammaQInv[float32](a, q)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |
| `q` | `T` (`float32` or `float64`) | no unit | A chance | It must be finite and from 0 to 1. |

- **Result:** `T`, the same type as the inputs. It has no unit. The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `a` or `q` is not valid. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
- **Example:**

```go
value, _ := special.GammaQInv(2.0, 0.99)
fmt.Printf("%.10g\n", value)
```

```text
0.1485547403
```

- **Method:** A bracketed Newton solver that works with the smaller of the two tails.

### `gamma_ratio`

- **In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

- **Call:** `func GammaRatio[T Float](a, b T) (T, error)`. Call `special.GammaRatio(a, b)` for `float64`. Call `special.GammaRatio[float32](a, b)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`float32` or `float64`) | no unit | No unit | It must be finite and greater than 0. |
| `b` | `T` (`float32` or `float64`) | no unit | No unit | It must be finite and greater than 0. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of gamma(a) / gamma(b). The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `a` or `b` is not finite or not above 0. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The result is larger than the biggest number of the type. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.GammaRatio(10.5, 10.0)
fmt.Printf("%.10g\n", value)
```

```text
3.123011433
```

- **Method:** It takes the difference of two log-gamma values in a way that loses few digits.

### `pochhammer`

- **In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

- **Call:** `func Pochhammer[T Float](x, n T) (T, error)`. Call `special.Pochhammer(x, n)` for `float64`. Call `special.Pochhammer[float32](x, n)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | Start of the product | It must be finite and greater than 0. |
| `n` | `T` (`float32` or `float64`) | no unit | Count of factors | It must be finite and at least 0. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of gamma(x + n) / gamma(x). The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite or not above 0. Give a finite input inside the limits above.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `n` is not finite or below 0. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The result is larger than the biggest number of the type. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.Pochhammer(3.0, 4.0)
fmt.Printf("%.10g\n", value)
```

```text
360
```

- **Method:** It uses the gamma ratio method.

### `binomial`

- **In plain words:** Gives the binomial coefficient: the number of ways to choose `k` items from `n`. It also works for numbers that are not whole.

- **Call:** `func Binomial[T Float](n, k T) (T, error)`. Call `special.Binomial(n, k)` for `float64`. Call `special.Binomial[float32](n, k)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `T` (`float32` or `float64`) | no unit | The number of items | It must be finite and greater than -1. |
| `k` | `T` (`float32` or `float64`) | no unit | The number chosen | It must be finite and greater than -1, and n - k must be greater than -1. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of C(n, k). The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `n` or `k` is not finite or is out of range. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The result is larger than the biggest number of the type. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.Binomial(5.0, 2.0)
fmt.Printf("%.10g\n", value)
```

```text
10
```

- **Method:** The relation C(n, k) = 1 / ((n + 1) B(n - k + 1, k + 1)).

### `ln_binomial`

- **In plain words:** Gives the natural logarithm of the binomial coefficient. Use it when the coefficient is too big to store.

- **Call:** `func LnBinomial[T Float](n, k T) (T, error)`. Call `special.LnBinomial(n, k)` for `float64`. Call `special.LnBinomial[float32](n, k)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `T` (`float32` or `float64`) | no unit | The number of items | It must be finite and greater than -1. |
| `k` | `T` (`float32` or `float64`) | no unit | The number chosen | It must be finite and greater than -1, and n - k must be greater than -1. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of ln C(n, k). It is exactly 0 at the ends. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `n` or `k` is not finite or is out of range. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.LnBinomial(50.0, 25.0)
fmt.Printf("%.10g\n", value)
```

```text
32.47055651
```

- **Method:** The relation ln C(n, k) = -ln(n + 1) - ln B(n - k + 1, k + 1).

### `ln_pochhammer`

- **In plain words:** Gives the natural logarithm of the rising factorial (x)_n. Use it when (x)_n is too big to store.

- **Call:** `func LnPochhammer[T Float](x, n T) (T, error)`. Call `special.LnPochhammer(x, n)` for `float64`. Call `special.LnPochhammer[float32](x, n)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | The start | It must be finite and greater than 0. |
| `n` | `T` (`float32` or `float64`) | no unit | The number of steps | It must be finite and not negative. It need not be whole. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of ln Gamma(x + n) - ln Gamma(x). It is 0 for `n` = 0. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` or `n` is not valid. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.LnPochhammer(3.0, 4.0)
fmt.Printf("%.10g\n", value)
```

```text
5.886104031
```

- **Method:** The difference of two log-gamma values.

### `beta_inc`

- **In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

- **Call:** `func BetaInc[T Float](a, b, x T) (T, error)`. Call `special.BetaInc(a, b, x)` for `float64`. Call `special.BetaInc[float32](a, b, x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |
| `b` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |
| `x` | `T` (`float32` or `float64`) | no unit | Upper limit | It must be finite and from 0 to 1. |

- **Result:** `T`, the same type as the inputs. It has no unit. A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `a`, `b` or `x` is not valid. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The continued fraction does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `special.ErrNoValue` (type `*NoValueError`): The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.BetaInc(2.0, 3.0, 0.4)
fmt.Printf("%.10g\n", value)
```

```text
0.5248
```

- **Method:** A continued fraction, with a swap of the two shapes when `x` is large.

### `beta_inc_c`

- **In plain words:** Gives the upper tail of the beta distribution: the chance that a beta-distributed value is above `x`. It keeps small tails exact.

- **Call:** `func BetaIncC[T Float](a, b, x T) (T, error)`. Call `special.BetaIncC(a, b, x)` for `float64`. Call `special.BetaIncC[float32](a, b, x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |
| `b` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |
| `x` | `T` (`float32` or `float64`) | no unit | Limit | It must be finite and from 0 to 1. |

- **Result:** `T`, the same type as the inputs. It has no unit. A value from 0 to 1: 1 - beta_inc(a, b, x). The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `a`, `b` or `x` is not valid. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The continued fraction does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `special.ErrNoValue` (type `*NoValueError`): The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.BetaIncC(2.0, 3.0, 0.4)
fmt.Printf("%.10g\n", value)
```

```text
0.4752
```

- **Method:** The same continued fraction as `beta_inc`, taken on the upper side.

### `student_t_cdf`

- **In plain words:** Gives the chance that a Student t random value is at most `t`. Use it for t-tests.

- **Call:** `func StudentTCdf[T Float](df, t T) (T, error)`. Call `special.StudentTCdf(df, t)` for `float64`. Call `special.StudentTCdf[float32](df, t)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `df` | `T` (`float32` or `float64`) | no unit | Degrees of freedom | It must be finite and greater than 0. |
| `t` | `T` (`float32` or `float64`) | no unit | The limit | It must be finite. |

- **Result:** `T`, the same type as the inputs. It has no unit. A value from 0 to 1. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `df` or `t` is not valid. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The beta function does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `special.ErrNoValue` (type `*NoValueError`): The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.StudentTCdf(10.0, 2.228)
fmt.Printf("%.10g\n", value)
```

```text
0.9749941141
```

- **Method:** The incomplete beta function I(df / (df + t^2); df / 2, 1/2), on the smaller tail.

### `f_cdf`

- **In plain words:** Gives the chance that an F random value is at most `x`. Use it for F-tests (analysis of variance).

- **Call:** `func FCdf[T Float](d1, d2, x T) (T, error)`. Call `special.FCdf(d1, d2, x)` for `float64`. Call `special.FCdf[float32](d1, d2, x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `T` (`float32` or `float64`) | no unit | Degrees of freedom of the numerator | It must be finite and greater than 0. |
| `d2` | `T` (`float32` or `float64`) | no unit | Degrees of freedom of the denominator | It must be finite and greater than 0. |
| `x` | `T` (`float32` or `float64`) | no unit | The limit | It must be finite and not negative. |

- **Result:** `T`, the same type as the inputs. It has no unit. A value from 0 to 1. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `d1`, `d2` or `x` is not valid. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The beta function does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `special.ErrNoValue` (type `*NoValueError`): The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.FCdf(3.0, 10.0, 3.71)
fmt.Printf("%.10g\n", value)
```

```text
0.9500574946
```

- **Method:** The incomplete beta function I(d1 x / (d2 + d1 x); d1 / 2, d2 / 2).

### `f_sf`

- **In plain words:** Gives the chance that an F random value is above `x`. It is the p-value of an F-test and it keeps small tails exact.

- **Call:** `func FSf[T Float](d1, d2, x T) (T, error)`. Call `special.FSf(d1, d2, x)` for `float64`. Call `special.FSf[float32](d1, d2, x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d1` | `T` (`float32` or `float64`) | no unit | Degrees of freedom of the numerator | It must be finite and greater than 0. |
| `d2` | `T` (`float32` or `float64`) | no unit | Degrees of freedom of the denominator | It must be finite and greater than 0. |
| `x` | `T` (`float32` or `float64`) | no unit | The limit | It must be finite and not negative. |

- **Result:** `T`, the same type as the inputs. It has no unit. A value from 0 to 1: 1 - f_cdf(d1, d2, x). The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `d1`, `d2` or `x` is not valid. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The beta function does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `special.ErrNoValue` (type `*NoValueError`): The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.FSf(3.0, 10.0, 3.71)
fmt.Printf("%.10g\n", value)
```

```text
0.04994250539
```

- **Method:** The upper tail of the incomplete beta function.

### `binomial_cdf`

- **In plain words:** Gives the chance of at most `k` successes in `n` tries, when each try succeeds with chance `p`.

- **Call:** `func BinomialCdf[T Float](k, n, p T) (T, error)`. Call `special.BinomialCdf(k, n, p)` for `float64`. Call `special.BinomialCdf[float32](k, n, p)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `T` (`float32` or `float64`) | no unit | The number of successes | It must be a finite whole number. |
| `n` | `T` (`float32` or `float64`) | no unit | The number of tries | It must be a finite whole number, not negative. |
| `p` | `T` (`float32` or `float64`) | no unit | The chance of one success | It must be from 0 to 1. |

- **Result:** `T`, the same type as the inputs. It has no unit. A value from 0 to 1. It is 0 below the support and 1 at or above `n`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `k`, `n` or `p` is not valid. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The beta function does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `special.ErrNoValue` (type `*NoValueError`): The result is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.BinomialCdf(3.0, 10.0, 0.5)
fmt.Printf("%.10g\n", value)
```

```text
0.171875
```

- **Method:** The relation P(X <= k) = 1 - I(p; k + 1, n - k) with the incomplete beta function.

### `expint_en`

- **In plain words:** Gives the exponential integral E_n(x): the integral from 1 to infinity of exp(-x t) / t^n. It appears in heat flow and radiation transport.

- **Call:** `func ExpintEn[T Float](n uint32, x T) (T, error)`. Call `special.ExpintEn(n, x)` for `float64`. Call `special.ExpintEn[float32](n, x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | no unit | The order | a whole number, the order, a whole number from 0 to 1000. It has no unit. |
| `x` | `T` (`float32` or `float64`) | no unit | The argument | It must be finite and not negative. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of E_n(x). The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `n` is more than 1000, or `x` is not finite or is negative. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The value has a pole, or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
- **Example:**

```go
value, _ := special.ExpintEn(2, 1.5)
fmt.Printf("%.10g\n", value)
```

```text
0.07310078654
```

- **Method:** A series for small `x` and a continued fraction for large `x`.

### `expint_e1`

- **In plain words:** Gives the exponential integral E_1(x): the integral from `x` to infinity of exp(-t) / t.

- **Call:** `func ExpintE1[T Float](x T) (T, error)`. Call `special.ExpintE1(x)` for `float64`. Call `special.ExpintE1[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | The argument | It must be finite and not negative. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of E_1(x). It is the same as `expint_en` with `n` = 1. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite or is negative. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): `x` is 0 (a pole) or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): The iteration does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
- **Example:**

```go
value, _ := special.ExpintE1(1.0)
fmt.Printf("%.10g\n", value)
```

```text
0.2193839344
```

- **Method:** The method of `expint_en` with `n` = 1.

### `gamma_p`

- **In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

- **Call:** `func GammaP[T Float](a, x T) (T, error)`. Call `special.GammaP(a, x)` for `float64`. Call `special.GammaP[float32](a, x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |
| `x` | `T` (`float32` or `float64`) | no unit | Upper limit | It must be finite and at least 0. |

- **Result:** `T`, the same type as the inputs. It has no unit. A value from 0 to 1 (the regularized lower incomplete gamma function). The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `a` is not finite or not above 0. Give a finite input inside the limits above.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite or is negative. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): A series or fraction does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `special.ErrNoValue` (type `*NoValueError`): The tail is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.GammaP(2.0, 1.5)
fmt.Printf("%.10g\n", value)
```

```text
0.4421745996
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `gamma_q`

- **In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

- **Call:** `func GammaQ[T Float](a, x T) (T, error)`. Call `special.GammaQ(a, x)` for `float64`. Call `special.GammaQ[float32](a, x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` (`float32` or `float64`) | no unit | Shape | It must be finite and greater than 0. |
| `x` | `T` (`float32` or `float64`) | no unit | Lower limit | It must be finite and at least 0. |

- **Result:** `T`, the same type as the inputs. It has no unit. A value from 0 to 1. It is `1 - gamma_p(a, x)`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `a` is not finite or not above 0. Give a finite input inside the limits above.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite or is negative. Give a finite input inside the limits above.
  - `special.ErrNoConvergence` (type `*NoConvergenceError`): A series or fraction does not converge. Try a less extreme input. If the input is valid, report the case on the issues page.
  - `special.ErrNoValue` (type `*NoValueError`): The tail is not finite. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.GammaQ(2.0, 1.5)
fmt.Printf("%.10g\n", value)
```

```text
0.5578254004
```

- **Method:** A power series for small `x` and a continued fraction for large `x`.

### `digamma`

- **In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

- **Call:** `func Digamma[T Float](x T) (T, error)`. Call `special.Digamma(x)` for `float64`. Call `special.Digamma[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | A real number | It must be finite. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of digamma at `x`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): `x` is 0 or a negative whole number. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.Digamma(1.0)
fmt.Printf("%.10g\n", value)
```

```text
-0.5772156649
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `trigamma`

- **In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

- **Call:** `func Trigamma[T Float](x T) (T, error)`. Call `special.Trigamma(x)` for `float64`. Call `special.Trigamma[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | A real number | It must be finite. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of trigamma at `x`. It is positive for `x > 0`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): `x` is 0 or a negative whole number. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.Trigamma(1.0)
fmt.Printf("%.10g\n", value)
```

```text
1.644934067
```

- **Method:** A recurrence moves `x` up to 10 or more, then an asymptotic series gives the value; a reflection formula handles negative `x`.

### `polygamma`

- **In plain words:** Gives the derivative of digamma of order `n`. Order 0 is digamma and order 1 is trigamma.

- **Call:** `func Polygamma[T Float](n uint32, x T) (T, error)`. Call `special.Polygamma(n, x)` for `float64`. Call `special.Polygamma[float32](n, x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32` | no unit | The order | a whole number, the order, a whole number from 0 to 64. It has no unit. |
| `x` | `T` (`float32` or `float64`) | no unit | The argument | It must be finite. For `n` above 1 it must be greater than 0. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of the `n`-th derivative of digamma at `x`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `n` is more than 64, or `x` is not valid. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): `x` is a pole, or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.Polygamma(2, 1.5)
fmt.Printf("%.10g\n", value)
```

```text
-0.8287966442
```

- **Method:** A recurrence and an asymptotic series.

### `hurwitz_zeta`

- **In plain words:** Gives the Hurwitz zeta function: the sum of (q + k) to the power -s, for k = 0, 1, 2 and so on.

- **Call:** `func HurwitzZeta[T Float](s, q T) (T, error)`. Call `special.HurwitzZeta(s, q)` for `float64`. Call `special.HurwitzZeta[float32](s, q)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `T` (`float32` or `float64`) | no unit | The exponent | It must be finite and greater than 1. |
| `q` | `T` (`float32` or `float64`) | no unit | The offset | It must be finite and greater than 0. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of the sum. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `s` or `q` is not valid. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.HurwitzZeta(2.0, 1.5)
fmt.Printf("%.10g\n", value)
```

```text
0.9348022005
```

- **Method:** The Euler-Maclaurin summation.

### `zeta`

- **In plain words:** Gives the Riemann zeta function: the sum of k to the power -s for k = 1, 2, 3 and so on, continued to all real `s`.

- **Call:** `func Zeta[T Float](s T) (T, error)`. Call `special.Zeta(s)` for `float64`. Call `special.Zeta[float32](s)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `T` (`float32` or `float64`) | no unit | The exponent | It must be finite and not equal to 1. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of zeta at `s`. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `s` is not finite. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): `s` is 1 (a pole) or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.Zeta(2.0)
fmt.Printf("%.10g\n", value)
```

```text
1.644934067
```

- **Method:** A direct sum, the Euler-Maclaurin summation, and a reflection formula for negative `s`.

### `zetac`

- **In plain words:** Gives zeta(s) - 1. It keeps small values exact for large `s`.

- **Call:** `func Zetac[T Float](s T) (T, error)`. Call `special.Zetac(s)` for `float64`. Call `special.Zetac[float32](s)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `T` (`float32` or `float64`) | no unit | The exponent | It must be finite and not equal to 1. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of zeta(s) - 1. The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `s` is not finite. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): `s` is 1 (a pole) or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.Zetac(2.0)
fmt.Printf("%.10g\n", value)
```

```text
0.6449340668
```

- **Method:** The method of `zeta`, with the 1 left out.

### `dilog`

- **In plain words:** Gives the dilogarithm Li_2(x): the integral of -ln(1 - t) / t from 0 to `x`.

- **Call:** `func Dilog[T Float](x T) (T, error)`. Call `special.Dilog(x)` for `float64`. Call `special.Dilog[float32](x)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` (`float32` or `float64`) | no unit | The argument | It must be finite and not greater than 1. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of Li_2(x). The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `x` is not finite or is greater than 1. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.Dilog(0.5)
fmt.Printf("%.10g\n", value)
```

```text
0.5822405265
```

- **Method:** A series with inversion and reflection formulas.

### `dirichlet_eta`

- **In plain words:** Gives the Dirichlet eta function: the alternating sum of k to the power -s. It equals (1 - 2^(1 - s)) zeta(s).

- **Call:** `func DirichletEta[T Float](s T) (T, error)`. Call `special.DirichletEta(s)` for `float64`. Call `special.DirichletEta[float32](s)` for `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `T` (`float32` or `float64`) | no unit | The exponent | It must be finite. |

- **Result:** `T`, the same type as the inputs. It has no unit. The value of eta at `s`. At `s` = 1 it is ln(2). The value is 0 when the error is not nil.
- **Errors:** The error tests with `errors.Is`. Use `errors.As` to read the fields.
  - `special.ErrInvalidInput` (type `*InvalidInputError`): `s` is not finite. Give a finite input inside the limits above.
  - `special.ErrNoValue` (type `*NoValueError`): The factor or the result overflows. Use an input where the result exists: not at a pole, and not so large that the result overflows.
- **Example:**

```go
value, _ := special.DirichletEta(2.0)
fmt.Printf("%.10g\n", value)
```

```text
0.8224670334
```

- **Method:** The relation eta(s) = (1 - 2^(1 - s)) zeta(s).

## Errors

Every function returns an error as its second result. It is nil when the call works.

- `special.ErrInvalidInput` is the category of an input that is not finite or is out of range. The type is `*special.InvalidInputError`. It has the fields `Name` (the input) and `Reason`.
- `special.ErrNoValue` is the category of a pole, an infinite end point or an overflow. The type is `*special.NoValueError`. It has the field `Reason`.
- `special.ErrNoConvergence` is the category of an iteration that used all its steps. The type is `*special.NoConvergenceError`. It has the field `Reason`.

Test the category with `errors.Is(err, special.ErrInvalidInput)`. Use `errors.As` with a pointer to the type to read the fields, as the second quick-start program does.

## Number types

- `Float` is the type set `~float32 | ~float64`. Every function is generic over it.
- A call with plain numbers, such as `special.Erf(0.5)`, uses `float64`.
- Write `special.Gamma[float32](4.5)` to use `float32`. The function then works in single precision (about 7 digits).
- All inputs and results have no unit. All logarithms are natural logarithms.
- `ExpintEn` and `Polygamma` take the order `n` as `uint32`.

```go
value, _ := special.Gamma[float32](4.5)
fmt.Printf("%.10g\n", value)
```

```text
11.63172817
```

## Accuracy

The Go results are not bit-identical to the Rust results. The last bits can differ. The tests compare every result with reference values from a high-precision calculation. Each result stays within the tolerance of its test row. The tests cover the chosen inputs. They are not a bound over the full domain. The largest error of each function is in the [validation report](https://github.com/ricemath/ricemath-special/blob/main/docs/validation-report.json).

## Release notes

Newest first. Only changes that a Go user can see are here.

- **Unreleased:** plain-language descriptions for the library and for each function, in this page.
- The Go package has all 44 functions of the Rust crate and uses only the Go standard library.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-special/blob/main/CHANGELOG.d/_frame.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-special/issues).

## Technical notes

- Releases will be git tags of the form `go/vX.Y.Z`, for example `go/v0.1.2`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- The package is a port of the Rust crate. It uses only the Go standard library.
- The folder `go/cgo` holds tests that call the Rust C library through cgo. They need the build tag `ricemath_capi` and a built C library. They are for a clone of the repository only.
- More notes for maintainers are in [docs/go.md](https://github.com/ricemath/ricemath-special/blob/main/docs/go.md). The package documentation is at https://pkg.go.dev/ricemath.com/special.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
