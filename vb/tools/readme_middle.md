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

