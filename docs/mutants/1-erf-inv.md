Reported uncaught: 39; killed by these tests: 28; equivalent: 9; unresolved: 2.

The supplied head's full scan found 36 missed, 109 caught and 23 unviable mutants, with no timeouts.
The three comparisons at 122 were already caught; the new `exhausted_bracket_preserves_last_sample_bits`
test also kills all three when run alone. Counts above cover the packet's original 39 mutations.
Production code is unchanged. Locations below use the packet's production source lines.

The following nine mutations have code-level equivalence reasons.

| Location in `src/erf_inv.rs` | Mutation | Equivalence reason |
|---|---|---|
| 108:19, `newton_solve` | `>` to `>=` | The earlier `y == ZERO` return excludes both signed zeros, so the two comparisons agree for every finite residual reaching this branch. |
| 190:20, `erf_inv` | `||` to `&&` | Each endpoint still reaches `erfc_inv(0)` and returns the same `INFINITE_INVERSE`, with the negative endpoint first reflected to the positive endpoint. |
| 190:28, `erf_inv` | delete `-` | The unchecked negative endpoint is reflected to the checked positive endpoint and returns the same `INFINITE_INVERSE`. |
| 196:10, `erf_inv` | `<` to `<=` | The earlier zero return excludes both signed zeros before the sign comparison. |
| 247:10, `erfc_inv` | `>` to `==` | For `q > 1`, `erf_inv(1-q)` reflects to the same positive argument as `erfc_inv(2-q)`, since subtraction from 1 is exact there and subtracting 1 from `2-q` recovers `q-1`. |
| 247:10, `erfc_inv` | `>` to `>=` | The earlier `q == ONE` return excludes the only newly included argument. |
| 271:21, `normal_quantile` | `||` to `&&` | Zero reaches `erfc_inv(0)` and one reaches `erf_inv(1)`, both returning the same `INFINITE_INVERSE` as the removed endpoint check. |
| 153:21, `solve_erfc` | `*` to `+` | Both initial upper bounds exceed `s`, and the first residual is negative because `erfcx(s) < 1` while `q exp(s²)` is near 1, so both bounds are replaced by `s` before use. |
| 153:25, `solve_erfc` | `+` to `*` | Both initial upper bounds exceed `s`, and the same negative first residual replaces each bound by `s` before any step uses it. |

Two survivors still need a distinguishing test or a proof; they are not classified as equivalent.

| Location | Mutation | Remaining issue |
|---|---|---|
| 325:21, `ln_normal_quantile` | `-` to `+` | The alternative lower bound contains the start, but huge inputs can round the first residual positive and use this bound in bisection, so ordinary-tail bound replacement alone does not prove bit equivalence. |
| 325:21, `ln_normal_quantile` | `-` to `/` | Removing the unit offset preserves the bracket, but the same rounded-positive first residual can use the initial lower bound, so no complete equivalence proof is established. |

The distinguishing tests cover the following packet mutations:

| Locations | Count | Tests |
|---|---:|---|
| 78 | 1 | `tail_slope_matches_change_in_residual` |
| 99, 113, 115, 122 | 10 | `rejects_nonfinite_and_closed_bracket_starts`, `invalid_derivatives_and_boundary_trials_bisect`, `exhausted_bracket_preserves_last_sample_bits` |
| 141, 144 | 6 | `inverse_fixture_accuracy`, `inverse_fixture_accuracy_f32` |
| 274, 315 | 2 | `median_has_positive_zero_bits` |
| 327, 336 | 9 | `logarithmic_tail_fixture_accuracy`, `logarithmic_tail_fixture_accuracy_f32`, `correctly_rounded_dyadic_tail_roots`, `logarithmic_cdf_round_trip_bits` |

Checks use cargo-mutants 27.1.0 with two workers to respect the CPU limit.
Final packet replay: 39 tested, 28 caught, 11 missed, no timeouts.
The 11 survivors are the nine equivalents and the two unresolved lower-bound mutations.
The full gate exits 0 and ends with `GATE GREEN`; the focused integration suite passes in 0.02 seconds.
The gate needs `XDG_CACHE_HOME` under `target/` because its default staticcheck cache is read-only.
