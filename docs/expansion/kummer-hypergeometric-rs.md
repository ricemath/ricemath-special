# Kummer's function M(a, b, x): part 1 (SPECIAL-KUMMER-HYPERGEOMETRIC-RS-1)

Module `ricemath_special::hyp1f1`, file `src/hyp1f1.rs`, `f64` only. Part 2 added `hyperu` (below); part 3 adds the `_u` and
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
- `hyperu`, the `_u` and `_f32` forms: parts 2 and 3.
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
- `hyperu_u` and `hyperu_f32`: part 3.
