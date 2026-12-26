# Complex zeta, Hardy Z, zeta zeros and Dirichlet L-functions (Rust)

Row: SPECIAL-COMPLEX-ZETA-AND-L-FUNCTIONS-RS. Module: `src/zeta_complex/` (`mod.rs`, and `consts.rs` that
`tools/oracle/gen_zeta_complex.py` writes). Test: `tests/zeta_complex.rs`. Data: `tests/data/zeta_complex/`.
Spec: `spec/zeta_complex.yaml`. A complex number is a pair `(re, im)`. Later tasks for other languages read
the signatures below. Languages that have the functions now: C, C#, Java and R; MATLAB and Octave have the real-valued
ones and the pair-valued ones are not offered there (one return value per call). Python, Perl, Fortran, COBOL and
Excel do not have them yet.

## Signatures

```text
pub fn zeta_complex<T: Float>(re: T, im: T) -> Result<(T, T), Error>
pub fn hurwitz_zeta_complex<T: Float>(re: T, im: T, a: T) -> Result<(T, T), Error>
pub fn riemann_siegel_theta<T: Float>(t: T) -> Result<T, Error>
pub fn hardy_z<T: Float>(t: T) -> Result<T, Error>
pub fn gram_point<T: Float>(n: i32) -> Result<T, Error>
pub fn zeta_zero<T: Float>(n: u32) -> Result<T, Error>
pub fn stieltjes_gamma<T: Float>(k: u32) -> Result<T, Error>
pub fn dirichlet_l<T: Float>(re: T, im: T, chi: &DirichletCharacter) -> Result<(T, T), Error>
pub fn riemann_siegel_theta_u<T: Float>(t: Measured<T>) -> Result<Uncertain<T>, UncertainError>
pub fn hardy_z_u<T: Float>(t: Measured<T>) -> Result<Uncertain<T>, UncertainError>

DirichletCharacter::new(q: u32, n: u32) -> Result<DirichletCharacter, Error>   // Conrey label
DirichletCharacter::{value::<T>(m: u32) -> (T, T), is_principal(), is_even(), order(), conductor(), modulus()}
```

The functions work in `f64` and round to `T`, so `f32` has the same code. `DirichletCharacter` is `Copy` and
holds at most four prime-power parts; nothing is allocated.

## Measured accuracy (release build, mpmath at 50 digits as the reference)

| Function | Range tested | Worst error | Measure |
|---|---|---|---|
| `zeta_complex` | `|im| <= 100`, `re` from -5.5 to 20 | 5.8e-14 | relative to `max(1, |zeta|)` |
| `zeta_complex` | `|im|` up to 10^4 | 2.2e-11 | same |
| `hurwitz_zeta_complex` | `re` 0 to 10, `|im| <= 2000`, `a` 0.1 to 17.3 | 3.1e-12 | same |
| `riemann_siegel_theta` | `t` 0.5 to 10^6 | 6.4e-16 | relative to `max(1, |theta|)` |
| `hardy_z` | `t <= 1000` | 2.6e-13 | absolute |
| `hardy_z` | `t = 2000 .. 5000` (Euler-Maclaurin) | 4.2e-12 | absolute |
| `hardy_z` | `t = 10^4 .. 10^6` (Riemann-Siegel) | 5.2e-10 | absolute |
| `zeta_zero` | 200 zeros, `n` from 1 to 10000, with `n` 120 to 139 | 3.6e-12 | absolute, in `t` |
| `gram_point` | `n` -1 to 10001 | below 1e-8 | absolute |
| `stieltjes_gamma` | `k` 0 to 20 | 1 ulp | the nearest `f64` |
| `dirichlet_l` | 28 characters, six values of `s` | 5.5e-14 | relative |

The change point from Euler-Maclaurin to Riemann-Siegel is `t = 10^4`. The Riemann-Siegel error at
`t = 1000.5` is 3.4e-8 and at `t = 100000.25` it is 1.5e-12 (the three correction terms); the
Euler-Maclaurin sum is better up to its range limit of `|im| = 10^4`, so the sum is used there.

Phase loss: in `f64` the phase `t ln n` of the Riemann-Siegel sum is rounded to about `1.1e-16 t ln n`. At
`t = 10^6` with `n` up to 398 the phase is near 6e6, so about 7 of the 16 digits of the phase are lost and
the absolute error of `Z` is 5e-10. The same loss limits `theta` (the terms `(t/2) ln(t/2 pi)` and `t/2`
cancel) and the Euler-Maclaurin sum at `|im| = 10^4` (phase near 1e5, 5 digits lost, error 2e-11).

Domain errors: `zeta_complex` and `hurwitz_zeta_complex` return `InvalidInput` for `|im| > 10^4` or
`|re| > 200`; `riemann_siegel_theta` and `hardy_z` for `|t| > 10^6`; `dirichlet_l` for `re` outside 0 to 100
or `|im| > 1000`.

## Method notes

- Euler-Maclaurin with `N = max(10, ceil(0.8 |s|))` and 14 correction terms; the coefficients `B_2k/(2k)!`
  come from the generator. The reflection formula for `re < 0` is evaluated as the exponential of a sum of
  logarithms; `ln sin(w) = y - ln 2 - i x + i pi/2 + ln(1 - exp(2 i w))` (derived here for `y >= 0`).
- `Psi` is evaluated from its Taylor series about `p = 1/2` (60 terms from the generator, made by formal
  series division, so no quotient is evaluated at the removable points `p = 1/4` and `3/4`). The test
  `psi_series_has_no_trouble_at_the_removable_points` crosses them.
- `zeta_zero` assumes `N(g_m) = m + 1` at a good Gram point `g_m` (that is, `(-1)^m Z(g_m) > 0`). It scans
  the block between two good Gram points with 16, 128 and then 1024 steps per unit and expects exactly
  `b - a` sign changes; any other count is `NoConvergence`. This assumption is the computed fact for good
  Gram points, not a proof here.
- `dirichlet_l` for `s = 1` and a character that is not principal uses the digamma form.

## Uncertainty forms

`riemann_siegel_theta_u` and `hardy_z_u` use a central-difference slope (first order rule). The other
functions have none: the results of `zeta_complex`, `hurwitz_zeta_complex` and `dirichlet_l` are complex
pairs and the crate has no measured type for a pair; `gram_point`, `zeta_zero` and `stieltjes_gamma` take an
integer argument; the characters are exact.

## Left out, with the reason

- `L(s, chi)` for `re < 0` (needs the functional equation with Gauss sums), and `hurwitz_zeta_complex` for
  `re < 0` (the sum cancels; use `zeta_complex` for `a = 1`).
- Zeros above `n = 10000` and `|im| > 10^4` for `zeta_complex`: outside the measured range.
- A second oracle with the algorithm of Borwein: not used; mpmath is the only reference.
<<<<<<< HEAD
- C, C#, Java and R have the functions now (`capi/src/lib.rs`, `capi/tests/zeta_complex.rs`, `csharp/`, `java/`, `r/`). MATLAB and Octave have the five functions with one real result (`riemann_siegel_theta`, `hardy_z`, `gram_point`, `zeta_zero`, `stieltjes_gamma`); the functions with a complex result are named on its page as not offered. Python, Perl, Fortran, COBOL and the Excel add-in do not have them yet. The C forms of `riemann_siegel_theta_u` and `hardy_z_u` are not exported yet.
=======
- Languages: Go has all of these functions now (`go/zeta_complex.go`); Ada has all but the two `_u` forms (`ada/ricemath_special-zeta_complex.ads`); JavaScript has them in `wasm/js/special.js`; Excel does not offer them: a pair or a character record does not fit one cell, and the real ones have no Excel fixture rows yet. C, Python and the others: later tasks. `capi/` and the language folders are not changed.
>>>>>>> origin/dev-001

## Sources

Edwards (1974), Borwein (2000), DLMF chapter 25 and the LMFDB page on Conrey labels: `read: none` for the
book and the papers; the formulas come from the text of the task (`read: via`).
