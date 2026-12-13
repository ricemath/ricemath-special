Previously not caught: 6; verified killed by this row: 0; equivalent: 4.

Two gamma-ratio kills remain pending verification: the focused mutation run timed
out during compilation (90 seconds per build), before either test could run.
The real-code tests pass with and without the default features.

The two gamma-ratio mutations are targeted independently in the `#[cfg(test)]`
module of `src/gamma_ratio.rs`: `numerator_at_stirling_threshold` and
`denominator_at_stirling_threshold`. Each uses the exact recurrence
Gamma(x + 1) / Gamma(x) = x at the Stirling threshold, with a relative error
bound of one machine epsilon; the reciprocal checks the other argument.
These are private-helper tests because the public function normally uses direct
gamma division for these small arguments. The previous combined test allowed
one unchanged operand direction to satisfy the assertion for both directions.

## Pending mutation checks

| Location | Mutation | Check |
|---|---|---|
| `src/gamma_ratio.rs:58:10`, `exp_ln_gamma_ratio` | numerator `<` to `<=` | `numerator_at_stirling_threshold` independently checks the exact reciprocal recurrence; mutant execution is pending because its build timed out. |
| `src/gamma_ratio.rs:58:20`, `exp_ln_gamma_ratio` | denominator `<` to `<=` | `denominator_at_stirling_threshold` independently checks the exact recurrence; mutant execution is pending because its build timed out. |

## Equivalent comparison mutations

Locations below refer to the production lines, which this row leaves unchanged.

| Location | Mutation | Reason |
|---|---|---|
| `src/incomplete_gamma.rs:169`, `gamma_pq` | `copysign(x) < 0` to `<= 0` | The receiver is exactly one, so copying any sign produces exactly +1 or -1 and never the equality case zero. |
| `src/polygamma.rs:94`, `digamma_core` | `x < 0` to `x <= 0` | The public entry rejects both signed zeros with `is_pole` before calling this private helper, and reflection recurses only with `1 - x > 0`. |
| `src/polygamma.rs:157`, `trigamma_core` | `x < 0` to `x <= 0` | The public entry rejects both signed zeros with `is_pole` before calling this private helper, and reflection recurses only with `1 - x > 0`. |
| `src/polygamma.rs:222`, `polygamma` | `x < 0` to `x <= 0` | Orders zero and one delegate to pole-checking entries, while higher supported orders reject both signed zeros as poles before this comparison. |

`tests/mutants_13_polygamma_gamma_ratio.rs` checks the public signed-zero
contracts in both precisions, including the exact bits of the gamma-tail
endpoints and the distinction between pole errors and invalid-input errors.
These tests document the boundaries; they cannot kill equivalent mutations.

## Timeout audit

An arithmetic overflow of a step counter is not an explicit iteration limit.
Debug overflow checks may panic eventually, but release wrapping is not a
bounded convergence policy.

| Location | Mutation | Iteration limit and termination |
|---|---|---|
| `src/polygamma.rs:231`, `polygamma` | shift-condition `+` to `-` | No explicit iteration limit exists; subtracting an increasing step count from a small positive input keeps it below the target. |
| `src/polygamma.rs:234`, `polygamma` | `steps += 1` to `steps *= 1` | No explicit iteration limit exists; the counter stays zero and an input below the target loops forever. |
| `src/polygamma.rs:234`, `polygamma` | `steps += 1` to `steps -= 1` | No explicit iteration limit exists; debug builds panic on the first unsigned underflow, while release builds wrap the counter. |
| `src/polygamma.rs:290`, `zeta_sum` | shift-condition `+` to `-` | No explicit iteration limit exists; the unchanged body may return on overflow or an underflowed term, but neither is a counter limit. |
| `src/polygamma.rs:294`, `zeta_sum` | `||` to `&&` | No explicit iteration limit exists; requiring both a nonfinite sum and a zero term removes the individual early exits for overflow and tail exhaustion. |
| `src/polygamma.rs:297`, `zeta_sum` | `n += 1` to `n *= 1` | No explicit iteration limit exists; the counter stays zero and a finite positive unchanged term can be added indefinitely. |

The real polygamma shift is bounded by its mathematical domain (`x > 0`,
`n <= 64`, target at most 74), but its loop has no independent iteration cap.
The real zeta shift accepts arbitrary finite exponents, so there is no small
uniform bound on its step count; the floating-point early exits are not a
substitute for an explicit iteration cap. Production changes are outside this
row's scope.

## Validation status

Cargo-mutants 27.1.0 enumerated 623 mutants in the requested three files.
The initial broad run was interrupted because the observed rate could not finish
within the session limit; it recorded 29 outcomes (2 caught, 27 unviable), not a
complete MISSED/TIMEOUT inventory. Temporary-space exhaustion also affected the
first gate run. A retry used temporary storage under `target/` and passed the
prerequisite checks and workspace Clippy. The requested full mutation inventory
must be supplied by a longer run before this report can claim completeness.

The gate subsequently passed the default-feature Rust suite and validation
report replay; it was stopped during no_std compilation before handoff, so
`GATE GREEN` has not been observed. Focused no_std helper tests passed separately.
