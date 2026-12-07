Mutants not caught before this row: 2. Killed by this row: 2. Listed as equivalent: 0.

# Mutants of `src/beta.rs` and `src/beta_inc_inv.rs` (row SPECIAL-MUTANTS-7-BETA-BETA-INC-INV)

The tests are in `tests/mutants_7_beta_beta_inc_inv.rs`.

| Location | Mutation | Killed by | Reason it is visible |
|---|---|---|---|
| `src/beta.rs` `ln_beta_core` (`c < gamma_limit - 2`) | `<` to `<=` | `ln_beta_at_exact_product_limit_avoids_gamma_overflow` | With a subnormal `a` and `b = 170` (f64) or `34` (f32), `a + b` rounds to exactly the limit, and the product form overflows in `gamma_core(a)`, so the mutant returns `NoValue` where the real code returns `-ln a`. |
| `src/beta_inc_inv.rs` `solve_coordinate` (`tiny = MIN_POSITIVE * EPSILON`) | `*` to `/` | `beta_inc_inv_root_below_min_positive_over_epsilon` | With `b = 1`, `I_x(a, 1) = x^a` has the exact root `2^-976` (f64) or `2^-128` (f32), below `MIN_POSITIVE / EPSILON`; the mutant starts and bisects from that larger floor and ends 109 or more ulps from the root (f64), where the real code is within 16. |

## Equivalent mutants

None.

## Notes

- At `c == 170` with integer `a` from 2 to 9, the product form of the mutant is as accurate as or more accurate than the
  `ln_gamma_difference` form of the real code against the exact `B(a, b) = 1 / ((c - 1) C(c - 2, a - 1))`
  (for example `beta(7, 163)`: 40 ulps for the real code, 11 ulps for the mutant). The result is still within the fixture
  bound; this row does not change the method.
- `beta_inc_inv(a, 1, p)` for roots near `2^-972` in f64 is about 450 ulps from the exact root in both the real code
  and the mutant (a measured fact, not a mutant effect).
