# Polylogarithm, Fermi-Dirac and Bose-Einstein integrals (Rust)

Row `SPECIAL-POLYLOG-AND-FERMI-DIRAC-RS`. Module `src/polylog.rs`, spec `spec/polylog.yaml`, tests
`tests/polylog.rs` and `tests/polylog_large.rs`, generator `tools/oracle/gen_polylog.py`.

## Signatures (all generic over `T: Float`, `Result<T, Error>`)

```text
pub fn polylog<T: Float>(s: T, x: T) -> Result<T, Error>                 // Li_s(x), x <= 1
pub fn fermi_dirac<T: Float>(s: T, x: T) -> Result<T, Error>             // F_s(x), s > -1
pub fn fermi_dirac_minus_half<T: Float>(x: T) -> Result<T, Error>        // F_{-1/2}
pub fn fermi_dirac_half<T: Float>(x: T) -> Result<T, Error>              // F_{1/2}
pub fn fermi_dirac_three_halves<T: Float>(x: T) -> Result<T, Error>      // F_{3/2}
pub fn bose_einstein<T: Float>(s: T, x: T) -> Result<T, Error>           // G_s(x), x < 0 (x = 0: s > 0)
pub fn polylog_u / fermi_dirac_u / bose_einstein_u<T: Float>(s: Measured<T>, x: Measured<T>)
    -> Result<Uncertain<T>, UncertainError>
pub fn polylog_propagate / fermi_dirac_propagate / bose_einstein_propagate<T: Float>(
    value: [T; 2], std_dev: [T; 2], correlation: Option<[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>
```

`F_s` and `G_s` include the factor `1/Gamma(s+1)` (DLMF 25.12.14 and 25.12.15). A text that leaves it
out has `Gamma(s+1) F_s(x)`. The inputs are in the order `s`, `x`. The functions are in the module
`ricemath_special::polylog` and not in the crate root. Errors: `InvalidInput` (name `s` or `x`),
`NoValue` (overflow, or the text "not supported"), `NoConvergence`.

## Draft specs

`docs/sverif/expansion.md` candidate 13 names `polylog(s, x)` for real `s`: the same function as in this
row; the name and the argument order are kept. `docs/sverif/proposed/` holds no draft for it, so no file
moved to `spec/`.

## Methods and sources

DLMF section 25.12 (25.12.10, 25.12.14, 25.12.15, 25.12.16): `read: via` the task text. All other
formulas are derived here (`read: none`): the expansion of `Li_s(e^mu)` in `mu` (residues of the Mellin
transform), the duplication formula `Li_s(x) + Li_s(-x) = 2^(1-s) Li_s(x^2)`, the Eulerian closed forms of
`Li_{-n}`, and the tanh-sinh nodes (computed from `exp` at run time, no stored constant). DLMF 25.12.12
and the Sommerfeld expansion were not read and are not used. No other library was read. mpmath is the
oracle only.

## Measured accuracy

2268 rows from `tools/oracle/gen_polylog.py` (mpmath at 50 digits; direct series for small arguments;
an independent mpmath `quad` of the integrals on every 30th row of the integral functions, agreeing to
1e-25). Worst relative error reached: 3.2e-14 (tolerance 1e-13). The tests run in about 1.3 s.

## Left out

| Case | Answer | Reason |
|---|---|---|
| `polylog`, non-whole `s < 0`, `x < -1` | NoValue "not supported" | needs the inversion formula or DLMF 25.12.12 (not read) |
| `polylog`, non-whole `s < -1`, `x < 0` where the terms cancel by more than 512 times | NoValue "not supported" | the series and the duplication formula lose digits |
| non-whole `s` within 0.01 of a whole number, `1/2 < x < 1` (also `bose_einstein` for `-ln 2 < x < 0`) | NoValue "not supported" | the expansion cancels the `zeta` pole against the `Gamma` term |
| whole `s < -15` | closed form not made | the Eulerian table has 16 places |
| `_u` of the three named orders | not added | one input: call `fermi_dirac_u` with a fixed order |
| `_f32` forms | not added | the functions are generic: `f32` works with the same names (tests: `single_precision`) |
| slope in `s` | not given | the `_u` forms need a standard deviation of 0 for `s` |
| `capi/` and the language folders | not changed | later rows |

## Languages

The functions of this note are in the C library, C#, Java, Python (ctypes and pyo3), MATLAB/Octave and Go (a native port: plain forms only, no `_u`, `_propagate` or `_f32`). Ada, JavaScript (`wasm/`), the Excel add-in, Perl, R, Fortran, COBOL and the Excel XLL do not have them yet (a later row). See `docs/pages/functions.md`.
