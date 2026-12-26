# Kummer's function M(a, b, x): part 1 (SPECIAL-KUMMER-HYPERGEOMETRIC-RS-1)

Module `ricemath_special::hyp1f1`, file `src/hyp1f1.rs`, `f64` only. Part 2 added `hyperu` (below); part 3 added the `_u` and
`_f32` forms. No draft spec for these functions was in `docs/sverif/proposed/`, so the names are those of the task text.

## Signatures

```text
pub fn hyp1f1(a: f64, b: f64, x: f64) -> Result<f64, Error>               // M(a, b, x)
pub fn hyp1f1_regularized(a: f64, b: f64, x: f64) -> Result<f64, Error>   // M(a, b, x) / Gamma(b)
pub fn ln_hyp1f1(a: f64, b: f64, x: f64) -> Result<(f64, f64), Error>     // (ln|M|, sign)
```

## Method

DLMF 13.2.2 (series) and 13.2.39 (Kummer's transformation) are used as the task text gives them (`read: via`).
The series is summed in the private double-double type `Dd` (two `f64`), scaled by `2^-k` so that the terms stay
near 1. The loss is the largest term divided by `|sum|`; above `1e14` the call gives `NoValue` ("not supported").
`Dd`, `scaled_series`, `kummer_sum` and `LOSS_LIMIT` are `pub(crate)` for part 2. For `x < 0` both the direct sum and
the sum of `M(b - a, b, -x)` times `e^x` are made and the smaller loss is used. A nonpositive whole `a` (or `b - a`)
ends the series exactly. For the regularized form the term factor `1 / (b)_s` is replaced by a product that has no zero
divisor at `b = -n`, and the sum is multiplied by `1 / Gamma(b + n + 1)`.

Not used (not read for this text and not confirmed by the generator): the recurrences 13.3 and the asymptotic
expansions 13.7 and 13.8.

## Region and accuracy

`|a| <= 50`, `1e-3 <= |b| <= 100` (not within `1e-9` of `0, -1, -2, ...`), `|x| <= 700`; `hyp1f1_regularized` takes
`|b| <= 100` with no pole exclusion. Outside: `InvalidInput`. Tolerance: relative `1e-13` where the result is not
within `1e-3` relative of a zero; `ln_hyp1f1`: absolute `1e-13 * max(1, |ln|M||)`.

Measured (tests/hyp1f1.rs, data tests/data/hyp1f1/hyp1f1.tsv, mpmath `hyp1f1` at 60 digits, 2000 or more M points):
- `hyp1f1`: worst relative error 3.0e-16 over about 2700 points that are not near a zero.
- `hyp1f1_regularized`: worst relative error 2.0e-15.
- `ln_hyp1f1`: worst error 4.0e-14 (scaled by max(1, |ln|M||)), sign correct at each point.

## Map of sub-regions

The call gives `NoValue` "not supported" only where the loss estimate (largest term over |sum|) is above `1e14`.
Measured sub-regions (all other points of the region reached the tolerance); the test file holds the same table.

| Sub-region | a | b | x | What happens |
|---|---|---|---|---|
| U1: large negative a, moderate positive x | a <= -25 | any in the region | 5 <= x <= 400 | may be "not supported" (measured from a = -28.8; all points with a = -50 and x = 10 or 50) |
| U2: large positive a, moderate negative x | a >= 20 | any in the region | -400 <= x <= -5 | may be "not supported" (measured from a = 33.5 for `hyp1f1`, from a = 23.8 for `hyp1f1_regularized`) |
| U3: exact zeros of M | any | any | at a root | "not supported" where M is zero to within `1e-14` of its largest term, for example M(0.5, -0.5, 0.5) = 0 |
| Supported | the rest of the region | | | tolerance reached |
| Outside the region | |a| > 50, |b| > 100, |b| < 1e-3 (`hyp1f1`), b within 1e-9 of 0, -1, ... (`hyp1f1`), |x| > 700 | | `InvalidInput` |

## Left out

- Large `|x|` and large parameters (DLMF 13.7, 13.8) and recurrences (13.3): not read, not confirmed. Where the
  series loses more than `1e14` the call gives "not supported" and not a wrong digit.
- `hyperu`: part 2. The `_u` and `_f32` forms: part 3 (below).
- Points within `1e-3` relative of a zero of `M` are not held to the relative tolerance.

# Tricomi's function U(a, b, x): part 2 (SPECIAL-KUMMER-HYPERGEOMETRIC-RS-2)

No draft spec for `hyperu` was in `docs/sverif/proposed/` (it holds other functions), so the name is that of the task text.

## Signature

```text
pub fn hyperu(a: f64, b: f64, x: f64) -> Result<f64, Error>   // U(a, b, x), 0 < x <= 700, |a| <= 30, |b| <= 30
```

Errors: `InvalidInput` for `a`, `b` or `x` outside the region (`x <= 0` included); `NoValue` "not supported" in the table below.

## Method

DLMF 13.2.7 (`a = -m`: polynomial), 13.2.40 then 13.2.7 (`a - b + 1 = -m`: `x^(1-b)` times a polynomial), and 13.2.42 for
the rest when `b` is not a whole number (all `read: via` the task text, see `spec/hyp1f1.yaml`). 13.2.42 is two terms,
`T1 = Gamma(1-b)/Gamma(a-b+1) M(a, b, x)` and `T2 = Gamma(b-1)/Gamma(a) x^(1-b) M(a-b+1, 2-b, x)`. They cancel for larger `x`
and near a whole number `b`: the call is refused when `(|T1| + |T2|) / |U|` is above 50. The sums use `Dd` and `scaled_series` of
part 1. The sum `a - b + 1` is made in double-double and `1 / Gamma(a - b + 1)` near a pole is `e (e-1) ... (e-k) / Gamma(1+e)`
(from `Gamma(1+e) = e (e-1) ... (e-k) Gamma(e-k)`), so that a decimal input like `a = -19.37, b = -5.37` keeps its digits (without
this the error was `2e-6`). `b` a whole number with `a` not a polynomial case: no confirmed method, so "not supported"
(`U(1, 1, 1)` gives that error). Asymptotics (13.7, 13.8), recurrences (13.3) and the integral form (13.4) were not read and are not used.

## Accuracy

Test `tests/hyperu.rs` against `tests/data/hyperu/hyperu.tsv` (generator `tools/oracle/gen_hyperu.py`, mpmath `hyperu` at 60
digits, 2960 points: grid, random, `b` at and near a whole number at `1e-12`, `1e-8`, `1e-4`, `a = 0, -1, -2, ...`,
`a - b + 1 = 0, -1, ...`). 1640 points that are not near a zero are numbers: worst relative error `9.97e-14` (at
`U(2.71784, -29.54558, 7.21736)`); 1320 points give "not supported". `U(0.5, 0.5, 1)` is correct to `1e-13`.

## Map of sub-regions

| Sub-region | a | b | x | Result |
|---|---|---|---|---|
| P1 | `a = 0, -1, ..., -30` | any | `0 < x < 20`, or `m < 25` | polynomial; supported |
| P2 | `a - b + 1 = 0, -1, ...` exactly | any | as P1 | `x^(1-b)` times polynomial; supported |
| P3 | P1 or P2 with `m >= 25` | any | `x >= 20` | "not supported" where the loss is above `1e14` |
| P4 | `a - b + 1` within `1e-13` of such a number, not equal | any | `x >= 100` | "not supported" |
| N1 | other | a whole number | all | "not supported" |
| N2 | other | within 0.05 of a whole number | all | "not supported" where the loss is above 50 |
| N3 | other | any | `x >= 1` | "not supported" where the loss is above 50 (a number up to `x = 84` at times) |
| N4 | `a > 1` | any | `x > 0.01` | "not supported" where the loss is above 50 |
| G1 | other | other | `x < 1` and (`a <= 1` or `x <= 0.01`) | supported |

Largest `x` of a grid (`0.05 * 1.45^i`) with a number, for a = 0.5, b from -29.5 to 29.5: 9 (b = -29.5), 3 (-10.5), 1.4 (-2.5 to 0.3), 2 (0.5).
The region is small for `x` from 1 up (the two terms cancel like `e^x`); the rest needs the large-`x` expansion (13.7).

## Left out

- `U` for large `x` and for whole-number `b` with `a` not a polynomial case (13.7, the limit form of 13.2.42, or the integral 13.4 need a
  source copy in `docs/sources/` or a generator check at 20 points).
- `hyperu_u` and `hyperu_f32`: built in part 3 (below).

# Uncertainty and `f32` forms: part 3 (SPECIAL-KUMMER-HYPERGEOMETRIC-RS-3)

No draft spec in `docs/sverif/expansion.md` or `docs/sverif/proposed/` names these functions (the drafts there are other
functions), so the names are those of the task text and no draft moved.

## All public signatures of parts 1 to 3 (module `ricemath_special::hyp1f1`)

```text
pub fn hyp1f1(a: f64, b: f64, x: f64) -> Result<f64, Error>
pub fn hyp1f1_regularized(a: f64, b: f64, x: f64) -> Result<f64, Error>
pub fn ln_hyp1f1(a: f64, b: f64, x: f64) -> Result<(f64, f64), Error>
pub fn hyperu(a: f64, b: f64, x: f64) -> Result<f64, Error>
pub fn hyp1f1_u(a: f64, b: f64, x: Measured<f64>) -> Result<Uncertain<f64>, UncertainError>
pub fn hyperu_u(a: f64, b: f64, x: Measured<f64>) -> Result<Uncertain<f64>, UncertainError>
pub fn hyp1f1_f32(a: f32, b: f32, x: f32) -> Result<f32, Error>
pub fn hyp1f1_regularized_f32(a: f32, b: f32, x: f32) -> Result<f32, Error>
pub fn ln_hyp1f1_f32(a: f32, b: f32, x: f32) -> Result<(f32, f32), Error>
pub fn hyperu_f32(a: f32, b: f32, x: f32) -> Result<f32, Error>
```

The crate has `_u` forms that are generic in the float type; these functions are `f64` (as the module), so the `f32`
forms are separate functions that calculate in `f64` and round once. An `f32` result above the largest `f32` is
`NoValue` "overflow".

## Derivatives (formulas marked)

- dM/dx = (a/b) M(a + 1, b + 1, x): **derived** (term by term from 13.2.2, `read: via` this task text, DLMF 13.2, read on 2026-12-24).
  Confirmed by `tools/oracle/gen_kummer_forms.py` at 112 points: worst relative difference to the mpmath numerical
  derivative 2.6e-51.
- dU/dx = -a U(a + 1, b + 1, x): **not read** (given by this task text as unread; `read: via` this task). Confirmed by the
  generator at 60 points: worst relative difference 3.6e-16 (the mpmath `hyperu` precision). It agrees, so `hyperu_u` exists.

The `_u` forms take `x` as a measured number only; `a` and `b` are exact. When `M(a + 1, b + 1, x)` or `U(a + 1, b + 1, x)`
is outside the region or "not supported", the call gives `UncertainError::Unavailable` with a reason that starts with
"not supported", and no number. A zero standard deviation gives a zero deviation with no derivative call.

## Accuracy (tests/hyp1f1_forms.rs, data tests/data/hyp1f1/forms.tsv)

- `hyp1f1_u`: value relative error below 1e-13, deviation relative error below 1e-12 over 224 points.
- `hyperu_u`: value 1e-12, deviation 1e-11 relative, at the points where the derivative `U(a + 1, b + 1, x)` is supported (at least 20 of 120).
- `f32` forms: relative error below 1e-6 (log form: absolute 1e-5 scaled), 28 to 112 points each.

## Map of unsupported sub-regions of the new forms

| Form | a | b | x | Result |
|---|---|---|---|---|
| `hyp1f1_u` | a + 1 > 50 (a > 49) or any sub-region U1 to U3 of M(a + 1, b + 1, x) | b + 1 > 100 | as part 1 | "not supported" |
| `hyp1f1_u` | `|a| <= 49` | within the region of part 1 | `|x| <= 700` outside U1 to U3 | supported |
| `hyperu_u` | a > 29 or a + 1 > 1 with x > 0.01 (sub-region N4 of U(a + 1, ...)) | b > 29 | x > 1 (N3) | "not supported" |
| `hyperu_u` | `-30 <= a <= 0`, a + 1 <= 1 | b + 1 not a whole number, not within 0.05 of one | x < 1 | supported |
| `_f32` forms | as the plain function | | | `overflow` where the result is above 3.4e38 |

## Left out

- `_u` forms in `a` or `b`: no derivative formula was given; the `x` form is the one the task asks for.
- `hyp1f1_regularized_u` and `ln_hyp1f1_u`: left out. The regularized slope needs a rule at the poles of `b`; the log form has two outputs (value and sign) and the `_u` type has one.
- `_propagate` forms: not asked.
- Other languages (`capi/` and the language folders): later tasks.

## Languages

The functions of this note are in the C library, C#, Java, Python (ctypes and pyo3), MATLAB/Octave and Go (a native port: plain forms only, no `_u`, `_propagate` or `_f32`). Ada, JavaScript (`wasm/`), the Excel add-in, Perl, R, Fortran, COBOL and the Excel XLL do not have them yet (a later row). See `docs/pages/functions.md`.
