Not caught before this row: 36; killed by this row: 5 (by a hand-made change of each line, since cargo-mutants may not run here); listed as equivalent: 17; open, not killed and not proven equal: 14.

Status: `tests/mutants_12_erf_inv_gamma.rs` pins the total ulp distance to the oracle rows of `erf`, `erfc`, `erfcx`, `dawson`, `erf_inv`, `erfc_inv`, `gamma`, `ln_gamma`, `gamma_p_inv`, `gamma_q_inv` and `beta_inc_inv`, the sign of Gamma at exact points, and the endpoint errors. Each of the 36 lines was changed by hand and the tests were run; the cargo-mutants command was not run (it needs approval in this session). A later run of the command in the task text must be read for the lines MISSED.

## Equivalent mutants (found by reading the code)

| Location | Mutation | Reason |
|---|---|---|
| src/erf.rs:49 `series` | `+` to `*` | `T::TWO + T::TWO` and `T::TWO * T::TWO` are both 4. |
| src/erf.rs:152 `erfc` | `>` to `>=` | `x == 0` returns in the `abs(x) <= 1` branch above, so the line never sees 0. |
| src/erf_inv.rs:108 `newton_solve` | `>` to `>=` | `y == 0` returns on the line above, so `y > 0` and `y >= 0` agree. |
| src/erf_inv.rs:190 `erf_inv` | delete `-` | For `p == -1` the code then calls `erf_inv(1)`, which gives the same NoValue error. |
| src/erf_inv.rs:196 `erf_inv` | `<` to `<=` | `p == 0` returns two lines above. |
| src/erf_inv.rs:247 `erfc_inv` | `>` to `>=` | `q == 1` returns above, so the two tests agree. |
| src/gamma.rs:47 `sin_pi` | `>` to `>=` | At `r == 1/2` the branch gives `1 - 1/2`, which is `1/2`. |
| src/gamma.rs:49 `sin_pi` | `<` to `<=` | At `r == -1/2` the branch gives `-1 - (-1/2)`, which is `-1/2`. |
| src/gamma.rs:123 `gamma_core` | `>` to `>=` | `x == 0` is a pole, and the public functions reject poles before the call. |
| src/gamma.rs:133 `gamma_core` | `<` to `<=` | `y == limit` means `x = 1 - limit`, a negative integer and so a pole. |
| src/gamma.rs:148 `ln_gamma_core` | `>` to `>=` | `x == 0` is a pole, rejected before the call. |
| src/gamma.rs:152 `ln_gamma_core` | `-` to `+` | The term `EULER_GAMMA * x` is below `EPSILON`, under half an ulp of `ln(x)`. |
| src/gamma.rs:277 `gamma_sign` | `>` to `>=` (col 10) | `x == 0` is a pole and returns the error first. |
| src/gamma.rs:277 `gamma_sign` | `>` to `>=` (col 33) | `sin_pi(x) == 0` only at integers, and the non-positive ones are poles. |
| src/gamma_inv.rs:68 `bracket` | `<` to `<=` | `r == 0` returns `Bracket::Root` before the loop. |
| src/gamma_inv.rs:89 `bracket` | `<` to `<=` | `r_lo == 0` returns two lines above. |
| src/gamma_inv.rs:128 `solve` | `<` to `<=` | `r == 0` returns on the line above. |
| src/beta_inc_inv.rs:122 `solve_coordinate` | `<` to `<=` | `residual == 0` returns on the lines above. |

## Open: not killed and not proven equal

| Location | Mutation | Note |
|---|---|---|
| src/beta_inc_inv.rs:134 | `>` to `>=` (col 52), `<` to `<=` (col 67) | Differs only when Newton lands exactly on a bracket end; no input found. |
| src/beta_inc_inv.rs:136 | `>` to `>=` (col 22) | Differs only when `hi == four * lo.max(tiny)` exactly; no input found. |
| src/erf.rs:56 | `/` to `*` | Stops the series earlier; the change is below the oracle rows' ulp totals. |
| src/erf_inv.rs:153 | `*` to `+` (col 21), `+` to `*` (col 25) | Only the upper bracket end changes; the root stays inside either bracket. |
| src/erf_inv.rs:190 | `||` to `&&` | `p == 1` then reaches the solver, which also ends with NoValue; no test sees a difference. |
| src/erf_inv.rs:247 | `>` to `==` | `erfc_inv(q)` for `q > 1` gives the same value through `erf_inv(1 - q)`. |
| src/erf_inv.rs:271 | `||` to `&&` | `p == 0` and `p == 1` cannot both hold, so only the endpoint error path differs. |
| src/erfcx.rs:65 | `/` to `*` | Stops the series earlier; below the ulp totals of the rows. |
| src/erfcx.rs:237 | delete `-` | Not reached by a row in the fixtures. |
| src/gamma_inv.rs:153 | `>` to `>=` | Differs only when the step is exactly `four * EPSILON`. |

## Timeouts

The six TIMEOUT mutants of `src/erf.rs` lines 45 to 56 sit in `series`, a `loop` with no counter. A changed stop test (`<=` to `>`, `+=` to `*=`, `*` to `+`) can keep it from ending, so the loop has no iteration limit that stops it. The location is `src/erf.rs` `series` (lines 45 to 56). The code was not changed in this row.
