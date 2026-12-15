Mutants not caught before this row: 6 (7 mutations); killed by this row: 2; listed as equivalent: 5. No cargo-mutants run was possible in this session; the analysis is by reading the code.

| Location | Mutation | Reason |
|---|---|---|
| src/gamma_ratio.rs `exp_ln_gamma_ratio` col 10 | `a < xs` to `a <= xs` | Killed: test `threshold_uses_difference_path` checks the bits at `a == XS`. |
| src/gamma_ratio.rs `exp_ln_gamma_ratio` col 20 | `b < xs` to `b <= xs` | Killed: same test, with `b == XS`. |
| src/incomplete_gamma.rs `gamma_pq` col 27 | `< ZERO` to `<= ZERO` | Equivalent: `ONE.copysign(x)` is +1 or -1, never 0. |
| src/polygamma.rs `digamma_core` col 10 | `x < 0` to `x <= 0` | Equivalent: `digamma` rejects `x <= 0` integers with `is_pole` before the call, and the recursive call has `1 - x > 1`. |
| src/polygamma.rs `trigamma_core` col 10 | `x < 0` to `x <= 0` | Equivalent: `trigamma` rejects 0 and -0 with `is_pole` first. |
| src/polygamma.rs `polygamma` col 10 | `x < 0` to `x <= 0` | Equivalent: `is_pole` returns an error for 0 and -0 on the line before. |

## Timeouts

- polygamma line 231 (`x + steps` to `x - steps`) and line 234 (`steps += 1` to `*=` or `-=`): the `while` has no iteration limit. With `-=` or `*=` from `steps = 0` the loop condition stays true for a fixed `x`, so the loop does not stop. Code change out of scope; location reported.
- zeta_sum line 290 (`q + n` to `q - n`), line 294 (`||` to `&&`), line 297 (`n += 1` to `*= 1`): the `while` has no iteration limit; with these changes the condition does not become false. Code change out of scope; location reported.
