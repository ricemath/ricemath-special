Mutants not caught before this row: 9; killed by this row: 2; listed as equivalent: 7.

# Mutants of src/erf.rs, src/incomplete_gamma.rs and src/polygamma.rs

The tests of this row are in `tests/mutants_9_erf_incomplete_gamma.rs`. They compare `f32` results with
the `f64` result of the same public function rounded to `f32`, at grid inputs that are exact in `f32`.

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/incomplete_gamma.rs:198 `gamma_pq` | `/` to `*` in `s * T::EPSILON / T::from_f64(4.0)` | `gamma_power_series_f32_total_ulps`: the total distance of `gamma_p` rises from 1812 to 1838 units |
| src/incomplete_gamma.rs:221 `gamma_pq` | `/` to `*` in `r.abs() * T::EPSILON / T::from_f64(4.0)` | `gamma_small_a_series_f32_bits`: at 7 grid points (a = i/64, x = k/512) the real code gives the `f64` value rounded to `f32` and the mutant is one unit away |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| src/erf.rs:49 `series` | `+` to `*` in `T::TWO + T::TWO` | `2 + 2` and `2 * 2` are both exactly 4 in every float type. |
| src/erf.rs:56 `series` | `/` to `*` in `sum.abs() * T::EPSILON / four` | The test follows `sum = sum + term`, so the mutant only drops the next term, which is below `x^2 / n` (about 1/15) of a term already at most `4 * EPSILON * sum`: under half a unit, and no bit changed on 2.8 million `f32` inputs in `[1/8, 1]` and 20000 `f64` inputs in `(0, 1]`. |
| src/erf.rs:152 `erfc` | `>` to `>=` in `x > T::ZERO` | Line 148 returns for `|x| <= 1`, so at line 152 `x` is never 0. |
| src/incomplete_gamma.rs:169 `gamma_pq` | `<` to `<=` in `T::ONE.copysign(x) < T::ZERO` | `copysign` of 1 is +1 or -1 and is never equal to 0. |
| src/polygamma.rs:94 `digamma_core` | `<` to `<=` in `x < T::ZERO` | The only outer caller `digamma` returns `POLE` for `x = ±0` (`is_pole`), and the inner call uses `1 - x > 1`. |
| src/polygamma.rs:157 `trigamma_core` | `<` to `<=` in `x < T::ZERO` | The only outer caller `trigamma` returns `POLE` for `x = ±0`, and the inner call uses `1 - x > 1`. |
| src/polygamma.rs:222 `polygamma` | `<` to `<=` in `x < T::ZERO` | Line 219 returns `POLE` for `x = ±0` before line 222. |

## Mutants with a test run over 120 seconds (TIMEOUT)

| Location | Mutation | Iteration limit |
|---|---|---|
| src/erf.rs:51 `series` | `+=` to `*=` on `n` | None: `n` stays 0, `t` becomes `-t * x2 / 0`, and the bare `loop` has no count limit. |
| src/erf.rs:53 `series` | `*` to `+` in `-t * x2` | None: the terms stop shrinking for some `x`, and the bare `loop` has no count limit. |
| src/polygamma.rs:231 `polygamma` | `+` to `-` in the `while` test | None: `x - steps` falls, so `while ... < target` holds for ever. |
| src/polygamma.rs:234 `polygamma` | `+=` to `*=` on `steps` | None: `steps` stays 0 and the `while` test never changes. |
| src/polygamma.rs:234 `polygamma` | `+=` to `-=` on `steps` | None in release; in a debug build the `u32` underflow panics at once. |
| src/polygamma.rs:290 `zeta_sum` | `+` to `-` in the `while` test | Partial: the loop ends only when `sum` is not finite or a term is 0 (line 294). |
| src/polygamma.rs:294 `zeta_sum` | `\|\|` to `&&` | Yes: the `while` test of line 290 still ends the loop once `q + n >= 10 + s`. |
| src/polygamma.rs:297 `zeta_sum` | `+=` to `*=` on `n` | Partial: `n` stays 0; the loop ends only when `sum` overflows (line 294). |

The loops of `erf::series`, `polygamma` and `zeta_sum` have no count limit: a changed line can make
them run for ever. This row does not change that code.
