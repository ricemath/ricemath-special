6 mutants not caught before this row, 2 killed by this row, 4 listed as equivalent.

| Location | Mutation | Reason |
|---|---|---|
| src/incomplete_gamma.rs gamma_pq, `T::ONE.copysign(x) < T::ZERO` | `<` to `<=` | `ONE.copysign(x)` is +1 or -1 and never zero, so both comparisons give the same result. |
| src/polygamma.rs digamma_core `x < 0` | `<` to `<=` | `digamma` rejects x = 0 and -0 as a pole before it calls the core, so the core never sees zero. |
| src/polygamma.rs trigamma_core `x < 0` | `<` to `<=` | `trigamma` rejects x = 0 and -0 as a pole before it calls the core, so the core never sees zero. |
| src/polygamma.rs polygamma `x < 0` | `<` to `<=` | `is_pole(x)` returns an error for zero just above this check, so zero never reaches it. |

Killed: src/gamma_ratio.rs exp_ln_gamma_ratio col 10 and col 20 (`<` to `<=`), by `mutant_tests::threshold_uses_difference_path` in that file, which uses an argument exactly at the threshold and compares bits with the two-core path.

## Timeouts

| Location | Mutation | Loop limit? |
|---|---|---|
| polygamma.rs 231 `x + steps < target` | `+` to `-` | No limit. `x - steps < target` stays true while steps grows, so the loop ends only at integer overflow. Code not changed here. |
| polygamma.rs 234 `steps += 1` | `*=` | No limit. steps stays 0, so the loop never ends. |
| polygamma.rs 234 `steps += 1` | `-=` | No limit. The sum `x + steps` falls, so the test stays true. |
| polygamma.rs 290 zeta_sum `q + n < 10 + s` | `+` to `-` | No limit. `q - n` falls, so the loop ends only at u32 overflow. |
| polygamma.rs 294 `\|\|` | `&&` | Stops only by the loop condition, which for a large `s` needs very many steps. The early return is lost. |
| polygamma.rs 297 `n += 1` | `*=` | No limit. n stays 0, so the loop never ends. |

None of these loops has an explicit iteration limit; the real code ends them through the loop condition only.
