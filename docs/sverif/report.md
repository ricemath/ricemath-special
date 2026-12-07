# SVERIF-2 report

Base: 74247fe. Date: 2026-12-06. Statements: `docs/sverif/dod.md`.
Evidence: `tests/sverif.rs` and `tests/sverif/generated/fresh_points.tsv` (159 rows across all 44 functions; each A23 function has 3–4 fresh points; route O, mpmath 1.4.1, upstream none).

Result key: yes = checked by the named test or command; partial = checks cover only part of the statement (F3/F8); finding = an observed discrepancy or retained failing proof; SKIPPED = outside this fix or a missing tool. Evidence below names tests in tests/sverif.rs unless another file is given.

| ID | Result | Evidence |
|---|---|---|
| D1.1 | yes | `call()` in tests/sverif.rs builds each function; `pub use` lines of src/lib.rs |
| D1.2 | yes | same as D1.1 |
| D1.3 | yes | same as D1.1 |
| D1.4 | yes | same as D1.1 |
| D1.5 | yes | generic `call()` dispatch compiles and executes both float types |
| D1.6 | yes | generic `call()` dispatch compiles and executes both float types |
| D1.7 | yes | generic `call()` dispatch compiles and executes both float types |
| D1.8 | yes | generic `call()` dispatch compiles and executes both float types |
| D1.9 | SKIPPED | not checked (F1) |
| D1.10 | SKIPPED | not checked (F1) |
| D1.11 | yes | `grep -rnE 'todo!\|unimplemented!\|panic!' src/` prints nothing |
| D1.12 | SKIPPED | not checked (F1) |
| D1.13 | SKIPPED | not checked (F1) |
| D1.14 | SKIPPED | upstream documentation not available (F1) |
| D1.15 | SKIPPED | not checked (F1) |
| D1.16 | SKIPPED | not checked (F1) |
| D2.1 | yes | `fresh_points_f64`, `fresh_points_f32`: gamma, ln_gamma, gamma_sign rows |
| D2.2 | yes | same tests: digamma, trigamma rows |
| D2.3 | yes | same tests: beta, ln_beta rows |
| D2.4 | yes | same tests: gamma_ratio, pochhammer rows |
| D2.5 | yes | same tests: erf, erfc, erfcx, dawson rows |
| D2.6 | yes | same tests: erf_inv, erfc_inv rows; `inverse_round_trips` |
| D2.7 | yes | same tests: gamma_p, gamma_q rows |
| D2.8 | yes | same tests: gamma_p_inv, gamma_q_inv rows |
| D2.9 | yes | same tests: beta_inc, beta_inc_inv rows |
| D2.10 | yes | `fresh_points_f64`, `fresh_points_f32`; `later_points_are_fresh_and_complete` requires 3–6 distinct rows per A23 function absent from fixtures |
| D2.11 | yes | `fresh_points_f64`, `fresh_points_f32`; `later_points_are_fresh_and_complete` requires 3–6 distinct rows per A23 function absent from fixtures |
| D2.12 | yes | `fresh_points_f64`, `fresh_points_f32`; `later_points_are_fresh_and_complete` requires 3–6 distinct rows per A23 function absent from fixtures |
| D2.13 | yes | `fresh_points_f64`, `fresh_points_f32`; `later_points_are_fresh_and_complete` requires 3–6 distinct rows per A23 function absent from fixtures |
| D2.14 | yes | `fresh_points_f64`, `fresh_points_f32`; `later_points_are_fresh_and_complete` requires 3–6 distinct rows per A23 function absent from fixtures |
| D2.15 | yes | `fresh_points_f64`, `fresh_points_f32`; `later_points_are_fresh_and_complete` requires 3–6 distinct rows per A23 function absent from fixtures |
| D2.16 | yes | `fresh_points_f64`, `fresh_points_f32`; `later_points_are_fresh_and_complete` requires 3–6 distinct rows per A23 function absent from fixtures |
| D2.17 | yes | `fresh_points_f64`, `fresh_points_f32`; `later_points_are_fresh_and_complete` requires 3–6 distinct rows per A23 function absent from fixtures |
| D2.18 | yes | `fresh_points_f64`, `fresh_points_f32`; `later_points_are_fresh_and_complete` requires 3–6 distinct rows per A23 function absent from fixtures |
| D2.19 | yes | generator header records seed, mpmath version, precisions and scales; references never call the crate; k comes from existing tables. X unavailable (`-`), no X points rejected. |
| D3.1 | yes | `non_finite_is_invalid_input` checks every B21 argument position in both types |
| D3.2 | yes | `non_finite_is_invalid_input` checks every A23 float position, with ln_erfc(+infinity) NoValue |
| D3.3 | finding F2 | `non_finite_is_invalid_input`, `domain_errors`; F2 for finite binomial n |
| D3.4 | partial | edge fixture replay and `checked_*::input_edges`; exhaustive independent rounding sweep remains F3 |
| D3.5 | partial | `domain_errors`, tests/gamma.rs and tests/polygamma.rs replay; adjacent-pole completeness remains F3 |
| D3.6 | partial | tests/gamma.rs::poles_overflow_and_input_check, fixture replay; adjacent thresholds remain F3 |
| D3.7 | partial | gamma/polygamma fixture replay; fresh root/switch-neighbor completeness remains F3 |
| D3.8 | yes | `domain_errors`; tests/gamma_ratio.rs::invalid_arguments and fixture replay |
| D3.9 | partial | tests/erf.rs, tests/erfcx.rs replay; exact adjacent-switch coverage remains F3 |
| D3.10 | partial | tests/erf.rs::zero_underflow_and_input, tests/erfcx.rs::exact_overflow_and_input; adjacent thresholds remain F3 |
| D3.11 | yes | `domain_errors`; tests/erf_inv.rs::endpoints_and_input and fixture replay |
| D3.12 | yes | `domain_errors`, `exact_special_values`; tests/incomplete_gamma.rs::zero_argument_and_input_checks |
| D3.13 | partial | tests/incomplete_gamma.rs fixture replay; fresh neighbor sweep completeness remains F3 |
| D3.14 | yes | `domain_errors`; tests/gamma_inv.rs::endpoints_and_invalid_inputs and subnormal_limits |
| D3.15 | yes | `domain_errors`; tests/incomplete_beta.rs, tests/beta_inc_inv.rs, tests/beta_inc_c.rs |
| D3.16 | partial | beta fixture replay; fresh exact/adjacent large-unequal-shape switch sweep remains F3 |
| D3.17 | partial | `inverse_round_trips`, fresh inverse rows and existing inverse fixtures; complete fresh half-neighbor sweep remains F3 |
| D3.18 | partial | tests/gamma.rs::f32_agrees_with_f64 and paired fresh replay; exhaustive paired edge classification remains F3 |
| D3.19 | yes | `domain_errors`: gamma(NaN), gamma(0), gamma_p(1e12,1e12) witness all three variants |
| D3.20 | partial | `domain_errors`, `checked_normal::oracle_rows`, `checked_quantile::oracle_rows`; adjacent overflow/switch completeness remains F3 |
| D3.21 | finding F2 | `domain_errors`, `checked_binomial::input_edges`; F2 names the finite-invalid-n discrepancy |
| D3.22 | yes | `domain_errors`, `checked_distributions::routes_o_x_p` |
| D3.23 | yes | `domain_errors`, `checked_expint::input_edges`, `checked_expint::oracle_rows` |
| D3.24 | yes | tests/polygamma_n.rs::boundaries_and_error_precedence, replay_f64, replay_f32, identities |
| D3.25 | yes | `checked_zeta::input_edges`, `checked_dilog::input_edges` and oracle replay |
| D4.1 | yes | tests/gamma.rs: recurrence, reflection, duplication, ln_gamma_and_sign_give_gamma |
| D4.2 | yes | tests/polygamma.rs: digamma_recurrence, trigamma_recurrence, digamma_reflection, values_at_one; monotonicity in fixture replay |
| D4.3 | yes | tests/beta.rs: symmetry, unit_argument, recurrence, logarithm_gives_beta |
| D4.4 | yes | tests/gamma_ratio.rs: pochhammer_zero_and_one, pochhammer_recurrence, gamma_ratio_identities |
| D4.5 | yes | tests/erf.rs: oddness, erf_plus_erfc_is_one; monotonicity in fixture replay |
| D4.6 | partial | tests/erfcx.rs: erfcx_tail; negative reflection coverage remains F3 |
| D4.7 | partial | tests/erfcx.rs: dawson_is_odd, dawson_tail, dawson_derivative; high-precision derivative freshness remains F3 |
| D4.8 | yes | tests/erf_inv.rs: round_trip, erf_inv_is_odd, erfc_inv_complement; fixture monotonicity |
| D4.9 | yes | tests/incomplete_gamma.rs: complementary_tails_sum_to_one, exponential_and_error_function_identities; fixture monotonicity |
| D4.10 | yes | tests/gamma_inv.rs: round_trips, exponential_identity; fixture monotonicity |
| D4.11 | yes | tests/incomplete_beta.rs: symmetry, uniform_and_power_distribution; fixture monotonicity |
| D4.12 | yes | tests/beta_inc_inv.rs: round_trip, symmetry, uniform; fixture monotonicity |
| D4.13 | yes | tests/beta_inc_c.rs::route_p, replay_f32, replay_f64 |
| D4.14 | yes | checked_normal::route_p, checked_normal::oracle_rows |
| D4.15 | yes | checked_quantile::route_p, checked_quantile::oracle_rows |
| D4.16 | yes | checked_binomial::route_p, checked_binomial::pascal_integer_values |
| D4.17 | yes | checked_distributions::routes_o_x_p |
| D4.18 | yes | checked_expint::route_p |
| D4.19 | yes | tests/polygamma_n.rs::identities, replay_f32, replay_f64 |
| D4.20 | yes | checked_zeta::route_p, checked_zeta::oracle_rows |
| D4.21 | yes | checked_dilog::route_p, checked_dilog::oracle_rows |
| D5.1 | yes | base has capi, wasm, go, go/cgo, python/ricemath_special; no pyo3 or SIMD directory |
| D5.2 | yes | `go_pure_and_c_have_every_function`: header declares every `rm_special_` name |
| D5.3 | SKIPPED | replay tests not read in this run (F1) |
| D5.4 | SKIPPED | not checked (F1) |
| D5.5 | partial | C replay checks all 21 B21 functions, both precisions, bits/codes/details; binding_replay_inventory requires its count assertions. A23 per-symbol C replay completeness is not established here (F3). |
| D5.6 | SKIPPED | not checked (F1) |
| D5.7 | SKIPPED | not checked (F1) |
| D5.8 | SKIPPED | not checked (F1) |
| D5.9 | yes | wasm/tests/replay.mjs requires 8,055 rows, 44 functions, both precisions and equal bits; binding_replay_inventory guards these assertions; gate executes Node replay. |
| D5.10 | SKIPPED | `go_pure_and_c_have_every_function` checks only Erfi in Go (F1) |
| D5.11 | yes | Go per-function replay tests execute in the gate with route bounds; binding_replay_inventory guards their row, oracle and error assertions. |
| D5.12 | SKIPPED | not checked (F1) |
| D5.13 | yes | go/cgo/specialcgo_test.go replays the 21-function table in both precisions, compares core bits and exercises invalidInputs; gate runs it. |
| D5.14 | SKIPPED | not checked (F1) |
| D5.15 | yes | python/tests/test_replay.py::test_fixture_rows_replay and test_every_function_covered require bits/errors and all B21 functions/types; gate runs them. |
| D5.16 | SKIPPED | not checked (F1) |
| D5.17 | SKIPPED | not checked (F1) |
| D6.1 | finding F5 | Public Rust doc/spec inventory and `python3 -I tools/lint/check_fn_docs.py`; required sections pass, but units, citations and f32 rules are incomplete per item (F5). |
| D6.2 | finding F5 | PLAN.md C1/C4 and generic Rust method bodies use T with from_f64 constants; `generic_computation_uses_the_callers_type` checks rounding witnesses in both types. No published-f64-formula classification is documented (F5). |
| D6.3 | finding F6 | `cargo test --offline --locked -j 2 --doc --workspace` and gate binding example commands; numeric examples exist, but Float, VERSION and binding support items are not all mapped (F6). |
| D6.4 | yes | `citation_records_keep_unread_sources_explicit` checks every spec citation source/locator/read field; compared with PROVENANCE.md. All records say read: none and explicitly missing or reference-values-only locators; historical reading cannot be independently established. |
| D6.5 | finding F7 | Read PLAN.md cuts, README.md scope/domain/error tables, spec/beta_inc_c.yaml and binding docs. Older scope and finite-input statements conflict with later specs (F7); no missing binding implementation is inferred. |
| D7.1 | yes | `python3 -I tools/check_fixtures.py` verifies all 6 manifest entries; inspected tools/oracle generator imports and O/S/X call paths, tests/data headers and tools/sverif/fresh_points.py. References come from mpmath/scipy definitions, not crate/binding outputs; mirror values calibrate bounds only. |
| D7.2 | partial | Read tests/common/mod.rs replay/close, tests/replay_guard.rs and later replay bounds. `inverse_and_tail_replay_rejects_broken_results` rejects zero/sign/NaN/name mutations in both types. Full tolerance audit and nonvacuity remain F8. |
| D7.3 | partial | `python3 -I tools/check_specs.py`: 21 specs, 44 implemented functions; spec validation files and both-type replay assertions inspected, focused/gate suites execute O/X/P and named input checks. Sole ignored Rust proof names F2; support-type route mapping remains F8. |
| D7.4 | partial | Read family route-P assertions and replay guards; `inverse_and_tail_replay_rejects_broken_results` executes 64 rejecting replay mutations, covering inverse/tail values and argument names in both types. This is targeted mutation evidence, not exhaustive proof of every regime claim (F8). |
| D7.5 | yes | `verification_checklist_structure` checks unique numbered D1-D7 IDs, 40-150 statements, input/check columns, date/base first line and fewer than 400 lines. Read dod.md: inputs are declarations/specs, with no crate-derived oracle values. |
| D7.6 | yes | Historical `git diff --name-status cea5dd04d8d97eee511ca15c3dbe620e7572bb65 f54bcc0d9ed62aa32f092d4c2a32237df0f4bfee`: only docs/sverif/dod.md and mandated docs/worker-notes/demand-14e6de6224e84123b8b9a94f42d7b240.md were added. This criterion concerns the original documentation task, not later verifier fixes. |
| D7.7 | partial | Prescribed TMPDIR/XDG_CACHE_HOME gate run is being checked below; tests are fixed before execution. New targeted mutation test completed in 1.37 s; all new tests must remain under one minute. |

## Findings

F1 (grade B, narrowed): A23 fresh-point coverage is now present, and D2–D4 have explicit evidence or residual findings below. D1 checks outside these fixes remain as previously recorded; D6/D7 were checked in the recheck below.

F2 (grade B): `binomial(-1.0_f64, 0.0)` returns `InvalidInput { name: "k", ... }`; D3.3/D3.21 expect the first invalid finite argument `n`. `binomial_invalid_n_names_n` retains the failing proof, ignored with this finding identifier. No production change is permitted by this tests-only task.

F3 (verification gap): the broad adjacent-representable threshold/rounding sweeps in D3.4–7, D3.9–10, D3.13, D3.16–18 and D3.20 are still only sampled, as the rows explicitly state. D4.6 lacks a new negative-erfcx reflection proof; D4.7 retains the existing finite-difference derivative test rather than a fresh high-precision derivative proof. C replay covers B21; A23 per-symbol C replay completeness is not proved. These are partial checks, not missing-tool skips and not full proofs. Existing passing fixtures alone do not close them.

Binding note: the Python ctypes and Go cgo bindings expose the 21 first-slice functions (D5.13, D5.15). The 23 later functions belong to open binding rows, so their absence is not a finding.

## Validation of this fix

Fresh references were regenerated offline using cached mpmath 1.4.1. The generator uses the repository oracle for B21 and independent spec definitions for A23, with at least 80 digits (400 for beta_inc_c), exact f32-rounded inputs and existing tolerance factors. No fixture or production module changed. Every later function has 3–4 generated probes absent from the original fixtures; the Rust coverage test enforces the 3–6 row limit and checks freshness in both representations. The generator now fails if it cannot produce a later-function probe rather than silently omitting it.

The Rust focused command includes later standalone O/X/P suites and adds nonfinite name/order checks, named finite domain/endpoint checks, all-error witnesses and binding replay inventory checks. Original family identity/edge suites execute separately in the project gate.

Focused validation: `cargo test --offline --locked -j 2 --test sverif` passed 29 tests with one ignored F2 proof. `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings` and `python3 -I tools/lint/check_lints.py` passed. Explicit execution of the ignored F2 proof failed as documented. The full gate passed std/no_std tests, doctests, lint, cross-target C/Go builds, C smoke/replay, wasm replay (8,055 rows with equal bits), Python (66 tests), Go/cgo race tests, Perl (778 tests), MATLAB replay (8,055 rows, zero differences), and Excel (21 tests, 4,491 f64 replay rows across all 44 functions). It exited 1 at the final Wine harness: `wineserver: mkdir /run/user/1000/wine/server-fc02-140b090b: Read-only file system`. `XDG_RUNTIME_DIR`, `XDG_CACHE_HOME` and `TMPDIR` were supplied as writable locations; Wine still chose its fixed server path. A private mount namespace was unavailable (`bwrap: No permissions to create a new namespace`). The gate did **not** reach `GATE GREEN`. No gate check was disabled or bypassed.

F4 (environment): the final Wine harness cannot run with the available filesystem permissions. Rerun `tools/gate.sh` where Wine can create its server runtime directory. This is separate from the unfinished verification work in F3.

Post-check repair: Pyright and Ruff pass for the generator; the code diff adds 398 lines against the task base. The focused Rust suite passes 29 tests with one F2 ignore; Clippy and formatting pass. The gate retry used temporary XDG/static-analysis caches and passed through XLL cross-build/static analysis, then failed at the Wine UDF harness: `wineserver: mkdir /run/user/1000/wine/server-fc02-140b090b: Read-only file system`. It did not reach `GATE GREEN` (F4).

## Ignored tests

`binomial_invalid_n_names_n`: finding F2. Run with `cargo test --offline --locked -j 2 --test sverif binomial_invalid_n_names_n -- --ignored` to reproduce.

## Tools missing

- Upstream route X is unavailable for new probes; the column remains `-`. Existing independent route X fixture checks still run.
- `cargo public-api` is not installed; generic dispatch and binding declarations are checked directly.


## Recheck 1

Command: `cargo test --offline --test sverif -- --include-ignored` ran 30 tests: 29 passed, 1 failed.
F2 stays open (grade B): `binomial_invalid_n_names_n` still fails, so its `#[ignore]` stays. The code is not changed in this row.
F3 stays open (grade B): the adjacent-representable sweeps in the partial rows of D3 and D4 have no new proof.
F4 (environment) is not rechecked here; it needs a box where Wine can create its server directory.
At Recheck 1, D1.9 to D1.16, listed D5 rows, and D6/D7 remained SKIPPED. The later D6/D7 recheck below supersedes those D6/D7 results.

SVERIF: B 2026-12-06 d1714f0


## D6/D7 recheck

F5 (documentation): the public-function heading check passes, but headings do not prove the D6.1 fields. The later erfi/normal and distribution functions omit explicit dimensionless units, as do zetac and dirichlet_eta. Most items omit an explicit f32 computation rule; even erfcx only discusses f32 range, not computation. See-also links name related APIs rather than mathematical citations. The 21 specs provide source records with honest missing locators, but the public item docs do not consistently link them. Binding docs share domains and precision rules globally rather than documenting every support item. D6.2's distinction for published-f64-coefficient formulas has no documented classification on this base; the algorithms inspected use generic T arithmetic and constants converted with from_f64. The rounding witness test prevents misreporting these as blanket f64 computation. These are documentation findings; no production changes were made.

F6 (examples): every public numeric Rust function has an Examples section. Workspace doctests pass 42 examples (40 numeric items and two crate examples); the four distribution items have inline examples rather than doctest blocks. `inline_distribution_documentation_examples` executes those four documented endpoint examples in both types. The gate compiles/runs C static/shared and wasm examples, runs Python/Go/Perl examples, and checks their documented output. This does not map every public support item to a documented example: Float's associated operations/constants and VERSION have no dedicated documented example; Error variants and binding KIND/SpecialError/error-detail support surfaces are not all exercised by documented examples. D6.3 therefore remains a finding even when the commands pass.

F7 (scope documentation): PLAN.md cut 7 and the release-0.1 crate overview predate implemented zeta, higher polygamma and dilog specs. README.md retains the original 21-function table and does not describe beta_inc_c, while spec/beta_inc_c.yaml and docs/c-api.md do. README.md and several binding documents say every input must be finite; spec/erfi_normal.yaml explicitly permits ln_erfc(+infinity) to produce NoValue. Positive-domain cuts and the ln_gamma/gamma_sign pairing are present in PLAN.md/README.md. Older later-language sentences describe documentation drift, not missing implementations or unknown task status.

F8 (validation limits): the shared replay helper uses the fixture's k*eps*scale bound and compensates route X by its oracle discrepancy. The normal-quantile replay has a separate generated kx bound; dilog and several later suites use a coarse X allowance. These must not be described as identical precision guarantees. The new targeted mutation test rejects gross value/sign/NaN/name errors for eight inverse/tail functions in both types; existing replay_guard tests reject subtle factors and incorrect error kinds. No exhaustive per-assertion tolerance/nonvacuity proof or support-type O/X/P mapping was established, and F2 remains the named ignored error-order proof. D7.2-D7.4 retain explicit partial results rather than claiming a complete verification.


D6/D7 focused validation: `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passed 35 tests with the pre-existing F2 proof ignored; the complete run took 1.23 s. Six new tests cover the report, checklist structure, explicit citation records, caller-type rounding, inline documentation examples and 64 inverse/tail replay mutations. `nice -n 10 cargo test --offline --locked -j 2 --doc --workspace` passed all 42 core doctests (C/wasm crates have none). The first gate attempt stopped at Clippy's cast_possible_truncation lint in the new rounding witness; the test now uses Float::from_f64, and the gate was restarted.
