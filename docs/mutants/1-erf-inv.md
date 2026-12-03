Before: 39 uncaught mutants; killed: pending final scan; equivalent: 11 proved.

Locations below use the production source lines from the packet; tests are appended after them.
Only changes with a code-level equivalence proof belong in this table.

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
| 325:21, `ln_normal_quantile` | `-` to `+` | In this underflow-tail branch `s` exceeds 9 for f32 and 26 for f64, so either lower bound is below `-sqrt(2)s` and the negative first residual replaces it by that start. |
| 325:21, `ln_normal_quantile` | `-` to `/` | Removing the unit offset still leaves the lower bound below the start, and the negative first residual overwrites it before use, including the explicit overflowing-CDF residual path. |

The final mutation scan and the project gate are pending.
