Before: 32 uncaught mutants; killed: 28; equivalent: 4.

The regression tests are in `tests/mutants_2_gamma_inv.rs` and the
`mutation_tests` and `rounding_tests` modules of `src/gamma_inv.rs`. References are the existing oracle
fixtures and the exact identities P(1,x) = 1 - exp(-x), Q(1,x) = exp(-x).
Locations below refer to the production code, whose lines are unchanged.

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `bracket`, line 68 | `<` to `<=` | The preceding `r == 0` branch returns, so equality cannot reach this comparison. |
| `bracket`, line 89 | `<` to `<=` | The preceding `r_lo == 0` branch returns, so equality cannot reach this comparison. |
| `solve`, line 128 | `<` to `<=` | The preceding `r == 0` branch returns, so equality cannot reach this comparison. |
| `solve`, line 153 | `>` to `>=` | The added zero candidate cannot improve the saved residual at this positive-root stopping point, so admitting zero still selects `best_x`. |

The strict best-sample comparison is covered by
`equal_residual_retains_first_root`: shape 7 and p = 2^-560 / 7! have the
correctly rounded root 2^-80, while replacing `<` with `<=` moves the returned
root by 32 ulps. The probability's rounding error divided by the shape and the
omitted relative correction 2^-80/8 are both below half an ulp of the root.

The full sweep covers all 102 generated mutations, using cargo-mutants 27.1.0
with `--lib --test=gamma_inv --test=mutants_2_gamma_inv` as cargo build/test
arguments. The original unrestricted command was also attempted; temporary
storage exhaustion and repeated rebuilding of unrelated tests required the
focused build targets. Scratch builds use `target/` and two workers.

Exact references cover exponential quantiles, the tiny half-shape limit
pi*p²/4, and tiny integer-shape roots x^a/a!. Their omitted corrections are
below rounding significance for the chosen probabilities. Other references
are read directly from the existing oracle fixtures without changes.

The completed sweep and final iterative recheck leave 87 caught mutations,
11 unviable mutations and exactly the four equivalent survivors above, with
no timeouts. The final best-sample regression was caught on its own and again
by the iterative recheck. Production code is unchanged from the dependency base.
