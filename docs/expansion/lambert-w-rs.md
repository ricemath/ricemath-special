# Lambert W and Wright omega (Rust): expansion note

Row SPECIAL-LAMBERT-W-RS. Module `src/lambert_w.rs`, spec `spec/lambert_w.yaml`, test `tests/lambert_w.rs`, generator
`tools/oracle/gen_lambert_w.py` (tables in `tests/data/lambert_w/`, the constant `1/e` as a double-double pair in
`src/lambert_w_consts.rs`, written by the same generator). Later tasks for other languages read the signatures below.
`capi/` and the other language folders are not changed.

## New signatures

All functions are generic over `T: Float` (`f32`, `f64`), allocate nothing and need no work memory.

```rust
pub fn lambert_w0<T: Float>(x: T) -> Result<T, Error>;     // W0(x), x >= -1/e
pub fn lambert_wm1<T: Float>(x: T) -> Result<T, Error>;    // W-1(x), -1/e <= x < 0
pub fn wright_omega<T: Float>(x: T) -> Result<T, Error>;   // W0(exp(x)), no overflow
pub fn lambert_w0_prime<T: Float>(x: T) -> Result<T, Error>;
pub fn lambert_wm1_prime<T: Float>(x: T) -> Result<T, Error>;
pub fn wright_omega_prime<T: Float>(x: T) -> Result<T, Error>;
pub fn lambert_w0_branch<T: Float>(p: T) -> Result<T, Error>;        // W0(p - 1/e), p >= 0
pub fn lambert_wm1_branch<T: Float>(p: T) -> Result<T, Error>;       // W-1(p - 1/e), 0 <= p <= 1/e
pub fn lambert_w0_prime_branch<T: Float>(p: T) -> Result<T, Error>;
pub fn lambert_wm1_prime_branch<T: Float>(p: T) -> Result<T, Error>;
pub fn lambert_w0_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError>;
pub fn lambert_wm1_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError>;
pub fn wright_omega_u<T: Float>(x: Measured<T>) -> Result<Uncertain<T>, UncertainError>;
```

Errors: `InvalidInput { name: "x" }` (or `"p"` for the branch forms) for a non-finite argument, `x < -1/e`, `x > 0` on
branch -1, `p < 0` and `p > 1/e` on branch -1. `NoValue` for `lambert_wm1(0)`, for the derivatives at the branch
point (infinite slope) and for a result that does not fit the type.

## Measured accuracy

From `tests/lambert_w.rs` (`measured_error_is_below_the_documented_bound`, f64 table, relative error in units of
eps): `lambert_w0` 2.6, `lambert_w0_branch` 0.7, `lambert_w0_prime` 1.7, `lambert_w0_prime_branch` 1.4,
`lambert_wm1` 0.9, `lambert_wm1_branch` 0.0, `lambert_wm1_prime` 1.0, `lambert_wm1_prime_branch` 1.4,
`wright_omega` 0.9, `wright_omega_prime` 0.7. The documented bound is 8 eps; the table bound is 64 eps. Values are
checked against mpmath (60 digits; 400 digits for the branch forms) and, where scipy itself is correct to 1e-8,
against scipy. `W` close to -1 is rounded to the type: the resolution of the result is eps, so a `p` below about
1e-32 gives -1 for both branches (the `_branch` forms still avoid the error that rounding `x` adds).

## Left out, with the reason

- `_propagate` forms (arrays, correlation): not asked; the `_u` forms follow the first-order rule of the other
  `_u` functions. The slope in `_u` is formed from `1 + W`, not from the rounded `W`, so it stays correct near `-1/e`.
- `_u` forms of the `_prime` and `_branch` functions: the first-order rule of a slope needs the second derivative;
  the `_branch` argument is not a measured quantity of the same kind. They are listed as out of scope in
  `docs/uncertainty-scope.md`.
- Complex arguments and `W-1` for `x > 0` (no real value): out of this row.
- scipy is not used as a reference where it is less accurate than 1e-8 (near the branch point, and `W-1` below
  1e-300); the table marks `peer` as `nan` there.

## Languages now (task SPECIAL-LAMBERT-AND-VOIGT-C-BINDINGS)

The ten real functions (not the `_u` forms) are in the C library (`rm_special_lambert_w0`, `rm_special_lambert_wm1`, `rm_special_wright_omega`,
the three `_prime`, the four `_branch` forms; `double` and `_f32`), in Java (`lambertW0` and so on) and in C#
(`LambertW0` and so on). Not yet: the `_u` forms in every language; Python, Perl, R, MATLAB and Octave, Fortran, COBOL and the Excel XLL.

Rust and Go have these functions too (`go/lambert_w.go`, `go/faddeeva.go`). Ada, WebAssembly and the Excel add-in do not have them yet.
