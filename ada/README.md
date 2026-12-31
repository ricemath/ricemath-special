# Ada special functions

The generic packages take `Float` or `Long_Float` and return a discriminated
result: check `Ok` before reading the value or `Failure`. The native packages
implement their algorithms in Ada. The scalar integer-order Bessel additions,
`Extended`, `Uncertain` and `Bulk` call the C library; link
`libricemath_special_capi.a` with `-ldl -lpthread -lm` as in
`tests/ricemath_special_tests.gpr`.

## Integer-order Bessel functions

Instantiate `Ricemath_Special.Bessel (Long_Float)` (or `Float`). It has
`Bessel_Jn`, `Bessel_Yn`, `Bessel_In`, `Bessel_Ine`, `Bessel_Kn` and `Bessel_Kne`,
with `(N : Integer; X : Real) return R.Result`. Orders have absolute value at
most 100000. Negative orders follow the integer-order symmetries. `Ine` and
`Kne` are exponentially scaled. `Float` uses the C f32 scalar functions;
`Long_Float` uses the C double functions. Domain, convergence and overflow
errors are returned as values.

## Integral, Kummer and complex functions

Instantiate `Ricemath_Special.Extended (Long_Float)`. The following functions
return `R.Result`; arguments and values have no unit:

| Function | Arguments |
| --- | --- |
| `Fermi_Dirac` | `S, X : Real` |
| `Bose_Einstein` | `S, X : Real` |
| `Fermi_Dirac_Half` | `X : Real` |
| `Fermi_Dirac_Minus_Half` | `X : Real` |
| `Fermi_Dirac_Three_Halves` | `X : Real` |
| `Hyp1f1` | `A, B, X : Real` |
| `Hyp1f1_Regularized` | `A, B, X : Real` |

`Faddeeva_W`, `Erf_Complex`, `Erfc_Complex` and `Erfi_Complex` take
`Re, Im : Real` and return `Complex_Result` with `Re` and `Im` on success.
These functions evaluate in C double and convert to `Real`; they do not
promise bit identity with the C f32 functions. Errors retain the C argument
name and reason, including unsupported regions and result overflow.

```ada
with Ricemath_Special.Extended;
procedure Example is
   package E is new Ricemath_Special.Extended (Long_Float);
   V : constant E.R.Result := E.Hyp1f1 (1.0, 2.0, 1.0);
begin
   if not V.Ok then
      raise Program_Error;
   end if;
end Example;
```

## Measured inputs

Instantiate `Ricemath_Special.Uncertain (Long_Float)`. Its `Fermi_Dirac` and
`Bose_Einstein` overloads take `S, X : Measured`; `Hyp1f1` takes
`A, B, X : Measured`. Read successful output with `Value` and `Std_Dev`.
The integral overloads cover the C `_u` and `_propagate` forms with independent
inputs and return gradients in input order. Their order `S` must have zero
standard deviation. Kummer uses the C `_u` form, requires exact `A` and `B`,
and returns `Count = 0` because that ABI provides no gradient. Negative
standard deviations are errors. Notes use the existing `Uncertain` note API;
check for unavailable output before reading its value or standard deviation.

## Dirichlet character names

`Ricemath_Special.Zeta_Complex.Make_Character (Q, N)` creates a character.
`Value (Chi, M)` is the C `dirichlet_character_value` operation. The C
`dirichlet_character_info` operation is the combination of `Is_Principal`,
`Is_Even`, `Order` and `Conductor` on the character. These APIs and their
fixture replay tests already exist; no duplicate operations are needed.

## Bulk calls and statistics

`Ricemath_Special.Bulk` is a C-double binding. `Function_Count` gives the
number of table functions; enumerate IDs from zero to count minus one.
`Function_Name` writes a `Text` and a status; `Function_Arity` returns the
input column count (negative for an invalid ID). `Call_Batch` takes an array
of `Column` access values, a result `Values` array and a `Statuses` array.
All columns and both output arrays must have equal length. Shape errors and
null columns return status 1 before calling C. Other return codes follow the
C ABI. A successful batch may still contain failed rows; inspect each row
status before using its value. The arrays remain owned by the caller.

`Call_Batch_Stats` also takes `First_Row` and a caller-owned `Bulk_Stats`.
Set `Struct_Size` to `Bulk_Stats'Size / System.Storage_Unit`. Call
`Initialize_Summary` for each summary, then assign its address to `Total` or to a
group summary array. `Read_Summary` reads the count, failed count,
mean, sample standard deviation, extrema and original row indexes.
`Bulk_Stats_Merge` merges matching statistics layouts. Optional limit,
histogram and group storage use C-compatible records and addresses: initialize
counts to zero and keep every referenced object alive during calls. Limits
are at most 16 and bins at most 256; group IDs are C uint32 values indexed by
the row number in the whole file. All status codes are returned as values.

## Tests

`tests/bessel_tests.adb` replays both precisions of the Bessel data.
`tests/language_gaps_tests.adb` replays `tests/data/polylog`, `hyp1f1`,
`faddeeva` and the measured integral reference, and checks bulk shape errors,
function lookup, summary calculation and chunk merging. Existing character
replays are in `tests/zeta_complex_tests.adb`. Build and run through
`tests/ricemath_special_tests.gpr` from the repository root.
