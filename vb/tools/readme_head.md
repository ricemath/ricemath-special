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

