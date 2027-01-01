# ricemath-special for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

This library calculates real special functions for science, engineering and statistics.
It includes gamma and beta functions, error functions, probability tails and their inverses.
Each plain function has a `Double` form and a `Float` form. The `Float` form calculates in float precision.
It is a Swift 6 package for Linux. It calls the C library of this project. The parts for iPhone and Mac are not in this release.

## Install

Build the C library with cargo. Then use the `swift/` folder as a path dependency.

```sh
cargo build --release -p ricemath-special-capi
```

In the `Package.swift` of your program:

```swift
dependencies: [
    .package(path: "../ricemath-special/swift"),
],
targets: [
    .executableTarget(name: "MyProgram", dependencies: [
        .product(name: "RiceMathSpecial", package: "swift"),
    ]),
]
```

Tell the linker where the C library is, and tell the program where to find it when it runs:

```sh
swift build -Xlinker -L -Xlinker ../ricemath-special/target/release \
    -Xlinker -rpath -Xlinker ../ricemath-special/target/release
```

The package is not on a package index. Use the path dependency.

## Example

This program is the file `swift/Sources/RiceMathSpecialExample/main.swift`.

<!-- example:begin -->
```swift
import RiceMathSpecial

// A plain call.
let g = try Special.gamma(5.0)
print("gamma(5) = \(g)")

// A call with a value and a standard deviation.
let r = try Special.erf(Measured(0.5, stdDev: 0.01))
print("erf(0.5) = \(r.value) with standard deviation \(r.stdDev)")
print("note: \(r.note ?? "none")")

// An error: the input is outside the range of the function.
do {
    _ = try Special.erfInv(1.5)
} catch let error as SpecialError {
    print("kind: \(error.kind)")
    print("input: \(error.field)")
}
```

Its output:

<!-- output:begin -->
```text
gamma(5) = 24.0
erf(0.5) = 0.5204998778130465 with standard deviation 0.008787825789354447
note: none
kind: invalidInput
input: p
```

## How to read an error

Each call can throw a `SpecialError`. It has these parts:

- `kind`: an `ErrorKind`. The kinds are `invalidInput`, `noValue`, `noConvergence`, `nullPointer`, `panic`, `unknownError`, `invalidCorrelation` and `unavailable`.
- `field`: the name of the input that caused the error.
- `position`: the place of that input, from 0, or `nil` when no input is named.
- `reason`: a short text that says why.

Use `try` and `catch let error as SpecialError`.

## Results with a standard deviation

A `Measured` value has a `value` and a `stdDev` (standard deviation). It has the same unit as the value.
A call with `Measured` inputs gives a `MeasuredResult` with `value`, `stdDev` and `note`.
Read `note` when you use the result: it is `nil` when there is nothing to report.
Otherwise it says that an input is near a limit of the function, or that the result is not available (then `value` and `stdDev` are NaN).
A `Propagate` call takes an array of `Measured` inputs and an optional correlation matrix (n by n values, row by row).
It also gives the `gradient`: the partial derivatives of the value, one for each input.

<!-- swift-functions:begin -->
## Functions

Each line is one function. `Double` and `Float` are the plain calls, `Measured` takes
values with a standard deviation, and `Propagate` also gives the partial derivatives.
The `Float` and the uncertain forms use the same unit as the `Double` form.

| Function | Forms | Inputs, with units | Result, with unit |
|---|---|---|---|
| `errorKind` | Special.errorKind | real numbers | a real number |
| `errorKindName` | Special.errorKindName | real numbers | a real number |
| `version` | Special.version | real numbers | a real number |
| `gamma` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | The value of gamma at `x` |
| `lnGamma` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | The value of ln(/gamma(x)/) |
| `gammaSign` | Double, Double/Float | `x`: a real number, no unit | `1` if gamma(x) is positive, `-1` if it is negative |
| `digamma` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | The value of digamma at `x` |
| `trigamma` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | The value of trigamma at `x` |
| `erf` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | A value from -1 to 1 |
| `erfc` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | A value from 0 to 2 |
| `erfcx` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | A positive value |
| `dawson` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | The value of Dawson's integral |
| `erfInv` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `p`: a value of the error function, no unit | The `x` with `erf(x) = p` |
| `erfcInv` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `q`: a value of the complementary error function, no unit | The `x` with `erfc(x) = q` |
| `beta` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `a`: shape, no unit; `b`: shape, no unit | The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b) |
| `lnBeta` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `a`: shape, no unit; `b`: shape, no unit | The value of ln(beta(a, b)) |
| `gammaRatio` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `a`: no unit; `b`: no unit | The value of gamma(a) / gamma(b) |
| `pochhammer` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: start of the product, no unit; `n`: count of factors, no unit | The value of gamma(x + n) / gamma(x) |
| `gammaP` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `a`: shape, no unit; `x`: upper limit, no unit | A value from 0 to 1 (the regularized lower incomplete gamma function) |
| `gammaQ` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `a`: shape, no unit; `x`: lower limit, no unit | A value from 0 to 1 |
| `gammaPInv` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `a`: shape, no unit; `p`: a chance, no unit | The `x` with `gamma_p(a, x) = p` |
| `gammaQInv` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `a`: shape, no unit; `q`: a chance, no unit | The `x` with `gamma_q(a, x) = q` |
| `betaInc` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `a`: shape, no unit; `b`: shape, no unit; `x`: upper limit, no unit | A value from 0 to 1 (the regularized incomplete beta function) |
| `betaIncInv` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `a`: shape, no unit; `b`: shape, no unit; `p`: a chance, no unit | The `x` from 0 to 1 with `beta_inc(a, b, x) = p` |
| `chi2Cdf` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `chi2Sf` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `chiSquareQuantile` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `chiSquareQuantileUpper` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `poissonCdf` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `poissonSf` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `studentTSf` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `studentTPpf` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `studentTTwoSidedQuantile` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `gammaDistCdf` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `gammaDistSf` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `gammaDistQuantile` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `fQuantile` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `fQuantileUpper` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `binomialSf` | Double, Double/Float | see the section below | A real number; for a chance, from 0 to 1 |
| `negBinomialCdf` | Double, Double/Float | `x`: a real number, no unit | A real number; for a chance, from 0 to 1 |
| `log1pexp` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `log1mexp` | Double, Double/Float | real numbers | a real number |
| `logaddexp` | Double, Double/Float | real numbers | a real number |
| `logsubexp` | Double, Double/Float | real numbers | a real number |
| `logit` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `expit` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `logExpit` | Double, Double/Float | real numbers | a real number |
| `xlogy` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `xlog1py` | Double, Double/Float | real numbers | a real number |
| `entr` | Double, Double/Float | real numbers | a real number |
| `relEntr` | Double, Double/Float | real numbers | a real number |
| `sinc` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `sincPi` | Double, Double/Float | real numbers | a real number |
| `cosm1` | Double, Double/Float | real numbers | a real number |
| `exprel` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `powm1` | Double, Double/Float | real numbers | a real number |
| `sqrt1pm1` | Double, Double/Float | real numbers | a real number |
| `log1pmx` | Double, Double/Float | real numbers | a real number |
| `hypot3` | Double, Double/Float | real numbers | a real number |
| `logsumexp` | Double, Double/Float | real numbers | a real number |
| `logsumexpWeighted` | Double, Double/Float | real numbers | a real number |
| `erfi` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `lnErfc` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `normalCdf` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `lnNormalCdf` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `normalQuantile` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `normalQuantileUpper` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `lnNormalQuantile` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `binomial` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `lnBinomial` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `lnPochhammer` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `betaIncC` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `studentTCdf` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `fCdf` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `fSf` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `binomialCdf` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `expintEn` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `expintE1` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `polygamma` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `hurwitzZeta` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `zeta` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `zetac` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `dilog` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `dirichletEta` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `struveH0` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `struveH1` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `struveL0` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `struveL1` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | real numbers | a real number |
| `besselJ0` | Double, Double/Float | `x`: a real number, no unit | The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)` |
| `besselJ1` | Double, Double/Float | `x`: a real number, no unit | The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)` |
| `besselY0` | Double, Double/Float | `x`: a real number, no unit | The value of Y. |
| `besselY1` | Double, Double/Float | `x`: a real number, no unit | The value of Y. |
| `besselI0` | Double, Double/Float | `x`: a real number, no unit | The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)` |
| `besselI1` | Double, Double/Float | `x`: a real number, no unit | The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)` |
| `besselI0e` | Double, Double/Float | `x`: a real number, no unit | The scaled value of I. |
| `besselI1e` | Double, Double/Float | `x`: a real number, no unit | The scaled value of I. |
| `besselK0` | Double, Double/Float | `x`: a real number, no unit | The value of K. `K(-n, x) = K(n, x)` |
| `besselK1` | Double, Double/Float | `x`: a real number, no unit | The value of K. `K(-n, x) = K(n, x)` |
| `besselK0e` | Double, Double/Float | `x`: a real number, no unit | The scaled value of K. |
| `besselK1e` | Double, Double/Float | `x`: a real number, no unit | The scaled value of K. |
| `airyAi` | Double, Double/Float | `x`: a real number, no unit, finite | The value `Ai(x)` |
| `airyAip` | Double, Double/Float | `x`: a real number, no unit, finite | The value `Ai'(x)` |
| `airyBi` | Double, Double/Float | `x`: a real number, no unit, finite | The value `Bi(x)` |
| `airyBip` | Double, Double/Float | `x`: a real number, no unit, finite | The value `Bi'(x)` |
| `airyAie` | Double, Double/Float | `x`: a real number, no unit, 0 or greater, finite | The scaled value; it is near `1 / (2 sqrt(pi) x^(1/4))` for large `x` |
| `airyAipe` | Double, Double/Float | `x`: a real number, no unit, 0 or greater, finite | The scaled value |
| `airyBie` | Double, Double/Float | `x`: a real number, no unit, 0 or greater, finite | The scaled value; it is near `1 / (sqrt(pi) x^(1/4))` for large `x` |
| `airyBipe` | Double, Double/Float | `x`: a real number, no unit, 0 or greater, finite | The scaled value |
| `besselJn` | Double, Double/Float | `n`: the order, a whole number with `-100000 <= n <= 100000`; `x`: a real number, no unit, finite | The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)` |
| `besselYn` | Double, Double/Float | `n`: the order, a whole number; `x`: a real number, no unit, greater than 0 | The value of Y. |
| `besselIn` | Double, Double/Float | `n`: the order, a whole number; `x`: a real number, no unit, finite | The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)` |
| `besselIne` | Double, Double/Float | `n`: the order, a whole number; `x`: a real number, no unit, finite | The scaled value of I. |
| `besselKn` | Double, Double/Float | `n`: the order, a whole number; `x`: a real number, no unit, greater than 0 | The value of K. `K(-n, x) = K(n, x)` |
| `besselKne` | Double, Double/Float | `n`: the order, a whole number; `x`: a real number, no unit, greater than 0 | The scaled value of K. |
| `sphericalBesselJ` | Double, Double/Float | `n`: the order, a whole number from 0 to 100000; `x`: a real number, no unit, finite | The value of j |
| `sphericalBesselY` | Double, Double/Float | `n`: the order, a whole number from 0 to 100000; `x`: a real number, no unit, greater than 0 | The value of y |
| `besselJFill` | Double, Double/Float | `x`: a real number, no unit (for the K forms it must be greater than 0); `out`: a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_jn](#bessel_jn) with `n = k` |
| `besselYFill` | Double, Double/Float | `x`: a real number, no unit (for the K forms it must be greater than 0); `out`: a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_yn](#bessel_yn) with `n = k` |
| `besselIFill` | Double, Double/Float | `x`: a real number, no unit (for the K forms it must be greater than 0); `out`: a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_in](#bessel_in) with `n = k` |
| `besselIeFill` | Double, Double/Float | `x`: a real number, no unit (for the K forms it must be greater than 0); `out`: a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_ine](#bessel_ine) with `n = k` |
| `besselKFill` | Double, Double/Float | `x`: a real number, no unit (for the K forms it must be greater than 0); `out`: a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_kn](#bessel_kn) with `n = k` |
| `besselKeFill` | Double, Double/Float | `x`: a real number, no unit (for the K forms it must be greater than 0); `out`: a slice of the float type; the length is the number of orders (0 to 100001) | `out[k]` holds the value of order `k`, the same as [bessel_kne](#bessel_kne) with `n = k` |
| `airy` | Double, Double/Float | `x`: a real number, no unit, finite | A tuple `(Ai, Ai', Bi, Bi')` |
| `airyScaled` | Double, Double/Float | `x`: a real number, no unit, 0 or greater, finite | A tuple of the four scaled values |
| `airyAiZeros` | Double, Double/Float | `out`: a slice that you give; its length is the number of zeros, at most 100000 | The slice holds the zeros in order |
| `airyAipZeros` | Double, Double/Float | `out`: a slice that you give; its length is the number of zeros, at most 100000 | The slice holds the zeros in order |
| `airyBiZeros` | Double, Double/Float | `out`: a slice that you give; its length is the number of zeros, at most 100000 | The slice holds the zeros in order |
| `airyBipZeros` | Double, Double/Float | `out`: a slice that you give; its length is the number of zeros, at most 100000 | The slice holds the zeros in order |
| `hyp1f1` | Double, Double/Float, Measured, Measured/Float | `a`: a real number, no unit, with absolute value at most 50; `b`: a real number, no unit, with absolute value from 0.001 to 100, and not within 1e-9 of 0, -1, -2, ...; `x`: a real number, no unit, with absolute value at most 700 | M(a, b, x), no unit |
| `hyp1f1Regularized` | Double, Double/Float | `a`: a real number, no unit, with absolute value at most 50; `b`: a real number, no unit, with absolute value at most 100; `x`: a real number, no unit, with absolute value at most 700 | M(a, b, x) / gamma(b), no unit |
| `hyperu` | Double, Double/Float, Measured, Measured/Float | `a`: a real number, no unit, with absolute value at most 30; `b`: a real number, no unit, with absolute value at most 30; `x`: a real number, no unit, with 0 < x <= 700 | U(a, b, x), no unit |
| `lnHyp1f1` | Double, Double/Float | see the section below | A pair: ln/M/ and the sign (1.0, -1.0, or 0.0 when M is 0 and ln/M/ is minus infinity) |
| `hyp2f1` | Double, Double/Float | `a`, `b`, `c`, `x`: real numbers, no unit, finite; `c` is not within 1e-9 of `0, -1, -2, ...` | The value `F(a, b; c; x)`, no unit |
| `hyp2f1Regularized` | Double, Double/Float | `a`, `b`, `c`, `x`: as for [hyp2f1](#hyp2f1) | The value `F(a, b; c; x) / Gamma(c)`, no unit |
| `polylog` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `s`: the order, a real number, no unit, finite (guaranteed from -10 to 30); `x`: a real number, no unit, finite, at most 1 (at 1 the order must be above 1) | The value `Li_s(x)`, no unit |
| `fermiDirac` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `s`: the order, a real number, no unit, above -1 (guaranteed up to 30); `x`: a real number, no unit, finite: the chemical potential in units of `kT` (guaranteed from -700 to 100000) | The value `F_s(x)`, no unit |
| `fermiDiracMinusHalf` | Double, Double/Float | `x`: a real number, no unit, finite (guaranteed from -700 to 100000) | The value `F_(-1/2)(x)`, no unit |
| `fermiDiracHalf` | Double, Double/Float | `x`: a real number, no unit, finite (guaranteed from -700 to 100000) | The value `F_(1/2)(x)`, no unit |
| `fermiDiracThreeHalves` | Double, Double/Float | `x`: a real number, no unit, finite (guaranteed from -700 to 100000) | The value `F_(3/2)(x)`, no unit |
| `boseEinstein` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `s`: the order, a real number, no unit, above -1 (above 0 when `x = 0`); `x`: a real number, no unit, at most 0 | The value `G_s(x)`, no unit |
| `lambertW0` | Double, Double/Float, Measured, Measured/Float | `x`: a real number, no unit, finite, at least `-1/e` (about -0.3679) | The value `W0(x)`, no unit |
| `lambertWm1` | Double, Double/Float, Measured, Measured/Float | `x`: a real number, no unit, finite, from `-1/e` up to but not including 0 | The value `W-1(x)`, no unit |
| `wrightOmega` | Double, Double/Float, Measured, Measured/Float | `x`: a real number, no unit, finite | The positive value `omega(x)` |
| `lambertW0Prime` | Double, Double/Float | `x`: a real number, no unit, finite, at least `-1/e` | The slope, no unit |
| `lambertWm1Prime` | Double, Double/Float | `x`: a real number, no unit, finite, from `-1/e` up to but not including 0 | The slope, no unit |
| `wrightOmegaPrime` | Double, Double/Float | `x`: a real number, no unit, finite | The slope, between 0 and 1 |
| `lambertW0Branch` | Double, Double/Float | `p`: a real number, no unit, finite, at least 0 | The value `W0(p - 1/e)` |
| `lambertWm1Branch` | Double, Double/Float | `p`: a real number, no unit, finite, from 0 up to `1/e` (that is `x <= 0`) | The value `W-1(p - 1/e)` |
| `lambertW0PrimeBranch` | Double, Double/Float | `p`: a real number, no unit, finite, at least 0 | The slope, no unit |
| `lambertWm1PrimeBranch` | Double, Double/Float | `p`: a real number, no unit, finite, from 0 up to `1/e` | The slope, no unit |
| `faddeevaW` | Double, Double/Float | `re`, `im`: the real and imaginary part of `z`, no unit, finite | The pair `(Re w, Im w)`, no unit |
| `erfComplex` | Double, Double/Float | `re`, `im`: the real and imaginary part of `z`, no unit, finite | The pair `(Re, Im)`, no unit |
| `erfcComplex` | Double, Double/Float | `re`, `im`: the real and imaginary part of `z`, no unit, finite | The pair `(Re, Im)`, no unit |
| `erfiComplex` | Double, Double/Float | `re`, `im`: the real and imaginary part of `z`, no unit, finite | The pair `(Re, Im)`, no unit |
| `voigtProfile` | Double, Double/Float, Measured, Measured/Float | `x`: the distance from the line centre, finite; `sigma`: the Gaussian standard deviation, at least 0, finite; `gamma`: the Lorentz half width at half maximum, at least 0, finite; `x`, `sigma` and `gamma` share one unit | The value `V` in the inverse of the unit of `x` |
| `voigtProfileDx` | Double, Double/Float | `x`: the distance from the line centre, finite; `sigma`: the Gaussian standard deviation, at least 0, finite; `gamma`: the Lorentz half width at half maximum, at least 0, finite; `x`, `sigma` and `gamma` share one unit | The derivative, in the unit of `V` divided by the unit of `x` |
| `voigtProfileDsigma` | Double, Double/Float | `x`: the distance from the line centre, finite; `sigma`: the Gaussian standard deviation, at least 0, finite; `gamma`: the Lorentz half width at half maximum, at least 0, finite; `x`, `sigma` and `gamma` share one unit | The derivative, in the unit of `V` divided by the unit of `sigma` |
| `voigtProfileDgamma` | Double, Double/Float | `x`: the distance from the line centre, finite; `sigma`: the Gaussian standard deviation, at least 0, finite; `gamma`: the Lorentz half width at half maximum, at least 0, finite; `x`, `sigma` and `gamma` share one unit | The derivative, in the unit of `V` divided by the unit of `gamma` |
| `fresnelC` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | It is odd, and it goes to 1/2 for large `x` |
| `fresnelS` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | It is odd, and it goes to 1/2 for large `x` |
| `fresnelF` | Double, Double/Float | `x`: a real number, no unit | f(x) for `x` of 0 or more |
| `fresnelG` | Double, Double/Float | `x`: a real number, no unit | g(x) for `x` of 0 or more |
| `sinIntegral` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | Si(x) |
| `sinIntegralSi` | Double, Double/Float | `x`: a real number, no unit | si(x) = Si(x) - pi/2 |
| `cosIntegral` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | Ci(x), which goes to 0 for large `x` and is 0 near 0.6165 |
| `cosIntegralCin` | Double, Double/Float | `x`: a real number, no unit | Cin(x) |
| `sinhIntegral` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | Shi(x) |
| `coshIntegral` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit | Chi(x) = gamma + ln x + the integral of (cosh t - 1)/t from 0 to x |
| `trigIntegralF` | Double, Double/Float | `x`: a real number, no unit | f(x), which goes to 1/x for large `x` |
| `trigIntegralG` | Double, Double/Float | `x`: a real number, no unit | g(x), which goes to 1/x squared for large `x` |
| `expintEin` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit, finite | The value `Ein(x)`, no unit |
| `expintEi` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit, finite | The value `Ei(x)`, no unit |
| `expintEiScaled` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit, finite | The value `e^-x Ei(x)`, no unit |
| `logIntegral` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit, finite, at least 0 | The value `li(x) = Ei(ln x)`, no unit |
| `logIntegralOffset` | Double, Double/Float, Measured, Measured/Float, Propagate, Propagate/Float | `x`: a real number, no unit, finite, at least 2 | The value of the integral of `1 / ln t` from 2 to `x`, no unit |
| `fresnel` | Double, Double/Float | `x`: a real number, no unit | The pair `(S, C)`, both odd in `x` |
| `sinCosIntegral` | Double, Double/Float | `x`: a real number, no unit | The pair `(Si, Ci)` |
| `zetaComplex` | Double, Double/Float | `re`, `im`: the real and imaginary part of `s`, no unit, `/re/ <= 200`, `/im/ <= 10000` | The pair `(Re zeta, Im zeta)`, no unit |
| `hurwitzZetaComplex` | Double, Double/Float | `re`, `im`: the real and imaginary part of `s`, no unit, `0 <= re <= 200`, `/im/ <= 10000`; `a`: the shift, no unit, `0 < a <= 1000` | The pair `(Re, Im)`, no unit |
| `riemannSiegelTheta` | Double, Double/Float | `t`: height on the critical line, no unit, `/t/ <= 1000000` | `theta(t)` in radians |
| `hardyZ` | Double, Double/Float | `t`: height on the critical line, no unit, `/t/ <= 1000000` | `Z(t)`, no unit |
| `gramPoint` | Double, Double/Float | `n`: the index, no unit, `-1 <= n <= 10001` | The height `g_n`, no unit |
| `zetaZero` | Double, Double/Float | `n`: the number of the zero, no unit, `1 <= n <= 10000` | The height `t` of the zero `1/2 + i t` |
| `stieltjesGamma` | Double, Double/Float | `k`: the index, no unit, `0 <= k <= 20` | `gamma_k`, no unit |
| `dirichletL` | Double, Double/Float | `re`, `im`: the real and imaginary part of `s`, no unit, `0 <= re <= 100`, `/im/ <= 1000`; `chi`: a `DirichletCharacter::new(q, n)` with the label of Conrey, `1 <= q <= 1000`, `gcd(n, q) = 1` | The pair `(Re L, Im L)`, no unit |
| `dirichletCharacterValue` | Double, Double/Float | real numbers | a real number |
| `dirichletCharacterInfo` | none | - | Not in this package: the call writes a C array of integers; the package has no form. |
| `besselJNu` | Double, Double/Float, Measured, Measured/Float | `nu`: the order, a real number, no unit, `/nu/ <= 200`; `x`: a real number, no unit, from 0 to 100000 | J_nu(x) |
| `besselYNu` | Double, Double/Float, Measured, Measured/Float | `nu`: the order, a real number, no unit, `/nu/ <= 200`; `x`: a real number, no unit, from 0 to 100000 | Y_nu(x) |
| `besselINu` | Double, Double/Float, Measured, Measured/Float | `nu`: the order, a real number, no unit, `/nu/ <= 200`; `x`: a real number, no unit, from 0 to 100000 | I_nu(x); for the pair, a tuple of two numbers |
| `besselKNu` | Double, Double/Float, Measured, Measured/Float | `nu`: the order, a real number, no unit, `/nu/ <= 200`; `x`: a real number, no unit, from 0 to 100000 | K_nu(x); for the pair, a tuple of two numbers |
| `besselINuScaled` | Double, Double/Float, Measured, Measured/Float | `nu`: the order, a real number, no unit, `/nu/ <= 200`; `x`: a real number, no unit, from 0 to 100000 | exp(-x) I_nu(x); for the pair, a tuple of two numbers |
| `besselKNuScaled` | Double, Double/Float, Measured, Measured/Float | `nu`: the order, a real number, no unit, `/nu/ <= 200`; `x`: a real number, no unit, from 0 to 100000 | exp(x) K_nu(x); for the pair, a tuple of two numbers |
| `besselJyNu` | Double, Double/Float | `nu`: the order, a real number, no unit, `/nu/ <= 200`; `x`: a real number, no unit, from 0 to 100000 | The pair `(J_nu(x), Y_nu(x))` |
| `besselIkNu` | Double, Double/Float | `nu`: the order, a real number, no unit, `/nu/ <= 200`; `x`: a real number, no unit, from 0 to 100000 | (I_nu(x), K_nu(x)); for the pair, a tuple of two numbers |
| `besselJZero` | Double, Double/Float | `n`: the order, a whole number from 0 to 100; `k`: the index of the zero, from 1 to 1000 | A real number, no unit (the zero, as the argument `x` of the Bessel function) |
| `besselYZero` | Double, Double/Float | `n`: the order, a whole number from 0 to 100; `k`: the index of the zero, from 1 to 1000 | A real number, no unit (the zero, as the argument `x` of the Bessel function) |
| `besselJPrimeZero` | Double, Double/Float | `n`: the order, a whole number from 0 to 100; `k`: the index of the zero, from 1 to 1000 | A real number, no unit (the zero, as the argument `x` of the Bessel function) |
| `besselJZeros` | Double, Double/Float | `n`: the order, a whole number from 0 to 100; `out`: the slice to fill; its length (at most 1000) is the number of zeros | Nothing; the slice `out` holds the first zeros in rising order |
| `functionId` | none | - | Not in this package: the call is for tables of functions by number; use the named one. |
| `functionCount` | none | - | Not in this package: the call is for tables of functions by number; use the named one. |
| `functionArity` | none | - | Not in this package: the call is for tables of functions by number; use the named one. |
| `functionName` | none | - | Not in this package: the call is for tables of functions by number; use the named one. |
| `callBatch` | none | - | Not in this package: the call is for tables of functions by number; use the named one. |
| `callBatchStats` | none | - | Not in this package: the call is for tables of functions by number; use the named one. |
| `summaryInit` | none | - | Not in this package: the call works on a C summary struct; the package has no form of it. |
| `summaryValuesGet` | none | - | Not in this package: the call works on a C summary struct; the package has no form of it. |
| `summaryMerge` | none | - | Not in this package: the call works on a C summary struct; the package has no form of it. |
| `bulkStatsMerge` | none | - | Not in this package: the call works on a C summary struct; the package has no form of it. |
| `airyAiRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyAiI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyAipRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyAipI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyBiRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyBiI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyBipRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyBipI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyAieRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyAieI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyAipeRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyAipeI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyBieRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyBieI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyBipeRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyBipeI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyScaledRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `airyScaledI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselJnRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselJnI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselJ0Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselJ0I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselJ1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselJ1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselYnRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselYnI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselY0Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselY0I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselY1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselY1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselInRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselInI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselIneRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselIneI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselI0Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselI0I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselI1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselI1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselI0eRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselI0eI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselI1eRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselI1eI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselKnRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselKnI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselKneRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselKneI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselK0Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselK0I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselK1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselK1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselK0eRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselK0eI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselK1eRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselK1eI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `sphericalBesselJRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `sphericalBesselJI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `sphericalBesselYRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `sphericalBesselYI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselINuRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselINuI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselINuScaledRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselINuScaledI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselKNuRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselKNuI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselKNuScaledRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselKNuScaledI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselIkNuRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselIkNuI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselJNuRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselJNuI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselYNuRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselYNuI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselJyNuRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `besselJyNuI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `betaRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `betaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnBetaRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnBetaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `betaIncInvRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `betaIncInvI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `chi2CdfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `chi2CdfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `chi2SfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `chi2SfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `chiSquareQuantileRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `chiSquareQuantileI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `chiSquareQuantileUpperRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `chiSquareQuantileUpperI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaDistCdfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaDistCdfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaDistSfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaDistSfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaDistQuantileRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaDistQuantileI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `poissonCdfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `poissonCdfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `poissonSfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `poissonSfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `studentTSfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `studentTSfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `studentTPpfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `studentTPpfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `studentTTwoSidedQuantileRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `studentTTwoSidedQuantileI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `fQuantileRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `fQuantileI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `fQuantileUpperRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `fQuantileUpperI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `binomialSfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `binomialSfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `negBinomialCdfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `negBinomialCdfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfcRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfcI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfInvRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfInvI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfcInvRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfcInvI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `normalQuantileRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `normalQuantileI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `normalQuantileUpperRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `normalQuantileUpperI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnNormalQuantileRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnNormalQuantileI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfcxRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfcxI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `dawsonRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `dawsonI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfiRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfiI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnErfcRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnErfcI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `normalCdfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `normalCdfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnNormalCdfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnNormalCdfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `expintEinRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `expintEinI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `expintEiRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `expintEiI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `expintEiScaledRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `expintEiScaledI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `logIntegralRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `logIntegralI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `logIntegralOffsetRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `logIntegralOffsetI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `faddeevaWRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `faddeevaWI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfComplexRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfComplexI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfcComplexRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfcComplexI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfiComplexRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `erfiComplexI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `voigtProfileRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `voigtProfileI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `voigtProfileDxRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `voigtProfileDxI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `voigtProfileDsigmaRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `voigtProfileDsigmaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `voigtProfileDgammaRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `voigtProfileDgammaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `fresnelCRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `fresnelCI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `fresnelSRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `fresnelSI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `fresnelRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `fresnelI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `fresnelFRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `fresnelFI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `fresnelGRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `fresnelGI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaAsRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnGammaRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnGammaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaSignRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaSignI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaPInvRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaPInvI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaQInvRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaQInvI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `pochhammerRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `pochhammerI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `binomialRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `binomialI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnBinomialRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnBinomialI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnPochhammerRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnPochhammerI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `hyp1f1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `hyp1f1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `hyp1f1RegularizedRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `hyp1f1RegularizedI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnHyp1f1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lnHyp1f1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `hyperuRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `hyperuI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `hyp2f1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `hyp2f1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `hyp2f1RegularizedRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `hyp2f1RegularizedI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `betaIncRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `betaIncI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `betaIncCRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `betaIncCI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `studentTCdfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `studentTCdfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `fCdfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `fCdfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `fSfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `fSfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `binomialCdfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `binomialCdfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `expintEnRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `expintEnI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `expintE1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `expintE1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaPRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaPI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaQRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `gammaQI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertW0Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertW0I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertWm1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertWm1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertW0BranchRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertW0BranchI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertWm1BranchRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertWm1BranchI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertW0PrimeRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertW0PrimeI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertWm1PrimeRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertWm1PrimeI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertW0PrimeBranchRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertW0PrimeBranchI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertWm1PrimeBranchRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `lambertWm1PrimeBranchI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `wrightOmegaRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `wrightOmegaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `wrightOmegaPrimeRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `wrightOmegaPrimeI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `digammaRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `digammaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `trigammaRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `trigammaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `polygammaRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `polygammaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `hurwitzZetaRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `hurwitzZetaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `zetaRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `zetaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `zetacRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `zetacI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `dilogRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `dilogI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `dirichletEtaRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `dirichletEtaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `polylogRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `polylogI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `fermiDiracRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `fermiDiracI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `fermiDiracMinusHalfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `fermiDiracMinusHalfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `fermiDiracHalfRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `fermiDiracHalfI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `fermiDiracThreeHalvesRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `fermiDiracThreeHalvesI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `boseEinsteinRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `boseEinsteinI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `log1pexpRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `log1pexpI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `log1mexpRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `log1mexpI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `logaddexpRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `logaddexpI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `logsubexpRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `logsubexpI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `logitRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `logitI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `expitRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `expitI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `logExpitRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `logExpitI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `xlogyRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `xlogyI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `xlog1pyRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `xlog1pyI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `entrRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `entrI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `relEntrRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `relEntrI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `sincRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `sincI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `sincPiRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `sincPiI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `cosm1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `cosm1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `exprelRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `exprelI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `powm1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `powm1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `sqrt1pm1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `sqrt1pm1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `log1pmxRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `log1pmxI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `hypot3Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `hypot3I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `struveH0Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `struveH0I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `struveH1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `struveH1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `struveL0Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `struveL0I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `struveL1Ratio` | none | - | Not in this package: the forms of this language come with its own task. |
| `struveL1I64` | none | - | Not in this package: the forms of this language come with its own task. |
| `sinIntegralRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `sinIntegralI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `sinIntegralSiRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `sinIntegralSiI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `cosIntegralRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `cosIntegralI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `cosIntegralCinRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `cosIntegralCinI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `sinhIntegralRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `sinhIntegralI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `coshIntegralRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `coshIntegralI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `sinCosIntegralRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `sinCosIntegralI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `trigIntegralFRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `trigIntegralFI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `trigIntegralGRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `trigIntegralGI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `zetaComplexRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `zetaComplexI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `hurwitzZetaComplexRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `hurwitzZetaComplexI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `riemannSiegelThetaRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `riemannSiegelThetaI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `hardyZRatio` | none | - | Not in this package: the forms of this language come with its own task. |
| `hardyZI64` | none | - | Not in this package: the forms of this language come with its own task. |
| `noteText` | Special.noteText | real numbers | a real number |

## Function notes

### gamma

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

### lnGamma

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

### gammaSign

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

### digamma

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

### trigamma

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

### beta

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

### lnBeta

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

### gammaRatio

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

### pochhammer

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

### hyp1f1

**In plain words:** Gives Kummer's function M(a, b, x), the sum of the series (a)(a+1)... x^s / ((b)(b+1)... s!).

### hyp1f1Regularized

**In plain words:** Gives M(a, b, x) divided by gamma(b). Unlike [hyp1f1](#hyp1f1) it has a finite value also when `b` is 0, -1, -2, ...

### lnHyp1f1

**In plain words:** Gives the natural logarithm of the absolute value of M(a, b, x), and the sign of M.

### hyperu

**In plain words:** Gives Tricomi's function U(a, b, x), the second solution of Kummer's equation, which decays like x^(-a) for large x.

### erf

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

### erfc

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

### erfcx

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

### dawson

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

### erfInv

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

### erfcInv

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

### gammaP

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

### gammaQ

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

### gammaPInv

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

### gammaQInv

**In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

### betaInc

**In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

### betaIncInv

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

### expintEi

**In plain words:** Gives the exponential integral `Ei(x)` for a real `x`. For negative `x` it is minus the function `E1` of `-x`.

### expintEin

**In plain words:** Gives the entire function `Ein(x)`, the integral of `(1 - e^-t) / t` from 0 to `x`, for every real `x`.

### expintEiScaled

**In plain words:** Gives `e^-x Ei(x)`. Use it for large `x`, where `Ei(x)` itself does not fit in the type.

### logIntegral

**In plain words:** Gives the logarithmic integral `li(x)`, the integral of `1 / ln t` from 0 to `x`. It estimates the number of primes up to `x`.

### logIntegralOffset

**In plain words:** Gives `li(x) - li(2)` for `x` of at least 2. Use it as the estimate of the number of primes up to `x`.

### besselJn

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna.

### besselJ0

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 0 form of [bessel_jn](#bessel_jn) (no `n` argument).

### besselJ1

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 1 form of [bessel_jn](#bessel_jn) (no `n` argument).

### besselYn

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0.

### besselY0

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 0 form of [bessel_yn](#bessel_yn) (no `n` argument).

### besselY1

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 1 form of [bessel_yn](#bessel_yn) (no `n` argument).

### besselIn

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder.

### besselI0

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 0 form of [bessel_in](#bessel_in) (no `n` argument).

### besselI1

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 1 form of [bessel_in](#bessel_in) (no `n` argument).

### besselIne

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`.

### besselI0e

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 0 form of [bessel_ine](#bessel_ine) (no `n` argument).

### besselI1e

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 1 form of [bessel_ine](#bessel_ine) (no `n` argument).

### besselKn

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials.

### besselK0

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 0 form of [bessel_kn](#bessel_kn) (no `n` argument).

### besselK1

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 1 form of [bessel_kn](#bessel_kn) (no `n` argument).

### besselKne

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`.

### besselK0e

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 0 form of [bessel_kne](#bessel_kne) (no `n` argument).

### besselK1e

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 1 form of [bessel_kne](#bessel_kne) (no `n` argument).

### sphericalBesselJ

**In plain words:** Gives the spherical Bessel function j of integer order `n`. Use it for waves in three dimensions and for scattering.

### sphericalBesselY

**In plain words:** Gives the spherical Bessel function y of integer order `n`; the second solution, which grows at 0.

### besselJFill

**In plain words:** Fills a caller-owned slice `out` with J of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

### besselYFill

**In plain words:** Fills a caller-owned slice `out` with Y of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

### besselIFill

**In plain words:** Fills a caller-owned slice `out` with I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

### besselIeFill

**In plain words:** Fills a caller-owned slice `out` with the scaled I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

### besselKFill

**In plain words:** Fills a caller-owned slice `out` with K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

### besselKeFill

**In plain words:** Fills a caller-owned slice `out` with the scaled K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

### airyAi

**In plain words:** Gives the Airy function `Ai(x)`, the solution that goes to 0 for large positive `x`.

### airyAip

**In plain words:** Gives the derivative `Ai'(x)` of the Airy function `Ai`.

### airyBi

**In plain words:** Gives the Airy function `Bi(x)`, the solution that grows for large positive `x`.

### airyBip

**In plain words:** Gives the derivative `Bi'(x)` of the Airy function `Bi`.

### airyAie

**In plain words:** Gives `exp(2/3 x^(3/2)) Ai(x)`, the scaled `Ai`, so that it does not underflow.

### airyAipe

**In plain words:** Gives `exp(2/3 x^(3/2)) Ai'(x)`, the scaled derivative of `Ai`.

### airyBie

**In plain words:** Gives `exp(-2/3 x^(3/2)) Bi(x)`, the scaled `Bi`, so that it does not overflow.

### airyBipe

**In plain words:** Gives `exp(-2/3 x^(3/2)) Bi'(x)`, the scaled derivative of `Bi`.

### airy

**In plain words:** Gives `Ai(x)`, `Ai'(x)`, `Bi(x)` and `Bi'(x)` in one call.

### airyScaled

**In plain words:** Gives the four scaled values `(exp(z) Ai, exp(z) Ai', exp(-z) Bi, exp(-z) Bi')`, `z = 2/3 x^(3/2)`, in one call.

### airyAiZeros

**In plain words:** Fills a slice with the first zeros of `Ai`, from the nearest to 0 downward. All are negative.

### airyAipZeros

**In plain words:** Fills a slice with the first zeros of `Ai'`, from the nearest to 0 downward. All are negative.

### airyBiZeros

**In plain words:** Fills a slice with the first zeros of `Bi`, from the nearest to 0 downward. All are negative.

### airyBipZeros

**In plain words:** Fills a slice with the first zeros of `Bi'`, from the nearest to 0 downward. All are negative.

### lambertW0

**In plain words:** Gives the Lambert W function of branch 0: the solution `w >= -1` of `w exp(w) = x`.

### lambertWm1

**In plain words:** Gives the Lambert W function of branch -1: the solution `w <= -1` of `w exp(w) = x`.

### wrightOmega

**In plain words:** Gives the Wright omega function `omega(x) = W0(exp(x))`, with no overflow of `exp(x)`.

### lambertW0Prime

**In plain words:** Gives the slope `W0'(x) = 1 / (exp(W) (1 + W))` of branch 0.

### lambertWm1Prime

**In plain words:** Gives the slope `W-1'(x) = 1 / (exp(W) (1 + W))` of branch -1.

### wrightOmegaPrime

**In plain words:** Gives the slope `omega'(x) = omega / (1 + omega)` of the Wright omega function.

### lambertW0Branch

**In plain words:** Gives `W0(p - 1/e)` for the distance `p` from the branch point `-1/e`: all digits are kept for very small `p`.

### lambertWm1Branch

**In plain words:** Gives `W-1(p - 1/e)` for the distance `p` from the branch point `-1/e`.

### lambertW0PrimeBranch

**In plain words:** Gives the slope of branch 0 at `x = p - 1/e`.

### lambertWm1PrimeBranch

**In plain words:** Gives the slope of branch -1 at `x = p - 1/e`.

### faddeevaW

**In plain words:** Gives the Faddeeva function `w(z) = exp(-z^2) erfc(-i z)` for a complex `z = re + i im`.

### erfComplex

**In plain words:** Gives the error function `erf(z)` for a complex `z`.

### erfcComplex

**In plain words:** Gives the complementary error function `erfc(z) = 1 - erf(z)` for a complex `z`.

### erfiComplex

**In plain words:** Gives the imaginary error function `erfi(z) = -i erf(i z)` for a complex `z`.

### voigtProfile

**In plain words:** Gives the Voigt line profile `V(x; sigma, gamma)`: a Gaussian of standard deviation `sigma` convolved with a Lorentz profile of half width `gamma`, with area 1.

### voigtProfileDx

**In plain words:** Gives the derivative of the Voigt profile with respect to `x`.

### voigtProfileDsigma

**In plain words:** Gives the derivative of the Voigt profile with respect to `sigma`.

### voigtProfileDgamma

**In plain words:** Gives the derivative of the Voigt profile with respect to `gamma`.

### hyp2f1

**In plain words:** Gives the Gauss hypergeometric function `F(a, b; c; x)`.

### hyp2f1Regularized

**In plain words:** Gives the regularized Gauss hypergeometric function `F(a, b; c; x) / Gamma(c)`.

### besselJZero

**In plain words:** Gives the k-th positive zero of the Bessel function J of order `n`. Use it for the vibration modes of a round membrane.

### besselYZero

**In plain words:** Gives the k-th positive zero of the Bessel function Y of order `n`.

### besselJPrimeZero

**In plain words:** Gives the k-th positive zero of the derivative of J of order `n`. Use it for the cut-off of the TE modes of a round waveguide.

### besselJZeros

**In plain words:** Fills a slice with the first zeros of J of order `n`, in one pass.

### besselINu

**In plain words:** Gives the modified Bessel function I of real order `nu`. Use it for the Matern covariance and the von Mises-Fisher distribution.

### besselJNu

**In plain words:** Gives the Bessel function J of real order `nu`. Use it for heat conduction in wedges and Airy-type solutions.

### besselYNu

**In plain words:** Gives the Bessel function Y of real order `nu`; it gives `-infinity` at `x = 0` for `nu >= 0`.

### besselJyNu

**In plain words:** Gives J and Y of real order `nu` in one call.

### besselKNu

**In plain words:** Gives the modified Bessel function K of real order `nu`; it gives `+infinity` at `x = 0`. Use it for the Matern covariance and the von Mises-Fisher distribution.

### besselINuScaled

**In plain words:** Gives `exp(-x)` times [bessel_i_nu](#bessel_i_nu); it does not overflow for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

### besselKNuScaled

**In plain words:** Gives `exp(x)` times [bessel_k_nu](#bessel_k_nu); it does not fall to 0 for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

### besselIkNu

**In plain words:** Gives `I` and `K` of real order in one call. Use it for the Matern covariance and the von Mises-Fisher distribution.

### chi2Cdf

**In plain words:** Chance that a chi-square value with `k` degrees of freedom is at most `x`.

### chi2Sf

**In plain words:** Chance that a chi-square value is above `x`: the p-value of a chi-square test.

### chiSquareQuantile

**In plain words:** The `x` where the chi-square chance of at most `x` is `p`.

### chiSquareQuantileUpper

**In plain words:** The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value.

### gammaDistCdf

**In plain words:** Chance that a gamma value is at most `x`.

### gammaDistSf

**In plain words:** Chance that a gamma value is above `x`.

### gammaDistQuantile

**In plain words:** The `x` where the gamma chance of at most `x` is `p`.

### poissonCdf

**In plain words:** Chance of at most `k` events when `mean` events are expected.

### poissonSf

**In plain words:** Chance of more than `k` events when `mean` events are expected.

### studentTSf

**In plain words:** Chance that a Student t value is above `t`.

### studentTPpf

**In plain words:** The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text).

### studentTTwoSidedQuantile

**In plain words:** Critical value of a two-sided Student t interval.

### fQuantile

**In plain words:** The `x` where the F chance of at most `x` is `p`.

### fQuantileUpper

**In plain words:** The `x` where the F chance of more than `x` is `q` (an F critical value).

### binomialSf

**In plain words:** Chance of more than `k` successes in `n` trials.

### negBinomialCdf

**In plain words:** Chance of at most `k` failures before the `r`-th success.

### polylog

**In plain words:** Gives the polylogarithm `Li_s(x)` of real order `s` for real `x` up to 1.

### fermiDirac

**In plain words:** Gives the Fermi-Dirac integral `F_s(x)` of order `s`: the integral of `t^s / (e^(t-x) + 1)` from 0 to infinity, divided by `Gamma(s+1)`.

### fermiDiracMinusHalf

**In plain words:** Gives the Fermi-Dirac integral of order -1/2, with the factor `1/Gamma(1/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

### fermiDiracHalf

**In plain words:** Gives the Fermi-Dirac integral of order 1/2, with the factor `1/Gamma(3/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

### fermiDiracThreeHalves

**In plain words:** Gives the Fermi-Dirac integral of order 3/2, with the factor `1/Gamma(5/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

### boseEinstein

**In plain words:** Gives the Bose-Einstein integral `G_s(x)` of order `s`: the integral of `t^s / (e^(t-x) - 1)` from 0 to infinity, divided by `Gamma(s+1)`.

### fresnelC

**In plain words:** Gives the Fresnel cosine integral C(x), the integral of cos(pi t squared / 2) from 0 to x. Use it for diffraction, antenna work and transition curves (clothoids) of roads and rails.

### fresnelS

**In plain words:** Gives the Fresnel sine integral S(x), the integral of sin(pi t squared / 2) from 0 to x. Use it with `fresnel_c` for diffraction and clothoid curves.

### fresnel

**In plain words:** Gives the pair (S(x), C(x)) of the two Fresnel integrals in one call.

### fresnelF

**In plain words:** Gives the Fresnel auxiliary function f(x). It is smooth, and `fresnel_c` and `fresnel_s` for large `x` are made from it.

### fresnelG

**In plain words:** Gives the Fresnel auxiliary function g(x), the companion of `fresnel_f`.

### sinIntegral

**In plain words:** Gives the sine integral Si(x), the integral of sin(t)/t from 0 to x. Use it in signal processing (the Gibbs effect) and in diffraction.

### sinIntegralSi

**In plain words:** Gives si(x), which is Si(x) minus pi/2, without the loss of digits that the subtraction has for large `x`.

### cosIntegral

**In plain words:** Gives the cosine integral Ci(x) for positive `x`. Use it in signal processing and in the study of oscillating integrals.

### cosIntegralCin

**In plain words:** Gives the entire cosine integral Cin(x), the integral of (1 - cos t)/t from 0 to x. It is defined for all `x`, also at 0 and below.

### sinhIntegral

**In plain words:** Gives the hyperbolic sine integral Shi(x), the integral of sinh(t)/t from 0 to x.

### coshIntegral

**In plain words:** Gives the hyperbolic cosine integral Chi(x) for positive `x`.

### sinCosIntegral

**In plain words:** Gives the pair (Si(x), Ci(x)) in one call, for positive `x`.

### trigIntegralF

**In plain words:** Gives the auxiliary function f(x) = Ci(x) sin x - si(x) cos x for positive `x`. It is smooth, and it is the base of the large-`x` values of Si and Ci.

### trigIntegralG

**In plain words:** Gives the auxiliary function g(x) = -Ci(x) cos x - si(x) sin x for positive `x`, the companion of `trig_integral_f`.

### zetaComplex

**In plain words:** Gives the Riemann zeta function `zeta(s)` for a complex `s = re + i im`.

### hurwitzZetaComplex

**In plain words:** Gives the Hurwitz zeta function `zeta(s, a)` for a complex `s` and a real `a > 0`.

### riemannSiegelTheta

**In plain words:** Gives the phase `theta(t)` that turns `zeta(1/2 + i t)` into a real number.

### hardyZ

**In plain words:** Gives the real function `Z(t) = exp(i theta(t)) zeta(1/2 + i t)`, which is zero where zeta has a zero on the critical line.

### gramPoint

**In plain words:** Gives the Gram point `g_n`, where `theta(t) = n pi`.

### zetaZero

**In plain words:** Gives the height `t` of the `n`-th zero of zeta on the line `Re s = 1/2`.

### stieltjesGamma

**In plain words:** Gives the Stieltjes constant `gamma_k`, a coefficient of the series of zeta at its pole `s = 1`.

### dirichletL

**In plain words:** Gives the Dirichlet L-function `L(s, chi)` of a character `chi` for a complex `s`.

<!-- swift-functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
