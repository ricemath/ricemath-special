# Fresnel integrals and the sine, cosine, hyperbolic sine and hyperbolic cosine integrals (Rust)

Row: SPECIAL-FRESNEL-AND-TRIG-INTEGRALS-RS. Modules `ricemath_special::fresnel` and
`ricemath_special::trig_integrals`. Later tasks for other languages read the signatures below.

## Signatures

All functions are generic over `T: Float` (`f32` and `f64`), work in `f64` and round the result to `T`.
The argument is a dimensionless real. An error is `Error::InvalidInput { name: "x", .. }` unless the
table says `NoValue`.

| Function | Result | Domain |
|---|---|---|
| `fresnel_c<T>(x: T) -> Result<T, Error>` | C(x), odd | finite x |
| `fresnel_s<T>(x: T) -> Result<T, Error>` | S(x), odd | finite x |
| `fresnel<T>(x: T) -> Result<(T, T), Error>` | `(S, C)`, odd | finite x |
| `fresnel_f<T>(x: T) -> Result<T, Error>` | f(x) (DLMF 7.2.10) | finite x >= 0 |
| `fresnel_g<T>(x: T) -> Result<T, Error>` | g(x) (DLMF 7.2.11) | finite x >= 0 |
| `sin_integral<T>(x: T) -> Result<T, Error>` | Si(x), odd | finite x |
| `sin_integral_si<T>(x: T) -> Result<T, Error>` | si(x) = Si(x) - pi/2 | finite x |
| `cos_integral<T>(x: T) -> Result<T, Error>` | Ci(x) | finite x > 0 |
| `cos_integral_cin<T>(x: T) -> Result<T, Error>` | Cin(x), even | finite x |
| `sinh_integral<T>(x: T) -> Result<T, Error>` | Shi(x), odd | finite x, `NoValue` past about 713 |
| `cosh_integral<T>(x: T) -> Result<T, Error>` | Chi(x) | finite x > 0, `NoValue` past about 713 |
| `sin_cos_integral<T>(x: T) -> Result<(T, T), Error>` | `(Si, Ci)` | finite x > 0 |
| `trig_integral_f<T>(x: T) -> Result<T, Error>` | f(x) (DLMF 6.2.17) | finite x > 0 |
| `trig_integral_g<T>(x: T) -> Result<T, Error>` | g(x) (DLMF 6.2.18) | finite x > 0 |

Uncertainty forms (`_u` with `Measured<T>`, `_propagate` with arrays and a correlation matrix) exist for
`fresnel_c` (C' = cos(pi x^2/2)), `fresnel_s` (S' = sin(pi x^2/2)), `sin_integral` (sin x / x, 1 at 0),
`cos_integral` (cos x / x), `sinh_integral` (sinh x / x, 1 at 0) and `cosh_integral` (cosh x / x). The
other functions have no `_u` form: `fresnel` and `sin_cos_integral` are pairs (use the forms of the
single functions), `sin_integral_si` has the slope of `sin_integral`, `cos_integral_cin` and the
auxiliary functions f and g have slopes that are not a short closed form of the integrand (the
slope of f and g is a combination of f, g and 1/x, which a later task may add). No `_f32` named
function was added: the generic functions take `f32` directly.

## Method

- Small argument: the power series of the task text (derived by term-by-term integration of the
  integrand series): C, S for x < 1; Si, Cin, for x < 5 (Ci for x < 1); Shi, Chi for x < 4. The Cin
  and Chi series run in `f64` with a recurrence for the terms; the loss by cancellation is below one
  digit at the change points.
- Large argument: auxiliary functions f and g, from Chebyshev fits made by
  `tools/oracle/gen_fresnel_trig.py` with mpmath at 70 digits (written to
  `src/fresnel_trig_consts.rs`). The fit target is `pi x f(x)` and `pi^2 x^3 g(x)` (Fresnel) or
  `x f(x)` and `x^2 g(x)` (trig), which go to 1. Intervals are on [1, 6] (Fresnel) and [1, 50] (trig),
  with degree 13 to 16; beyond that a polynomial in `x^-4` (Fresnel, degree 6) or `x^-2` (trig,
  degree 7). Largest measured fit error 3e-17 (relative). Then C = 1/2 + f sin w - g cos w,
  S = 1/2 - f cos w - g sin w with w = pi x^2/2 reduced modulo 2 using a double-double `x^2`;
  Si = pi/2 - f cos x - g sin x, Ci = f sin x - g cos x. No asymptotic series was written: DLMF 7.12
  and 6.12 are not in `docs/sources/`.
- For x < 1, f and g of Fresnel are direct Chebyshev fits (the definition cancels).
- Shi and Chi for x >= 4: `(Ei(x) + E1(x))/2` and `(Ei(x) - E1(x))/2`, with `x exp(-x) Ei(x)` fitted on
  [4, 45] and a polynomial in 1/x beyond; `E1` is the crate function `expint_e1` (omitted for x >= 40
  where it is below 1e-30 of Ei). `exp(x)` is formed as `exp(x/2)^2` so that no half overflows early.
- Infinity: `|C|, |S|` are exactly 1/2 for |x| >= 1e17; Si goes to pi/2 and Ci to 0 by the formulas.

## Measured accuracy

3213 rows from mpmath (80 digits, `tools/oracle/gen_fresnel_trig_data.py`, `tests/data/fresnel_trig/fresnel_trig.tsv`):
x from 1e-300 to 1e6 in decades (and 2.5, 5 times each decade), both signs where defined, dense steps
between 0.05 and 2000, and points around each change point and each first zero. Largest relative error
in units of `f64::EPSILON` (about 2.2e-16): fresnel_c 1.34, fresnel_s 1.05, fresnel_f 1.60, fresnel_g
1.72, sin_integral 3.87, sin_integral_si 3.00, cos_integral_cin 1.90, sinh_integral 1.59,
trig_integral_f 1.27, trig_integral_g 1.85. For `cos_integral` and `cosh_integral` the rows with
|value| below 0.5 are judged by an absolute bound: measured 1.11e-16 (Ci) and 5.8e-17 (Chi); the
other rows are within 0.99 and 2.04. The test file `tests/fresnel_trig.rs` asserts 4.5 relative and
2e-16 absolute. `f32` inputs round the `f64` result.

## Left out, with the reason

- No `_u` form for the pairs and the auxiliary functions (see above).
- No complex argument.
- No `_f32` named functions: the generic functions cover `f32`.
- No asymptotic series from DLMF 7.12 and 6.12 (not read); the fits replace them.
- The absolute tolerance near the zero of Ci at 0.6165 is the measured 1.11e-16, not a guaranteed 1e-16.

## Sources

DLMF sections 7.2 and 6.2 were read via the task text (read: via); the power series are derived
for the task. mpmath is the oracle only. No other library code was read.

## Draft specs

`docs/sverif/expansion.md` and `docs/sverif/proposed/` hold no draft of these functions; nothing was moved.

## Languages (SPECIAL-FRESNEL-TRIG-AND-EI-INTEGRALS-C-BINDINGS)

C library (`capi/`): all functions, `double` and `float` (`_f32`); the pairs have two out-pointers.
Python (ctypes and pyo3): all functions; a pair is a tuple. R and MATLAB/Octave: the single-result functions only.
Not yet: C#, Java, Perl, Fortran, COBOL, Excel XLL. The `_u` and `_propagate` forms are not in C yet.

## Languages (SPECIAL-FRESNEL-TRIG-AND-EI-INTEGRALS-NATIVE-PORTS)

Go (native port, `go/`): all functions; a pair is a struct. WebAssembly and JavaScript (`wasm/`): all functions; a pair is an array `[S, C]` or `[Si, Ci]`.
Ada (native port, `ada/`): all functions; a pair is a record (`Fresnel_Result`, `Sin_Cos_Result`).
Excel add-in (`excel/`): all functions; a pair returns two cells in one row. The `_u` and `_propagate` forms are not in Go, Ada, JavaScript or Excel yet.
