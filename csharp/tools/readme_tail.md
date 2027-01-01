### FunctionCount

`int SpecialFunctions.FunctionCount()` returns the number of bulk functions.

### FunctionName

`string SpecialFunctions.FunctionName(int function)` returns the C name for an id from zero through
`FunctionCount() - 1`. An invalid id throws `SpecialException` with kind `InvalidInput`.
`BulkStatistics.Merge` joins summaries when both objects request only a summary.

## Numbers with an uncertainty

Plain calls do not change: the same signature, the same result bits, no new argument and no new dependency.
This section is for a measured input that has a standard deviation.
Each function that has an uncertain form has a second overload with the same name.
Each real argument is a `Measured(Value, StdDev)`, in the order of the plain method.
`Measured.Exact(x)` is an exact input. The result is a `MeasuredResult`.
The plain call and the uncertain call, side by side:

```csharp uncertain
using RiceMath.Special;

double plain = SpecialFunctions.Erf(0.5);
MeasuredResult measured = SpecialFunctions.Erf(new Measured(0.5, 0.01));
Console.WriteLine($"plain = {plain}");
Console.WriteLine($"measured = {measured}");
Console.WriteLine($"gradient = {measured.Gradient[0]}");

MeasuredResult near = SpecialFunctions.ErfInv(new Measured(0.99, 0.01));
Console.WriteLine($"near = {near}");
Console.WriteLine($"warnings = {near.Warnings.Count}");

try
{
    _ = new Measured(0.5, -1.0);
}
catch (SpecialException error)
{
    Console.WriteLine($"{error.Kind}: {error.Field}");
}
```

Output:

```text uncertain
plain = 0.5204998778130465
measured = 0.5204998778130465 +/- 0.008787825789354447
gradient = 0.8787825789354448
near = 1.8213863677184496 +/- 0.24450876473746427 [near_limit: an input is near a limit or a formula seam: p]
warnings = 1
BadStdDev: std_dev
```

`measured.Value` has the same bits as `plain`. `measured.StdDev` is the standard deviation of the result, in its unit.
`measured.Gradient` holds the partial derivative for each input.
An input within 2 standard deviations of its limit gives the full result and a `near_limit` warning that names the input.
`ToString` shows the warnings, and `Warnings` lists them. A std_dev that is negative, infinite or NaN throws
`SpecialException` of kind `BadStdDev`, and the message names `std_dev`.
An output that is unavailable has a `Reason` and `IsAvailable` is false. To read `Value` or `StdDev` then throws
`SpecialException` of kind `Unavailable` with the reason.
`SpecialFunctions.ErfPropagate(values, stdDevs, correlation)` takes spans and an optional correlation matrix in row order.
Count arguments of a function (such as `k` and `n` of `BinomialCdf`) must have `StdDev` 0.

## Bulk call

`SpecialFunctions.CallArray(name, params double[][] columns)` calculates a whole column with one call into
the C library. It gives `(double[] Value, int[] Status)` (0 value, 1 invalid input, 2 no value, 3 no
convergence). A bad row has NaN. A column of length 1 is used for every row. A wrong call throws
`SpecialException`.

```csharp bulk
(double[] value, int[] status) = SpecialFunctions.CallArray("ln_gamma", [1, 2.5, double.NaN, 4]);
```

## Release notes

The C# binding provides the C library's real functions in float and double precision.
It requires .NET 10 and uses source-generated P/Invoke.

Source and issues: https://github.com/ricemath/ricemath-special/tree/main/csharp

{{FOOTER}}
