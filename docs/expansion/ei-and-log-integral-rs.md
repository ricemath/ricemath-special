# Ei, Ein and li in Rust (SPECIAL-EI-AND-LOG-INTEGRAL-RS)

Module `ricemath_special::expint_ei` (`src/expint_ei.rs`). Spec: `spec/expint_ei.yaml`. Oracle:
`tools/oracle/gen_ei.py` (mpmath only), data `tests/data/ei/ei.tsv`, constants `src/ei_consts.rs`.
Tests: `tests/expint_ei.rs`.

## Signatures

All functions take `T: Float` (`f32` or `f64`), return `Result<T, Error>`, allocate nothing and use `libm`.
The work is done in `f64`; an `f32` result is the rounded `f64` value (no separate `_f32` names, as for `expint_e1`).

```text
pub fn expint_ein<T: Float>(x: T) -> Result<T, Error>
pub fn expint_ei<T: Float>(x: T) -> Result<T, Error>
pub fn expint_ei_scaled<T: Float>(x: T) -> Result<T, Error>
pub fn log_integral<T: Float>(x: T) -> Result<T, Error>
pub fn log_integral_offset<T: Float>(x: T) -> Result<T, Error>
// and for each: <name>_u(Measured<T>) -> Result<Uncertain<T>, UncertainError>
//               <name>_propagate([T;1], [T;1], Option<[[T;1];1]>) -> Result<Propagated<T,1>, UncertainError>
```

Domain: `Ein`, `Ei`, scaled: finite `x` (`Ei(0)` and the scaled form at 0 return `-inf` as `Ok`);
`li`: finite `x >= 0` (`li(0) = 0`, `li(1) = -inf` as `Ok`); offset: finite `x >= 2`.
Invalid input is `Error::InvalidInput { name: "x" }`. `Ei(x)` above about 709.7 and `Ein(x)` below about
-710 are `Error::NoValue` (overflow). Slopes of the `_u` forms: `e^x/x`, `(1 - e^-x)/x` (1 at 0),
`1/x - e^-x Ei(x)`, `1/ln x`, `1/ln x`.

## Method

Series and a Taylor step, written from the equations of the task text (DLMF 6.2.3 to 6.2.8, `read: via` this task;
the series are derived by term-by-term integration; DLMF 6.12 was not read). Near the zero `x0` of `Ei`
the Taylor step uses the stored zero in two parts (`EI_ZERO`) and `e^x0` (`EXP_EI_ZERO`). For `li` near its
zero the offset `ln x - x0` is `log1p((x - c)/c)` minus the stored relative error of `c = e^x0`, so that `ln x` is not rounded first.
For large `x`, `li(x) = x e^-t Ei(t)` with `t = ln x` avoids an error of `t` eps from the rounding of `t`.
The asymptotic series is used from 40, where its smallest term is about 1e-16 of the sum.
`Ei(x)` for `x < 0` is `-E1(-x)` with `expint_e1` of the crate, as the task asks.

## Measured accuracy (tests/expint_ei.rs, 1279 rows, mpmath at 60 digits or more)

Worst relative error in eps (2.2e-16): `Ei` 6.4 (at x = -2, from `E1` of the crate), scaled 6.9, `Ein` 1.5,
`li` 4.4, offset 4.7. Bounds in the data: 4 eps for `Ein`, 8 eps for the others. Within 1e-6 of the zero of `Ei`
and within 1e-5 of the zero of `li` the relative error is at most 4 eps (the tests check it for 50 or more rows).
Points: `Ei`, `Ein` and scaled from 1e-300 to 700 and from -700 to -1e-300, 50 points near the zero; `li` from 1e-10 to 1e300.

## Left out

- `_f32` names: the generic `T` covers `f32`, as for `expint_e1`.
- No separate low-level fit for large `x` from mpmath: the asymptotic series is used (derived, not read).
- `capi/` and the other language folders: later tasks.
- The draft specs in `docs/sverif/proposed/` name no function of this task; none was moved.
- `docs/uncertainty-scope.md` lists the new `_u` names (see the file).

## Languages (SPECIAL-FRESNEL-TRIG-AND-EI-INTEGRALS-C-BINDINGS)

C library (`capi/`): all functions, `double` and `float` (`_f32`); the pairs have two out-pointers.
Python (ctypes and pyo3): all functions; a pair is a tuple. R and MATLAB/Octave: the single-result functions only.
Not yet: C#, Java, Perl, Fortran, COBOL, Excel XLL. The `_u` and `_propagate` forms are not in C yet.

## Languages (SPECIAL-FRESNEL-TRIG-AND-EI-INTEGRALS-NATIVE-PORTS)

Go (native port, `go/`): all functions; a pair is a struct. WebAssembly and JavaScript (`wasm/`): all functions; a pair is an array `[S, C]` or `[Si, Ci]`.
Ada (native port, `ada/`): all functions.
Excel add-in (`excel/`): all functions; a pair returns two cells in one row. The `_u` and `_propagate` forms are not in Go, Ada, JavaScript or Excel yet.
