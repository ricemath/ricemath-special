# Airy functions (Rust): expansion note

Row SPECIAL-AIRY-FUNCTIONS-RS. Module `src/airy.rs`, spec `spec/airy.yaml`, test `tests/airy.rs`, generator
`tools/oracle/gen_airy.py` (tables in `tests/data/airy/`, method constants in `src/airy_consts.rs`, written by
the same generator). Later tasks for other languages read the signatures below. `capi/` and the other language folders
are not changed.

## New signatures

All functions are generic over `T: Float` (`f32`, `f64`). The zero functions fill the caller's slice and allocate nothing.

```rust
pub fn airy_ai<T: Float>(x: T) -> Result<T, Error>;
pub fn airy_aip<T: Float>(x: T) -> Result<T, Error>;
pub fn airy_bi<T: Float>(x: T) -> Result<T, Error>;
pub fn airy_bip<T: Float>(x: T) -> Result<T, Error>;
pub fn airy_aie<T: Float>(x: T) -> Result<T, Error>;   // exp(2/3 x^(3/2)) Ai(x), x >= 0
pub fn airy_aipe<T: Float>(x: T) -> Result<T, Error>;  // exp(2/3 x^(3/2)) Ai'(x), x >= 0
pub fn airy_bie<T: Float>(x: T) -> Result<T, Error>;   // exp(-2/3 x^(3/2)) Bi(x), x >= 0
pub fn airy_bipe<T: Float>(x: T) -> Result<T, Error>;  // exp(-2/3 x^(3/2)) Bi'(x), x >= 0
pub fn airy<T: Float>(x: T) -> Result<(T, T, T, T), Error>;         // (Ai, Ai', Bi, Bi')
pub fn airy_scaled<T: Float>(x: T) -> Result<(T, T, T, T), Error>;  // the four scaled values, x >= 0
pub fn airy_ai_zeros<T: Float>(out: &mut [T]) -> Result<(), Error>;
pub fn airy_aip_zeros<T: Float>(out: &mut [T]) -> Result<(), Error>;
pub fn airy_bi_zeros<T: Float>(out: &mut [T]) -> Result<(), Error>;
pub fn airy_bip_zeros<T: Float>(out: &mut [T]) -> Result<(), Error>;
```

Also `pub const MAX_ZEROS: usize = 100_000`. The zeros are all negative, nearest to 0 first (`out[0]` is `-2.338...` for
`Ai`). Errors: `InvalidInput { name: "x" }` for a non-finite `x` and, for the scaled forms, for a negative `x`;
`InvalidInput { name: "out" }` for a slice longer than 100000; `NoValue` when `Bi` or `Bi'` does not fit in the type
(`x` above about 104 for `f64`); `NoConvergence` if Newton's method for a zero fails (not seen in the tests).
`Ai` and `Ai'` underflow to 0 for large `x` without an error (use the scaled forms).

## Method

From the definition `y'' = x y` only (citation: `read: none`, `locator: missing`; see the module doc). Maclaurin series of
the two basic solutions in double-double for `|x| <= 9`; asymptotic series in `zeta = 2/3 |x|^(3/2)` beyond (a plain
series with all terms positive for `Bi`, alternating for `Ai`, and the oscillating form with the angle `zeta - pi/4` for
`x < 0`), cut at the smallest term; zeros by a first guess from the leading oscillating term and Newton's method, using
`y'' = x y` for the derivative of each solved function. The values `Ai(0)`, `-Ai'(0)` and the low part of pi are written
by the generator from mpmath (no constant is typed by hand). The coefficient recurrences of the asymptotic series were
checked against mpmath at 30 digits before they were used.

## Measured accuracy

Reference: mpmath at 60 digits (`tools/oracle/gen_airy.py`), eight functions (plain and scaled, value and derivative), x
from -1e7 to 1e7 with the points 0, +-8.999, +-9, +-9.001 on both sides of the method change. The test `oracle_rows` passes
with the bound `64 eps * scale` for `f64` and `f32`, where `scale = max(|value|, amplitude)` for `x < 0` (amplitude
`|x|^(-1/4)/sqrt(pi)` for the functions and `|x|^(1/4)/sqrt(pi)` for the derivatives) and `scale = |value|` for `x >= 0`.
The scipy values (`airy`, `airye`) are a coarse check with the bound `1e-8 * scale` (scipy loses digits for large `|x|`;
at `x = 1e7` scipy gives NaN and that route is skipped). The Wronskian `Ai Bi' - Ai' Bi = 1/pi` holds to `200 eps` of the
size of its terms from `x = -1e5` to `x = 50` (test `wronskian_over_the_range_and_at_the_changeover`). The first 60 zeros of each
of the four functions agree with mpmath to `8 eps` relative (test `zeros_match_mpmath`). Invalid inputs for `x` and `out`
are tested in `invalid_inputs_give_errors`.

## Left out, with the reason

- The `_u` forms (value with an uncertainty): the crate has none for the like functions (the Bessel functions of
  `src/bessel.rs`; `PLAN.md` lists them as later). All eight Airy functions have a useful first-order rule
  (`Ai'' = x Ai`, so the derivative of `Ai'` is `x Ai`), but a `_u` form needs reference rows in
  `tools/oracle/uncertain_reference*.py` and the scope page `docs/uncertainty-scope.md`; that is the next row, together
  with the Bessel `_u` forms. The zero functions and `airy`, `airy_scaled` (tuples) have no single-value `_u` form.
- The values of `Ai`, `Ai'`, `Bi`, `Bi'` at the zeros (scipy `ai_zeros` gives them): call `airy` at the zero.
- Complex argument and the integrals of `Ai` and `Bi`: not in this task.
- Precision: the work is done in `f64` with double-double only in the series and in the angle; there is no `f32`-only path.

## Languages that have the functions now

Go (pure Go, package `special`): all functions of this note, with `Airy` and `AiryScaled` returning an `AiryValues` struct. Ada, WebAssembly, JavaScript: see the CHANGELOG. The Excel add-in has them in `excel/src/airy_bessel.ts`.
