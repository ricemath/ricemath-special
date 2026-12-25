# Faddeeva function and Voigt line profile (Rust): expansion note

Row SPECIAL-FADDEEVA-AND-VOIGT-RS. Module `src/faddeeva.rs`, spec `spec/faddeeva.yaml`, test `tests/faddeeva.rs`, generator
`tools/oracle/gen_faddeeva.py` (tables in `tests/data/faddeeva/`). Later tasks for other languages read the signatures below.
`capi/` and the other language folders are not changed.

## New signatures

All functions are generic over `T: Float` (`f32`, `f64`), allocate nothing and need no work memory. The crate has no complex
type: a complex number is a pair `(re, im)`.

```rust
pub fn faddeeva_w<T: Float>(re: T, im: T) -> Result<(T, T), Error>;       // w(z) = exp(-z^2) erfc(-i z)
pub fn erf_complex<T: Float>(re: T, im: T) -> Result<(T, T), Error>;
pub fn erfc_complex<T: Float>(re: T, im: T) -> Result<(T, T), Error>;
pub fn erfi_complex<T: Float>(re: T, im: T) -> Result<(T, T), Error>;
pub fn voigt_profile<T: Float>(x: T, sigma: T, gamma: T) -> Result<T, Error>;        // unit area
pub fn voigt_profile_dx<T: Float>(x: T, sigma: T, gamma: T) -> Result<T, Error>;
pub fn voigt_profile_dsigma<T: Float>(x: T, sigma: T, gamma: T) -> Result<T, Error>;
pub fn voigt_profile_dgamma<T: Float>(x: T, sigma: T, gamma: T) -> Result<T, Error>;
pub fn voigt_profile_u<T: Float>(x: Measured<T>, sigma: Measured<T>, gamma: Measured<T>)
    -> Result<Uncertain<T>, UncertainError>;
```

Errors: `InvalidInput { name }` with `"re"`, `"im"` (not finite) or `"x"`, `"sigma"`, `"gamma"` (not finite; `sigma` and `gamma` also
when negative). `NoValue` when `exp(-z^2)` overflows (`Im z < 0` for `w`, about `im^2 - re^2 > 709`; the same rule decides
`erf`, `erfc`, `erfi`), for `sigma = gamma = 0` (a delta function) and for a result that does not fit the type.

## Method

Derived from the definition `w(z) = exp(-z^2) erfc(-i z)`; no paper or library code was read (citation: the method by name,
`read: none`, `locator: missing`). For `Im z > 0` the trapezoidal rule with step 0.3 on `w(z) = (i/pi) Int exp(-t^2)/(z-t) dt`
plus the pole correction `-2 exp(-z^2) q/(1-q)` (`q = exp(2 pi i z/0.3)`), with the node nearest to `z` combined with the
correction in a smooth form (no cancellation as `Im z -> 0`); the Laplace continued fraction (80 levels) for `Im z >= 1` and
`|z| >= 5`; `w(x) = exp(-x^2) + 2 i dawson(x)/sqrt(pi)` on the real axis; `w(z) = 2 exp(-z^2) - w(-z)` below it. The derivative
`w' = -2 z w + 2 i/sqrt(pi)` is used for small `|z|`; for large `|z|` the derivative of the continued fraction, or of the
asymptotic series of the Dawson part near the real axis, so that no digits cancel. No fitted constant is used.

## Measured accuracy

From `tests/faddeeva.rs` (`given_the_f64_table_when_measured_then_the_documented_bound_holds`, f64 table, error in units of
eps times the scale of the row; the scale is `|w|` for `w`, `max(1, |erf|)` for the error functions, the condition of the
profile for the Voigt rows): `faddeeva_w` 7.1, `erf_complex` 3.8, `erfc_complex` 3.8, `erfi_complex` 1.6, `voigt_profile` 2.2,
`voigt_profile_dx` 6.1, `voigt_profile_dsigma` 21.7, `voigt_profile_dgamma` 14.2, `voigt_profile_u` 5.5. The documented bound is
40 eps; the table bound is 64 eps. The reference is mpmath at 60 digits over a grid of the complex plane (close to the real axis,
at the nodes of the rule and at 0.299999, in the lower half plane, and up to `|z| = 1e10`). The area of the profile is 1 by a
separate mpmath integral (generator) and by quadrature of the crate function (`given_the_profile_when_integrated_then_the_area_is_one`).
Where the result overflows: `w(z)` with `Im z < 0` and `Im z^2 - Re z^2 > 709` (`faddeeva_w(0.0, -30.0)` is `NoValue`).

## Left out

- `_u` forms of `faddeeva_w`, `erf_complex`, `erfc_complex`, `erfi_complex`: the result is complex, and the crate has no
  `Uncertain` type for a pair. A later task may add one. The three derivatives of the profile have no `_u` form: their first-order
  rule needs second derivatives of `w`, which are not given here.
- `_propagate` for `voigt_profile` (correlated inputs): not requested.
- The routes: route X (scipy) is not used; mpmath is the reference.
- The Voigt profile for negative `gamma` or `sigma` is an error, not an extension by symmetry.
- Other languages: see "Languages now" below.

## Languages now (task SPECIAL-LAMBERT-AND-VOIGT-C-BINDINGS)

The nine real and complex functions (not the `_u` form) are in the C library (`rm_special_faddeeva_w`, `rm_special_erf_complex`,
`rm_special_erfc_complex`, `rm_special_erfi_complex`, `rm_special_voigt_profile` and the three derivatives; `double` and `_f32`), in
Java (`faddeevaW` and so on; a complex result is an array of two values) and in C# (`FaddeevaW` and so on; a complex result is a
pair `(Re, Im)`). Not yet: the `_u` form in every language; Python, Perl, R, MATLAB and Octave, Fortran, COBOL and the Excel XLL.

Rust and Go have these functions too (`go/lambert_w.go`, `go/faddeeva.go`). Ada, WebAssembly and the Excel add-in do not have them yet.
