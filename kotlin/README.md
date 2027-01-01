# ricemath-special for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

This library calculates real special functions for science, engineering and statistics.
It includes gamma and beta functions, error functions, probability tails and their inverses.
The Kotlin package is a thin layer over the Java package. It has named arguments, default values and a `Double` and a `Float` form of each function. All calculations are done by the C library.
It runs on the desktop and server JVM with Java 22 or later. It does not run on Android.

## Install

Build it from the source folder. Run these commands in a copy of this repository. You need `cargo`, `javac` and `kotlinc` (Kotlin 2 or later).

```sh
cargo build --release -p ricemath-special-capi
mkdir -p build/java build/kotlin
javac --release 22 -d build/java java/src/main/java/com/ricemath/special/*.java
kotlinc -jvm-target 22 -cp build/java -d build/kotlin kotlin/src/main/kotlin/com/ricemath/special/kotlin/*.kt
```

The C library is `target/release/libricemath_special_capi.so` (`.dylib` on macOS, `ricemath_special_capi.dll` on Windows).
Tell the JVM where it is with the system property `ricemath.special.lib`.
To run a program, put `build/java`, `build/kotlin` and the Kotlin standard library `kotlin-stdlib.jar` on the class path:

```sh
kotlinc -jvm-target 22 -cp build/java:build/kotlin -d build/example Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.special.lib=target/release/libricemath_special_capi.so -cp build/java:build/kotlin:build/example:path/to/kotlin-stdlib.jar ExampleKt
```

Use `;` instead of `:` between class path entries on Windows.

## Complete example

Save this as `Example.kt`:

```kotlin
import com.ricemath.special.Measured
import com.ricemath.special.SpecialException
import com.ricemath.special.kotlin.Special

fun main() {
    println("gamma(5) = ${Special.gamma(x = 5.0)}")
    val result = Special.gamma(Measured(5.0, 0.1))
    println("gamma(5 +- 0.1) = ${result.value()}, standard deviation %.3f".format(java.util.Locale.ROOT, result.stdDev()))
    try {
        Special.beta(a = 2.0, b = -1.0)
    } catch (error: SpecialException) {
        println("${error.kind}: ${error.field}")
    }
}
```

Output:

```text
gamma(5) = 24.0
gamma(5 +- 0.1) = 24.0, standard deviation 3.615
INVALID_INPUT: b
```

## Read an error

A failed calculation throws `SpecialException`, an unchecked exception.
Its `kind` is `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
Read `field` for the core argument name and `reason` for its explanation.
`argumentPosition` is the zero-based position in the C signature, or -1 if absent.
Successful calculations return only a value.
The example catches an invalid second beta argument and continues normally.

## Read a result with a standard deviation

Give `Measured(value, stdDev)` to a function. The result is a `MeasuredResult` with these fields:
- `value()`: the value. It throws `SpecialException` of kind `UNAVAILABLE` when the result has no usable value.
- `stdDev()`: the standard deviation of the value, in the unit of the value.
- `gradient()`: the partial derivatives of the value, in input order.
- `warnings`: a list of notes, for example `near_limit` when an input is near the limit of its range.
- `reason`: `null` when the value is available, or the reason why it is not. `isAvailable()` tells the same.

A `Measured` with a negative or infinite standard deviation throws `SpecialException` of kind `BAD_STD_DEV`.
The functions with the name ending in `Propagate` take arrays of values and standard deviations, and an optional correlation matrix (`null` means no correlation).

## Bulk call

`Special.callArray(name, columns...)` calculates a whole column with one call into the C library.
It gives a `BulkResult`: `value` and `status` (0 value, 1 invalid input, 2 no value, 3 no convergence).
A bad row has NaN. A column of length 1 is used for every row. A wrong call throws `SpecialException`.
`Special.callArrayStats` counts the results into a `BulkStatistics`, made by `Special.bulkStatistics(...)`.

```kotlin
val out = Special.callArray("ln_gamma", doubleArrayOf(1.0, 2.5, Double.NaN, 4.0))
```

## Functions

All inputs and results have no unit, except that a normal standard score measures standard deviations.
Every floating input must be finite. Calls can run at the same time on different threads.
Each line of the table is one function. The `Float` form and the form with a standard deviation have the same name.
The Kotlin package has no wrapper for the C functions in the file `kotlin/not-in-this-package.tsv`; the file gives the reason for each.

<!-- functions:begin -->

| Function | Inputs (all without unit) | Result (without unit) | Forms |
| --- | --- | --- | --- |
| `Special.functionCount` | none | `Int` | Int |
| `Special.functionName` | `function: Int` | `String` | String |
| `Special.version` | none | `String` | String |
| `Special.errorKind` | `code: Int` | `com.ricemath.special.SpecialException.Kind` | com.ricemath.special.SpecialException.Kind |
| `Special.errorKindName` | `code: Int` | `String` | String |
| `Special.gamma` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.lnGamma` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.gammaSign` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.digamma` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.trigamma` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.erf` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.erfc` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.erfcx` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.dawson` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.erfInv` | `p: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.erfcInv` | `q: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.beta` | `a: Double`, `b: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.lnBeta` | `a: Double`, `b: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.gammaRatio` | `a: Double`, `b: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.pochhammer` | `x: Double`, `n: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.gammaP` | `a: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.gammaQ` | `a: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.gammaPInv` | `a: Double`, `p: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.gammaQInv` | `a: Double`, `q: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.betaInc` | `a: Double`, `b: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.betaIncInv` | `a: Double`, `b: Double`, `p: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.chi2Cdf` | `x: Double`, `k: Double` | `Double` (and `Float`) | Double, Float |
| `Special.chi2Sf` | `x: Double`, `k: Double` | `Double` (and `Float`) | Double, Float |
| `Special.chiSquareQuantile` | `p: Double`, `k: Double` | `Double` (and `Float`) | Double, Float |
| `Special.chiSquareQuantileUpper` | `q: Double`, `k: Double` | `Double` (and `Float`) | Double, Float |
| `Special.poissonCdf` | `k: Double`, `mean: Double` | `Double` (and `Float`) | Double, Float |
| `Special.poissonSf` | `k: Double`, `mean: Double` | `Double` (and `Float`) | Double, Float |
| `Special.studentTSf` | `t: Double`, `df: Double` | `Double` (and `Float`) | Double, Float |
| `Special.studentTPpf` | `p: Double`, `df: Double` | `Double` (and `Float`) | Double, Float |
| `Special.studentTTwoSidedQuantile` | `confidence: Double`, `df: Double` | `Double` (and `Float`) | Double, Float |
| `Special.gammaDistCdf` | `x: Double`, `shape: Double`, `scale: Double` | `Double` (and `Float`) | Double, Float |
| `Special.gammaDistSf` | `x: Double`, `shape: Double`, `scale: Double` | `Double` (and `Float`) | Double, Float |
| `Special.gammaDistQuantile` | `p: Double`, `shape: Double`, `scale: Double` | `Double` (and `Float`) | Double, Float |
| `Special.fQuantile` | `p: Double`, `d1: Double`, `d2: Double` | `Double` (and `Float`) | Double, Float |
| `Special.fQuantileUpper` | `q: Double`, `d1: Double`, `d2: Double` | `Double` (and `Float`) | Double, Float |
| `Special.binomialSf` | `k: Double`, `n: Double`, `p: Double` | `Double` (and `Float`) | Double, Float |
| `Special.negBinomialCdf` | `k: Double`, `r: Double`, `p: Double` | `Double` (and `Float`) | Double, Float |
| `Special.erfi` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.lnErfc` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.normalCdf` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.lnNormalCdf` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.normalQuantile` | `p: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.normalQuantileUpper` | `q: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.lnNormalQuantile` | `ln_p: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.binomial` | `n: Double`, `k: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.lnBinomial` | `n: Double`, `k: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.lnPochhammer` | `x: Double`, `n: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.betaIncC` | `a: Double`, `b: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.studentTCdf` | `df: Double`, `t: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.fCdf` | `d1: Double`, `d2: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.fSf` | `d1: Double`, `d2: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.binomialCdf` | `k: Double`, `n: Double`, `p: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.expintEn` | `n: Long`, `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.expintE1` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.polygamma` | `n: Long`, `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.hurwitzZeta` | `s: Double`, `q: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.zeta` | `s: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.zetac` | `s: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.dilog` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.dirichletEta` | `s: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.struveH0` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.struveH1` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.struveL0` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.struveL1` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.gammaPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.lnGammaPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.digammaPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.trigammaPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.erfPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.erfcPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.erfcxPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.dawsonPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.erfInvPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.erfcInvPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.betaPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.lnBetaPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.gammaRatioPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.pochhammerPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.gammaPPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.gammaQPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.gammaPInvPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.gammaQInvPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.betaIncPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.betaIncInvPropagate` | `values: DoubleArray`, `stdDevs: DoubleArray`, `correlation: Array<DoubleArray>` | `MeasuredResult` | arrays with correlation |
| `Special.besselJ0` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselJ1` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselY0` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselY1` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselI0` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselI1` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselI0e` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselI1e` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselK0` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselK1` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselK0e` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselK1e` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.airyAi` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.airyAip` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.airyBi` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.airyBip` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.airyAie` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.airyAipe` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.airyBie` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.airyBipe` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselJn` | `n: Int`, `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselYn` | `n: Int`, `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselIn` | `n: Int`, `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselIne` | `n: Int`, `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselKn` | `n: Int`, `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselKne` | `n: Int`, `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.sphericalBesselJ` | `n: Long`, `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.sphericalBesselY` | `n: Long`, `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.besselJFill` | `x: Double`, `count: Int` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.besselYFill` | `x: Double`, `count: Int` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.besselIFill` | `x: Double`, `count: Int` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.besselIeFill` | `x: Double`, `count: Int` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.besselKFill` | `x: Double`, `count: Int` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.besselKeFill` | `x: Double`, `count: Int` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.airy` | `x: Double` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.airyScaled` | `x: Double` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.airyAiZeros` | `out: DoubleArray` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.airyAipZeros` | `out: DoubleArray` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.airyBiZeros` | `out: DoubleArray` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.airyBipZeros` | `out: DoubleArray` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.hyp1f1` | `a: Double`, `b: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.hyp1f1Regularized` | `a: Double`, `b: Double`, `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.hyperu` | `a: Double`, `b: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.hyp2f1` | `a: Double`, `b: Double`, `c: Double`, `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.hyp2f1Regularized` | `a: Double`, `b: Double`, `c: Double`, `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.polylog` | `s: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.fermiDirac` | `s: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.fermiDiracMinusHalf` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.fermiDiracHalf` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.fermiDiracThreeHalves` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.boseEinstein` | `s: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.lnHyp1f1` | `a: Double`, `b: Double`, `x: Double` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.lambertW0` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.lambertWm1` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.wrightOmega` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.lambertW0Prime` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.lambertWm1Prime` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.wrightOmegaPrime` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.lambertW0Branch` | `p: Double` | `Double` (and `Float`) | Double, Float |
| `Special.lambertWm1Branch` | `p: Double` | `Double` (and `Float`) | Double, Float |
| `Special.lambertW0PrimeBranch` | `p: Double` | `Double` (and `Float`) | Double, Float |
| `Special.lambertWm1PrimeBranch` | `p: Double` | `Double` (and `Float`) | Double, Float |
| `Special.faddeevaW` | `re: Double`, `im: Double` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.erfComplex` | `re: Double`, `im: Double` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.erfcComplex` | `re: Double`, `im: Double` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.erfiComplex` | `re: Double`, `im: Double` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.voigtProfile` | `x: Double`, `sigma: Double`, `gamma: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.voigtProfileDx` | `x: Double`, `sigma: Double`, `gamma: Double` | `Double` (and `Float`) | Double, Float |
| `Special.voigtProfileDsigma` | `x: Double`, `sigma: Double`, `gamma: Double` | `Double` (and `Float`) | Double, Float |
| `Special.voigtProfileDgamma` | `x: Double`, `sigma: Double`, `gamma: Double` | `Double` (and `Float`) | Double, Float |
| `Special.fresnelC` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.fresnelS` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.fresnelF` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.fresnelG` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.sinIntegral` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.sinIntegralSi` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.cosIntegral` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.cosIntegralCin` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.sinhIntegral` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.coshIntegral` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.trigIntegralF` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.trigIntegralG` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.expintEin` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.expintEi` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.expintEiScaled` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.logIntegral` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.logIntegralOffset` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.fresnel` | `x: Double` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.sinCosIntegral` | `x: Double` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.log1pexp` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.log1mexp` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.logaddexp` | `a: Double`, `b: Double` | `Double` (and `Float`) | Double, Float |
| `Special.logsubexp` | `a: Double`, `b: Double` | `Double` (and `Float`) | Double, Float |
| `Special.logit` | `p: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.expit` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.logExpit` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.xlogy` | `x: Double`, `y: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.xlog1py` | `x: Double`, `y: Double` | `Double` (and `Float`) | Double, Float |
| `Special.entr` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.relEntr` | `x: Double`, `y: Double` | `Double` (and `Float`) | Double, Float |
| `Special.sinc` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.sincPi` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.cosm1` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.exprel` | `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.powm1` | `x: Double`, `y: Double` | `Double` (and `Float`) | Double, Float |
| `Special.sqrt1pm1` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.log1pmx` | `x: Double` | `Double` (and `Float`) | Double, Float |
| `Special.hypot3` | `x: Double`, `y: Double`, `z: Double` | `Double` (and `Float`) | Double, Float |
| `Special.logsumexp` | `x: DoubleArray` | `Double` (and `Float`) | Double, Float |
| `Special.logsumexpWeighted` | `x: DoubleArray`, `w: DoubleArray` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.besselJNu` | `nu: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.besselYNu` | `nu: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.besselINu` | `nu: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.besselKNu` | `nu: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.besselINuScaled` | `nu: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.besselKNuScaled` | `nu: Double`, `x: Double` | `Double` (and `Float`) | Double, Float, Measured with standard deviation |
| `Special.besselJyNu` | `nu: Double`, `x: Double` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.besselIkNu` | `nu: Double`, `x: Double` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.besselJZero` | `n: Long`, `k: Long` | `Double` | Double |
| `Special.besselJZeroF32` | `n: Long`, `k: Long` | `Float` (and `Float`) | Float |
| `Special.besselYZero` | `n: Long`, `k: Long` | `Double` | Double |
| `Special.besselYZeroF32` | `n: Long`, `k: Long` | `Float` (and `Float`) | Float |
| `Special.besselJPrimeZero` | `n: Long`, `k: Long` | `Double` | Double |
| `Special.besselJPrimeZeroF32` | `n: Long`, `k: Long` | `Float` (and `Float`) | Float |
| `Special.besselJZeros` | `n: Long`, `out: DoubleArray` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.zetaComplex` | `re: Double`, `im: Double` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.hurwitzZetaComplex` | `re: Double`, `im: Double`, `a: Double` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.riemannSiegelTheta` | `t: Double` | `Double` (and `Float`) | Double, Float |
| `Special.hardyZ` | `t: Double` | `Double` (and `Float`) | Double, Float |
| `Special.gramPoint` | `n: Int` | `Double` | Double |
| `Special.gramPointFloat` | `n: Int` | `Float` (and `Float`) | Float |
| `Special.zetaZero` | `n: Long` | `Double` | Double |
| `Special.zetaZeroFloat` | `n: Long` | `Float` (and `Float`) | Float |
| `Special.stieltjesGamma` | `k: Long` | `Double` | Double |
| `Special.stieltjesGammaFloat` | `k: Long` | `Float` (and `Float`) | Float |
| `Special.dirichletL` | `re: Double`, `im: Double`, `q: Long`, `n: Long` | `DoubleArray` (and `Float`) | Double, Float |
| `Special.dirichletCharacterValue` | `q: Long`, `n: Long`, `m: Long` | `DoubleArray` | Double |
| `Special.dirichletCharacterValueFloat` | `q: Long`, `n: Long`, `m: Long` | `FloatArray` (and `Float`) | Float |
| `Special.dirichletCharacterInfo` | `q: Long`, `n: Long` | `LongArray` | LongArray |
| `Special.callArray` | `name: String`, `columns: Array<DoubleArray>` | `BulkResult` | BulkResult |
| `Special.callArrayStats` | `name: String`, `stats: BulkStatistics`, `firstRow: Long`, `values: Boolean`, `columns: Array<DoubleArray>` | `BulkResult` | BulkResult |
| `Special.bulkStatistics` | `withSummary`, `limits`, `bins`, `low`, `high`, `groupIds` | `BulkStatistics` | statistics for a bulk call |

### beta

Call `Special.beta` with a `Double` or a `Float`.

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).

### lnBeta

Call `Special.lnBeta` with a `Double` or a `Float`.

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of ln(beta(a, b)).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value).

### betaIncInv

Call `Special.betaIncInv` with a `Double` or a `Float`.

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1. Do not use percent.

**Result:** The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.

**It fails when:** `a`, `b` or `p` is not valid (invalid input). The solver does not converge (no convergence). A step has no finite value (no value).

### erf

Call `Special.erf` with a `Double` or a `Float`.

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from -1 to 1. It is 0 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.

### erfc

Call `Special.erfc` with a `Double` or a `Float`.

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from 0 to 2.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.

### erfInv

Call `Special.erfInv` with a `Double` or a `Float`.

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

**Inputs:**
- `p`: a value of the error function, no unit. It must be finite and from -1 to 1.

**Result:** The `x` with `erf(x) = p`.

**It fails when:** `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).

### erfcInv

Call `Special.erfcInv` with a `Double` or a `Float`.

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

**Inputs:**
- `q`: a value of the complementary error function, no unit. It must be finite and from 0 to 2.

**Result:** The `x` with `erfc(x) = q`.

**It fails when:** `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).

### dawson

Call `Special.dawson` with a `Double` or a `Float`.

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.

**It fails when:** `x` is not finite (invalid input).

### erfcx

Call `Special.erfcx` with a `Double` or a `Float`.

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A positive value. It is 1 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence).

### gamma

Call `Special.gamma` with a `Double` or a `Float`.

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

**Inputs:**
- `x`: a real number, no unit. It must be finite (not NaN and not infinite).

**Result:** The value of gamma at `x`. It is negative for some negative `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`.

### gammaSign

Call `Special.gammaSign` with a `Double` or a `Float`.

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** `1` if gamma(x) is positive, `-1` if it is negative.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

### lnGamma

Call `Special.lnGamma` with a `Double` or a `Float`.

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

### gammaPInv

Call `Special.gammaPInv` with a `Double` or a `Float`.

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1.

**Result:** The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.

**It fails when:** `a` or `p` is not valid (invalid input). `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge (no convergence).

### gammaQInv

Call `Special.gammaQInv` with a `Double` or a `Float`.

**In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `q`: a chance, no unit. It must be finite and from 0 to 1.

**Result:** The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.

**It fails when:** `a` or `q` is not valid (invalid input). `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge (no convergence).

### gammaRatio

Call `Special.gammaRatio` with a `Double` or a `Float`.

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

**Inputs:**
- `a`: no unit. It must be finite and greater than 0.
- `b`: no unit. It must be finite and greater than 0.

**Result:** The value of gamma(a) / gamma(b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).

### pochhammer

Call `Special.pochhammer` with a `Double` or a `Float`.

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

**Inputs:**
- `x`: start of the product, no unit. It must be finite and greater than 0.
- `n`: count of factors, no unit. It must be finite and at least 0.

**Result:** The value of gamma(x + n) / gamma(x).

**It fails when:** `x` is not finite or not above 0 (invalid input). `n` is not finite or below 0 (invalid input). The result is larger than the biggest number of the type (no value).

### betaInc

Call `Special.betaInc` with a `Double` or a `Float`.

**In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.
- `x`: upper limit, no unit. It must be finite and from 0 to 1.

**Result:** A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.

**It fails when:** `a`, `b` or `x` is not valid (invalid input). The continued fraction does not converge (no convergence). The result is not finite (no value).

### gammaP

Call `Special.gammaP` with a `Double` or a `Float`.

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: upper limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1 (the regularized lower incomplete gamma function).

**It fails when:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value).

### gammaQ

Call `Special.gammaQ` with a `Double` or a `Float`.

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: lower limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1. It is `1 - gamma_p(a, x)`.

**It fails when:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value).

### digamma

Call `Special.digamma` with a `Double` or a `Float`.

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of digamma at `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

### trigamma

Call `Special.trigamma` with a `Double` or a `Float`.

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of trigamma at `x`. It is positive for `x > 0`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

<!-- functions:end -->

## Release notes

This page documents the Kotlin package and its checked example.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
