Not caught before this row: 39; killed by this row: 6; listed as equivalent: 20; not killed and not proven equivalent: 13.

# Mutants of erf_inv, gamma, beta_inc_inv, erfcx, gamma_ratio and gamma_inv

The full `cargo mutants` run of the row has 810 mutants and takes longer than one work session, so it was
not completed. The work started from the row's list: mutants were applied by hand, and the mutants of
`src/gamma_ratio.rs` lines 58, 61 and 104 were checked with a focused `cargo mutants -F` run against the
tests in `tests/mutants_8_erf_inv_gamma.rs` (13 caught, 2 missed). Line numbers are those of the list.

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/erfcx.rs:240 (ln_erfc) | `<` to `<=` | `ln_erfc_at_half_uses_erfcx_branch`: in f32 the `ln_1p(-erf)` branch is one ulp off at x = 1/2 |
| src/gamma_ratio.rs:104 (gamma_ratio) | `<` to `<=` (col 18) | `gamma_ratio_at_the_direct_limit_is_exact`: `gamma_ratio(170, 169)` is exactly 169 only by the logarithmic difference method |
| src/gamma_ratio.rs:104 (gamma_ratio) | `<` to `<=` (col 31) | `gamma_ratio_at_the_direct_limit_is_exact`: `gamma_ratio(169, 170)` is exactly 1/169 rounded only by the logarithmic difference method |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| src/beta_inc_inv.rs:122 (solve_coordinate) | `<` to `<=` | `residual == 0` returns before this comparison. |
| src/erf_inv.rs:108 (newton_solve) | `>` to `>=` | `y == 0` returns before this comparison. |
| src/erf_inv.rs:190 (erf_inv) | `\|\|` to `&&` | p = 1 then reaches `erfc_inv(0)`, and p = -1 reaches `-erf_inv(1)`; both return the same `INFINITE_INVERSE` error. |
| src/erf_inv.rs:190 (erf_inv) | delete `-` | p = -1 recurses into `erf_inv(1)`, which returns the same `INFINITE_INVERSE` error. |
| src/erf_inv.rs:196 (erf_inv) | `<` to `<=` | `p == 0` returns before this comparison. |
| src/erf_inv.rs:247 (erfc_inv) | `>` to `==` | For q in (1, 2), `erf_inv(1 - q)` reflects to the same call as `erfc_inv(2 - q)`, because `q - 1`, `2 - q` and `1 - (q - 1)` are exact (Sterbenz). |
| src/erf_inv.rs:247 (erfc_inv) | `>` to `>=` | `q == 1` returns before this comparison. |
| src/erf_inv.rs:271 (normal_quantile) | `\|\|` to `&&` | p = 0 reaches `erfc_inv(0)` and p = 1 reaches `erf_inv(1)`; both return the same `INFINITE_INVERSE` error. |
| src/erfcx.rs:237 (ln_erfc) | delete `-` | `value()` maps both +inf and -inf to `NoValue`, so the sign is not seen (test `ln_erfc_of_positive_infinity_is_no_value`). |
| src/gamma.rs:47 (sin_pi) | `>` to `>=` | At r = 1/2, `1 - r` equals r. |
| src/gamma.rs:49 (sin_pi) | `<` to `<=` | At r = -1/2, `-1 - r` equals r. |
| src/gamma.rs:123 (gamma_core) | `>` to `>=` | x = 0 is a pole, and every caller rejects it (`is_pole` or `check_positive`). |
| src/gamma.rs:133 (gamma_core) | `<` to `<=` | `y == limit` needs x = 1 - 172 (f64) or 1 - 36 (f32), and these are poles that callers reject. |
| src/gamma.rs:148 (ln_gamma_core) | `>` to `>=` | x = 0 is a pole, and callers reject it. |
| src/gamma.rs:152 (ln_gamma_core) | `-` to `+` | For x < EPSILON the term `EULER_GAMMA * x` (below 0.58 EPSILON) is less than a quarter ulp of `-ln x` (at least 15.9 in f32 and 36 in f64). |
| src/gamma.rs:277 (gamma_sign) | `>` to `>=` (x > 0) | x = 0 is a pole, and `is_pole` rejects it first. |
| src/gamma.rs:277 (gamma_sign) | `>` to `>=` (sin_pi) | `sin_pi` is zero only at integers: integers at or below zero are poles that are rejected, and positive x takes the first operand. |
| src/gamma_inv.rs:68 (bracket) | `<` to `<=` | `r == 0` returns before the loop. |
| src/gamma_inv.rs:89 (bracket) | `<` to `<=` | `r_lo == 0` returns before this comparison. |
| src/gamma_inv.rs:128 (solve) | `<` to `<=` | `r == 0` returns before this comparison. |

## Not killed and not proven equivalent

| Location | Mutation | Finding |
|---|---|---|
| src/beta_inc_inv.rs:134 (solve_coordinate) | `>` to `>=`, `<` to `<=` | Newton landing exactly on a bracket end only changes the step choice; no input was found. |
| src/beta_inc_inv.rs:136 (solve_coordinate) | `>` to `==`, `>` to `>=`, `*` to `+`, `*` to `/` | This only chooses a geometric or an arithmetic bisection. A hand test of `*` to `+` changed some bits on a 588-point grid, but no reference is precise enough to name the better root. |
| src/erf_inv.rs:153 (solve_erfc) | `*` to `+`, `+` to `*` | The root stays inside both brackets; with `+` a hand test gave the same bits on 4000 points. |
| src/erfcx.rs:65 (series) | `/` to `*` | This stop-rule tolerance changes the result by under one ulp; the oracle rows stay within 5 ulps. |
| src/erfcx.rs:92 (dawson_series) | `/` to `*` | This stop-rule tolerance changes the result by under one ulp. |
| src/erfcx.rs:116 (dawson_asymptotic) | `/` to `*` | A hand test showed the same oracle distance (3 ulps) on the rows with \|x\| >= 6.5. |
| src/gamma.rs:151 (ln_gamma_core) | `<` to `<=` | A hand test at x = EPSILON gave the same bits in f32 and f64 (test `ln_gamma_at_epsilon_is_log_of_gamma`). |
| src/gamma_ratio.rs:58 (exp_ln_gamma_ratio) | `<` to `<=` (twice) | Confirmed MISSED by `cargo mutants -F`: at a = 10 or b = 10 with the other argument above the limit, both methods have an error near 58 EPSILON in f32 (test `gamma_ratio_at_stirling_threshold`), so no exact reference separates them. |
| src/gamma_inv.rs:153 (solve) | `>` to `>=` | This only replaces an iterate equal to `ht` with a midpoint; no input was found. |
