# ricemath-special for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-special/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-special/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-special/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-special/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-special/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-special/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-special/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-special/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-special/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-special/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-special/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-special/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-special/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-special/blob/main/cobol/README.md)

This library calculates real special functions for science, engineering and statistics.
It includes gamma and beta functions, error functions, probability tails and their inverses.
This page is for VB.NET on .NET 10 or newer. A Visual Basic program calls the assembly `RiceMath.Special`
of the C# package. There is no second wrapper.
Each function has a `Double` form and a `Single` overload. The `Single` form calculates in float precision.
VBA in Office is not covered. For Excel, use the page [Excel](https://github.com/ricemath/ricemath-special/blob/main/docs/excel.md).

## Install

Build the C library and put a project reference to the C# assembly in your `.vbproj` file:

```sh
cargo build --release -p ricemath-special-capi
```

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Special.csproj" />
</ItemGroup>
```

Set the environment variable `RICEMATH_SPECIAL_LIB` to the built C library before you run the program.
On Linux the file is `target/release/libricemath_special_capi.so`.
On macOS it is `libricemath_special_capi.dylib`, and on Windows it is `ricemath_special_capi.dll`.
When the variable is not set, the assembly looks next to itself and then in the system library search path.
When none works, the error names `RICEMATH_SPECIAL_LIB` and the expected file name.

## Complete example

Save this as `Program.vb`:

```vb
Imports System.Globalization
Imports RiceMath.Special

Module Program
    Sub Main()
        Console.WriteLine("gamma(5) = " & SpecialFunctions.Gamma(5.0).ToString(CultureInfo.InvariantCulture))

        Dim plain As Double = SpecialFunctions.Erf(0.5)
        Dim measured As MeasuredResult = SpecialFunctions.Erf(New Measured(0.5, 0.01))
        Console.WriteLine("plain = " & plain.ToString(CultureInfo.InvariantCulture))
        Console.WriteLine("measured = " & measured.ToString())
        Console.WriteLine("gradient = " & measured.Gradient(0).ToString(CultureInfo.InvariantCulture))

        Try
            SpecialFunctions.Beta(2.0, -1.0)
        Catch ex As SpecialException
            Console.WriteLine(ex.Kind.ToString() & ": " & ex.Field)
        End Try
    End Sub
End Module
```

Output:

```text
gamma(5) = 24
plain = 0.5204998778130465
measured = 0.5204998778130465 +/- 0.008787825789354447
gradient = 0.8787825789354448
InvalidInput: b
```

## Read an error

A failed calculation throws `SpecialException`. Its `Kind` is `InvalidInput`, `NoValue`, `NoConvergence`,
`NullPointer`, `Panic` or `UnknownError`. Catch it with `Catch ex As SpecialException`.
Read `Field` for the core argument name and `Reason` for its explanation.
`ArgumentPosition` is the zero-based position in the C signature, or -1 if absent.
A successful call returns only the value. The example above catches an invalid second beta argument and goes on.

## Functions

All inputs and results are dimensionless, except that a normal standard score measures standard deviations.
Every floating input must be finite. Each call uses its own storage for the error detail.
Calls can run at the same time on different threads.
All methods are static methods of `RiceMath.Special.SpecialFunctions`.
No C functions are excluded. The header has no slice arguments, callbacks or returned result structs,
so no method needs a span, a delegate or a record struct.
For `ExpintEn` and `Polygamma`, the order `n` is a `UInteger`.
The library may reject orders within that range if the mathematical method does not support them.

### Gamma

`Function Gamma(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

**Inputs:**
- `x`: a real number, no unit. It must be finite (not NaN and not infinite).

**Result:** The value of gamma at `x`. It is negative for some negative `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`.

### LnGamma

`Function LnGamma(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

### GammaSign

`Function GammaSign(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** `1` if gamma(x) is positive, `-1` if it is negative.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

### Digamma

`Function Digamma(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of digamma at `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

### Trigamma

`Function Trigamma(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of trigamma at `x`. It is positive for `x > 0`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

### Erf

`Function Erf(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from -1 to 1. It is 0 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.

### Erfc

`Function Erfc(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from 0 to 2.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.

### Erfcx

`Function Erfcx(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A positive value. It is 1 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence).

### Dawson

`Function Dawson(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.

**It fails when:** `x` is not finite (invalid input).

### ErfInv

`Function ErfInv(p As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

**Inputs:**
- `p`: a value of the error function, no unit. It must be finite and from -1 to 1.

**Result:** The `x` with `erf(x) = p`.

**It fails when:** `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).

### ErfcInv

`Function ErfcInv(q As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

**Inputs:**
- `q`: a value of the complementary error function, no unit. It must be finite and from 0 to 2.

**Result:** The `x` with `erfc(x) = q`.

**It fails when:** `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).

### Beta

`Function Beta(a As Double, b As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).

### LnBeta

`Function LnBeta(a As Double, b As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of ln(beta(a, b)).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value).

### GammaRatio

`Function GammaRatio(a As Double, b As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

**Inputs:**
- `a`: no unit. It must be finite and greater than 0.
- `b`: no unit. It must be finite and greater than 0.

**Result:** The value of gamma(a) / gamma(b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).

### Pochhammer

`Function Pochhammer(x As Double, n As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

**Inputs:**
- `x`: start of the product, no unit. It must be finite and greater than 0.
- `n`: count of factors, no unit. It must be finite and at least 0.

**Result:** The value of gamma(x + n) / gamma(x).

**It fails when:** `x` is not finite or not above 0 (invalid input). `n` is not finite or below 0 (invalid input). The result is larger than the biggest number of the type (no value).

### GammaP

`Function GammaP(a As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the chance that a gamma-distributed random value is at most `x`. Use it for waiting times and for the chi-squared test.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: upper limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1 (the regularized lower incomplete gamma function).

**It fails when:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value).

### GammaQ

`Function GammaQ(a As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the chance that a gamma-distributed random value is more than `x`. Use it when you need the small upper tail with full accuracy, for example a p-value.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `x`: lower limit, no unit. It must be finite and at least 0.

**Result:** A value from 0 to 1. It is `1 - gamma_p(a, x)`.

**It fails when:** `a` is not finite or not above 0 (invalid input). `x` is not finite or is negative (invalid input). A series or fraction does not converge (no convergence). The tail is not finite (no value).

### GammaPInv

`Function GammaPInv(a As Double, p As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Answers this question: which `x` gives `gamma_p(a, x) = p`? Use it to find a limit for a given chance.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1.

**Result:** The `x` with `gamma_p(a, x) = p`. It is 0 when `p` is 0.

**It fails when:** `a` or `p` is not valid (invalid input). `p` is exactly 1 (no value, because the answer is infinite). The solver does not converge (no convergence).

### GammaQInv

`Function GammaQInv(a As Double, q As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Answers this question: which `x` gives `gamma_q(a, x) = q`? Use it when you know the small upper tail chance, for example a p-value, and need the limit.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `q`: a chance, no unit. It must be finite and from 0 to 1.

**Result:** The `x` with `gamma_q(a, x) = q`. It is 0 when `q` is 1.

**It fails when:** `a` or `q` is not valid (invalid input). `q` is exactly 0 (no value, because the answer is infinite). The solver does not converge (no convergence).

### BetaInc

`Function BetaInc(a As Double, b As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the chance that a beta-distributed random value is at most `x`. Use it for rates and fractions, and for the t, F and binomial tests.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.
- `x`: upper limit, no unit. It must be finite and from 0 to 1.

**Result:** A value from 0 to 1 (the regularized incomplete beta function). It is 0 at `x = 0` and 1 at `x = 1`.

**It fails when:** `a`, `b` or `x` is not valid (invalid input). The continued fraction does not converge (no convergence). The result is not finite (no value).

### BetaIncInv

`Function BetaIncInv(a As Double, b As Double, p As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Answers this question: which `x` gives `beta_inc(a, b, x) = p`? Use it to find a limit for a given chance.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.
- `p`: a chance, no unit. It must be finite and from 0 to 1. Do not use percent.

**Result:** The `x` from 0 to 1 with `beta_inc(a, b, x) = p`. It is 0 for `p = 0` and 1 for `p = 1`.

**It fails when:** `a`, `b` or `p` is not valid (invalid input). The solver does not converge (no convergence). A step has no finite value (no value).

### Chi2Cdf

`Function Chi2Cdf(x As Double, k As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Chance that a chi-square value with `k` degrees of freedom is at most `x`.

**Inputs:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, no unit, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### Chi2Sf

`Function Chi2Sf(x As Double, k As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Chance that a chi-square value is above `x`: the p-value of a chi-square test.

**Inputs:** `x`: value, no unit, finite and at least 0. `k`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### ChiSquareQuantile

`Function ChiSquareQuantile(p As Double, k As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** The `x` where the chi-square chance of at most `x` is `p`.

**Inputs:** `p`: chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### ChiSquareQuantileUpper

`Function ChiSquareQuantileUpper(q As Double, k As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** The `x` where the chi-square chance of more than `x` is `q`: a critical value from a p-value.

**Inputs:** `q`: upper-tail chance from 0 to 1. `k`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### PoissonCdf

`Function PoissonCdf(k As Double, mean As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Chance of at most `k` events when `mean` events are expected.

**Inputs:** `k`: whole number of events, 0 or more. `mean`: expected count, finite and at least 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### PoissonSf

`Function PoissonSf(k As Double, mean As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Chance of more than `k` events when `mean` events are expected.

**Inputs:** As `poisson_cdf`.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### StudentTSf

`Function StudentTSf(t As Double, df As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Chance that a Student t value is above `t`.

**Inputs:** `t`: finite, no unit. `df`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### StudentTPpf

`Function StudentTPpf(p As Double, df As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** The `t` where the chance of at most `t` is `p` (the Student t quantile; `student_t_quantile` of the task text).

**Inputs:** `p`: chance, greater than 0 and less than 1. `df`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### StudentTTwoSidedQuantile

`Function StudentTTwoSidedQuantile(confidence As Double, df As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Critical value of a two-sided Student t interval.

**Inputs:** `confidence`: from 0 to 1. `df`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### GammaDistCdf

`Function GammaDistCdf(x As Double, shape As Double, scale As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Chance that a gamma value is at most `x`.

**Inputs:** `x`: value in the unit of `scale`, finite and at least 0. `shape` and `scale`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### GammaDistSf

`Function GammaDistSf(x As Double, shape As Double, scale As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Chance that a gamma value is above `x`.

**Inputs:** As `gamma_dist_cdf`.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### GammaDistQuantile

`Function GammaDistQuantile(p As Double, shape As Double, scale As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** The `x` where the gamma chance of at most `x` is `p`.

**Inputs:** `p`: chance from 0 to 1. `shape` and `scale`: finite and greater than 0; the result has the unit of `scale`.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### FQuantile

`Function FQuantile(p As Double, d1 As Double, d2 As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** The `x` where the F chance of at most `x` is `p`.

**Inputs:** `p`: from 0 to 1. `d1`, `d2`: degrees of freedom, finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### FQuantileUpper

`Function FQuantileUpper(q As Double, d1 As Double, d2 As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** The `x` where the F chance of more than `x` is `q` (an F critical value).

**Inputs:** `q`: from 0 to 1. `d1`, `d2`: finite and greater than 0.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### BinomialSf

`Function BinomialSf(k As Double, n As Double, p As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Chance of more than `k` successes in `n` trials.

**Inputs:** `k`, `n`: whole numbers, `n` at least 0. `p`: success chance from 0 to 1.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### NegBinomialCdf

`Function NegBinomialCdf(k As Double, r As Double, p As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Chance of at most `k` failures before the `r`-th success.

**Inputs:** `k`: whole number, 0 or more. `r`: finite and greater than 0. `p`: success chance from 0 to 1.

**Result:** A real number; for a chance, from 0 to 1.

**It fails when:** an input is not valid (invalid input, naming the argument), or the result is not finite (no value).

### Log1pexp

`Function Log1pexp(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives ln(1 + e^x). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Log1mexp

`Function Log1mexp(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives ln(1 - e^x) for x at most 0. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Logaddexp

`Function Logaddexp(a As Double, b As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives ln(e^a + e^b). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Logsubexp

`Function Logsubexp(a As Double, b As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives ln(e^a - e^b) for a at least b. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Logit

`Function Logit(p As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives ln(p / (1 - p)). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Expit

`Function Expit(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives 1 / (1 + e^-x), the logistic function. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### LogExpit

`Function LogExpit(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives ln(expit(x)). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Xlogy

`Function Xlogy(x As Double, y As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives x ln y, with 0 when x = 0. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Xlog1py

`Function Xlog1py(x As Double, y As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives x ln(1 + y), with 0 when x = 0. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Entr

`Function Entr(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives -x ln x. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### RelEntr

`Function RelEntr(x As Double, y As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives x ln(x / y). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Sinc

`Function Sinc(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives sin(x) / x. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### SincPi

`Function SincPi(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives sin(pi x) / (pi x), the NumPy sinc. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Cosm1

`Function Cosm1(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives cos(x) - 1. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Exprel

`Function Exprel(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives (e^x - 1) / x. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Powm1

`Function Powm1(x As Double, y As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives x^y - 1. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Sqrt1pm1

`Function Sqrt1pm1(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives sqrt(1 + x) - 1. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Log1pmx

`Function Log1pmx(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives ln(1 + x) - x. Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Hypot3

`Function Hypot3(x As Double, y As Double, z As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives sqrt(x^2 + y^2 + z^2). Use it where the plain formula loses digits.

**It fails when:** the input is outside the domain (invalid input); see the Stable helper functions part of the function list for the domain.

### Erfi

`Function Erfi(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the imaginary error function as a real value. Use it for integrals of exp(t squared).

**Inputs:** x is any finite real number. All values have no unit.

**Result:** The real integral 2/sqrt(pi) times the integral from 0 to x of exp(t squared).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### LnErfc

`Function LnErfc(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the natural logarithm of the complementary error function. Use it for small tails that would round to zero.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** ln(erfc(x)).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### NormalCdf

`Function NormalCdf(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the chance that a standard normal value is at or below x.

**Inputs:** x is a finite standard score, measured in standard deviations from the mean. All values have no unit.

**Result:** A probability between 0 and 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### LnNormalCdf

`Function LnNormalCdf(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the natural logarithm of the standard normal lower-tail chance.

**Inputs:** x is a finite standard score, measured in standard deviations from the mean. All values have no unit.

**Result:** ln(P(Z <= x)) for a standard normal Z.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### NormalQuantile

`Function NormalQuantile(p As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the standard normal value at a lower-tail chance.

**Inputs:** p is a finite probability strictly between 0 and 1. All values have no unit.

**Result:** The standard score x with P(Z <= x) = p.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### NormalQuantileUpper

`Function NormalQuantileUpper(q As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the standard normal value at an upper-tail chance.

**Inputs:** q is a finite probability strictly between 0 and 1. All values have no unit.

**Result:** The standard score x with P(Z > x) = q.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### LnNormalQuantile

`Function LnNormalQuantile(ln_p As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the standard normal value from the logarithm of a lower-tail chance.

**Inputs:** ln_p is finite and strictly negative. All values have no unit.

**Result:** The standard score x with ln(P(Z <= x)) = ln_p.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### Binomial

`Function Binomial(n As Double, k As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the number of ways to choose k objects from n objects.

**Inputs:** n and k are finite real numbers with n > -1, k > -1 and n - k > -1. Whole numbers with 0 <= k <= n give the usual count. All values have no unit.

**Result:** The binomial coefficient n choose k.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### LnBinomial

`Function LnBinomial(n As Double, k As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the natural logarithm of the number of ways to choose k objects from n objects.

**Inputs:** n and k are finite real numbers with n > -1, k > -1 and n - k > -1. Whole numbers with 0 <= k <= n give the usual count. All values have no unit.

**Result:** ln(n choose k).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### LnPochhammer

`Function LnPochhammer(x As Double, n As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the natural logarithm of the rising factorial.

**Inputs:** x is finite and positive; n is finite and nonnegative. All values have no unit.

**Result:** ln(Gamma(x + n) / Gamma(x)).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### BetaIncC

`Function BetaIncC(a As Double, b As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the upper-tail chance of a beta distribution directly. Use it to keep a small tail accurate.

**Inputs:** a and b are finite positive shapes; x is finite and between 0 and 1. All values have no unit.

**Result:** 1 - I_x(a, b), without subtracting the lower tail from 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### StudentTCdf

`Function StudentTCdf(df As Double, t As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the chance that a Student t value is at or below t.

**Inputs:** df is finite and positive, the degrees of freedom; t is any finite standard score. All values have no unit.

**Result:** P(T <= t), a probability between 0 and 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### FCdf

`Function FCdf(d1 As Double, d2 As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the chance that an F value is at or below x.

**Inputs:** d1 and d2 are finite positive degrees of freedom; x is finite and nonnegative. All values have no unit.

**Result:** P(F <= x), a probability between 0 and 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### FSf

`Function FSf(d1 As Double, d2 As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the chance that an F value is above x. Use it for a small upper tail.

**Inputs:** d1 and d2 are finite positive degrees of freedom; x is finite and nonnegative. All values have no unit.

**Result:** P(F > x), a probability between 0 and 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### BinomialCdf

`Function BinomialCdf(k As Double, n As Double, p As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the chance of at most k successes in n trials.

**Inputs:** k is a finite whole number; n is a finite nonnegative whole number; p is a finite success probability from 0 to 1. All values have no unit.

**Result:** P(X <= k), including 0 below the support and 1 at or above n.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### ExpintEn

`Function ExpintEn(n As UInteger, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the generalized exponential integral of order n.

**Inputs:** n is an integer from 0 to 4294967295, passed as a `UInteger`; x is finite and nonnegative. All values have no unit.

**Result:** The integral from 1 to infinity of exp(-x t) / t^n. At x = 0 it needs n > 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### ExpintE1

`Function ExpintE1(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the exponential integral of order 1.

**Inputs:** x is finite and strictly positive. All values have no unit.

**Result:** The integral from x to infinity of exp(-t) / t.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### Polygamma

`Function Polygamma(n As UInteger, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives a derivative of digamma of order n.

**Inputs:** n is an integer from 0 to 64, passed as a `UInteger`; x is finite. Orders 0 and 1 accept negative nonintegers; higher orders need x > 0. All values have no unit.

**Result:** The order n derivative of digamma. Poles and overflow have no value.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### HurwitzZeta

`Function HurwitzZeta(s As Double, q As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the sum of inverse powers starting at q.

**Inputs:** s is finite and greater than 1; q is finite and positive. All values have no unit.

**Result:** The sum of (q + k)^(-s) for whole k from 0 to infinity.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### Zeta

`Function Zeta(s As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Riemann zeta function and its real continuation.

**Inputs:** s is finite and different from 1. All values have no unit.

**Result:** The sum of k^(-s) from k = 1 to infinity when s > 1, and its real continuation elsewhere.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### Zetac

`Function Zetac(s As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives zeta minus 1 while retaining small positive tails.

**Inputs:** s is finite and different from 1. All values have no unit.

**Result:** zeta(s) - 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### Dilog

`Function Dilog(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the real dilogarithm.

**Inputs:** x is finite and no greater than 1. All values have no unit.

**Result:** Li_2(x), the integral from 0 to x of -ln(1 - t) / t.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### DirichletEta

`Function DirichletEta(s As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the alternating power sum and its real continuation.

**Inputs:** s is any finite real number. All values have no unit.

**Result:** (1 - 2^(1-s)) times zeta(s), with ln(2) at s = 1.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### StruveH0

`Function StruveH0(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Struve function of order 0.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** H0(x), an odd function.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### StruveH1

`Function StruveH1(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Struve function of order 1.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** H1(x), an even function.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### StruveL0

`Function StruveL0(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the modified Struve function of order 0.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** L0(x), an odd function that grows exponentially.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### StruveL1

`Function StruveL1(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the modified Struve function of order 1.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** L1(x), an even function that grows exponentially.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### BesselJ0

`Function BesselJ0(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 0 form of [bessel_jn](#bessel_jn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_jn](#bessel_jn) for the limits.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### BesselJ1

`Function BesselJ1(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna. This is the fixed order 1 form of [bessel_jn](#bessel_jn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_jn](#bessel_jn) for the limits.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### BesselY0

`Function BesselY0(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 0 form of [bessel_yn](#bessel_yn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_yn](#bessel_yn) for the limits.

**Result:** The value of Y.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### BesselY1

`Function BesselY1(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0. This is the fixed order 1 form of [bessel_yn](#bessel_yn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_yn](#bessel_yn) for the limits.

**Result:** The value of Y.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### BesselI0

`Function BesselI0(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 0 form of [bessel_in](#bessel_in) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_in](#bessel_in) for the limits.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there.

### BesselI1

`Function BesselI1(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder. This is the fixed order 1 form of [bessel_in](#bessel_in) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_in](#bessel_in) for the limits.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there.

### BesselI0e

`Function BesselI0e(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 0 form of [bessel_ine](#bessel_ine) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_ine](#bessel_ine) for the limits.

**Result:** The scaled value of I.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### BesselI1e

`Function BesselI1e(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`. This is the fixed order 1 form of [bessel_ine](#bessel_ine) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_ine](#bessel_ine) for the limits.

**Result:** The scaled value of I.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### BesselK0

`Function BesselK0(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 0 form of [bessel_kn](#bessel_kn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kn](#bessel_kn) for the limits.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### BesselK1

`Function BesselK1(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials. This is the fixed order 1 form of [bessel_kn](#bessel_kn) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kn](#bessel_kn) for the limits.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### BesselK0e

`Function BesselK0e(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 0 form of [bessel_kne](#bessel_kne) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kne](#bessel_kne) for the limits.

**Result:** The scaled value of K.

**It fails when:** As [bessel_kn](#bessel_kn), but it does not fall to 0.

### BesselK1e

`Function BesselK1e(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`. This is the fixed order 1 form of [bessel_kne](#bessel_kne) (no `n` argument).

**Inputs:**
- `x`: a real number, no unit. See [bessel_kne](#bessel_kne) for the limits.

**Result:** The scaled value of K.

**It fails when:** As [bessel_kn](#bessel_kn), but it does not fall to 0.

### AiryAi

`Function AiryAi(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Airy function `Ai(x)`, the solution that goes to 0 for large positive `x`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ai(x)`. It underflows to 0 above about `x = 105`; use [airy_aie](#airy_aie) there.

**It fails when:** `x` is not finite (invalid input).

### AiryAip

`Function AiryAip(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the derivative `Ai'(x)` of the Airy function `Ai`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ai'(x)`.

**It fails when:** `x` is not finite (invalid input).

### AiryBi

`Function AiryBi(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Airy function `Bi(x)`, the solution that grows for large positive `x`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Bi(x)`.

**It fails when:** `x` is not finite (invalid input), or `Bi` does not fit in the type (above about `x = 104` for `f64`; no value).

### AiryBip

`Function AiryBip(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the derivative `Bi'(x)` of the Airy function `Bi`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Bi'(x)`.

**It fails when:** `x` is not finite (invalid input), or the result does not fit in the type (no value).

### AiryAie

`Function AiryAie(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `exp(2/3 x^(3/2)) Ai(x)`, the scaled `Ai`, so that it does not underflow.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value; it is near `1 / (2 sqrt(pi) x^(1/4))` for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

### AiryAipe

`Function AiryAipe(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `exp(2/3 x^(3/2)) Ai'(x)`, the scaled derivative of `Ai`.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value.

**It fails when:** `x` is negative or not finite (invalid input).

### AiryBie

`Function AiryBie(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `exp(-2/3 x^(3/2)) Bi(x)`, the scaled `Bi`, so that it does not overflow.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value; it is near `1 / (sqrt(pi) x^(1/4))` for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

### AiryBipe

`Function AiryBipe(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `exp(-2/3 x^(3/2)) Bi'(x)`, the scaled derivative of `Bi`.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** The scaled value.

**It fails when:** `x` is negative or not finite (invalid input).

### BesselJn

`Function BesselJn(n As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Bessel function of the first kind J of integer order `n`. Use it for waves in a round drum, a round pipe or a round antenna.

**Inputs:**
- `n`: the order, a whole number with `-100000 <= n <= 100000`.
- `x`: a real number, no unit, finite.

**Result:** The value of J. It is even or odd by the order: `J(n, -x) = (-1)^n J(n, x)`. `J(0, 0) = 1`; for other orders it is 0 at 0.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### BesselYn

`Function BesselYn(n As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Bessel function of the second kind Y of integer order `n`. It is the second solution of the Bessel equation, and it grows at 0.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, greater than 0.

**Result:** The value of Y.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### BesselIn

`Function BesselIn(n As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the modified Bessel function I of integer order `n`. Use it for heat flow and diffusion in a cylinder.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, finite.

**Result:** The value of I. `I(n, -x) = (-1)^n I(n, x)` and `I(-n, x) = I(n, x)`.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input). The result is larger than the biggest number of the type, for `x` above about 713 (no value). Use the scaled form there.

### BesselIne

`Function BesselIne(n As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `exp(-|x|)` times [bessel_in](#bessel_in). It never overflows, so use it for large `x`.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, finite.

**Result:** The scaled value of I.

**It fails when:** `x` is not finite or `|n|` is above 100000 (invalid input).

### BesselKn

`Function BesselKn(n As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the modified Bessel function K of integer order `n`. It falls fast; use it for the field near a wire and for screened potentials.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, greater than 0.

**Result:** The value of K. `K(-n, x) = K(n, x)`. It is 0 when it falls below the smallest number of the type.

**It fails when:** `x` is negative or not finite, or `|n|` is above 100000 (invalid input). `x` is 0, or the result is too large for the type (no value).

### BesselKne

`Function BesselKne(n As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `exp(x)` times [bessel_kn](#bessel_kn). It does not fall to 0 for large `x`.

**Inputs:**
- `n`: the order, a whole number.
- `x`: a real number, no unit, greater than 0.

**Result:** The scaled value of K.

**It fails when:** As [bessel_kn](#bessel_kn), but it does not fall to 0.

### SphericalBesselJ

`Function SphericalBesselJ(n As UInteger, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the spherical Bessel function j of integer order `n`. Use it for waves in three dimensions and for scattering.

**Inputs:**
- `n`: the order, a whole number from 0 to 100000.
- `x`: a real number, no unit, finite.

**Result:** The value of j. `j(n, -x) = (-1)^n j(n, x)`.

**It fails when:** `x` is not finite or `n` is above 100000 (invalid input).

### SphericalBesselY

`Function SphericalBesselY(n As UInteger, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the spherical Bessel function y of integer order `n`; the second solution, which grows at 0.

**Inputs:**
- `n`: the order, a whole number from 0 to 100000.
- `x`: a real number, no unit, greater than 0.

**Result:** The value of y.

**It fails when:** `x` is negative or not finite, or `n` is above 100000 (invalid input). `x` is 0 or the result is too large (no value).

### BesselJFill

`Function BesselJFill(x As Double, len As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Fills a caller-owned slice `out` with J of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_jn](#bessel_jn) with `n = k`. The recurrence runs in the stable direction (stable direction: backward for large orders).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### BesselYFill

`Function BesselYFill(x As Double, len As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Fills a caller-owned slice `out` with Y of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_yn](#bessel_yn) with `n = k`. The recurrence runs in the stable direction (forward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### BesselIFill

`Function BesselIFill(x As Double, len As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Fills a caller-owned slice `out` with I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_in](#bessel_in) with `n = k`. The recurrence runs in the stable direction (backward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### BesselIeFill

`Function BesselIeFill(x As Double, len As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Fills a caller-owned slice `out` with the scaled I of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_ine](#bessel_ine) with `n = k`. The recurrence runs in the stable direction (backward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### BesselKFill

`Function BesselKFill(x As Double, len As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Fills a caller-owned slice `out` with K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_kn](#bessel_kn) with `n = k`. The recurrence runs in the stable direction (forward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### BesselKeFill

`Function BesselKeFill(x As Double, len As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Fills a caller-owned slice `out` with the scaled K of every order from 0 to `out.len() - 1` in one call, at the same `x`. It is faster than one call per order.

**Inputs:**
- `x`: a real number, no unit (for the K forms it must be greater than 0).
- `out`: a slice of the float type; the length is the number of orders (0 to 100001). The function allocates nothing.

**Result:** `out[k]` holds the value of order `k`, the same as [bessel_kne](#bessel_kne) with `n = k`. The recurrence runs in the stable direction (forward).

**It fails when:** `x` is not valid or `out` is longer than 100001 (invalid input); a value is too large for the type (no value).

### Airy

`Function Airy(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `Ai(x)`, `Ai'(x)`, `Bi(x)` and `Bi'(x)` in one call.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** A tuple `(Ai, Ai', Bi, Bi')`.

**It fails when:** `x` is not finite (invalid input), or `Bi` or `Bi'` does not fit in the type (no value).

### AiryScaled

`Function AiryScaled(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the four scaled values `(exp(z) Ai, exp(z) Ai', exp(-z) Bi, exp(-z) Bi')`, `z = 2/3 x^(3/2)`, in one call.

**Inputs:**
- `x`: a real number, no unit, 0 or greater, finite.

**Result:** A tuple of the four scaled values.

**It fails when:** `x` is negative or not finite (invalid input).

### AiryAiZeros

`Function AiryAiZeros(len As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Fills a slice with the first zeros of `Ai`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

### AiryAipZeros

`Function AiryAipZeros(len As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Fills a slice with the first zeros of `Ai'`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

### AiryBiZeros

`Function AiryBiZeros(len As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Fills a slice with the first zeros of `Bi`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

### AiryBipZeros

`Function AiryBipZeros(len As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Fills a slice with the first zeros of `Bi'`, from the nearest to 0 downward. All are negative.

**Inputs:**
- `out`: a slice that you give; its length is the number of zeros, at most 100000.

**Result:** The slice holds the zeros in order.

**It fails when:** `out` is longer than 100000 (invalid input), or a refinement does not converge.

### Hyp1f1

`Function Hyp1f1(a As Double, b As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives Kummer's function M(a, b, x), the sum of the series (a)(a+1)... x^s / ((b)(b+1)... s!).

**Inputs:** a, b, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### Hyp1f1Regularized

`Function Hyp1f1Regularized(a As Double, b As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives M(a, b, x) divided by gamma(b). Unlike [hyp1f1](#hyp1f1) it has a finite value also when `b` is 0, -1, -2, ...

**Inputs:** a, b, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### Hyperu

`Function Hyperu(a As Double, b As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives Tricomi's function U(a, b, x), the second solution of Kummer's equation, which decays like x^(-a) for large x.

**Inputs:** a, b, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### LnHyp1f1

`Function LnHyp1f1(a As Double, b As Double, x As Double) As Double()` and an overload with `Single` arguments and a `float[]` result.

**In plain words:** Gives the natural logarithm of the absolute value of M(a, b, x), and the sign of M.

**Inputs:** a, b, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** An array of two values: ln|M| and the sign of M (1 or -1).

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### Hyp2f1

`Function Hyp2f1(a As Double, b As Double, c As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Gauss hypergeometric function `F(a, b; c; x)`.

**Inputs:** a, b, c, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### Hyp2f1Regularized

`Function Hyp2f1Regularized(a As Double, b As Double, c As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the regularized Gauss hypergeometric function `F(a, b; c; x) / Gamma(c)`.

**Inputs:** a, b, c, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### Polylog

`Function Polylog(s As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the polylogarithm `Li_s(x)` of real order `s` for real `x` up to 1.

**Inputs:** s, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### FermiDirac

`Function FermiDirac(s As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Fermi-Dirac integral `F_s(x)` of order `s`: the integral of `t^s / (e^(t-x) + 1)` from 0 to infinity, divided by `Gamma(s+1)`.

**Inputs:** s, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### FermiDiracMinusHalf

`Function FermiDiracMinusHalf(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Fermi-Dirac integral of order -1/2, with the factor `1/Gamma(1/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

**Inputs:** x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### FermiDiracHalf

`Function FermiDiracHalf(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Fermi-Dirac integral of order 1/2, with the factor `1/Gamma(3/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

**Inputs:** x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### FermiDiracThreeHalves

`Function FermiDiracThreeHalves(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Fermi-Dirac integral of order 3/2, with the factor `1/Gamma(5/2)`. Use it for the carrier density of a semiconductor and for a degenerate electron gas.

**Inputs:** x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### BoseEinstein

`Function BoseEinstein(s As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Bose-Einstein integral `G_s(x)` of order `s`: the integral of `t^s / (e^(t-x) - 1)` from 0 to infinity, divided by `Gamma(s+1)`.

**Inputs:** s, x: finite numbers with no unit. The region where the result is guaranteed is in the table of the Rust note `docs/expansion/` for this function; outside it the call fails.

**Result:** One number with no unit.

**It fails when:** an input is outside its region (`SpecialException`, kind `INVALID_INPUT`), or the value cannot be given to the stated accuracy (kind `NO_VALUE`, reason "not supported"). The result is never a NaN without a message.

### LambertW0

`Function LambertW0(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Lambert W function of branch 0: the solution `w >= -1` of `w exp(w) = x`.

**Inputs:** x is a finite real number, at least -1/e (about -0.3679). All values have no unit.

**Result:** W0(x), the value w >= -1 with w exp(w) = x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### LambertWm1

`Function LambertWm1(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Lambert W function of branch -1: the solution `w <= -1` of `w exp(w) = x`.

**Inputs:** x is a finite real number from -1/e up to but not including 0. All values have no unit.

**Result:** W-1(x), the value w <= -1 with w exp(w) = x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### WrightOmega

`Function WrightOmega(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Wright omega function `omega(x) = W0(exp(x))`, with no overflow of `exp(x)`.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** omega(x), the value w with w + ln(w) = x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### LambertW0Prime

`Function LambertW0Prime(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the slope `W0'(x) = 1 / (exp(W) (1 + W))` of branch 0.

**Inputs:** x is a finite real number greater than -1/e. All values have no unit.

**Result:** dW0/dx at x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### LambertWm1Prime

`Function LambertWm1Prime(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the slope `W-1'(x) = 1 / (exp(W) (1 + W))` of branch -1.

**Inputs:** x is a finite real number greater than -1/e and below 0. All values have no unit.

**Result:** dW-1/dx at x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### WrightOmegaPrime

`Function WrightOmegaPrime(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the slope `omega'(x) = omega / (1 + omega)` of the Wright omega function.

**Inputs:** x is any finite real number. All values have no unit.

**Result:** d omega/dx at x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### LambertW0Branch

`Function LambertW0Branch(p As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `W0(p - 1/e)` for the distance `p` from the branch point `-1/e`: all digits are kept for very small `p`.

**Inputs:** p is a finite real number, at least 0 (the distance from -1/e). All values have no unit.

**Result:** W0(p - 1/e).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### LambertWm1Branch

`Function LambertWm1Branch(p As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `W-1(p - 1/e)` for the distance `p` from the branch point `-1/e`.

**Inputs:** p is a finite real number from 0 up to 1/e (about 0.3679). All values have no unit.

**Result:** W-1(p - 1/e).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### LambertW0PrimeBranch

`Function LambertW0PrimeBranch(p As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the slope of branch 0 at `x = p - 1/e`.

**Inputs:** p is a finite real number greater than 0. All values have no unit.

**Result:** dW0/dx at p - 1/e.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### LambertWm1PrimeBranch

`Function LambertWm1PrimeBranch(p As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the slope of branch -1 at `x = p - 1/e`.

**Inputs:** p is a finite real number greater than 0 and at most 1/e. All values have no unit.

**Result:** dW-1/dx at p - 1/e.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### FaddeevaW

`Function FaddeevaW(re As Double, im As Double) As (Re As Double, Im As Double)` and an overload with `Single` arguments and a `(float Re, float Im)` result.

**In plain words:** Gives the Faddeeva function `w(z) = exp(-z^2) erfc(-i z)` for a complex `z = re + i im`.

**Inputs:** re and im are finite real numbers (the real and the imaginary part of z). All values have no unit.

**Result:** a pair (Re, Im). `NoValue` is thrown when exp(-z^2) overflows (for example im = -30 with re = 0).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### ErfComplex

`Function ErfComplex(re As Double, im As Double) As (Re As Double, Im As Double)` and an overload with `Single` arguments and a `(float Re, float Im)` result.

**In plain words:** Gives the error function `erf(z)` for a complex `z`.

**Inputs:** re and im are finite real numbers (the real and the imaginary part of z). All values have no unit.

**Result:** a pair (Re, Im). `NoValue` is thrown when exp(-z^2) overflows (for example im = -30 with re = 0).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### ErfcComplex

`Function ErfcComplex(re As Double, im As Double) As (Re As Double, Im As Double)` and an overload with `Single` arguments and a `(float Re, float Im)` result.

**In plain words:** Gives the complementary error function `erfc(z) = 1 - erf(z)` for a complex `z`.

**Inputs:** re and im are finite real numbers (the real and the imaginary part of z). All values have no unit.

**Result:** a pair (Re, Im). `NoValue` is thrown when exp(-z^2) overflows (for example im = -30 with re = 0).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### ErfiComplex

`Function ErfiComplex(re As Double, im As Double) As (Re As Double, Im As Double)` and an overload with `Single` arguments and a `(float Re, float Im)` result.

**In plain words:** Gives the imaginary error function `erfi(z) = -i erf(i z)` for a complex `z`.

**Inputs:** re and im are finite real numbers (the real and the imaginary part of z). All values have no unit.

**Result:** a pair (Re, Im). `NoValue` is thrown when exp(-z^2) overflows (for example im = -30 with re = 0).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### VoigtProfile

`Function VoigtProfile(x As Double, sigma As Double, gamma As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Voigt line profile `V(x; sigma, gamma)`: a Gaussian of standard deviation `sigma` convolved with a Lorentz profile of half width `gamma`, with area 1.

**Inputs:** x is a finite real number; sigma and gamma are finite and not negative, and not both 0. All values have no unit.

**Result:** the profile value at x.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### VoigtProfileDx

`Function VoigtProfileDx(x As Double, sigma As Double, gamma As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the derivative of the Voigt profile with respect to `x`.

**Inputs:** x is a finite real number; sigma and gamma are finite and not negative, and not both 0. All values have no unit.

**Result:** dV/dx.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### VoigtProfileDsigma

`Function VoigtProfileDsigma(x As Double, sigma As Double, gamma As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the derivative of the Voigt profile with respect to `sigma`.

**Inputs:** x is a finite real number; sigma and gamma are finite and not negative, and not both 0. All values have no unit.

**Result:** dV/dsigma.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### VoigtProfileDgamma

`Function VoigtProfileDgamma(x As Double, sigma As Double, gamma As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the derivative of the Voigt profile with respect to `gamma`.

**Inputs:** x is a finite real number; sigma and gamma are finite and not negative, and not both 0. All values have no unit.

**Result:** dV/dgamma.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### FresnelC

`Function FresnelC(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Fresnel cosine integral C(x), the integral of cos(pi t squared / 2) from 0 to x. Use it for diffraction, antenna work and transition curves (clothoids) of roads and rails.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** It is odd, and it goes to 1/2 for large `x`.

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_fresnel_c`. An input that the library cannot use throws `SpecialException`.

### FresnelS

`Function FresnelS(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Fresnel sine integral S(x), the integral of sin(pi t squared / 2) from 0 to x. Use it with `fresnel_c` for diffraction and clothoid curves.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** It is odd, and it goes to 1/2 for large `x`.

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_fresnel_s`. An input that the library cannot use throws `SpecialException`.

### FresnelF

`Function FresnelF(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Fresnel auxiliary function f(x). It is smooth, and `fresnel_c` and `fresnel_s` for large `x` are made from it.

**Inputs:**
- `x`: a real number, no unit. It must be finite and 0 or more.

**Result:** f(x) for `x` of 0 or more. `f(0)` is 1/2, and `f(x)` goes to 1/(pi x) for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

Calls the C function `rm_special_fresnel_f`. An input that the library cannot use throws `SpecialException`.

### FresnelG

`Function FresnelG(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Fresnel auxiliary function g(x), the companion of `fresnel_f`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and 0 or more.

**Result:** g(x) for `x` of 0 or more. `g(0)` is 1/2, and `g(x)` goes to 1/(pi squared x cubed) for large `x`.

**It fails when:** `x` is negative or not finite (invalid input).

Calls the C function `rm_special_fresnel_g`. An input that the library cannot use throws `SpecialException`.

### SinIntegral

`Function SinIntegral(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the sine integral Si(x), the integral of sin(t)/t from 0 to x. Use it in signal processing (the Gibbs effect) and in diffraction.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** Si(x). It is odd, and it goes to pi/2 for large `x`.

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_sin_integral`. An input that the library cannot use throws `SpecialException`.

### SinIntegralSi

`Function SinIntegralSi(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives si(x), which is Si(x) minus pi/2, without the loss of digits that the subtraction has for large `x`.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** si(x) = Si(x) - pi/2. For negative `x`, si(-x) = -si(x) - pi.

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_sin_integral_si`. An input that the library cannot use throws `SpecialException`.

### CosIntegral

`Function CosIntegral(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the cosine integral Ci(x) for positive `x`. Use it in signal processing and in the study of oscillating integrals.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** Ci(x), which goes to 0 for large `x` and is 0 near 0.6165. Near a zero the error is absolute, below 2e-16.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

Calls the C function `rm_special_cos_integral`. An input that the library cannot use throws `SpecialException`.

### CosIntegralCin

`Function CosIntegralCin(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the entire cosine integral Cin(x), the integral of (1 - cos t)/t from 0 to x. It is defined for all `x`, also at 0 and below.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** Cin(x). It is even, and Cin(x) = ln|x| + gamma - Ci(|x|).

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_cos_integral_cin`. An input that the library cannot use throws `SpecialException`.

### SinhIntegral

`Function SinhIntegral(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the hyperbolic sine integral Shi(x), the integral of sinh(t)/t from 0 to x.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** Shi(x). It is odd, and it grows like exp(x)/(2x).

**It fails when:** `x` is not finite (invalid input), or the result is above the largest finite number (no value, for `|x|` above about 713).

Calls the C function `rm_special_sinh_integral`. An input that the library cannot use throws `SpecialException`.

### CoshIntegral

`Function CoshIntegral(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the hyperbolic cosine integral Chi(x) for positive `x`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** Chi(x) = gamma + ln x + the integral of (cosh t - 1)/t from 0 to x. It is 0 near 0.5238, where the error is absolute, below 2e-16.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input), or the result is above the largest finite number (no value).

Calls the C function `rm_special_cosh_integral`. An input that the library cannot use throws `SpecialException`.

### TrigIntegralF

`Function TrigIntegralF(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the auxiliary function f(x) = Ci(x) sin x - si(x) cos x for positive `x`. It is smooth, and it is the base of the large-`x` values of Si and Ci.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** f(x), which goes to 1/x for large `x`.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

Calls the C function `rm_special_trig_integral_f`. An input that the library cannot use throws `SpecialException`.

### TrigIntegralG

`Function TrigIntegralG(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the auxiliary function g(x) = -Ci(x) cos x - si(x) sin x for positive `x`, the companion of `trig_integral_f`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** g(x), which goes to 1/x squared for large `x`.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

Calls the C function `rm_special_trig_integral_g`. An input that the library cannot use throws `SpecialException`.

### ExpintEin

`Function ExpintEin(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the entire function `Ein(x)`, the integral of `(1 - e^-t) / t` from 0 to `x`, for every real `x`.

**Inputs:**
- `x`: a real number, no unit, finite.

**Result:** The value `Ein(x)`, no unit. `Ein(0)` is 0.

**It fails when:** `x` is not finite (invalid input). `x` is below about -710 and the result does not fit in the type (no value).

Calls the C function `rm_special_expint_ein`. An input that the library cannot use throws `SpecialException`.

### ExpintEi

`Function ExpintEi(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the exponential integral `Ei(x)` for a real `x`. For negative `x` it is minus the function `E1` of `-x`.

**Inputs:**
- `x`: a real number, no unit, finite. `x = 0` gives minus infinity.

**Result:** The value `Ei(x)`, no unit. It is 0 at `x = 0.3725074107813666`.

**It fails when:** `x` is not finite (invalid input). `x` is above about 709.7 and the result does not fit in the type (no value).

Calls the C function `rm_special_expint_ei`. An input that the library cannot use throws `SpecialException`.

### ExpintEiScaled

`Function ExpintEiScaled(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `e^-x Ei(x)`. Use it for large `x`, where `Ei(x)` itself does not fit in the type.

**Inputs:**
- `x`: a real number, no unit, finite. `x = 0` gives minus infinity.

**Result:** The value `e^-x Ei(x)`, no unit. For large `|x|` it is close to `1/x`.

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_expint_ei_scaled`. An input that the library cannot use throws `SpecialException`.

### LogIntegral

`Function LogIntegral(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the logarithmic integral `li(x)`, the integral of `1 / ln t` from 0 to `x`. It estimates the number of primes up to `x`.

**Inputs:**
- `x`: a real number, no unit, finite, at least 0. `x = 1` gives minus infinity.

**Result:** The value `li(x) = Ei(ln x)`, no unit. `li(0)` is 0. The zero of `li` is at `1.4513692348833811`.

**It fails when:** `x` is not finite or is negative (invalid input). The result does not fit in the type (no value).

Calls the C function `rm_special_log_integral`. An input that the library cannot use throws `SpecialException`.

### LogIntegralOffset

`Function LogIntegralOffset(x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `li(x) - li(2)` for `x` of at least 2. Use it as the estimate of the number of primes up to `x`.

**Inputs:**
- `x`: a real number, no unit, finite, at least 2.

**Result:** The value of the integral of `1 / ln t` from 2 to `x`, no unit. `x = 2` gives 0.

**It fails when:** `x` is below 2 or not finite (invalid input).

Calls the C function `rm_special_log_integral_offset`. An input that the library cannot use throws `SpecialException`.

### Fresnel

`Function Fresnel(x As Double) As (Double, Double)` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the pair (S(x), C(x)) of the two Fresnel integrals in one call.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The pair `(S, C)`, both odd in `x`.

**It fails when:** `x` is not finite (invalid input).

Calls the C function `rm_special_fresnel`. An input that the library cannot use throws `SpecialException`.

### SinCosIntegral

`Function SinCosIntegral(x As Double) As (Double, Double)` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the pair (Si(x), Ci(x)) in one call, for positive `x`.

**Inputs:**
- `x`: a real number, no unit. It must be finite and greater than 0.

**Result:** The pair `(Si, Ci)`.

**It fails when:** `x` is not finite, or it is 0 or negative (invalid input).

Calls the C function `rm_special_sin_cos_integral`. An input that the library cannot use throws `SpecialException`.

### ZetaComplex

`Function ZetaComplex(re As Double, im As Double) As (Re As Double, Im As Double)` and an overload with `Single` arguments and a `(float Re, float Im)` result.

**In plain words:** Gives the Riemann zeta function `zeta(s)` for a complex `s = re + i im`.

**Inputs:** re and im are finite real numbers. s = 1 has no value. All values have no unit.

**Result:** a pair (Re, Im).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### HurwitzZetaComplex

`Function HurwitzZetaComplex(re As Double, im As Double, a As Double) As (Re As Double, Im As Double)` and an overload with `Single` arguments and a `(float Re, float Im)` result.

**In plain words:** Gives the Hurwitz zeta function `zeta(s, a)` for a complex `s` and a real `a > 0`.

**Inputs:** re and im are finite real numbers; a is finite and greater than 0. All values have no unit.

**Result:** a pair (Re, Im).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### RiemannSiegelTheta

`Function RiemannSiegelTheta(t As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the phase `theta(t)` that turns `zeta(1/2 + i t)` into a real number.

**Inputs:** t is a finite real number. The value is in radians.

**Result:** theta(t).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### HardyZ

`Function HardyZ(t As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the real function `Z(t) = exp(i theta(t)) zeta(1/2 + i t)`, which is zero where zeta has a zero on the critical line.

**Inputs:** t is a finite real number. All values have no unit.

**Result:** Z(t).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### GramPoint

`Function GramPoint(n As Integer) As Double` and `float GramPointF32(int n)`, which has the same inputs and a `Single` result.

**In plain words:** Gives the Gram point `g_n`, where `theta(t) = n pi`.

**Inputs:** n is an integer from -1 upward, passed as a Java int.

**Result:** the Gram point t.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### ZetaZero

`Function ZetaZero(n As UInteger) As Double` and `float ZetaZeroF32(uint n)`, which has the same inputs and a `Single` result.

**In plain words:** Gives the height `t` of the `n`-th zero of zeta on the line `Re s = 1/2`.

**Inputs:** n is an integer from 1, passed as a `UInteger`.

**Result:** the height t of the zero.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### StieltjesGamma

`Function StieltjesGamma(k As UInteger) As Double` and `float StieltjesGammaF32(uint k)`, which has the same inputs and a `Single` result.

**In plain words:** Gives the Stieltjes constant `gamma_k`, a coefficient of the series of zeta at its pole `s = 1`.

**Inputs:** k is an integer from 0, passed as a `UInteger`.

**Result:** gamma_k.

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### DirichletL

`Function DirichletL(re As Double, im As Double, q As UInteger, n As UInteger) As (Re As Double, Im As Double)` and an overload with `Single` arguments and a `(float Re, float Im)` result.

**In plain words:** Gives the Dirichlet L-function `L(s, chi)` of a character `chi` for a complex `s`.

**Inputs:** re and im are finite real numbers; q and n are integers passed as `UInteger` values.

**Result:** a pair (Re, Im).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### DirichletCharacterValue

`Function DirichletCharacterValue(q As UInteger, n As UInteger, m As UInteger) As (Re As Double, Im As Double)` and an overload with `Single` arguments and a `(float Re, float Im)` result.

**In plain words:** The value chi(m) of the character with the Conrey label q, n.

**Inputs:** q, n and m are integers passed as `UInteger` values.

**Result:** a pair (Re, Im).

**It fails when:** an input is outside its domain, the result overflows, or the calculation does not converge.

### BesselJNu

`Function BesselJNu(nu As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Bessel function J of real order `nu`. Use it for heat conduction in wedges and Airy-type solutions.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** J_nu(x). At `x = 0`: 1 for `nu = 0`, 0 for `nu > 0`.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported".

Calls the C function `rm_special_bessel_j_nu`. An input that the library cannot use throws `SpecialException`.

### BesselYNu

`Function BesselYNu(nu As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the Bessel function Y of real order `nu`; it gives `-infinity` at `x = 0` for `nu >= 0`.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** Y_nu(x).

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported". The result outside the range of `f64` (small `x`, large `nu`) is an error, as for `bessel_yn`.

Calls the C function `rm_special_bessel_y_nu`. An input that the library cannot use throws `SpecialException`.

### BesselINu

`Function BesselINu(nu As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the modified Bessel function I of real order `nu`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** I_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

Calls the C function `rm_special_bessel_i_nu`. An input that the library cannot use throws `SpecialException`.

### BesselKNu

`Function BesselKNu(nu As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives the modified Bessel function K of real order `nu`; it gives `+infinity` at `x = 0`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** K_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

Calls the C function `rm_special_bessel_k_nu`. An input that the library cannot use throws `SpecialException`.

### BesselINuScaled

`Function BesselINuScaled(nu As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `exp(-x)` times [bessel_i_nu](#bessel_i_nu); it does not overflow for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** exp(-x) I_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

Calls the C function `rm_special_bessel_i_nu_scaled`. An input that the library cannot use throws `SpecialException`.

### BesselKNuScaled

`Function BesselKNuScaled(nu As Double, x As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `exp(x)` times [bessel_k_nu](#bessel_k_nu); it does not fall to 0 for large `x`. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** exp(x) K_nu(x); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

Calls the C function `rm_special_bessel_k_nu_scaled`. An input that the library cannot use throws `SpecialException`.

### BesselJyNu

`Function BesselJyNu(nu As Double, x As Double) As (Double, Double)` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives J and Y of real order `nu` in one call.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** The pair `(J_nu(x), Y_nu(x))`.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; `x = 0` with a negative non-whole `nu` (not supported); a non-whole `nu` where the power series loses digits (`x` above about `1.5 sqrt(|nu| + 1)`, or `nu` within 0.25 of a whole number for `Y`) gives the error "not supported".

Calls the C function `rm_special_bessel_jy_nu`. An input that the library cannot use throws `SpecialException`.

### BesselIkNu

`Function BesselIkNu(nu As Double, x As Double) As (Double, Double)` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Gives `I` and `K` of real order in one call. Use it for the Matern covariance and the von Mises-Fisher distribution.

**Inputs:**
- `nu`: the order, a real number, no unit, `|nu| <= 200`.
- `x`: a real number, no unit, from 0 to 100000.

**Result:** (I_nu(x), K_nu(x)); for the pair, a tuple of two numbers.

**It fails when:** `nu` or `x` is NaN, infinite or outside the range; the result is above the largest `f64`; `x = 0` with a negative non-whole `nu` for `I` (not supported).

Calls the C function `rm_special_bessel_ik_nu`. An input that the library cannot use throws `SpecialException`.

### BesselJZero

`Function BesselJZero(n As UInteger, k As UInteger) As Double` and `float BesselJZeroF32(uint n, uint k)`, which has the same inputs and a `Single` result.

**In plain words:** Gives the k-th positive zero of the Bessel function J of order `n`. Use it for the vibration modes of a round membrane.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `k`: the index of the zero, from 1 to 1000.

**Result:** A real number, no unit (the zero, as the argument `x` of the Bessel function).

**It fails when:** `n` is above 100, `k` is 0 or above 1000 (not supported).

Calls the C function `rm_special_bessel_j_zero`. An input that the library cannot use throws `SpecialException`.

### BesselYZero

`Function BesselYZero(n As UInteger, k As UInteger) As Double` and `float BesselYZeroF32(uint n, uint k)`, which has the same inputs and a `Single` result.

**In plain words:** Gives the k-th positive zero of the Bessel function Y of order `n`.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `k`: the index of the zero, from 1 to 1000.

**Result:** A real number, no unit (the zero, as the argument `x` of the Bessel function).

**It fails when:** `n` is above 100, `k` is 0 or above 1000 (not supported).

Calls the C function `rm_special_bessel_y_zero`. An input that the library cannot use throws `SpecialException`.

### BesselJPrimeZero

`Function BesselJPrimeZero(n As UInteger, k As UInteger) As Double` and `float BesselJPrimeZeroF32(uint n, uint k)`, which has the same inputs and a `Single` result.

**In plain words:** Gives the k-th positive zero of the derivative of J of order `n`. Use it for the cut-off of the TE modes of a round waveguide.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `k`: the index of the zero, from 1 to 1000.

**Result:** A real number, no unit (the zero, as the argument `x` of the Bessel function).

**It fails when:** `n` is above 100, `k` is 0 or above 1000 (not supported).

Calls the C function `rm_special_bessel_j_prime_zero`. An input that the library cannot use throws `SpecialException`.

### BesselJZeros

`Function BesselJZeros(n As UInteger, len As Double) As Double` and an overload with `Single` arguments and a `Single` result.

**In plain words:** Fills a slice with the first zeros of J of order `n`, in one pass.

**Inputs:**
- `n`: the order, a whole number from 0 to 100.
- `out`: the slice to fill; its length (at most 1000) is the number of zeros.

**Result:** Nothing; the slice `out` holds the first zeros in rising order.

**It fails when:** `n` is above 100, `k` is 0 or above 1000, or `out` has more than 1000 places (not supported).

Calls the C function `rm_special_bessel_j_zeros`. It returns an array that holds the values in order. An input that the library cannot use throws `SpecialException`.

### LogSumExp

`Function LogSumExp(x As ReadOnlySpan(Of Double)) As Double` and an overload with `Single`. It takes a span: a pointer and a length in C.

**In plain words:** Gives ln(sum of e^x) without overflow. An empty span gives negative infinity.

### LogSumExpWeighted

`Function LogSumExpWeighted(x As ReadOnlySpan(Of Double), w As ReadOnlySpan(Of Double)) As (Value As Double, Sign As Double)` and an overload with `Single`.

**In plain words:** Gives ln|sum of w e^x| and the sign of the sum. The spans must have the same length.

### DirichletCharacterInfo

`Function DirichletCharacterInfo(q As UInteger, n As UInteger) As (IsPrincipal As Boolean, IsEven As Boolean, Order As UInteger, Conductor As UInteger)`.

**In plain words:** Gives whether the character with the Conrey label q, n is principal and even, its order and its conductor.

**It fails when:** the label is not valid.

### Version

`Function Version() As String` gives the version of the loaded C library. It has no input or unit.

### ErrorKind

`Function ErrorKind(code As Integer) As SpecialErrorKind` decodes a C error code. It returns `Ok` for success.
The input is an encoded C code, with no unit. Calculation methods throw an exception instead of returning a code.

### ErrorKindName

`Function ErrorKindName(code As Integer) As String` gives the C name, such as `invalid_input`, for an encoded C code.
The input and output have no unit.

## Numbers with an uncertainty

Plain calls do not change. This section is for a measured input that has a standard deviation.
Each function that has an uncertain form has a second overload with the same name.
Each real argument is a `Measured(Value, StdDev)`, in the order of the plain method.
`Measured.Exact(x)` is an exact input. The result is a `MeasuredResult`.
The example above shows a plain call and a measured call side by side.

`measured.Value` has the same bits as the plain result. `measured.StdDev` is the standard deviation of the result, in its unit.
`measured.Gradient` holds the partial derivative for each input. Its first item has the index 0.
An input within 2 standard deviations of its limit gives the full result and a `near_limit` warning that names the input.
`ToString` shows the warnings, and `Warnings` lists them.
A standard deviation that is negative, infinite or NaN throws `SpecialException` of kind `BadStdDev`,
and its `Field` is `std_dev`.
An output that is unavailable has a `Reason`, and `IsAvailable` is false. To read `Value` or `StdDev` then throws
`SpecialException` of kind `Unavailable` with the reason.
Count arguments of a function (such as `k` and `n` of `BinomialCdf`) must have `StdDev` 0.

## Bulk call

`SpecialFunctions.CallArray(name, columns)` calculates a whole column with one call into the C library.
It gives the arrays `Value` and `Status` (0 value, 1 invalid input, 2 no value, 3 no convergence).
A bad row has NaN. A column of length 1 is used for every row. A wrong call throws `SpecialException`.

### hyp1f1_u

`Function Hyp1f1(a As Measured, b As Measured, x As Measured) As MeasuredResult`. The standard deviations of `a` and `b` must be 0.

**In plain words:** Gives M(a, b, x) and its first-order standard deviation for an uncertain `x`.

### hyperu_u

`Function Hyperu(a As Measured, b As Measured, x As Measured) As MeasuredResult`. The standard deviations of `a` and `b` must be 0.

**In plain words:** Gives U(a, b, x) and its first-order standard deviation for an uncertain `x`.

### bessel_j_nu_u

`Function BesselJNu(nu As Measured, x As Measured) As MeasuredResult`. The standard deviation of `nu` must be 0.

**In plain words:** Gives J of real order with a standard uncertainty in `x`. The order has no uncertainty.

### bessel_y_nu_u

`Function BesselYNu(nu As Measured, x As Measured) As MeasuredResult`. The standard deviation of `nu` must be 0.

**In plain words:** Gives Y of real order with a standard uncertainty in `x`. The order has no uncertainty.

### bessel_i_nu_u

`Function BesselINu(nu As Measured, x As Measured) As MeasuredResult`. The standard deviation of `nu` must be 0.

**In plain words:** Gives I of real order with a standard uncertainty in `x`. The order has no uncertainty.

### bessel_k_nu_u

`Function BesselKNu(nu As Measured, x As Measured) As MeasuredResult`. The standard deviation of `nu` must be 0.

**In plain words:** Gives K of real order with a standard uncertainty in `x`. The order has no uncertainty.

### bessel_i_nu_scaled_u

`Function BesselINuScaled(nu As Measured, x As Measured) As MeasuredResult`. The standard deviation of `nu` must be 0.

**In plain words:** Gives e^-x I of real order with a standard uncertainty in `x`. The order has no uncertainty.

### bessel_k_nu_scaled_u

`Function BesselKNuScaled(nu As Measured, x As Measured) As MeasuredResult`. The standard deviation of `nu` must be 0.

**In plain words:** Gives e^x K of real order with a standard uncertainty in `x`. The order has no uncertainty.

### lambert_w0_u

`Function LambertW0(x As Measured) As MeasuredResult`.

**In plain words:** Gives `W0(x)` for a measured `x` (a value and a standard deviation) with the standard deviation of the result.

### lambert_wm1_u

`Function LambertWm1(x As Measured) As MeasuredResult`.

**In plain words:** Gives `W-1(x)` for a measured `x` with the standard deviation of the result.

### wright_omega_u

`Function WrightOmega(x As Measured) As MeasuredResult`.

**In plain words:** Gives `omega(x)` for a measured `x` with the standard deviation of the result.

### voigt_profile_u

`Function VoigtProfile(x As Measured, sigma As Measured, gamma As Measured) As MeasuredResult`.

**In plain words:** Gives the Voigt profile for measured inputs, with its standard deviation.

## Release notes

This page documents the Visual Basic binding and its checked example.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-special/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
