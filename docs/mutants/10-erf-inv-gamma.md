Not caught before this row: 36; killed by this row: not measured (the cargo-mutants run was not allowed in this session); listed as equivalent by reading the code: 17.

Status: `tests/mutants_10_erf_inv_gamma.rs` pins the total ulp distance to the oracle rows of `erf`, `erfc`,
`erfcx`, `dawson`, `erf_inv`, `erfc_inv`, `gamma_p_inv`, `gamma_q_inv` and `beta_inc_inv`, and checks the
endpoint errors of `erf_inv`, `erfc_inv` and `normal_quantile`. The kill count of each mutant was not
confirmed by a mutation run. A later run of the command in the task text must be read for the lines MISSED.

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
| src/gamma.rs:133 `gamma_core` | `<` to `<=` | `y == limit` (172 or 36) means `x = 1 - limit`, a negative integer and so a pole. |
| src/gamma.rs:148 `ln_gamma_core` | `>` to `>=` | `x == 0` is a pole, rejected before the call. |
| src/gamma.rs:152 `ln_gamma_core` | `-` to `+` | The term `EULER_GAMMA * x` is below `EPSILON`, under half an ulp of `ln(x)` (about 36 or more). |
| src/gamma.rs:277 `gamma_sign` | `>` to `>=` (col 10) | `x == 0` is a pole and returns the error first. |
| src/gamma.rs:277 `gamma_sign` | `>` to `>=` (col 33) | `sin_pi(x) == 0` only at integers, and the non-positive ones are poles. |
| src/gamma_inv.rs:68 `bracket` | `<` to `<=` | `r == 0` returns `Bracket::Root` before the loop. |
| src/gamma_inv.rs:89 `bracket` | `<` to `<=` | `r_lo == 0` returns two lines above. |
| src/gamma_inv.rs:128 `solve` | `<` to `<=` | `r == 0` returns on the line above. |
| src/beta_inc_inv.rs:122 `solve_coordinate` | `<` to `<=` | `residual == 0` returns on the lines above. |

Not yet classified (no kill and no equivalence shown): src/beta_inc_inv.rs lines 134 and 136 (fall-back
choice between Newton and bisection), src/erf_inv.rs line 153 (bracket top), src/erf_inv.rs line 247 `>` to
`==`, src/erf_inv.rs line 190 `||` to `&&`, line 271 `||` to `&&` (killed by `inverse_endpoints_are_no_value`
on reading, not on a run), src/erf.rs line 56, src/erfcx.rs lines 65, 92, 116 and 237, src/gamma.rs line
151 and src/gamma_inv.rs line 153.

## Timeout mutants (src/erf.rs `series`)

`series` is `loop { ... if term.abs() <= sum.abs() * EPSILON / four { break; } }` with no iteration counter.
The 6 mutants (line 45 `*` to `/`, line 49 `+` to `-`, line 51 `+=` to `*=`, line 53 `*` to `+` and `/`,
line 56 `<=` to `>`) can each stop the term from falling below the stop rule, so the loop can run with no
limit. The code is not changed in this row. Location for the owner: src/erf.rs lines 44 to 60, `series`.
