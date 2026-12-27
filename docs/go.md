# Pure Go package `special`

The module `go/` ports all 44 public Rust functions to pure Go. It uses only the standard library.
The Go package is `special`; its version constant is `Version`.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, float helpers, errors, gamma and fixture reader | done |
| 2 | Beta, gamma ratios, Pochhammer and binomial functions | done |
| 3 | Error functions and normal probabilities | done |
| 4 | Inverse error functions and normal quantiles | done |
| 5 | Incomplete gamma, inverses and exponential integrals | done |
| 6 | Incomplete beta, inverse and distribution functions | done |
| 7 | Polygamma, zeta, dilogarithm and eta functions | done |
| 8 | Document, checked examples and README | done |
| 9 | cgo package | done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/special`.
The package needs no C compiler or third-party module. Install it from the module proxy:

```sh
go get ricemath.com/special@latest
```

See [go/README.md](../go/README.md) for the package files.

Import it as follows:

```go
import special "ricemath.com/special"
```

Call `special.Erf(0.5)` for `float64`, or `special.Erf(float32(0.5))` for `float32`.
Explicit type arguments such as `special.Gamma[float32](4.5)` also select the precision.
Check the returned error before using the value.

## API

Every numeric function returns `(T, error)`, with `T` constrained by the type set `Float`:
`interface{ ~float32 | ~float64 }`. Defined types whose underlying type is `float32` or `float64`
are also accepted. Arguments follow the Rust signature order; `Polygamma` and `ExpintEn` take
an order `n uint32` before their floating argument. All inputs and outputs are dimensionless;
convert physical quantities to dimensionless values before calling. Logarithms are natural logarithms.
The domains and error conditions are documented on each Go function and in the Rust function specs.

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

| Rust type or variant | Go type or sentinel |
|---|---|
| `Float` (`f32`, `f64`) | `Float` (`float32`, `float64`) |
| `Result<T, Error>` | `(T, error)` |
| `Error` | `error`, with one of the three pointer types below |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError { Name, Reason }`, `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError { Reason }`, `ErrNoValue` |
| `Error::NoConvergence { reason }` | `*NoConvergenceError { Reason }`, `ErrNoConvergence` |

`GammaSign` returns the sign in `T`, as in Rust. `BetaInc` is the regularized lower tail;
`BetaIncC` computes its complement directly. `NormalCdf`, `StudentTCdf`, `FCdf` and `BinomialCdf`
return lower probabilities; `FSf` returns the upper F tail. `NormalQuantileUpper` inverts the
upper normal probability. `LnNormalCdf` and `LnNormalQuantile` use log probabilities.
`Binomial` allows real arguments; `BinomialCdf` requires whole counts.

## Errors

Use `errors.Is(err, special.ErrInvalidInput)`, `errors.Is(err, special.ErrNoValue)` or
`errors.Is(err, special.ErrNoConvergence)` to test the category, including through wrapping.
Use `errors.As` with a pointer target (`var detail *special.NoValueError`, then
`errors.As(err, &detail)`) to read its fields. `InvalidInputError` has `Name` and `Reason`;
`NoValueError` and `NoConvergenceError` have `Reason`.

The concrete types implement `error` and `Is`. Their messages preserve the Rust `Display` texts:

| Category | Message template |
|---|---|
| Invalid input | `invalid input {name}: {reason}` |
| No value | `no value: {reason}` |
| No convergence | `no convergence: {reason}` |

Input checks run in signature order before computation. Nonfinite or out-of-domain inputs give
`ErrInvalidInput`; consult the function documentation for endpoint exceptions. Poles, infinite
inverse endpoints and overflow give `ErrNoValue`. An exhausted iteration gives `ErrNoConvergence`.
Underflow rounds, possibly to zero. Do not use the returned numeric value when the error is non-nil.

## Results and bits

The Go functions take the steps of the Rust code. Go's `math` transcendental functions use algorithms
that differ from Rust's `libm`, and the Go wrappers evaluate `float32` transcendental operations in
`float64` before rounding to `float32`. Go results are not bit-identical to Rust results: the last bits
can differ. The Go tests hold every tested result within each fixture row's tolerance, using the same
bounds as the Rust tests. These checks cover the fixture inputs, rather than guarantee a bound over
the full domain.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion forces rounding of the
product to `T`, preventing an architecture from fusing that product and sum into an FMA.

## Tests

From the repository root, `nice -n 10 tools/gate.sh` runs all project checks and ends with
`GATE GREEN` on success. The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`,
and the paired float64/float32 tables under `tests/data/`: `binomial.tsv`, `erfi_normal.tsv`,
`normal_quantile.tsv`, `expint.tsv`, `beta_inc_c.tsv`, `beta_distributions.tsv`, `dilog.tsv`,
`zeta.tsv` and `polygamma_n.tsv` (each also has a `_f32.tsv` file). Each numeric replay retains the Rust oracle (O), scipy (X), and property (P)
bounds where present, including expected errors and monotonicity. Property tests also check
identities, inverse round trips, endpoints and input precedence.

The Go steps of the gate run the following commands from the repository root (the tools must
already be installed; the gate does not download them):

```sh
(cd go && go build ./... && go vet ./...)
gofumpt -l go
goimports -l go
(cd go && staticcheck ./...)
(cd go && golangci-lint run ./...)
(cd go && CGO_ENABLED=1 go test -race -count=1 ./...)
(cd go && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
```

The formatter lists must be empty. `golangci-lint` uses `go/.golangci.yml`. The module has no
`require` entries and no `go.sum`. Without a C compiler the gate runs tests without the race
detector, using `CGO_ENABLED=0`. The pure Go package itself never requires cgo.

The gate also cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian
linux/s390x, then vets linux/s390x:

```sh
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
```

Run only the checked examples and document tests from `go/` with:

```sh
go test -race -run 'Example|Docs' -v ./...
```

`TestDocsGoHoldsTheExample` checks both marked snippets and their output, with document line
numbers for output differences. `TestDocsGoNamesEveryFunction` checks all 44 Rust-to-Go names
against the map in `TestEveryRustFunctionHasAGoFunction`.

## Bulk call

`special.CallArray(name, columns ...[]float64)` calls one function of the bulk table for every row of the
input columns. The loop is inside the library. It gives `value []float64`, `status []int32` and an error.
A bad row has NaN and its code in the status (0 value, 1 invalid input, 2 no value, 3 no convergence). A
column of length 1 is used for every row. A mistake in the call itself (unknown name, wrong column count,
columns of other lengths) gives an error that wraps `special.ErrBulkCall`. This module has 41 of the 47
functions of the table; the six real-order Bessel functions are not in it. The package `specialcgo` has the
same call and makes one C call for the whole column. See [bulk data](guide/bulk-data.md).

Statistics of the results: `specialcgo.CallArrayStats(name, stats, firstRow, values, columns...)` is a second function with a `*Statistics` from `specialcgo.NewStatistics(StatsOptions{...})` (fields `Summary`, `Limits`, `Histogram`, `Groups`; method `Merge`). `CallArray` does not change.

```go
value, status, err := special.CallArray("gamma_p", []float64{2.5}, []float64{0.5, 1, 2, 4})
```

## Example

These snippets are the marked bodies in `go/example_test.go` (package `special_test`).
They use `fmt`, `errors` and the `special` import shown above. The five executable examples
use the first successful row for each function in `tests/fixtures/values.tsv`; the error example
uses that file's first error row, `gamma(171.625)`, which overflows `float64`.
Values print with 10 significant digits (`%.10g`).

```go
value, err := special.Erf(-1e300)
if err != nil {
	fmt.Printf("erf: %v\n", err)
	return
}
fmt.Printf("erf(-1e300) = %.10g\n", value)
```

```go
_, err := special.Gamma(171.625)
fmt.Printf("gamma(171.625): no value = %t\n", errors.Is(err, special.ErrNoValue))
var detail *special.NoValueError
if errors.As(err, &detail) {
	fmt.Printf("reason: %s\n", detail.Reason)
	fmt.Printf("error: %v\n", err)
}
```

<!-- expected output of go/example_test.go -->
```text
erf(-1e300) = -1
gamma(171.625): no value = true
reason: the result is not a finite value of the type
error: no value: the result is not a finite value of the type
```

## Bessel and Airy functions

Bessel functions of integer order `n` (`|n|` at most 100000) and real `x`: `BesselJN`, `BesselYN`,
`BesselIN`, `BesselKN` and the short forms `BesselJ0`, `BesselJ1`, `BesselY0`, `BesselY1`, `BesselI0`,
`BesselI1`, `BesselK0`, `BesselK1`. The scaled forms `BesselINe`, `BesselKNe`, `BesselI0e`, `BesselI1e`,
`BesselK0e`, `BesselK1e` return `exp(-|x|) I_n(x)` and `exp(x) K_n(x)`, so they do not overflow.
`SphericalBesselJ` and `SphericalBesselY` take an order `n` of type `uint32`. `BesselJFill`, `BesselYFill`,
`BesselIFill`, `BesselIeFill`, `BesselKFill` and `BesselKeFill` fill a slice with the orders 0 to `len(out)-1`
in one call. `Y` and `K` need `x > 0`: `x = 0` gives `ErrNoValue` and a negative `x` gives `ErrInvalidInput`.

```go
value, err := special.BesselJN(0, 1.0)
fmt.Printf("J0(1) = %.10g\n", value) // J0(1) = 0.7651976866
```

Airy functions of real `x`: `AiryAi`, `AiryAip` (the derivative), `AiryBi`, `AiryBip`. For `x >= 0` the scaled
forms `AiryAie`, `AiryAipe`, `AiryBie` and `AiryBipe` remove the factor `exp(±2/3 x^(3/2))`. `Airy` and
`AiryScaled` return the four values in an `AiryValues` struct (fields `Ai`, `Aip`, `Bi`, `Bip`).
`AiryAiZeros`, `AiryAipZeros`, `AiryBiZeros` and `AiryBipZeros` fill a slice with the zeros, which are all
negative, nearest to 0 first (at most 100000). `Bi` gives `ErrNoValue` above `x` of about 104 for `float64`;
`Ai` becomes 0 without an error, so use the scaled form there. A non-finite `x` gives `ErrInvalidInput`.

```go
v, err := special.Airy(0.0)
fmt.Printf("Ai(0) = %.10g, Bi(0) = %.10g\n", v.Ai, v.Bi) // Ai(0) = 0.3550280539, Bi(0) = 0.6149266274
```

Both examples are run by `go test` (`ExampleBesselJN`, `ExampleAiry`).

## Bessel functions of real order and Bessel zeros

These functions are a Go translation of the Rust modules `bessel_real` and `bessel_zeros`. They are pure Go.
The plain call comes first: `special.BesselJZero[float64](0, 1)` gives 2.404825557695773, and
`special.BesselJNu(0.5, 1.0)` gives 0.671396707142. The checked examples are `ExampleBesselJZero` and `ExampleBesselJNu` in `go/bessel_real_test.go`.

| Go function | What it computes | Valid input |
|---|---|---|
| `BesselJNu`, `BesselYNu` | J and Y of real order `nu` | `abs(nu)` at most 200, `x` from 0 to 100000 |
| `BesselINu`, `BesselKNu` | modified I and K of real order | same |
| `BesselINuScaled`, `BesselKNuScaled` | exp(-x) I and exp(x) K | same |
| `BesselJYNu`, `BesselIKNu` | `JYPair{J, Y}` and `IKPair{I, K}` | same |
| `BesselJZero`, `BesselYZero`, `BesselJPrimeZero` | k-th positive zero of J, Y and J' of whole order `n` | `n` 0 to 100, `k` 1 to 1000 |
| `BesselJZeros` | fills a slice with the first zeros of J | `n` 0 to 100, at most 1000 values |

A value out of range gives `*InvalidInputError`. A point that the module does not answer gives `*NoValueError`.
The tests replay `tests/data/bessel_real/` and `tests/data/bessel_zeros/` in place with the tolerance of the Rust tests.

## Distribution functions

Tail and quantile functions of named distributions. Each takes plain numbers (no unit; `x`, `scale` and the
gamma quantile share one unit) and returns `(value, error)`. A bad argument gives `ErrInvalidInput` naming
it (shape arguments are checked first); an infinite quantile or an overflow gives `ErrNoValue`.

| Go name | Result |
| --- | --- |
| `Chi2Cdf(x, k)`, `Chi2Sf(x, k)` | chi-square `P(X <= x)` and `P(X > x)` |
| `ChiSquareQuantile(p, k)`, `ChiSquareQuantileUpper(q, k)` | `x` for a lower or upper tail probability |
| `GammaDistCdf(x, shape, scale)`, `GammaDistSf(...)`, `GammaDistQuantile(p, shape, scale)` | gamma distribution |
| `PoissonCdf(k, mean)`, `PoissonSf(k, mean)` | Poisson `P(X <= k)` and `P(X > k)`, whole `k` |
| `StudentTSf(t, df)`, `StudentTPpf(p, df)`, `StudentTTwoSidedQuantile(confidence, df)` | Student t |
| `FQuantile(p, d1, d2)`, `FQuantileUpper(q, d1, d2)` | F distribution |
| `BinomialSf(k, n, p)`, `NegBinomialCdf(k, r, p)` | binomial `P(X > k)`, negative binomial `P(X <= k)` |

The tests replay `tests/data/distributions/distributions.tsv` at the tolerance of the Rust test. All 16 functions
exist in Go; none is left out. `ExampleChi2Cdf` is run by `go test`:

```go
p, _ := special.Chi2Cdf(2.0, 2.0)  // 0.6321205588
t, _ := special.StudentTPpf(0.975, 326.0) // 1.967267522
```

## Lambert W and Faddeeva functions

`LambertW0(x)` is the principal branch W0 of the Lambert W function for `x >= -1/e`. `LambertWm1(x)` is the
branch -1 for `-1/e <= x < 0`. `WrightOmega(x)` is `W0(exp(x))` and does not overflow. `LambertW0Prime`,
`LambertWm1Prime` and `WrightOmegaPrime` give the derivatives. The `Branch` forms (`LambertW0Branch`,
`LambertWm1Branch`, `LambertW0PrimeBranch`, `LambertWm1PrimeBranch`) take `p = x + 1/e` and keep full accuracy
near the branch point. `LambertW0U`, `LambertWm1U` and `WrightOmegaU` take a `Measured` and return a `Result`.
A non-finite `x`, or `x` outside the range, gives `ErrInvalidInput`. `LambertWm1(0)` and the derivatives at the
branch point give `ErrNoValue`.

```go
value, err := special.LambertW0(1.0)
fmt.Printf("W0(1) = %.10g\n", value) // W0(1) = 0.5671432904
```

`FaddeevaW(re, im)`, `ErfComplex`, `ErfcComplex` and `ErfiComplex` take the real and imaginary part of `z`
and return a `Complex[T]` struct (fields `Re`, `Im`). `VoigtProfile(x, sigma, gamma)` is the Voigt line
profile with unit area; `sigma` and `gamma` are not negative. `VoigtProfileDx`, `VoigtProfileDsigma` and
`VoigtProfileDgamma` are the derivatives, and `VoigtProfileU` takes `Measured` values. A non-finite input or a
negative `sigma` or `gamma` gives `ErrInvalidInput`. `ErrNoValue` is returned when `exp(-z^2)` overflows
(for example `FaddeevaW(0, -30)`) and when `sigma` and `gamma` are both 0.

```go
v, err := special.VoigtProfile(0.0, 1.0, 1.0)
fmt.Printf("V(0) = %.10g\n", v) // V(0) = 0.2087092805
```

Both examples are run by `go test` (`ExampleLambertW0`, `ExampleVoigtProfile`).

## Fresnel, sine, cosine and exponential integrals

These functions are a Go translation of the Rust modules `fresnel`, `trig_integrals` and `expint_ei`.
They take `float32` or `float64` and return `(T, error)`. All inputs are plain real numbers with no unit.
The plain call comes first: `special.FresnelC(1.0)` gives 0.779893.

| Go function | What it computes | Valid input |
|---|---|---|
| `FresnelC`, `FresnelS` | C(x) and S(x), odd | finite x |
| `Fresnel` | `FresnelPair{S, C}` | finite x |
| `FresnelF`, `FresnelG` | auxiliary f(x) and g(x) | finite x >= 0 |
| `SinIntegral`, `SinIntegralSi` | Si(x), and si(x) = Si(x) - pi/2 | finite x |
| `CosIntegral` | Ci(x) | finite x > 0 |
| `CosIntegralCin` | Cin(x), even | finite x |
| `SinhIntegral`, `CoshIntegral` | Shi(x) (finite x) and Chi(x) (x > 0) | `NoValue` past about 713 |
| `SinCosIntegral` | `SinCosPair{Si, Ci}` | finite x > 0 |
| `TrigIntegralF`, `TrigIntegralG` | auxiliary f(x) and g(x) | finite x > 0 |
| `ExpintEin`, `ExpintEi`, `ExpintEiScaled` | Ein(x), Ei(x), exp(-x) Ei(x) | finite x; Ei(0) is -Inf |
| `LogIntegral`, `LogIntegralOffset` | li(x) (x >= 0), li(x) - li(2) (x >= 2) | finite x |

A bad input gives `*InvalidInputError` with `Name` "x". A result that is too large gives `*NoValueError`
(`SinhIntegral` and `CoshIntegral` past about 713, `ExpintEi` above about 709.7, `ExpintEin` below about -710).
A pair is a struct with two fields. The tests replay `tests/data/fresnel_trig/fresnel_trig.tsv` and `tests/data/ei/ei.tsv`
in place with the bounds of the Rust tests. For the Fresnel and trigonometric rows the relative bound is 1.05e-15
and not 1e-15, because Go `math.Sin` and `math.Cos` have up to 1 ulp more error than libm.
The forms for measured arguments are not in Go yet: the Go uncertainty code has no rule for them.

```go
c, _ := special.FresnelC(1.0)
p, _ := special.Fresnel(2.5)
si, _ := special.SinIntegral(1.0)
_, err := special.CosIntegral(0.0)
fmt.Printf("C(1) = %.6f\nS(2.5) = %.6f, C(2.5) = %.6f\nSi(1) = %.6f\nCi(0): %v\n", c, p.S, p.C, si, err)
```

The `go test` run checks this output (`ExampleFresnelC`):

```text
C(1) = 0.779893
S(2.5) = 0.619182, C(2.5) = 0.457413
Si(1) = 0.946083
Ci(0): invalid input x: must be finite and greater than 0
```

## Hypergeometric functions, polylogarithm and Fermi-Dirac integrals

The package has these functions of the Rust modules `hyp1f1`, `hyp2f1` and `polylog`, as a native port. Each takes
plain real numbers with no unit and returns `(value, error)`. The plain call comes first: `special.Hyp1F1(1.0, 2.0, 1.0)`
gives 1.718282. The work is done in `float64`; the `float32` form rounds the result.

| Function | Gives | Inputs |
|---|---|---|
| `Hyp1F1`, `Hyp1F1Regularized` | M(a, b, x) and M(a, b, x) / Gamma(b) | `\|a\| <= 50`, `\|b\| <= 100`, `\|x\| <= 700` |
| `LnHyp1F1` | ln\|M\| and the sign of M (two values) | as `Hyp1F1` |
| `HyperU` | U(a, b, x) | `0 < x <= 700`, `\|a\| <= 30`, `\|b\| <= 30` |
| `Hyp2F1`, `Hyp2F1Regularized` | F(a, b; c; x) and F / Gamma(c) | `-1 <= x <= 0.9`, `\|a\|, \|b\| <= 30`, `1e-3 <= \|c\| <= 60` |
| `Polylog` | Li_s(x) | `x <= 1` |
| `FermiDirac`, `FermiDiracMinusHalf`, `FermiDiracHalf`, `FermiDiracThreeHalves` | F_s(x), with the factor 1/Gamma(s+1) | `s > -1` |
| `BoseEinstein` | G_s(x) | `s > -1`, `x < 0` (`x = 0` needs `s > 0`) |

An input that is not finite or is outside its range gives `InvalidInputError` that names `a`, `b`, `c`, `s` or `x`.
A value that the method cannot give within 1e-13 gives `NoValueError` with the reason "not supported". An overflow
gives `NoValueError`. `Polylog`, `FermiDirac` and `BoseEinstein` can also give `NoConvergenceError`.
The tests `go/hyp1f1_test.go`, `go/hyp2f1_test.go` and `go/polylog_test.go` replay the reference files of `tests/data/`
in place with the tolerance of the Rust tests and test invalid input. The `_u`, `_propagate` and `_f32` forms of the
Rust modules are not in Go yet (a later row). The examples `ExampleHyp1F1`, `ExampleHyp2F1` and `ExamplePolylog` in
`go/hypergeometric_example_test.go` are run by `go test`; for instance `special.Polylog(3.0, 0.5)` prints 0.537213 and
`special.Polylog(2.5, 1.01)` gives the error "invalid input x: must be at most 1 (the value is complex above 1)".

## Complex zeta, Hardy Z, zeta zeros and Dirichlet L-functions

These functions are a Go translation of the Rust module `zeta_complex` (`src/zeta_complex/mod.rs`; the method
constants are in `go/zeta_complex_consts.go`, made by `tools/rs_consts_to_go.py`). They take `float32` or
`float64`; the work is done in `float64`. A complex result is a `Complex[T]` struct (fields `Re`, `Im`).
The plain call comes first: `special.ZetaComplex(2.0, 0.0)` gives `Re` 1.644934. All values have no unit.
`t` is in radians of the argument `1/2 + i t`.

| Go function | What it computes | Valid input |
|---|---|---|
| `ZetaComplex(re, im)` | zeta(s) for s = re + i im | `|re| <= 200`, `|im| <= 10000`, not s = 1 |
| `HurwitzZetaComplex(re, im, a)` | Hurwitz zeta(s, a) | `0 <= re <= 200`, `|im| <= 10000`, `0 < a <= 1000` |
| `RiemannSiegelTheta(t)` | theta(t) in radians | `|t| <= 1e6` |
| `HardyZ(t)` | Z(t), real and even | `|t| <= 1e6` |
| `GramPoint(n)` | Gram point g_n | `-1 <= n <= 10001` |
| `ZetaZero(n)` | imaginary part of the n-th zero | `1 <= n <= 10000` |
| `StieltjesGamma(k)` | Stieltjes constant gamma_k | `0 <= k <= 20` |
| `NewDirichletCharacter(q, n)` | the character with the label of Conrey | `1 <= q <= 1000`, `gcd(n, q) = 1` |
| `DirichletValue(chi, m)` | chi(m) as `Complex[T]` | any `m` |
| `DirichletL(re, im, chi)` | L(s, chi) | `0 <= re <= 100`, `|im| <= 1000` |
| `RiemannSiegelThetaU`, `HardyZU` | theta and Z for a `Measured` | `|t| <= 1e6` |

`DirichletCharacter` has the methods `IsPrincipal`, `IsEven`, `Order`, `Conductor` and `Modulus`.
A bad input gives `*InvalidInputError`. `*NoValueError` is returned at the pole `s = 1` (for `DirichletL`
only for the principal character) and when a result is not finite. `ZetaZero` gives `*NoConvergenceError` when
the sign changes in the Gram block do not agree with `n`. The tests replay `tests/data/zeta_complex/` in place
with the bounds of the Rust test `tests/zeta_complex.rs` (`go/zeta_complex_test.go`).

```go
z, _ := special.ZetaComplex(2.0, 0.0)
t, _ := special.ZetaZero[float64](1)
chi, _ := special.NewDirichletCharacter(4, 3)
l, _ := special.DirichletL(2.0, 0.0, chi)
_, err := special.ZetaComplex(1.0, 0.0)
fmt.Printf("zeta(2) = %.6f\nfirst zero t = %.6f\nL(2, chi_4) = %.6f\nzeta(1): %v\n", z.Re, t, l.Re, err)
```

The `go test` run checks this output (`ExampleZetaComplex`):

```text
zeta(2) = 1.644934
first zero t = 14.134725
L(2, chi_4) = 0.915966
zeta(1): no value: zeta has a pole at s = 1
```

## Uncertainty

A guide for all languages: [numbers with an uncertainty](https://github.com/ricemath/ricemath-special/blob/main/docs/guide/numbers-with-an-uncertainty.md).

Plain calls do not change. `special.Erf`, `special.Beta` and every other plain function keep their
signature, error text and result bits. The uncertain forms are separate functions with a `U` or
`Propagate` suffix. They use only the standard library and need no cgo.

| Call | Plain | Uncertain |
|---|---|---|
| One input | `special.Erf(0.5)` returns `(T, error)` | `special.ErfU(special.Measured{Value: 0.5, StdDev: 0.01})` returns a `Result` |
| Two inputs | `special.Beta(2.5, 3.5)` returns `(T, error)` | `special.BetaU(a, b)` for two `Measured` values |
| Slices and correlation | not available | `special.BetaPropagate(values, stdDevs, corr)` returns the gradient |

```go
r := special.BetaU(special.Measured{Value: 2.5, StdDev: 0.1}, special.Measured{Value: 3.5, StdDev: 0.2})
if r.Err != nil {
	fmt.Println(r.Err)
	return
}
fmt.Println(r.Value, r.StdDev, r.Warning)
```

`Result.Value` has the bits of the plain result. `Result.StdDev` comes from the exact gradient.
`Result.Err` holds a typed error (use `errors.As`), and `Result.Warning` shows `near_limit` when an
input is within two standard deviations of a limit. A nil correlation matrix means independent inputs.
Every function that has a `_u` or `_propagate` form in the C header has a `U` or `Propagate` form in
`go/`; the test `tests/go_uncertain_coverage.rs` in the gate checks this. This includes the incomplete gamma and
beta functions and their inverses (`GammaPU`, `GammaQU`, `BetaIncU`, `BetaIncInvU`), `StudentTCdfU`, `FCdfU`, the
Lambert W and Voigt forms, and the normal distribution functions. One plain call and one call with an
uncertainty:

```go
p, err := special.GammaP(2.5, 1.5) // plain call
r := special.GammaPU(special.Measured{Value: 2.5, StdDev: 0.1}, special.Measured{Value: 1.5, StdDev: 0.05})
```

The scope is in [uncertainty-scope.md](uncertainty-scope.md): it records that the
library has no corner or jump seam, so no step output is needed.

## cgo package

Import `ricemath.com/special/cgo`; first run `cargo build --release -p ricemath-special-capi`.
With cgo and a C compiler, its 21 numeric functions return Rust results through the C library; `F32` variants compute in float32. Errors use `special` types with per-call storage. Without cgo, only documentation builds.
Choose pure Go for portability and all 44 functions; choose cgo for exact Rust results. One `go test -run '^$' -bench . -benchtime 1x ./cgo/` run on Intel(R) Xeon(R) CPU @ 2.80GHz:

| Benchmark | ns/op |
|---|---:|
| BenchmarkErfGo | 4791 |
| BenchmarkErfCgo | 22918 |
| BenchmarkDigammaGo | 4571 |
| BenchmarkDigammaCgo | 18386 |
Arguments use each function's first good fixture row; loading is outside the timer. Single-iteration numbers include cold-call overhead, not steady-state speed.

## Stable helper functions

The package has the 20 stable helper functions of the Rust module `stable`: `Log1pExp`, `Log1mExp`, `LogAddExp`, `LogSubExp`, `LogSumExp`, `LogSumExpWeighted`, `Logit`, `Expit`, `LogExpit`, `Xlogy`, `Xlog1py`, `Entr`, `RelEntr`, `Sinc`, `SincPi`, `Cosm1`, `Exprel`, `Powm1`, `Sqrt1pm1`, `Log1pmx` and `Hypot3`. Each is generic over `float32` and `float64`. Inputs are dimensionless numbers. A function with a limited input returns `(value, error)`; a bad input gives an `*InvalidInputError`. `LogSumExp` takes one slice. `LogSumExpWeighted` returns a struct with `Log` (ln of the absolute sum) and `Sign`. Example: `special.Log1pExp(0.0)` is 0.693147 (checked by `go/example_test.go`). The test is `go/stable_test.go`. It replays `tests/data/stable.dat` and `stable_f32.dat` in place and tests `Logit(2)`.

The measured real-order forms `bessel_j_nu_u`, `bessel_y_nu_u`, `bessel_i_nu_u`, `bessel_k_nu_u`,
`bessel_i_nu_scaled_u` and `bessel_k_nu_scaled_u`
are not offered in Go. Its wrapper accepts plain numeric arguments for this family;
it has no adapter for an exact order and a measured x. Use the Rust or C measured API.
