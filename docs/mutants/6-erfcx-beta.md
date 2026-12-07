Mutants not caught before this row: 24; killed by this row: 5; listed as equivalent: 10; still open (not killed, not shown equivalent): 9.

Tests: `tests/mutants_6_erfcx_beta.rs` (ulp bounds against `tests/fixtures/values.tsv`).
Each kill was checked by changing the line by hand and running the new tests.

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/beta.rs:107 col 37 (beta) | `-` to `/` | `beta_middle_sum_ulps`: for 86 <= a + b < 170, exp(ln_beta) loses about ln B ulps |
| src/erfcx.rs:159 col 18 (erfcx) | `>` to `>=` | `erfcx_region_ulps`: x = 1 moves to the continued fraction and goes over the bound |
| src/beta.rs:61 col 31 (ln_beta_core) | `-` to `/` | `ln_beta_exact_middle_sum`: ln B(2, 130) = -ln(130 * 131) leaves the gamma product and is 1 ulp off |
| src/beta.rs:107 col 16 (beta) | `<` to `<=` | `beta_exact_at_sum_170`: B(1, 169) = 1/169 exactly; exp(ln_beta) is 1 ulp off |
| src/erfcx.rs:199 col 24 (dawson) | `<` to `<=` | `dawson_f32_switch_point`: in f32 the Taylor series at x = 6.5 is 6 ulps from the oracle |

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| src/erf.rs:49 col 23 (series) | `+` to `*` | `T::TWO + T::TWO` and `T::TWO * T::TWO` are both exactly 4. |
| src/erf.rs:152 col 10 (erfc) | `>` to `>=` | This branch runs only for `|x| > 1`, so `x` is never 0. |
| src/erfcx.rs:237 col 22 (ln_erfc) | delete `-` | `value` rejects every infinite value with the same `NoValue` error, so `-inf` and `+inf` give the same result. |
| src/gamma_inv.rs:68 col 14 (bracket) | `<` to `<=` | `r == 0` returns `Bracket::Root` before the loop. |
| src/gamma_inv.rs:89 col 21 (bracket) | `<` to `<=` | `r_lo == 0` returns `Bracket::Root` on the line before. |
| src/gamma_inv.rs:128 col 14 (solve) | `<` to `<=` | `r == 0` returns from `solve` on the line before. |
| src/incomplete_gamma.rs:169 col 27 (gamma_pq) | `<` to `<=` | `T::ONE.copysign(x)` is +1 or -1 and never 0. |
| src/polygamma.rs:94 col 10 (digamma_core) | `<` to `<=` | `digamma` rejects +0 and -0 with `is_pole` (`x <= 0 && floor(x) == x`), and the recursive call gets `1 - x > 1`, so `x` is never 0 here. |
| src/polygamma.rs:157 col 10 (trigamma_core) | `<` to `<=` | `trigamma` rejects +0 and -0 with `is_pole`, and the recursive call gets `1 - x > 1`, so `x` is never 0 here. |
| src/polygamma.rs:222 col 10 (polygamma) | `<` to `<=` | `is_pole(x)` returns the pole error for +0 and -0 on the line before, so `x` is never 0 here. |

## Open (not killed by this row)

| Location | Mutation | Note |
|---|---|---|
| src/beta.rs:61 col 10 (ln_beta_core) | `<` to `<=` | Differs only at a + b exactly 170; there the mutant is closer to exact: ln B(2, 168) is 0 ulps from -ln(168 * 169) with the mutant and 1 ulp with the real code. |
| src/erf.rs:56 col 49 (series) | `/` to `*` | Stop rule 16 times looser; fixture rows stay inside the bound. |
| src/erfcx.rs:65 col 47 (series) | `/` to `*` | As above. |
| src/erfcx.rs:92 col 35 (dawson_series) | `/` to `*` | As above. |
| src/erfcx.rs:116 col 32 (dawson_asymptotic) | `/` to `*` | As above. |
| src/erfcx.rs:240 col 16 (ln_erfc) | `<` to `<=` | Differs only at x = 0.5; there both methods give the same f64 bits (checked by hand). |
| src/gamma_inv.rs:153 col 34 (solve) | `>` to `>=` | Differs only when the Newton step lands exactly on `ht`. |
| src/incomplete_gamma.rs:198 col 36 (gamma_pq) | `/` to `*` | Stop rule; fixture rows stay inside the bound. |
| src/incomplete_gamma.rs:221 col 51 (gamma_pq) | `/` to `*` | Stop rule; confirmed MISSED by cargo-mutants. |

## Timeouts (loops)

| Location | Mutation | Iteration limit |
|---|---|---|
| src/erf.rs:51 col 11 (series) | `+=` to `*=` | No limit: `loop` with no counter cap; at x = 0, n stays 0, the term is NaN and the stop test never holds. |
| src/polygamma.rs:231 col 13 (polygamma) | `+` to `-` | No limit: the `while` loop has no step cap. |
| src/polygamma.rs:234 col 15 (polygamma) | `+=` to `*=` / `-=` | No limit: `steps` never grows, so the `while` condition stays true. |
| src/polygamma.rs:290 col 13 (zeta_sum) | `+` to `-` | No limit: the `while` loop has no step cap. |
| src/polygamma.rs:294 col 29 (zeta_sum) | `||` to `&&` | Ends only after about 10 + s steps; for a large `s` that has no useful limit. |
| src/polygamma.rs:297 col 11 (zeta_sum) | `+=` to `*=` | No limit: `n` stays 0. |
