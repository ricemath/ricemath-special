# special

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/special.svg)](https://pkg.go.dev/ricemath.com/special)

Package `special` calculates special functions of real arguments in `float32` and `float64`: the gamma family, error functions, incomplete gamma and beta functions and their inverses, and the polygamma, zeta and dilogarithm functions. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/special@latest
```

Use Go 1.24 or later. The package is pure Go. It needs no cgo and no other module.

## Example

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

## Functions

Every function returns `(T, error)`. `T` is `float32` or `float64`.

| Rust function | Go function |
|---|---|
| `beta` | `Beta` |
| `ln_beta` | `LnBeta` |
| `beta_inc_inv` | `BetaIncInv` |
| `erf` | `Erf` |
| `erfc` | `Erfc` |
| `erf_inv` | `ErfInv` |
| `erfc_inv` | `ErfcInv` |
| `normal_quantile` | `NormalQuantile` |
| `normal_quantile_upper` | `NormalQuantileUpper` |
| `ln_normal_quantile` | `LnNormalQuantile` |
| `erfcx` | `Erfcx` |
| `dawson` | `Dawson` |
| `erfi` | `Erfi` |
| `ln_erfc` | `LnErfc` |
| `normal_cdf` | `NormalCdf` |
| `ln_normal_cdf` | `LnNormalCdf` |
| `gamma` | `Gamma` |
| `ln_gamma` | `LnGamma` |
| `gamma_sign` | `GammaSign` |
| `gamma_p_inv` | `GammaPInv` |
| `gamma_q_inv` | `GammaQInv` |
| `gamma_ratio` | `GammaRatio` |
| `pochhammer` | `Pochhammer` |
| `binomial` | `Binomial` |
| `ln_binomial` | `LnBinomial` |
| `ln_pochhammer` | `LnPochhammer` |
| `beta_inc` | `BetaInc` |
| `beta_inc_c` | `BetaIncC` |
| `student_t_cdf` | `StudentTCdf` |
| `f_cdf` | `FCdf` |
| `f_sf` | `FSf` |
| `binomial_cdf` | `BinomialCdf` |
| `expint_en` | `ExpintEn` |
| `expint_e1` | `ExpintE1` |
| `gamma_p` | `GammaP` |
| `gamma_q` | `GammaQ` |
| `digamma` | `Digamma` |
| `trigamma` | `Trigamma` |
| `polygamma` | `Polygamma` |
| `hurwitz_zeta` | `HurwitzZeta` |
| `zeta` | `Zeta` |
| `zetac` | `Zetac` |
| `dilog` | `Dilog` |
| `dirichlet_eta` | `DirichletEta` |

The types are `Float` (the type set `~float32 | ~float64`), `InvalidInputError`, `NoValueError` and `NoConvergenceError`.

## Errors

Use `errors.Is(err, special.ErrInvalidInput)`, `errors.Is(err, special.ErrNoValue)` or `errors.Is(err, special.ErrNoConvergence)` to test the category. Use `errors.As` with a pointer target to read the fields. Nonfinite or out-of-domain inputs give `ErrInvalidInput`. Poles, infinite inverse endpoints and overflow give `ErrNoValue`. An exhausted iteration gives `ErrNoConvergence`. Do not use the value when the error is not nil.

## Accuracy

The Go results are not bit-identical to the Rust results. The last bits can differ. The tests hold every tested result within the tolerance of its fixture row. These checks cover the fixture inputs. They are not a bound over the full domain.

## Versions

Each release is the git tag `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/special
- https://github.com/ricemath/ricemath-special/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
