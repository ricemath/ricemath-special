# Zeros of Bessel functions (SPECIAL-BESSEL-ZEROS-RS)

Module `ricemath_special::bessel_zeros`. No draft of `docs/sverif/proposed/` or `docs/sverif/expansion.md`
names these functions; no draft was moved. The crate has a `spec/` folder: `spec/bessel_zeros.yaml`.

## Signatures

All take the order `n` and the index `k` as `u32` and give `Result<T, Error>` with `T: Float` (`f32` or `f64`).
Supported: `n <= 100`, `1 <= k <= 1000`; else `Error::InvalidInput` with the text "not supported".

- `bessel_j_zero<T: Float>(n: u32, k: u32) -> Result<T, Error>`: `j_{n,k}`, the k-th positive zero of `J_n`.
- `bessel_y_zero<T: Float>(n: u32, k: u32) -> Result<T, Error>`: the k-th positive zero of `Y_n`.
- `bessel_j_prime_zero<T: Float>(n: u32, k: u32) -> Result<T, Error>`: the k-th positive zero of `J_n'`.
  Convention: for `n = 0` the zero at `x = 0` is not counted, so the first one is `3.8317059702075123 = j_{1,1}`.
- `bessel_j_zeros<T: Float>(n: u32, out: &mut [T]) -> Result<(), Error>`: the first `out.len()` zeros of `J_n`
  (`out.len() <= 1000`; no allocation).

## Measured accuracy

Against mpmath at 30 digits: all `(n, k)` with `n <= 20`, `k <= 50` and 200 scattered pairs up to `(100, 1000)`,
for the three functions (`tests/data/bessel_zeros/zeros.tsv`). The test bound is 4 ulp (relative 8.9e-16).
MEASURED

## Method

1. Start table: the first zero for each `n <= 100` for `J`, `Y` and `J'` (`src/bessel_zeros_table.rs`), made by
   `tools/oracle/gen_bessel_zeros.py` (mpmath; the oracle only, no code of it in `src/`).
2. Next zero: consecutive zeros of one function are more than 2.4 apart (task text, `read: via`). From the last
   zero `z` the function is scanned from `z + 2` in steps of 1/2 until its sign changes. This gives a bracket.
   This replaces the guess `z + pi` of the task text, because for large `n` the first spacings are well above pi.
3. Refinement: Newton steps kept inside the bracket (bisection when a step leaves it) until the step is below
   half an ulp. `J_n' = J_{n-1} - (n/x) J_n` and the same for `Y` (derived, confirmed by the generator).
   For `J_n'` the slope at a zero is `-(1 - n^2/x^2) J_n` (Bessel equation, derived, not read).
4. The sign-change guard is a test (`n <= 20`, `k <= 50`), not a run-time check.

The McMahon and Olver expansions were not written (no copy of DLMF 10.21 in `docs/sources/`).

## Left out, with the reason

- `_u` forms: a zero is a constant; there is no input to propagate an uncertainty from.
- `_f32` forms: the functions are generic; `T = f32` works (the work is done in `f64`, then rounded).
- Order above 100 or index above 1000: not supported (the guaranteed region of the task).
- Real (non-whole) order: not in this task.
- `capi/` and the language folders: the next tasks.

<<<<<<< HEAD
## Languages (SPECIAL-BESSEL-REAL-ORDER-AND-ZEROS-C-BINDINGS)

C (`rm_special_bessel_j_zero`, `_y_zero`, `_j_prime_zero`, `_j_zeros`, with `_f32` forms), C# and Java have the four functions.
Python, Perl, MATLAB and Octave, R, Fortran, COBOL and the Excel XLL do not have them yet (see `docs/pages/functions.md`).

## Languages (SPECIAL-BESSEL-REAL-ORDER-AND-ZEROS-NATIVE-PORTS)

Go has the functions now, as a native port (`go/bessel_real.go`, `go/bessel_zeros.go`). WebAssembly and JavaScript have them (`wasm/src/real_order.rs`, `wasm/js/special.js`); the Excel add-in has them (`excel/src/airy_bessel.ts`). Ada does not have them yet (see `docs/pages/functions.md`).
## C binding availability

C now exports every function listed in this note in double and float precision.
The scalar uncertainty calls take measured nu with zero deviation and measured x.
See docs/c-api.md for domains, errors and checked examples.
C#, Java, Python, Perl, MATLAB/Octave, R, Fortran, COBOL and Excel XLL wrappers
for these functions remain to be added; their current wrappers cover earlier families.
=======
## C binding status

The C extension `capi/include/ricemath_special_bessel.h` exposes every function
in this note in both precisions, including the real-order measured forms.
`capi/tests/bessel_real_zeros.rs` replays the common reference tables and checks
error details, null pointers and unchanged outputs on errors.
C#, Java, Python (ctypes and pyo3), Perl, MATLAB/Octave, R, Fortran, COBOL and
Excel XLL wrappers remain to be added. The assigned checkout did not contain
the earlier language-binding work mentioned in the work packet.
>>>>>>> dd2c9aafb7695e1264d017c76a201d041cdb1482
