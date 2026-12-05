Previously not caught: 35; killed: 23; equivalent: 12.

The locations below use the production line numbers from the work packet; production code is unchanged.
The regression tests are in `tests/mutants_4_incomplete_beta_erf_inv.rs` and the test module of
`src/incomplete_beta.rs`; earlier inverse regressions remain in `tests/mutants_1_erf_inv.rs`.

## Equivalent mutations

| Location | Mutation | Code fact establishing equivalence |
|---|---|---|
| `erf_inv.rs:108`, `newton_solve` | `>` → `>=` | A zero residual returns before the sign comparison, so equality cannot reach it. |
| `erf_inv.rs:153`, `solve_erfc` | `*` → `+` | Both `2+s+1` and `2*s+1` exceed the initial `s`; the first negative residual replaces the upper bracket by `s`. |
| `erf_inv.rs:153`, `solve_erfc` | `+` → `*` | Both `2*s*1` and `2*s+1` exceed the initial positive `s`; the first negative residual replaces the upper bracket by `s`. |
| `erf_inv.rs:190`, `erf_inv` | `||` → `&&` | The positive endpoint reaches `erfc_inv(0)` and the negative endpoint reflects to it, preserving the same infinite-inverse error. |
| `erf_inv.rs:190`, `erf_inv` | delete unary `-` | The omitted negative-endpoint check is recovered by reflection to the positive endpoint, returning the identical error. |
| `erf_inv.rs:196`, `erf_inv` | `<` → `<=` | Both signed zeros return before the sign branch. |
| `erf_inv.rs:247`, `erfc_inv` | `>` → `==` | The median already returned, and for `q>1` the subsequent `erf_inv(1-q)` uses the same reflection and exact complementary subtraction to reach the same solver. |
| `erf_inv.rs:247`, `erfc_inv` | `>` → `>=` | The only added case is the median, which already returned positive zero. |
| `erf_inv.rs:271`, `normal_quantile` | `||` → `&&` | Zero reaches `erfc_inv(0)` and one reaches `erf_inv(1)`, both returning the identical infinite-inverse error. |
| `polygamma.rs:94`, `digamma_core` | `<` → `<=` | The public caller rejects both signed zeros as poles before entering the core. |
| `polygamma.rs:157`, `trigamma_core` | `<` → `<=` | The public caller rejects both signed zeros as poles before entering the core. |
| `polygamma.rs:222`, `polygamma` | `<` → `<=` | The pole check returns before either signed zero reaches the domain comparison. |

The erfc bracket argument uses `q<1/2`, hence `s=sqrt(-ln(q))>sqrt(ln(2))`;
its first scaled residual is `erfcx(s)-q*exp(s*s)<0`, with a wide margin from zero.
After that first update, both the bracket and all following solver samples agree.

## Timeout audit

Neither summation `while` loop has an explicit iteration limit; integer overflow in a debug build
is not an iteration-limit contract. The finite eight-term asymptotic loops follow the shifts and
cannot stop a shift that does not terminate. The inverse Newton solver separately has 100 steps.

| Location | Historical TIMEOUT mutation | Iteration limit and termination consequence |
|---|---|---|
| `polygamma.rs:231`, `polygamma` | `+` → `*` | No cap: the initial zero step keeps `x*steps` at zero; tiny `x` can keep the mutated condition true through counter overflow. |
| `polygamma.rs:231`, `polygamma` | `+` → `-` | No cap: increasing steps decreases the left side, so a true condition does not approach the target. |
| `polygamma.rs:231`, `polygamma` | `<` → `>` | No cap: starting above the target makes every increment increase the already excessive left side. |
| `polygamma.rs:234`, `polygamma` | `+=` → `*=` | No cap: multiplying the initial zero counter leaves it zero forever when a shift is required. |
| `polygamma.rs:234`, `polygamma` | `+=` → `-=` | No cap: the first decrement underflows the counter, panicking in checked builds or wrapping in unchecked builds. |
| `polygamma.rs:290`, `zeta_sum` | `+` → `-` | No cap: the decreasing coordinate does not approach the upper threshold, and a NaN term does not satisfy either early-return condition. |
| `polygamma.rs:294`, `zeta_sum` | `||` → `&&` | No cap: overflowing sums and zero terms can no longer return separately, removing the only early exits for very large shifts. |
| `polygamma.rs:297`, `zeta_sum` | `+=` → `*=` | No cap: the counter stays zero, so ordinary finite nonzero terms keep the shift running indefinitely. |

## Existing behavior exposed

At `incomplete_beta.rs:189-193`, the positive degree `f64::from_bits(1)` is halved to zero.
At `t=sqrt(df)` the current branch reports `InvalidInput` for the internal beta argument `a`;
the inclusive-switch mutant reports `b` instead. The regression records this observable argument
identity. The distribution accepts positive degrees, so reporting an internal zero shape for a
valid degree is an existing underflow limitation; this tests-only row does not change it.

At `erf_inv.rs:338`, the logarithmic-quantile slope subtracts large nearly equal logarithms.
For `ln_p = f64::from_bits(14_105_064_158_347_380_729)`, the existing result differs from
`-sqrt(-2*ln_p)` by over seven trillion ulps, although the logarithmic Mills correction is
less than one root ulp at this magnitude. This is an existing accuracy defect; production
code is unchanged.

## Validation

The final focused cargo-mutants 27.1.0 run tested all 76 mutations generated at the historical
sites: **60 caught, 12 missed, 2 unviable, 2 timeouts** in 92 seconds. Every missed mutation is
in the equivalent table above; the two observed timeouts are the subtraction mutations at
lines 231 and 290. Restricting this result to the original list gives **23 caught, 12 equivalent**.

The focused run used the three requested source filters, a regex selecting the historical
lines, `-j 2 --jobserver-tasks 2 --timeout 5`, and cargo arguments `--lib`,
`--test=mutants_4_incomplete_beta_erf_inv`, `--test=mutants_1_erf_inv` applied to both build
and test phases with `-C`. All new tests passed in under 0.1 seconds per suite.
The complete unfiltered 683-mutation command was started twice but interrupted because
its default build phase rebuilt every integration test for each mutation; it did not finish.
No claim is made about completing that broader scan.

| Original non-equivalent sites | Regression coverage |
|---|---|
| `erf_inv.rs:325`, both arithmetic mutations | `logarithmic_bracket_rounding`, independent large-tail square-root bound |
| `incomplete_beta.rs:187` | `student_t_at_subnormal_switch`, exact internal argument identity |
| `incomplete_beta.rs:237,242,243,245`, including the signed-zero comparison | `ordinary_coordinates_and_swap_boundary`, `recover_intermediate_underflow` |
| `polygamma.rs:94,157`, equality mutations | `reflection_oracle_bits`, existing independently generated fixture values |
| `polygamma.rs:230,231` | `polygamma_at_exact_shift_boundary`, bounded integer power sum |
| `polygamma.rs:290` | `hurwitz_at_exact_shift_boundary`, bounded integer power sum |
| `polygamma.rs:336` | `zeta_at_negative_epsilon`, exact boundary ordering |
| `polygamma.rs:403` | `dilogarithm_is_increasing_above_minus_half`, mathematical monotonicity |

The gate runs with `XDG_CACHE_HOME`, `GOLANGCI_LINT_CACHE` and `XDG_RUNTIME_DIR` under
`target/`, because the default external cache and Wine runtime directory are read-only.
The full gate passed all stages through XLL cross-build and lint, then exited 1 at
`XLL: UDF harness under wine`: `wineserver` could not create its socket directory under
`/run/user/1000/wine` because that path is read-only. The installed Wine ignores the runtime
override; a direct harness retry has the same failure. The gate did **not** print `GATE GREEN`.
This tests-only row does not modify the gate or external runtime permissions.
