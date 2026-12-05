38 previously missed; 21 killed by this row; 10 equivalent; 7 unresolved.

The killed inverse-beta locations are 79, 92, 99, 106, 111 (both), 112
(all five), 129 and 130 (both); exact endpoint, coordinate and polynomial bits
cover these. The seven killed gamma changes are 138 (all four), 153 (`==`),
156 and 159; subnormal log values, reflection/log identities and oracle rows
near two cover these.

Production code is unchanged. The integration tests use exact polynomial CDFs,
uniform quantiles, signed endpoint bits, and the gamma recurrence. Private tests
check coordinate bits and recurrence shift counts. All new tests take less than
one second without mutations.

Equivalent boundary mutations (original source line numbers):

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `gamma.rs:53`, `sin_pi` | `>` to `>=` | At `r = 1/2`, replacement `1 - r` is exactly `r`. |
| `gamma.rs:55`, `sin_pi` | `<` to `<=` | At `r = -1/2`, replacement `-1 - r` is exactly `r`. |
| `gamma.rs:125`, `gamma_core` | `>` to `>=` | The only changed inputs are signed zeros, excluded by the public pole check. |
| `gamma.rs:135`, `gamma_core` | `<` to `<=` | Equality requires the negative integer `1 - limit`, excluded by the public pole check. |
| `gamma.rs:150`, `ln_gamma_core` | `>` to `>=` | The only changed inputs are signed zeros, excluded by the public pole check. |
| `gamma.rs:279`, `gamma_sign` first comparison | `>` to `>=` | Both signed zeros are rejected as poles before this comparison. |
| `gamma.rs:279`, `gamma_sign` sine comparison | `>` to `>=` | For finite negative nonintegers the reduced sine is nonzero, while integers are rejected as poles. |
| `beta_inc_inv.rs:122`, `solve_coordinate` | `<` to `<=` | A zero residual has already returned before the bracket comparison. |

| `gamma.rs:153`, `ln_gamma_core` | `<` to `<=` | At epsilon, both type-specific paths round to `-ln(epsilon)`, checked by `log_gamma_of_subnormal_inputs`. |
| `gamma.rs:154`, `ln_gamma_core` | `-` to `+` | For positive `x < EPSILON`, the Euler correction is smaller than half an ulp of `-ln(x)` in either float type. |

Unresolved survivors are not claimed equivalent:

| Location | Mutation | Remaining issue |
|---|---|---|
| `beta_inc_inv.rs:109:32` | `*` to `/` | Changes the initial floor; the bracket solver can still recover the tested roots. |
| `beta_inc_inv.rs:134:52` | `>` to `>=` | Acceptance at the lower bracket endpoint lacks an independent counterexample or equality proof. |
| `beta_inc_inv.rs:134:67` | `<` to `<=` | Acceptance at the upper bracket endpoint lacks an independent counterexample or equality proof. |
| `beta_inc_inv.rs:136:22` | `>` to `==` | Changes geometric versus arithmetic bisection selection; output bit equivalence is unproved. |
| `beta_inc_inv.rs:136:22` | `>` to `>=` | Equality selects a different midpoint; no exact-boundary counterexample was established. |
| `beta_inc_inv.rs:136:29` | `*` to `+` | Changes bisection selection while the tested brackets still converge. |
| `beta_inc_inv.rs:136:29` | `*` to `/` | Changes bisection selection while the tested brackets still converge. |

The completed focused audit tested all 287 mutants: 246 caught, 18 missed and
23 unviable. One extra survivor, `gamma.rs:102:30`, `+` to `*`, changes the
fallback argument of `ln_gamma_1p`; the added Gamma(3/2) unit check kills it.
The full-suite survivor replay failed its unmutated baseline on disk quota in
the lint regression test, so no full-suite mutation result is claimed.

The timeout mutation `gamma.rs:91`, `shift`, changes subtraction to division.
There is no unbounded loop: the float-to-`u32` conversion saturates at `u32::MAX`,
and `gamma_core` iterates over the finite range `1..n`. Tiny positive inputs can
therefore cause billions of multiplications. `recurrence_shift_boundaries`
checks the count directly without entering that loop. The inverse-beta loop
has its separate explicit limit of 300 iterations.

An existing production defect was observed at `gamma.rs:135-136`:
`gamma(-34.5_f32)` returns negative zero because `gamma_core(35.5_f32)`
overflows in the direct reflection denominator, although the negative gamma
value is representable. This tests-only row does not change that code.

Validation: default and no_std focused tests and clippy pass. Full gate attempts
passed every stage through XLL static checks but failed in the Wine harness:
`wineserver` cannot create its server directory below read-only `/run/user/1000`.
Cache, temporary and runtime environment overrides did not resolve this; no
`GATE GREEN` is claimed.
