# Stable elementary helpers (Rust): expansion note

Row SPECIAL-STABLE-ELEMENTARY-HELPERS-RS. Module `src/stable.rs` (added to `src/lib.rs` as `pub mod stable`), test
`tests/stable.rs`, generator `tools/oracle/gen_stable.py` (mpmath at 1500 digits, shares no code with the crate; tables
`tests/data/stable.dat` and `tests/data/stable_f32.dat`). `capi/` and the language folders are not changed. Later tasks
for other languages read the signatures below.

## New signatures

All functions are generic over `T: Float` (`f32` and `f64`: the `f32` form is the same function at `T = f32`) and
allocate nothing. A function with a limited argument returns `Result<T, Error>`; the others return `T`.

```rust
pub fn log1pexp<T: Float>(x: T) -> T
pub fn log1mexp<T: Float>(x: T) -> Result<T, Error>            // x <= 0; x = 0 gives -inf
pub fn logaddexp<T: Float>(a: T, b: T) -> T
pub fn logsubexp<T: Float>(a: T, b: T) -> Result<T, Error>     // a >= b
pub fn logsumexp<T: Float>(xs: &[T]) -> T
pub fn logsumexp_weighted<T: Float>(xs: &[T], weights: &[T]) -> Result<(T, T), Error> // (ln|s|, sign)
pub fn logit<T: Float>(p: T) -> Result<T, Error>               // 0 <= p <= 1; ends give -inf, +inf
pub fn expit<T: Float>(x: T) -> T
pub fn log_expit<T: Float>(x: T) -> T
pub fn xlogy<T: Float>(x: T, y: T) -> T
pub fn xlog1py<T: Float>(x: T, y: T) -> T
pub fn entr<T: Float>(x: T) -> T
pub fn rel_entr<T: Float>(x: T, y: T) -> T
pub fn sinc<T: Float>(x: T) -> T                               // sin(x)/x
pub fn sinc_pi<T: Float>(x: T) -> T                            // sin(pi x)/(pi x), the NumPy sinc
pub fn cosm1<T: Float>(x: T) -> T
pub fn exprel<T: Float>(x: T) -> T
pub fn powm1<T: Float>(x: T, y: T) -> Result<T, Error>        // x < 0 needs a whole y
pub fn sqrt1pm1<T: Float>(x: T) -> Result<T, Error>            // x >= -1
pub fn log1pmx<T: Float>(x: T) -> Result<T, Error>            // x > -1
pub fn hypot3<T: Float>(x: T, y: T, z: T) -> T
```

Uncertain forms (`_u` with `Measured`, and `_propagate` with arrays): `log1pexp` (slope `expit(x)`), `logit`
(`1/(p(1-p))`), `expit` (`expit(1-expit)`), `xlogy` (`ln y`, `x/y`), `sinc` (`(cos x - sinc x)/x`) and `exprel`
(`(e^x - exprel)/x`). The other functions have none: the slice functions have no fixed number of inputs, and the
functions with a switch or a clamp (`entr`, `rel_entr`, `xlog1py`, `log1mexp`, `logaddexp`, `logsubexp`, `cosm1`,
`powm1`, `sqrt1pm1`, `log1pmx`, `hypot3`, `sinc_pi`) were left out of this row to stay inside its size.

## Measured accuracy

The table rows hold 200 or more points for each function (tiny, huge, both signs, around each switch point and the
special values). Worst relative error in eps (`f64`: 2.2e-16, `f32`: 1.2e-7) before any absolute term; tolerance 2 eps.

`f64`: cosm1 1.09, entr 0.61, expit 0.63, exprel 0.66, hypot3 0.69, log1mexp 0.62, log1pexp 0.73, log1pmx 1.05,
log_expit 0.78, logaddexp 0.38, logit 1.00, logsubexp 0.52, powm1 1.11, rel_entr 0.89, sinc 0.57, sinc_pi 0.81,
sqrt1pm1 0.85, xlog1py 0.85, xlogy 0.71, logsumexp 1.29. The `f32` table gives at most 1.18 eps (`log1pmx`) apart from
`logsumexp` (see below).

`logsumexp`, `logaddexp` and `logsubexp` add the largest argument and a logarithm; when the result is near 0 the sum
cancels, so the test adds an absolute term of 1 eps times the largest argument magnitude. This is the conditioning of
the sum, not a defect of the method.

## Notes on the work list

- Draft `docs/sverif/proposed/logistic.yaml` (`expit`, `logit`, `log_expit`, status proposed): the names match, but the
  meaning differs (the draft returns `Result` for `expit` and `log_expit`, and `NoValue` for `logit` at 0 and 1; this
  text gives `-inf` and `+inf` at the ends and a plain `T`). The function of this text is built; the draft stays
  where it is, and no `spec/` file was written for it.
- Properties: `logaddexp(a, a) = a + ln 2` holds to 2 eps; `expit(-x) = 1 - expit(x)` holds within 1 eps of 1 in
  absolute terms (a relative statement cannot hold for `x` near 30, where `1 - expit(x)` is rounded at 1e-16 of 1).
  `logit(expit(x)) = x` holds within 4 ulp for `x <= 0`; for `x > 0` the condition number of `logit` near 1 is
  `1/(1 - p)`, so the test uses 4 eps times that factor. A 4 ulp bound for `0 < x < 30` is not possible with a
  rounded `expit`.
- `log1pexp` uses `x + ln_1p(e^-x)` above 0 and `ln_1p(e^x)` below, which are the forms of the text without a switch
  point of their own. `log1pmx` switches at `|x| = 1/2` (chosen by the test).
- `sinc_pi` reduces `x` modulo 2 (exact), then uses `sin(pi (1 - |r|))` when `|r| > 1/2` so that the zeros are exact and
  the values near them keep their relative accuracy.
- A private `log1pmx` was not found in `src/gamma.rs`, so the function is written once, here.
- Left out: `capi/` and the other languages (next tasks); no new `spec/` file (`tools/check_specs.py` ties each spec to a
  module with the three routes O, X and P; the oracle here is route O only, so a spec would be wrong).

## Citations

Each source named by the task text: SciPy (`logsumexp`, `xlogy`, `expit`, `log1p` family) and Boost.Math (`powm1`,
`sqrt1pm1`, `sinc_pi`): read: none (via this task text, which named them as the places a user looks). mpmath: oracle only,
read: none. The formulas are definitions or algebra derived for the task text; none was read from a library.

## Languages that have these functions now

C library (`capi/`): all 20 functions, each as `rm_special_<name>` for `double` and `rm_special_<name>_f32` for `float`, plus
`rm_special_logsumexp_weighted` (pointer, weights, length; the sign goes to a second output). `logsumexp` takes a pointer and a
length. The test is `capi/tests/stable.rs` (the reference files of `tests/data/stable.dat` and `stable_f32.dat`, read in place, and one
invalid input). The uncertain forms are not exported yet. Python (`pyrmathspecial`, ctypes layer, `python/tests/test_stable.py`; the pyo3 wheel gives the same names through the ctypes layer; `logsumexp` takes any sequence and a NumPy array without a copy), C# (`SpecialFunctions`, `ReadOnlySpan` for `LogSumExp`; `csharp/tests/Program.cs`), Java (`Special`, `double[]` and `float[]` for `logsumexp`; `BindingTest`) and Perl (`Math::RiceMath::Special::Stable`, an array reference for `logsumexp`; `perl/t/11-stable.t`) have all of them now, each replaying `tests/data/stable.dat` and `stable_f32.dat` in place and testing `logit(2)`. MATLAB and Octave, R, Fortran, COBOL and the Excel XLL do not have these functions yet; each is a later step (continuation task). No callback exists in these functions, so no error can cross the C call from a callback.

Go (`go/stable.go`, generic over `float32` and `float64`; `go/stable_test.go`), Ada (`ricemath_special-stable`, generic over the float type; `ada/tests/stable_tests.adb`), WebAssembly and JavaScript (`wasm/`, `f64` and `f32`; `wasm/tests/stable.mjs`) and the Excel add-in (`excel/`; `excel/tests/stable.test.ts`, `replay.test.ts`; `logsumexp` takes one range) have all 20 functions now, each replaying the reference files in place and testing one invalid input.
