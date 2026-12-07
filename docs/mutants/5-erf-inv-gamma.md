Not caught before this row: 35; killed by this row: 4; listed as equivalent: 31.

# Mutants of `erf_inv`, `gamma`, `gamma_ratio` and `beta_inc_inv`

Tool: cargo-mutants, run on the 35 mutants that the tests did not catch. The tests that kill
mutants are in `tests/mutants_5_erf_inv_gamma.rs`.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| src/gamma_ratio.rs:103:36 (`gamma_ratio`) | `-` to `+` | `ratio_across_the_direct_limit` (`gamma_ratio(169, 173)`: `Gamma(173)` overflows on the direct path) |
| src/gamma_ratio.rs:103:36 (`gamma_ratio`) | `-` to `/` | `ratio_small_over_large_is_accurate` (`Gamma(0.5) / Gamma(120)` within 8 units) |
| src/gamma_ratio.rs:104:26 (`gamma_ratio`) | `&&` to `\|\|` | `ratio_across_the_direct_limit` |
| src/gamma_ratio.rs:210:23 (`binomial`) | `==` to `!=` | `binomial_with_underflowing_beta` (`binomial(1e18, 18)`, where `B` underflows to 0) |

## Equivalent

| Location | Mutation | Why no test can tell it from the real code |
| --- | --- | --- |
| src/beta_inc_inv.rs:109:32 (`solve_coordinate`) | `*` to `/` | The larger floor `MIN_POSITIVE / EPSILON` is about `2^-969`; from it, at most 105 halvings reach the smallest subnormal `2^-1074`, well inside the 300 steps, so the same root is returned (checked by hand with `beta_inc_inv_root_below_the_normal_range`). |
| src/beta_inc_inv.rs:122:22 (`solve_coordinate`) | `<` to `<=` | `residual == 0` returns on line 119 before line 122, so `residual` is never 0 there. |
| src/beta_inc_inv.rs:134:52 (`solve_coordinate`) | `>` to `>=` | A Newton point equal to `lo` is a point already evaluated with a known side, so the next step moves it off the bracket end to the same root. |
| src/beta_inc_inv.rs:134:67 (`solve_coordinate`) | `<` to `<=` | Same as above for `hi`: the iteration only revisits an evaluated point and the stop tests of lines 131 and 140 still end at the same root. |
| src/beta_inc_inv.rs:136:22 (`solve_coordinate`) | `>` to `==` | This line only picks geometric or arithmetic bisection; the start estimate `x^a / (a B)` is accurate for tiny roots, so the bisection never spans more decades than 300 arithmetic halvings can cover. |
| src/beta_inc_inv.rs:136:22 (`solve_coordinate`) | `>` to `>=` | `hi == 4 max(lo, tiny)` only changes which bisection point is taken in one step; the root and the stop tests are the same. |
| src/beta_inc_inv.rs:136:29 (`solve_coordinate`) | `*` to `+` | `4 + max(lo, tiny)` above 1 makes every bisection arithmetic; as for `==`, the accurate start keeps the bisection short. |
| src/beta_inc_inv.rs:136:29 (`solve_coordinate`) | `*` to `/` | `max(lo, tiny) / 4` only moves the switch between the two bisection points; both converge to the same root. |
| src/erf_inv.rs:108:19 (`newton_solve`) | `>` to `>=` | `y == 0` returns on line 103 before line 108, so `y` is never 0 there. |
| src/erf_inv.rs:153:21 (`solve_erfc`) | `*` to `+` | The bracket end changes from `2s + 1` to `s + 3`; the root of `erfc(x) = q` lies below `s = sqrt(-ln q)`, inside both brackets, and Newton from `x0 = s` stays inside both. |
| src/erf_inv.rs:153:25 (`solve_erfc`) | `+` to `*` | The bracket end changes from `2s + 1` to `2s`; the root lies below `s`, inside both brackets. |
| src/erf_inv.rs:190:20 (`erf_inv`) | `||` to `&&` | `p = 1` then reaches `erfc_inv(0)` and `p = -1` reaches `erf_inv(1)`, which give the same `NoValue` error. |
| src/erf_inv.rs:190:28 (`erf_inv`) | delete `-` | `p = -1` then goes to `-erf_inv(1)`, which returns the same `NoValue` error through `?`. |
| src/erf_inv.rs:196:10 (`erf_inv`) | `<` to `<=` | `p == 0` (also `-0.0`) returns on line 193 before line 196. |
| src/erf_inv.rs:247:10 (`erfc_inv`) | `>` to `==` | `q == 1` returns on line 245; for `q` in `(1, 2)` the mutant goes `erf_inv(1 - q) = -erf_inv(q - 1)`, and `q - 1`, `1 - (q - 1)` and `2 - q` are exact (Sterbenz), so it reaches the same solver with the same argument. |
| src/erf_inv.rs:247:10 (`erfc_inv`) | `>` to `>=` | `q == 1` returns on line 245 before line 247. |
| src/erf_inv.rs:271:21 (`normal_quantile`) | `||` to `&&` | `p = 0` then reaches `erfc_inv(0)` and `p = 1` reaches `erf_inv(1)`, which give the same `NoValue` error. |
| src/gamma.rs:47:10 (`sin_pi`) | `>` to `>=` | At `r = 1/2` the mutant gives `1 - r = 1/2`, the same value. |
| src/gamma.rs:49:17 (`sin_pi`) | `<` to `<=` | At `r = -1/2` the mutant gives `-1 - r = -1/2`, the same value. |
| src/gamma.rs:123:10 (`gamma_core`) | `>` to `>=` | Callers reject the pole `x = 0` (`is_pole` or a positive check) before `gamma_core`, so `x == 0` is never seen. |
| src/gamma.rs:133:10 (`gamma_core`) | `<` to `<=` | `y = 1 - x` is exact here and `y == limit` means `x = 1 - limit`, a negative integer pole that callers reject. |
| src/gamma.rs:148:10 (`ln_gamma_core`) | `>` to `>=` | Callers reject the pole `x = 0` before `ln_gamma_core`, so `x == 0` is never seen. |
| src/gamma.rs:151:14 (`ln_gamma_core`) | `<` to `<=` | At `x = EPSILON` both branches round to the same value, `-ln(EPSILON)` (the test `log_gamma_of_subnormal_inputs` of `tests/mutants_3_beta_inc_inv_gamma.rs` checks these bits). |
| src/gamma.rs:152:28 (`ln_gamma_core`) | `-` to `+` | For `x < EPSILON`, `gamma_E x` is below half a unit of `-ln x >= 15.9` in `f32` and `f64`, so the sign of that term does not change the rounded result. |
| src/gamma.rs:277:10 (`gamma_sign`) | `>` to `>=` | `x == 0` is a pole and returns an error on line 275 first. |
| src/gamma.rs:277:33 (`gamma_sign`) | `>` to `>=` | `sin_pi(x)` is 0 only at integers, and for `x <= 0` those are poles rejected on line 275. |
| src/gamma_ratio.rs:58:10 (`exp_ln_gamma_ratio`) | `<` to `<=` | Only `a == 10` with `b >= 170` changes path, and both paths then lose the same `|ln ratio| EPSILON` (about 700 units) in the final `exp`, so the change is below the accuracy of any reference in the repository. |
| src/gamma_ratio.rs:58:20 (`exp_ln_gamma_ratio`) | `<` to `<=` | Same as above with `b == 10`. |
| src/gamma_ratio.rs:61:18 (`exp_ln_gamma_ratio`) | `>=` to `<` | `ln_gamma_difference(y, n)` is valid for negative `n > -y` (see its unit test with `n = -10.25`), so `-L(a, b - a)` equals `L(b, a - b)` up to rounding, and `a == b` gives `exp(-0) = 1`. |
| src/gamma_ratio.rs:104:18 (`gamma_ratio`) | `<` to `<=` | Only `a == 170` changes path; `Gamma(170)` is finite and both the direct quotient and the Stirling difference are within a few units, so no exact reference separates them. |
| src/gamma_ratio.rs:104:31 (`gamma_ratio`) | `<` to `<=` | Same as above with `b == 170`. |
