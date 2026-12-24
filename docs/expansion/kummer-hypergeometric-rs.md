# Kummer's function M(a, b, x): part 1 (SPECIAL-KUMMER-HYPERGEOMETRIC-RS-1)

Module `ricemath_special::hyp1f1`, file `src/hyp1f1.rs`, `f64` only. Part 2 adds `hyperu`; part 3 adds the `_u` and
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

Measured (tests/hyp1f1.rs, data tests/data/hyp1f1.tsv, mpmath `hyp1f1` at 60 digits, 2000 or more M points):
WORST_PLACEHOLDER

## Map of sub-regions

TABLE_PLACEHOLDER

## Left out

- Large `|x|` and large parameters (DLMF 13.7, 13.8) and recurrences (13.3): not read, not confirmed. Where the
  series loses more than `1e14` the call gives "not supported" and not a wrong digit.
- `hyperu`, the `_u` and `_f32` forms: parts 2 and 3.
- Points within `1e-3` relative of a zero of `M` are not held to the relative tolerance.
