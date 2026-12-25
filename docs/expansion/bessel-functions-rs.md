# Bessel functions (Rust): expansion note

Row SPECIAL-BESSEL-FUNCTIONS-RS. Module `src/bessel.rs`, spec `spec/bessel.yaml`, test `tests/bessel.rs`,
generator `tools/oracle/gen_bessel.py` (tables in `tests/data/bessel/`). Later tasks for other languages read the
signatures below. `capi/` and the other language folders are not changed.

## New signatures

All functions are generic over `T: Float` (`f32`, `f64`) and return `Result<_, Error>`. `n` is `i32` with
`|n| <= 100000` (`u32` for the spherical functions). A fill function takes the caller's slice `out`; it allocates nothing.

```rust
pub fn bessel_jn<T: Float>(n: i32, x: T) -> Result<T, Error>;
pub fn bessel_j0<T: Float>(x: T) -> Result<T, Error>;
pub fn bessel_j1<T: Float>(x: T) -> Result<T, Error>;
pub fn bessel_yn<T: Float>(n: i32, x: T) -> Result<T, Error>;
pub fn bessel_y0<T: Float>(x: T) -> Result<T, Error>;
pub fn bessel_y1<T: Float>(x: T) -> Result<T, Error>;
pub fn bessel_in<T: Float>(n: i32, x: T) -> Result<T, Error>;
pub fn bessel_ine<T: Float>(n: i32, x: T) -> Result<T, Error>;
pub fn bessel_i0<T: Float>(x: T) -> Result<T, Error>;
pub fn bessel_i1<T: Float>(x: T) -> Result<T, Error>;
pub fn bessel_i0e<T: Float>(x: T) -> Result<T, Error>;
pub fn bessel_i1e<T: Float>(x: T) -> Result<T, Error>;
pub fn bessel_kn<T: Float>(n: i32, x: T) -> Result<T, Error>;
pub fn bessel_kne<T: Float>(n: i32, x: T) -> Result<T, Error>;
pub fn bessel_k0<T: Float>(x: T) -> Result<T, Error>;
pub fn bessel_k1<T: Float>(x: T) -> Result<T, Error>;
pub fn bessel_k0e<T: Float>(x: T) -> Result<T, Error>;
pub fn bessel_k1e<T: Float>(x: T) -> Result<T, Error>;
pub fn spherical_bessel_j<T: Float>(n: u32, x: T) -> Result<T, Error>;
pub fn spherical_bessel_y<T: Float>(n: u32, x: T) -> Result<T, Error>;
pub fn bessel_j_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>;
pub fn bessel_y_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>;
pub fn bessel_i_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>;
pub fn bessel_ie_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>;
pub fn bessel_k_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>;
pub fn bessel_ke_fill<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>;
```

Errors: `InvalidInput { name: "x" }` for a non-finite `x` (and for a negative `x` of Y, K and the spherical y);
`InvalidInput { name: "n" }` for `|n| > 100000`; `InvalidInput { name: "out" }` for a slice longer than 100001;
`NoValue` for `x = 0` of Y, K, y, and for a result that is not finite in the type (I above about 713, K at small `x`
and large `n`).

## Method

From the definitions only (citation: `read: none`, `locator: missing`; see the module doc). Power series in
double-double for `|x| <= 25`; Hankel asymptotic series for larger `x` when `n^2 <= 3x`; Y_0, Y_1 by the logarithmic
series; K_0, K_1 by the trapezoid rule of `int exp(-x cosh t) cosh(v t) dt` (all terms positive); Y_n, K_n by forward
recurrence; J_n and I_n by backward recurrence (Miller) normalised with two reference orders where the forward
direction is unstable. No constant is typed from memory: the Euler constant is the crate's `EULER_GAMMA`.

## Measured accuracy

Reference: mpmath at 60 digits (`tools/oracle/gen_bessel.py`), 26 functions, x from 1e-8 to 1e5, orders 0 to 100 and
-1, -2, -7, negative x for J, I and j, points at zeros of J_0, J_1, J_5, Y_0, Y_1. The test `oracle_rows` passes with the
bound `(64 + |n|) eps * scale`, where `scale = max(|value|, sqrt(2/(pi x)))` for the oscillating functions J, Y, j, y
(absolute error near zeros) and `scale = |value|` for I, K (relative error), for `f64` and `f32`. The scipy values are a
sanity route with the bound `1e-9 * scale` (scipy itself loses digits for large `n`). Wronskians
`J(n+1)Y(n) - J(n)Y(n+1) = 2/(pi x)` and `I(n)K(n+1) + I(n+1)K(n) = 1/x` hold to 1e-13 (test `wronskians`). Rows whose
value is below the normal range of the type are not tested for relative error. Results below 1e-300 of the J and I
series may be flushed to 0.

## Left out, with the reason

- Real (fractional) order: not in this task.
- The `_u` forms (value with an uncertainty): every new function has a useful first-order rule (for example
  `J_n' = (J_{n-1} - J_{n+1})/2`, `I_n' = (I_{n-1} + I_{n+1})/2`, `K_n' = -(K_{n-1} + K_{n+1})/2`), but a `_u` form also
  needs reference rows in `tools/oracle/uncertain_reference*.py`, the scope page `docs/uncertainty-scope.md` and the
  checkers that read them. That work did not fit in the session and is the next row.
- Spherical fill functions (all orders of j and y in one call): the single-order functions use the same recurrences.
- Cost: J_n and I_n for `x > 25` and `n` near or above `x` take O(max(n, x)) steps; the fill functions for `J` with
  `x > 25` take O(max(len, x)) steps when `len` is above `x - 3 x^(1/3)`.

## Languages that have the functions now

Go (pure Go, package `special`): all functions of this note. Ada, WebAssembly and JavaScript: see the CHANGELOG. The Excel add-in has them in `excel/src/airy_bessel.ts`.
