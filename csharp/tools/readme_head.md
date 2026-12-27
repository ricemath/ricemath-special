# ricemath-special for C# and .NET

{{LANGUAGES}}

This library calculates real special functions for science, engineering and statistics.
It includes gamma and beta functions, error functions, probability tails and their inverses.
Each function has a `double` form and a `float` overload. The float form calculates in float precision.
It needs .NET 10 or later. The assembly is `RiceMath.Special` and has no NuGet dependency.
You can call it from C#, F# and Visual Basic.

## Install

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


## Scalar Bessel functions of real order

`SpecialFunctions.BesselJNu(0.0, 0.0)` gives `1`. The overloads accept double or float.

Use `BesselJNu`, `BesselYNu`, `BesselINu`, `BesselKNu`, `BesselINuScaled` and `BesselKNuScaled` for J, Y, I, K, `exp(-x) I` and `exp(x) K`. The dimensionless order `nu` must satisfy `|nu| <= 200`; the dimensionless argument must satisfy `0 <= x <= 100000`. Nonfinite or out-of-domain inputs raise `SpecialException`. Regions with no supported evaluation also raise that exception, with the explanation "not supported".
