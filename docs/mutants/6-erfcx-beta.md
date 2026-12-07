Mutants not caught before this row: 24; killed by this row: 2; listed as equivalent: 7; still open (not killed, not shown equivalent): 15.

Tests: `tests/mutants_6_erfcx_beta.rs` (ulp bounds against `tests/fixtures/values.tsv`).
Each kill was checked by changing the line by hand and running the new tests.

## Killed

| Location | Mutation | Test |
|---|---|---|
| src/beta.rs:107 col 37 (beta) | `-` to `/` | `beta_middle_sum_ulps`: for 86 <= a + b < 170, exp(ln_beta) loses about ln B ulps |
| src/erfcx.rs:159 col 18 (erfcx) | `>` to `>=` | `erfcx_region_ulps`: x = 1 moves to the continued fraction and goes over the bound |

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

## Open (not killed by this row)

| Location | Mutation | Note |
|---|---|---|
| src/beta.rs:61 col 10 (ln_beta_core) | `<` to `<=` | Differs only at a + b exactly 170; both methods are accurate there. |
| src/beta.rs:61 col 31 (ln_beta_core) | `-` to `/` | Stirling and ln_gamma forms stay within 1 ulp on the fixture rows. |
| src/beta.rs:107 col 16 (beta) | `<` to `<=` | Differs only at a + b exactly 170. |
| src/erf.rs:56 col 49 (series) | `/` to `*` | Stop rule 16 times looser; fixture rows stay inside the bound. |
| src/erfcx.rs:65 col 47 (series) | `/` to `*` | As above. |
| src/erfcx.rs:92 col 35 (dawson_series) | `/` to `*` | As above. |
| src/erfcx.rs:116 col 32 (dawson_asymptotic) | `/` to `*` | As above. |
| src/erfcx.rs:199 col 24 (dawson) | `<` to `<=` | Differs only at |x| = 6.5. |
| src/erfcx.rs:240 col 16 (ln_erfc) | `<` to `<=` | Differs only at x = 0.5. |
| src/gamma_inv.rs:153 col 34 (solve) | `>` to `>=` | Differs only when the Newton step lands exactly on `ht`. |
| src/incomplete_gamma.rs:198 col 36 (gamma_pq) | `/` to `*` | Stop rule; fixture rows stay inside the bound. |
| src/incomplete_gamma.rs:221 col 51 (gamma_pq) | `/` to `*` | Stop rule; confirmed MISSED by cargo-mutants. |
| src/polygamma.rs:94 col 10 (digamma_core) | `<` to `<=` | Differs only at x = +-0, a pole; not checked that every caller rejects -0 first. |
| src/polygamma.rs:157 col 10 (trigamma_core) | `<` to `<=` | As above. |
| src/polygamma.rs:222 col 10 (polygamma) | `<` to `<=` | `is_pole` runs before; -0 not checked. |

## Timeouts (loops)

| Location | Mutation | Iteration limit |
|---|---|---|
| src/erf.rs:51 col 11 (series) | `+=` to `*=` | No limit: `loop` with no counter cap; at x = 0, n stays 0, the term is NaN and the stop test never holds. |
| src/polygamma.rs:231 col 13 (polygamma) | `+` to `-` | No limit: the `while` loop has no step cap. |
| src/polygamma.rs:234 col 15 (polygamma) | `+=` to `*=` / `-=` | No limit: `steps` never grows, so the `while` condition stays true. |
| src/polygamma.rs:290 col 13 (zeta_sum) | `+` to `-` | No limit: the `while` loop has no step cap. |
| src/polygamma.rs:294 col 29 (zeta_sum) | `||` to `&&` | Ends only after about 10 + s steps; for a large `s` that has no useful limit. |
| src/polygamma.rs:297 col 11 (zeta_sum) | `+=` to `*=` | No limit: `n` stays 0. |
