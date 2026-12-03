Before: 32 uncaught mutants; killed and equivalent counts pending the full mutation run.

The regression tests are in `tests/mutants_2_gamma_inv.rs` and the
`mutation_tests` module of `src/gamma_inv.rs`. References are the existing oracle
fixtures and the exact identities P(1,x) = 1 - exp(-x), Q(1,x) = exp(-x).
Locations below refer to the production code, whose lines are unchanged.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `bracket`, line 68 | `<` to `<=` | The preceding `r == 0` branch returns, so equality cannot reach this comparison. |
| `bracket`, line 89 | `<` to `<=` | The preceding `r_lo == 0` branch returns, so equality cannot reach this comparison. |
| `solve`, line 128 | `<` to `<=` | The preceding `r == 0` branch returns, so equality cannot reach this comparison. |
| `solve`, line 153 | `>` to `>=` | The added zero candidate has infinite logarithmic residual and cannot improve the already finite `best_error`, so it still selects `best_x`. |
