# X01: Struve functions

Search of `src/` on 2026-12-16 found no Struve function. No recorded decision or licence forbids them.

## Built (module `ricemath_special::struve`, file `src/struve.rs`, spec `spec/struve.yaml`)

```text
pub fn struve_h0<T: Float>(x: T) -> Result<T, Error>   // H0, odd
pub fn struve_h1<T: Float>(x: T) -> Result<T, Error>   // H1, even
pub fn struve_l0<T: Float>(x: T) -> Result<T, Error>   // L0, odd
pub fn struve_l1<T: Float>(x: T) -> Result<T, Error>   // L1, even
```

Valid range: all finite `x`; NaN or infinity gives `InvalidInput "x"`. `L0`, `L1` give `NoValue` on overflow
(`|x|` above about 713 for `f64`).

Method: power series. `H` is summed in double-double arithmetic for `|x| <= 36`, then
`H = Y + R` with the Hankel expansion of `Y` and the asymptotic series of `R = H - Y`. `L` uses the
series with positive terms. All work is in `f64` and the result is rounded to the type.

Tests: `tests/struve.rs`; fixtures `tests/data/struve/struve.tsv` and `tests/data/struve/struve_f32.tsv` come
from `tools/oracle/gen_struve.py` (mpmath at 60 digits, and scipy.special as a second source). The tables are
in a subfolder because the replays of the other languages read `tests/data/*.tsv`, and the languages that replay
`tests/data/*.tsv` do not all bind these functions.

## Left out

- Struve functions of general order `nu`, and the modified function `M_nu = L_nu - I_nu`: they need Bessel
  functions that the crate does not have. Orders 0 and 1 are the usual use.
- Integrals of the Struve functions: not named by the plan text.
- Citation locators: no source text was read; every citation has `read: none`.

## C and wasm bindings

`capi/` exports `rm_special_struve_h0`, `_h1`, `_l0`, `_l1` and their `_f32` forms. `wasm/` exports function
numbers 44 to 47 (`struve_h0`, `struve_h1`, `struve_l0`, `struve_l1`) and the JavaScript members `struveH0`,
`struveH1`, `struveL0`, `struveL1`. Rust tests in both crates compare results bit for bit with the core.

## MATLAB/Octave and Excel

The four functions are `ricemath.special.struve_*` in MATLAB/Octave and `SPECIAL.STRUVE_*` in the Office.js
add-in and the XLL. `fixture_results --struve` writes the Rust results for the Struve fixtures; the MATLAB and
Office.js replay tests compare them bit for bit (the Office.js test uses the `f64` rows). The XLL harness
compares each UDF with the C library bit for bit at points in each method range.

## Ada and Perl

Ada: the generic `Ricemath_Special.Struve`, tested by `ada/tests/struve_tests.adb`. Perl:
`Math::RiceMath::Special` exports the four names and their `_f32` forms; `perl/t/04-struve.t` tests them.

## Python

`pyrmathspecial` exports `struve_h0`, `struve_h1`, `struve_l0`, `struve_l1` and their `_f32` forms, in the ctypes
layer (over the C functions above) and in the pyo3 module (`python/pyo3/src/lib.rs`). The README has a section for
each. `python/tests/test_struve.py` replays the output of `fixture_results --struve` through the package, the
ctypes layer and the pyo3 module: equal bits, or the same error class.
