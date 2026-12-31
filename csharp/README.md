# ricemath-special for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-special/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-special/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-special/blob/main/python/REA <<cut 1255 chars by kit>>

This library calculates real special functions for science, engineering and statistics.
It includes gamma and beta functions, error functions, probability tails and their inverses.
Each function has a `double` form and a `float` overload. The float form calculates in float precision.
It needs .NET 10 or later. The assembly is `RiceMath.Special` and has no NuGet dependency.
You can call it from C#, F# and Visual Basic.

## Install

Install the package with:

```sh
dotnet add package RiceMath.Special
```

If the registry does not have this version, build it from the source:

Build the assembly and reference it from your project:

```sh
dotnet build csharp/src/RiceMath.Special.csproj -c Release
```

```xml
<ItemGroup>
  <Reference Include="RiceMath.Special" HintPath="RiceMath.Special.dll" />
</ItemGroup>
```

The assembly calls the C library `ricemath_special_capi` (`libricemath_special_capi.so` on Linux,
`libricemath_special_capi.dylib` on macOS, `ricemath_special_capi.dll` on Windows).
The loader looks for the library in this order:

1. The file named by the environment variable `RICEMATH_SPECIAL_LIB`. A bad path is an error.
2. The library next to the assembly, or in its `runtimes/<rid>/native` folder.
3. The system library search path.

When none works, the error names `RICEMATH_SPECIAL_LIB` and the expected file name.

## Complete example

Save this as `Program.cs`:

```csharp
using RiceMath.Special;

Console.WriteLine($"gamma(5) = {SpecialFunctions.Gamma(5.0)}");
try
{
    SpecialFunctions.Beta(2.0, -1.0);
}
catch (SpecialException error)
{
    Console.WriteLine($"{error.Kind}: {error.Field}");
}
```

Output:

```text
gamma(5) = 24
InvalidInput: b
```

## Read an error

A failed calculation throws `SpecialException`. Its `Kind` is `InvalidInput`, `NoValue`, `NoConvergence`,
`NullPointer`, `Panic` or `UnknownError`.
Read `Field` for the core argument name and `Reason` for its explanation.
`ArgumentPosition` is the zero-based position in the C signature, or -1 if absent.
The exception also has `Code`, `Set`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`.
These copy every field of the C error detail. This library leaves `Set` and the numeric detail fields at zero.
A successful call returns only the value. The example above catches an invalid second beta argument and goes on.

## F# and Visual Basic

F#:

```fsharp
open RiceMath.Special

printfn "gamma(5) = %g" (SpecialFunctions.Gamma 5.0)
```

Visual Basic:

```vb
Imports RiceMath.Special

Module Program
    Sub Main()
        Console.WriteLine("gamma(5) = " & SpecialFunctions.Gamma(5.0).ToString())
    End Sub
End Module
```

## Functions

All inputs and results are dimensionless, except that a normal standard score measures standard deviations.
Every floating input must be finite. Each call uses its own storage for the error detail.
Calls can run at the same time on different threads.
All methods are static methods of `RiceMath.Special.SpecialFunctions`.
No C functions are excluded. The header has no slice arguments, callbacks or returned result structs,
so no method needs a span, a delegate or a record struct.
For `ExpintEn` and `Polygamma`, the order `n` is a C# `uint`.
The library may reject orders within that range if the mathematical method does not support them.

### Gamma

`double Gamma(double x)` and an overload with `float` arguments and a `float` result.

**In plain words:** Gives the gamma function. It is the smooth version of the factorial: gamma(5) is 24, which is 4 factorial. Use it when you need a factorial of a number that is not a whole number.

**Inputs:**
- `x`: a real number, no unit. It must be finite (not NaN and not infinite).

**Result:** The value of gamma at `x`. It is negative for some negative `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value). The result is larger than the biggest number of the type (no value); for `f64` this starts at about `x = 171.62`.

### LnGamma

`double LnGamma(double x)` and an overload with `float` arguments and a `float` result.

**In plain words:** Gives the natural logarithm of the absolute value of gamma. Use it when gamma itself is too big to store, for example for `x` of 1000.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of ln(|gamma(x)|). Use `gamma_sign` to get the sign.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

### GammaSign

`double GammaSign(double x)` and an overload with `float` arguments and a `float` result.

**In plain words:** Tells you if gamma is positive or negative at a point. Use it with `ln_gamma` when you need the full signed value.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** `1` if gamma(x) is positive, `-1` if it is negative.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

### Digamma

`double Digamma(double x)` and an overload with `float` arguments and a `float` result.

**In plain words:** Gives the rate of change of ln(gamma) at a point. Use it in statistics, for example to fit a gamma or beta distribution.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of digamma at `x`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

### Trigamma

`double Trigamma(double x)` and an overload with `float` arguments and a `float` result.

**In plain words:** Gives the rate of change of digamma at a point. Use it when you need the variance of an estimate in a gamma or beta model.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of trigamma at `x`. It is positive for `x > 0`.

**It fails when:** `x` is not finite (invalid input). `x` is 0 or a negative whole number (no value).

### Erf

`double Erf(double x)` and an overload with `float` arguments and a `float` result.

**In plain words:** Gives the error function. It tells you the chance that a normal random value falls within a set distance of its mean, after a scale change. Use it in statistics and in heat flow problems.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from -1 to 1. It is 0 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.

### Erfc

`double Erfc(double x)` and an overload with `float` arguments and a `float` result.

**In plain words:** Gives 1 minus the error function. Use it when `x` is large and you need the small tail value with full accuracy. A direct `1 - erf(x)` would lose all digits.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A value from 0 to 2.

**It fails when:** `x` is not finite (invalid input). The continued fraction does not converge (no convergence); this is rare.

### Erfcx

`double Erfcx(double x)` and an overload with `float` arguments and a `float` result.

**In plain words:** Gives the complementary error function, multiplied by a growth factor that cancels its fast fall. Use it when `erfc(x)` is too small to store but you still need a number.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** A positive value. It is 1 at `x = 0`.

**It fails when:** `x` is not finite (invalid input). The result is larger than the biggest number of the type, for a very negative `x` (no value). The continued fraction does not converge (no convergence).

### Dawson

`double Dawson(double x)` and an overload with `float` arguments and a `float` result.

**In plain words:** Gives Dawson's integral. Use it in plasma physics, in spectral line shapes and in the study of the imaginary error function.

**Inputs:**
- `x`: a real number, no unit. It must be finite.

**Result:** The value of Dawson's integral. It is odd: the result for `-x` is the negative of the result for `x`.

**It fails when:** `x` is not finite (invalid input).

### ErfInv

`double ErfInv(double p)` and an overload with `float` arguments and a `float` result.

**In plain words:** Answers this question: which `x` gives `erf(x) = p`? Use it to turn a chance into a distance from the mean.

**Inputs:**
- `p`: a value of the error function, no unit. It must be finite and from -1 to 1.

**Result:** The `x` with `erf(x) = p`.

**It fails when:** `p` is not finite or is outside -1 to 1 (invalid input). `p` is exactly -1 or 1 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).

### ErfcInv

`double ErfcInv(double q)` and an overload with `float` arguments and a `float` result.

**In plain words:** Answers this question: which `x` gives `erfc(x) = q`? Use it when `q` is a small tail chance that you know with full accuracy.

**Inputs:**
- `q`: a value of the complementary error function, no unit. It must be finite and from 0 to 2.

**Result:** The `x` with `erfc(x) = q`.

**It fails when:** `q` is not finite or is outside 0 to 2 (invalid input). `q` is exactly 0 or 2 (no value, because the answer is infinite). The solver does not stop within 100 steps (no convergence).

### Beta

`double Beta(double a, double b)` and an overload with `float` arguments and a `float` result.

**In plain words:** Gives the beta function. It tells you how two shapes `a` and `b` combine. Use it as the scale factor of the beta distribution.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of beta(a, b), which is gamma(a) times gamma(b) divided by gamma(a + b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).

### LnBeta

`double LnBeta(double a, double b)` and an overload with `float` arguments and a `float` result.

**In plain words:** Gives the natural logarithm of the beta function. Use it when beta itself is too big or too small to store.

**Inputs:**
- `a`: shape, no unit. It must be finite and greater than 0.
- `b`: shape, no unit. It must be finite and greater than 0.

**Result:** The value of ln(beta(a, b)).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is not finite in the type (no value).

### GammaRatio

`double GammaRatio(double a, double b)` and an overload with `float` arguments and a `float` result.

**In plain words:** Gives gamma(a) divided by gamma(b) without storing the two big numbers. Use it when `a` and `b` are large and close to each other.

**Inputs:**
- `a`: no unit. It must be finite and greater than 0.
- `b`: no unit. It must be finite and greater than 0.

**Result:** The value of gamma(a) / gamma(b).

**It fails when:** `a` or `b` is not finite or not above 0 (invalid input). The result is larger than the biggest number of the type (no value).

### Pochhammer

`double Pochhammer(double x, double n)` and an overload with `float` arguments and a `float` result.

**In plain words:** Gives the rising product x times (x + 1) times (x + 2) and so on, for `n` factors. Use it in series and in counting formulas. The count `n` does not need to be a whole number.

**Inputs:**
- `x`: start of the product, no unit. It must be finite and greater than 0.
- `n`: count of factors, no unit. It must be finite and at least 0.

**Result:** The value of gamma(x + n) / gamma(x).

**It fails when:** `x` is not finite or not above 0 (invalid input). `n` is not finite or below 0 (invalid input). The result is larger than the biggest number of the type (no value).

### GammaP

`double GammaP(double a, double x)` and an overload with `float` arguments and a `float` result.

**In plain words:** Gives the chance that a gamma-
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 102716 bytes)
