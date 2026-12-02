# Pure Go package `special`

The module `go/` ports all 44 public Rust functions to pure Go. It uses only the standard library.
It is not published. The Go package is `special`; its version constant is `Version`.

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

Use Go 1.24 or newer. The module path is `github.com/ricemath/ricemath-special-rust/go`.
The package needs no C compiler or third-party module. Publication is pending; use a clone and add
these lines to your application's `go.mod`, adjusting the local path:

```go.mod
require github.com/ricemath/ricemath-special-rust/go v0.0.0

replace github.com/ricemath/ricemath-special-rust/go => ../ricemath-special-rust/go
```

Import it as follows:

```go
import special "github.com/ricemath/ricemath-special-rust/go"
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

## cgo package

The optional package `github.com/ricemath/ricemath-special-rust/go/cgo` calls the
Rust implementation through the C library. Build the static library from the repository root first:

```sh
cargo build --release -p ricemath-special-capi
```

Then import the package and call its concrete precision variants:

```go
import specialcgo "github.com/ricemath/ricemath-special-rust/go/cgo"

// Inside a function:
y, err := specialcgo.Erf(0.5)       // float64, Rust f64 computation
z, err32 := specialcgo.ErfF32(0.5) // float32, Rust f32 computation
```

The package needs cgo and a C compiler, and links the static library at
`target/release/libricemath_special_capi.a` with `dl`, `pthread`, and `m`.
It wraps the 21 numeric functions declared by the C header in both precisions.
Functions absent from that header remain available only in pure Go; the package
comment lists them. Errors use the same three pointer types and sentinels as
`special`, including the invalid argument name and the reason from Rust.
Every call owns its error record, so concurrent calls have no shared error state.
With `CGO_ENABLED=0`, only the package documentation builds; the callable API is excluded.

One run of `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/`
on an Intel(R) Xeon(R) CPU @ 2.80GHz produced:

| Benchmark | ns/op |
|---|---:|
| `BenchmarkErfGo` | 2617 |
| `BenchmarkErfCgo` | 13670 |
| `BenchmarkDigammaGo` | 1882 |
| `BenchmarkDigammaCgo` | 15768 |

Each benchmark uses the argument of the first successful row for its function in
`values.tsv`; fixture loading is outside the timer. These single-iteration
measurements include cold-call overhead and are not steady-state speed estimates.
Use the default pure Go package for portable builds and all 44 functions. Choose
`specialcgo` when the exact Rust results are needed and a native C/Rust toolchain
is available. The cgo call overhead can dominate inexpensive functions.
