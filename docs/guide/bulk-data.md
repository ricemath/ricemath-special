# Bulk data: one call for a whole column

A table with many rows needs one function result for each row. A call for each row is slow in
Python, because the loop costs more than the formula. One bulk call does the loop in the library.
In the project `ricemath-psychro`, one function took 1086 ns for each row in a Python loop and
18.8 ns in one bulk call. Measured numbers for this library are in
[benchmarks](../benchmarks.md#bulk-calls) and `docs/bulk-facts.json`.

The bulk call is in Rust (`ricemath_special::bulk`), in the C library (`rm_special_call_batch`) and in
Python (`call_batch` and `call_array`), in R (`rm_call_array`), in MATLAB (`ricemath.special.call_array`),
in Go (`special.CallArray`), in JavaScript with wasm (`callArray`), in Java (`Special.callArray`), in C#
(`SpecialFunctions.CallArray`) and in Fortran (`rm_call_array`).
Ada, Perl, COBOL and Excel have no bulk call yet, and no statistics call (`call_array_stats`): they list it as missing.

## Rules

- Each row uses the plain function with the same name, and has its bits. A bulk call has no
  formula of its own.
- Sources: for a row, the sources are those of the plain function. Read the "Sources" line of the
  function in [the function pages](../pages/functions.md), and its spec file in `spec/`. A function
  with no citation stays on `docs/missing-citations.txt`.
- A bad row does not stop the call. Its result is NaN and its status is not 0.
- An input column of length 1 is used for every row.
- A mistake in the call itself (unknown function, wrong column count, columns of other lengths)
  is found before any value is written.

| Status | Meaning |
|---|---|
| 0 | the row has a value |
| 1 | invalid input |
| 2 | no value (a pole, an end point or an overflow) |
| 3 | no convergence |

## One column

Give one input column and get one result column.

```rust
use ricemath_special::bulk::{call_batch, function_id};

let id = function_id("erf").unwrap();
let x = [0.0, 0.5, 1.0, 2.0];
let mut out = [0.0; 4];
let mut status = [0; 4];
call_batch(id, &[&x], &mut [&mut out[..]], &mut status).unwrap();
for i in 0..4 {
    assert_eq!(out[i].to_bits(), ricemath_special::erf(x[i]).unwrap().to_bits());
    assert_eq!(status[i], 0);
}
```

In Python: `values, status = pyrmathspecial.call_array("erf", [0.0, 0.5, 1.0, 2.0])`.

### R

`rm_call_array(name, ...)` takes one numeric vector or data frame column for each input. It makes one
call into the C library for all rows. It gives a list with `value` and `status`. A bad row has `NA`
in `value` and its code in `status`. A vector of length 1 is used for every row.

```r
out <- rm_call_array("ln_gamma", c(1, 2.5, NaN, 4))
out$value   # 0.0, 0.2846829, NA, 1.7917595
out$status  # 0, 0, 1, 0
```

### MATLAB

`[y, status] = ricemath.special.call_array(name, x1, ...)` takes one real array for each input and
makes one call into the C library. `y` is a double array of the input shape, with NaN for a bad row.
`status` is an `int32` array with the code of each row. A scalar input is used for every row.

```matlab
[y, status] = ricemath.special.call_array('ln_gamma', [1 2.5 NaN 4]);
% status is int32([0 0 1 0]) and y(3) is NaN
```

### Go

`special.CallArray(name, columns ...[]float64)` takes one `[]float64` for each input. The loop is inside
the library. It gives the result slice and the `[]int32` status slice. A bad row has NaN and its code in the
status. A column of length 1 is used for every row. A mistake in the call itself gives an error that wraps
`special.ErrBulkCall`. The Go module has 41 of the 47 functions: the six real-order Bessel functions
(`bessel_i_nu` and the other five) are not in it. The package `specialcgo` (tag `ricemath_capi`) has
the same call; it makes one C call (`rm_special_call_batch`) for the whole column.

```go
value, status, err := special.CallArray("ln_gamma", []float64{1, 2.5, math.NaN(), 4})
// status is []int32{0, 0, 1, 0} and value[2] is NaN
```

### JavaScript

`callArray(name, ...columns)` of the object `f64` of the wasm module takes one `Float64Array` for each
input. One call crosses the wasm boundary for the whole column: the loop is inside the module. It gives
`{ value: Float64Array, status: Int32Array }`. A bad row has NaN and its code in the status. A column of
length 1 is used for every row.

```js
const { value, status } = m.f64.callArray("ln_gamma", Float64Array.of(1, 2.5, NaN, 4));
// status is Int32Array [0, 0, 1, 0] and value[2] is NaN
```

### Java

`Special.callArray(name, double[]... columns)` takes one `double[]` for each input and makes one call into
the C library (`rm_special_call_batch`) for the whole column. It gives a `BulkResult` with `value()` and
`status()`. A bad row has NaN and its code in the status. A column of length 1 is used for every row. A
mistake in the call itself throws `SpecialException` of kind `INVALID_INPUT`.

```java bulk
BulkResult out = Special.callArray("ln_gamma", new double[] {1, 2.5, Double.NaN, 4});
// out.status() is {0, 0, 1, 0} and out.value()[2] is NaN
```

### C#

`SpecialFunctions.CallArray(name, params double[][] columns)` takes one `double[]` for each input and makes
one call into the C library for the whole column. It gives the tuple `(double[] Value, int[] Status)`. A bad
row has NaN and its code in the status. A column of length 1 is used for every row. A mistake in the call
itself throws `SpecialException` of kind `InvalidInput`.

```csharp bulk
(double[] value, int[] status) = SpecialFunctions.CallArray("ln_gamma", [1, 2.5, double.NaN, 4]);
// status is { 0, 0, 1, 0 } and value[2] is NaN
```

### Fortran

`call rm_call_array(name, value, status, call_status, x1 [, x2])` takes one `real(c_double)` array for each
input and makes one call into the C library for the whole column. It fills the arrays `value` and `status`
(one entry for each row). A bad row has NaN and its code in `status`. A column of length 1 is used for every
row. `call_status` is 0, or 1 when the call itself is wrong; then nothing is written.

```fortran
call rm_call_array('ln_gamma', value, status, call_status, [1.0_c_double, 2.5_c_double, 4.0_c_double])
! call_status is 0 and status is 0, 0, 0
```

## One constant input

A column of length 1 is used for every row. Here `a` is 2.5 for all rows.

```rust
use ricemath_special::bulk::{call_batch, function_id};

let id = function_id("gamma_p").unwrap();
let x = [0.5, 1.0, 2.0, 4.0];
let mut out = [0.0; 4];
let mut status = [-1; 4];
call_batch(id, &[&[2.5], &x], &mut [&mut out[..]], &mut status).unwrap();
for i in 0..4 {
    let plain = ricemath_special::gamma_p(2.5_f64, x[i]).unwrap();
    assert_eq!(out[i].to_bits(), plain.to_bits());
}
assert_eq!(status, [0; 4]);
```

## Failed rows

A row that fails has NaN and a status that is not 0. The other rows keep the bits of the plain call.

```rust
use ricemath_special::bulk::{call_batch, function_id, STATUS_OK};

let id = function_id("ln_gamma").unwrap();
let x = [1.0, 2.5, f64::NAN, 4.0];
let mut out = [0.0; 4];
let mut status = [0; 4];
call_batch(id, &[&x], &mut [&mut out[..]], &mut status).unwrap();
assert!(out[2].is_nan());
assert_ne!(status[2], STATUS_OK);
for i in [0, 1, 3] {
    assert_eq!(status[i], STATUS_OK);
    assert_eq!(out[i].to_bits(), ricemath_special::ln_gamma(x[i]).unwrap().to_bits());
}
```

In Python, `status[k] != 0` marks the bad rows of `call_array`.

## Chunks of a large file

Read a part of the file, call, write, and read the next part. Memory stays small and the result
equals one call on the whole file, because each row depends on its own inputs only.

```rust
use ricemath_special::bulk::{call_batch, function_id};

let id = function_id("erfc").unwrap();
let column: Vec<f64> = (0..1000).map(|i| f64::from(i) * 0.01 - 2.0).collect();
let mut joined = Vec::new();
for chunk in column.chunks(256) {
    let mut out = vec![0.0; chunk.len()];
    let mut status = vec![0; chunk.len()];
    call_batch(id, &[chunk], &mut [&mut out[..]], &mut status).unwrap();
    joined.extend(out);
}
let mut whole = vec![0.0; column.len()];
let mut status = vec![0; column.len()];
call_batch(id, &[&column[..]], &mut [&mut whole[..]], &mut status).unwrap();
for (a, b) in joined.iter().zip(&whole) {
    assert_eq!(a.to_bits(), b.to_bits());
}
```

## Threads

Cut the rows into parts, with the same cut for every column, the output and the status. Call each
part on its own thread. The joined result equals one call bit for bit.

```rust
use ricemath_special::bulk::{call_batch, function_id};

let id = function_id("erfcx").unwrap();
let x: Vec<f64> = (0..1003).map(|i| f64::from(i) * 0.013 - 2.0).collect();
let mut whole = vec![0.0; x.len()];
let mut whole_status = vec![0; x.len()];
call_batch(id, &[&x[..]], &mut [&mut whole[..]], &mut whole_status).unwrap();

let mut parts = vec![0.0; x.len()];
let mut parts_status = vec![0; x.len()];
let size = x.len().div_ceil(4);
std::thread::scope(|s| {
    let jobs = parts.chunks_mut(size).zip(parts_status.chunks_mut(size));
    for (k, (out, status)) in jobs.enumerate() {
        let col = &x[k * size..k * size + out.len()];
        s.spawn(move || call_batch(id, &[col], &mut [out], status).unwrap());
    }
});
assert_eq!(whole_status, parts_status);
for (a, b) in whole.iter().zip(&parts) {
    assert_eq!(a.to_bits(), b.to_bits());
}
```

Python releases the interpreter lock during the call, so the same cut works with
`threading.Thread` and `memoryview` slices.

## Statistics of the results

With a very large table you may want only an answer about the results, not the results. In Rust,
`call_batch_stats` (and `call_batch_stats_f32`) gives statistics in the same pass. Pass `None` for the
result column: the call then uses a small buffer on the stack and allocates nothing.

The parts are optional, in `BulkStatistics` of `ricemath-core`: a summary (count, failed rows, mean,
standard deviation, smallest and largest with their row), the rows below and above limits, a
histogram, and a summary for each group. A failed row is counted and left out of the other parts.
`first_row` is the number of the first row of the call in the whole file, so a file in chunks has
correct row numbers and the same statistics value goes on over the chunks. For threads, give each
thread its own statistics and join them with `RunningSummary::merge`.

```rust
use num_core::bulk::{BulkStatistics, RunningSummary};
use ricemath_special::bulk::{call_batch_stats, function_id};

let id = function_id("erf").unwrap();
let x = [0.0, 0.5, f64::NAN, 2.0];
let mut summary = RunningSummary::new();
let mut stats = BulkStatistics { summary: Some(&mut summary), ..Default::default() };
call_batch_stats(id, &[&x], x.len(), 0, None, None, &mut stats).unwrap();
assert_eq!((summary.count(), summary.failed()), (3, 1));
```

### Python

`call_array` and `call_batch` take the same parts as optional keyword parameters: `summary=True`,
`limits=[...]`, `histogram=(low, high, bins)` and `groups=ids` (a group number for each row of the
whole file). They then return a `BulkStatistics` with the named fields `summary`, `limits`,
`histogram` and `groups`, and the method `merge`. `values=False` gives the statistics only: no result
array is made. `first_row=` is the number of the first row of the call in the whole file, and
`stats=` continues the statistics of an earlier chunk. The calculation is in the library, not in a
Python loop. With no such parameter the return value is the same as before.

```python
import numpy as np
from pyrmathspecial import call_array

x = np.array([0.0, 0.5, np.nan, 2.0])
_values, _status, stats = call_array("erf", [x], summary=True, values=False)
assert (stats.summary.count, stats.summary.failed) == (3, 1)
```

For threads, give each thread its own call and join the objects with `merge`. The C form is
`rm_special_call_batch_stats` (see the [C bulk calls](../c-api.md#bulk-calls)).

### R, MATLAB, C#, JavaScript and Fortran

These languages take the statistics through an optional or named parameter of the bulk call, and keep the
call without statistics as it was. R: `rm_call_array(name, ..., stats = rm_bulk_stats(...))` and
`rm_bulk_stats_merge`. MATLAB: `ricemath.special.call_array` with a statistics struct from
`ricemath.special.bulk_stats`, and `ricemath.special.bulk_stats_merge`. C#: `SpecialFunctions.CallArray(name,
columns, statistics)` with a `BulkStatistics` object and its method `Merge`. JavaScript (wasm): `callArray(name,
...columns, options)` with an options object as the last argument, and `mergeStats`. Fortran: `rm_call_array`
with optional arguments of the type `rm_bulk_stats`, with `rm_bulk_stats_init` and `rm_bulk_stats_merge`.

### Go and Java

Go and Java have no optional or named parameters, so each has a second function. The first function does not
change, and present user code works with no change. The statistics are calculated in the C library.

Go (package `specialcgo`, tag `ricemath_capi`): `specialcgo.NewStatistics(StatsOptions{...})` makes a
`*Statistics` with the named fields `Summary`, `Limits`, `Histogram` and `Groups`, and
`specialcgo.CallArrayStats(name, stats, firstRow, values, columns...)` is the second function. The method
`Merge` joins two statistics, and `Close` frees the C memory. The pure Go package `special` has no C library
and so no statistics call.

```go
st, _ := specialcgo.NewStatistics(specialcgo.StatsOptions{Summary: true})
defer st.Close()
_, _, err := specialcgo.CallArrayStats("erf", st, 0, false, []float64{0, 0.5, math.NaN(), 2})
// st.Summary.Count is 3 and st.Summary.Failed is 1
```

Java: `new BulkStatistics(withSummary, limits, bins, low, high, groupIds)` (or `BulkStatistics.summaryOnly()`)
has the accessors `summary()`, `limits()`, `histogram()` and `groups()` and the method `merge`.
`Special.callArrayStats(name, stats, firstRow, values, columns...)` is the second function. Close the object.

```java
try (BulkStatistics stats = BulkStatistics.summaryOnly()) {
    Special.callArrayStats("erf", stats, 0, false, new double[] {0, 0.5, Double.NaN, 2});
    // stats.summary().count() is 3 and stats.summary().failed() is 1
}
```

### What the statistics mean

The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out. A percentile
from a histogram is a range between two bin edges, not one number. Sources: Welford (1962) for the
running mean and variance and Chan, Golub and LeVeque (1983) for the merge; see `spec/bulk.yaml`.

## More

- [Python bulk calls](../python.md#bulk-calls) and [C bulk calls](../c-api.md#bulk-calls).
- Which functions have a bulk call: `ricemath_special::bulk::function_info`, or `docs/bulk-facts.json`.
