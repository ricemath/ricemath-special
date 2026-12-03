Before: 32 uncaught mutants; killed: 27; equivalent: 4; unresolved: 1.

The regression tests are in `tests/mutants_2_gamma_inv.rs` and the
`mutation_tests` module of `src/gamma_inv.rs`. References are the existing oracle
fixtures and the exact identities P(1,x) = 1 - exp(-x), Q(1,x) = exp(-x).
Locations below refer to the production code, whose lines are unchanged.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `bracket`, line 68 | `<` to `<=` | The preceding `r == 0` branch returns, so equality cannot reach this comparison. |
| `bracket`, line 89 | `<` to `<=` | The preceding `r_lo == 0` branch returns, so equality cannot reach this comparison. |
| `solve`, line 128 | `<` to `<=` | The preceding `r == 0` branch returns, so equality cannot reach this comparison. |
| `solve`, line 153 | `>` to `>=` | The added zero candidate cannot improve the saved residual at this positive-root stopping point, so admitting zero still selects `best_x`. |

The following survivor is unresolved, not classified as equivalent:

| Location | Mutation | Remaining issue |
|---|---|---|
| `solve`, line 121 | `<` to `<=` | Equal residual magnitudes may replace the first saved sample with a later sample; the tests do not yet distinguish their returned bits. |

The full sweep covers all 102 generated mutations, using cargo-mutants 27.1.0
with `--lib --test=gamma_inv --test=mutants_2_gamma_inv` as cargo build/test
arguments. The original unrestricted command was also attempted; temporary
storage exhaustion and repeated rebuilding of unrelated tests required the
focused build targets. Scratch builds use `target/` and two workers.

Exact references cover exponential quantiles, the tiny half-shape limit
pi*p²/4, and tiny integer-shape roots x^a/a!. Their omitted corrections are
below rounding significance for the chosen probabilities. Other references
are read directly from the existing oracle fixtures without changes.
