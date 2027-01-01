# SVERIF-2 report

Base: 74247fe. Date: 2026-12-06. Statements: `docs/sverif/dod.md`.
Evidence: `tests/sverif.rs` and `tests/sverif/generated/fresh_points.tsv` (159 rows across all 44 functions; each A23 function has 3–4 fresh points; route O, mpmath 1.4.1, upstream none).

Result key: yes = checked by the named test or command; partial = checks cover only part of the statement (F3/F8); finding = an observed discrepancy or retained failing proof; SKIPPED = outside this fix or a missing tool (D1/D5 require a missing-tool reason). Evidence below names tests in tests/sverif.rs unless another file is given.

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
| D1.9 | yes | `shared_api_and_version`; external rustc probes accept f32/f64 Result and core::error::Error, reject Local: Float (private Sealed), i32 input, and exhaustive Error match. |
| D1.10 | yes | `shared_api_and_version`; independent mpmath 100-digit command re-evaluated all 59 constants from the oracle definitions and checked strict nearest-f64 midpoints; Float::from_f64 native conversion inspected. See R2 recheck. |
| D1.11 | yes | `python3 -I tools/check_specs.py`; source search finds no todo!/unimplemented!/panic! in src; legitimate NoValue checks remain covered by domain_errors. |
| D1.12 | yes | PLAN.md scope cuts 1/7 compared with src/lib.rs exports and all spec function lists: Bessel, Airy, elliptic, general polylog, hypergeometric and complex arguments stay excluded; dilog is order two only. |
| D1.13 | yes | Scope reconciliation table in R2 recheck explicitly distinguishes the later polygamma/zeta/expint specs from older PLAN.md exclusions. |
| D1.14 | finding F9 | Recheck 3: the pinned mpmath 1.3.0, scipy 1.16.3 and numpy 2.3.5 packages now import offline (`python3 -I`), so the inventories are available: scipy.special exports 363 public callables and mpmath 367. The classification of each as scoped, excluded with a PLAN reason, or neither is not done yet (F9); no exhaustive upstream claim. |
| D1.15 | yes | Named, non-exhaustive reference-to-local mapping table in R2 recheck; general polylog beyond order two explicitly excluded. |
| D1.16 | yes | Gate runs locked offline std, host no_std and thumb no_std builds; Cargo.toml dependency section has libm only; src/lib.rs forbids unsafe; src/float.rs routes transcendentals to libm; allocation/source inspection found no core allocation path. |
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
| D3.4 | partial | edge fixture replay and `checked_*::input_edges`; exhaustive independent rounding sweep remains F3 Fresh adjacent-representable rows (next f32 below and above poles, roots and switch values, made by `tools/sverif/fresh_points.py`, checked by `adjacent_sweeps_are_fresh` and `fresh_points_f64`/`fresh_points_f32`) were added; an exhaustive proof is not claimed. |
| D3.5 | partial | `domain_errors`, tests/gamma.rs and tests/polygamma.rs replay; adjacent-pole completeness remains F3 Fresh adjacent-representable rows (next f32 below and above poles, roots and switch values, made by `tools/sverif/fresh_points.py`, checked by `adjacent_sweeps_are_fresh` and `fresh_points_f64`/`fresh_points_f32`) were added; an exhaustive proof is not claimed. |
| D3.6 | partial | tests/gamma.rs::poles_overflow_and_input_check, fixture replay; adjacent thresholds remain F3 Fresh adjacent-representable rows (next f32 below and above poles, roots and switch values, made by `tools/sverif/fresh_points.py`, checked by `adjacent_sweeps_are_fresh` and `fresh_points_f64`/`fresh_points_f32`) were added; an exhaustive proof is not claimed. |
| D3.7 | partial | gamma/polygamma fixture replay; fresh root/switch-neighbor completeness remains F3 Fresh adjacent-representable rows (next f32 below and above poles, roots and switch values, made by `tools/sverif/fresh_points.py`, checked by `adjacent_sweeps_are_fresh` and `fresh_points_f64`/`fresh_points_f32`) were added; an exhaustive proof is not claimed. |
| D3.8 | yes | `domain_errors`; tests/gamma_ratio.rs::invalid_arguments and fixture replay |
| D3.9 | partial | tests/erf.rs, tests/erfcx.rs replay; exact adjacent-switch coverage remains F3 Fresh adjacent-representable rows (next f32 below and above poles, roots and switch values, made by `tools/sverif/fresh_points.py`, checked by `adjacent_sweeps_are_fresh` and `fresh_points_f64`/`fresh_points_f32`) were added; an exhaustive proof is not claimed. |
| D3.10 | partial | tests/erf.rs::zero_underflow_and_input, tests/erfcx.rs::exact_overflow_and_input; adjacent thresholds remain F3 Fresh adjacent-representable rows (next f32 below and above poles, roots and switch values, made by `tools/sverif/fresh_points.py`, checked by `adjacent_sweeps_are_fresh` and `fresh_points_f64`/`fresh_points_f32`) were added; an exhaustive proof is not claimed. |
| D3.11 | yes | `domain_errors`; tests/erf_inv.rs::endpoints_and_input and fixture replay |
| D3.12 | yes | `domain_errors`, `exact_special_values`; tests/incomplete_gamma.rs::zero_argument_and_input_checks |
| D3.13 | partial | tests/incomplete_gamma.rs fixture replay; fresh neighbor sweep completeness remains F3 Fresh adjacent-representable rows (next f32 below and above poles, roots and switch values, made by `tools/sverif/fresh_points.py`, checked by `adjacent_sweeps_are_fresh` and `fresh_points_f64`/`fresh_points_f32`) were added; an exhaustive proof is not claimed. |
| D3.14 | yes | `domain_errors`; tests/gamma_inv.rs::endpoints_and_invalid_inputs and subnormal_limits |
| D3.15 | yes | `domain_errors`; tests/incomplete_beta.rs, tests/beta_inc_inv.rs, tests/beta_inc_c.rs |
| D3.16 | partial | beta fixture replay; fresh exact/adjacent large-unequal-shape switch sweep remains F3 Fresh adjacent-representable rows (next f32 below and above poles, roots and switch values, made by `tools/sverif/fresh_points.py`, checked by `adjacent_sweeps_are_fresh` and `fresh_points_f64`/`fresh_points_f32`) were added; an exhaustive proof is not claimed. |
| D3.17 | partial | `inverse_round_trips`, fresh inverse rows and existing inverse fixtures; complete fresh half-neighbor sweep remains F3 Fresh adjacent-representable rows (next f32 below and above poles, roots and switch values, made by `tools/sverif/fresh_points.py`, checked by `adjacent_sweeps_are_fresh` and `fresh_points_f64`/`fresh_points_f32`) were added; an exhaustive proof is not claimed. |
| D3.18 | partial | tests/gamma.rs::f32_agrees_with_f64 and paired fresh replay; exhaustive paired edge classification remains F3 Fresh adjacent-representable rows (next f32 below and above poles, roots and switch values, made by `tools/sverif/fresh_points.py`, checked by `adjacent_sweeps_are_fresh` and `fresh_points_f64`/`fresh_points_f32`) were added; an exhaustive proof is not claimed. |
| D3.19 | yes | `domain_errors`: gamma(NaN), gamma(0), gamma_p(1e12,1e12) witness all three variants |
| D3.20 | partial | `domain_errors`, `checked_normal::oracle_rows`, `checked_quantile::oracle_rows`; adjacent overflow/switch completeness remains F3 Fresh adjacent-representable rows (next f32 below and above poles, roots and switch values, made by `tools/sverif/fresh_points.py`, checked by `adjacent_sweeps_are_fresh` and `fresh_points_f64`/`fresh_points_f32`) were added; an exhaustive proof is not claimed. |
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
| D4.6 | partial | tests/erfcx.rs: erfcx_tail; negative reflection coverage remains F3 Fresh adjacent-representable rows (next f32 below and above poles, roots and switch values, made by `tools/sverif/fresh_points.py`, checked by `adjacent_sweeps_are_fresh` and `fresh_points_f64`/`fresh_points_f32`) were added; an exhaustive proof is not claimed. |
| D4.7 | partial | tests/erfcx.rs: dawson_is_odd, dawson_tail, dawson_derivative; high-precision derivative freshness remains F3 Fresh adjacent-representable rows (next f32 below and above poles, roots and switch values, made by `tools/sverif/fresh_points.py`, checked by `adjacent_sweeps_are_fresh` and `fresh_points_f64`/`fresh_points_f32`) were added; an exhaustive proof is not claimed. |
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
| D5.3 | yes | `cargo test --offline --locked -j 2 -p ricemath-special-capi`: error_mapping, static_texts_and_version, fault_mapping_and_text_boundaries, panic_fills_detail_after_catch, f32_details/f64_details and replay input checks pass. |
| D5.4 | yes | Same C command: f32_details/f64_details, detail_layout, concurrent_details_are_independent, four_threads_match_serial_codes_bits_and_details pass; sentinel outputs, null detail, zero numeric fields and success-after-error checked. |
| D5.5 | partial | C replay checks all 21 B21 functions, both precisions, bits/codes/details; binding_replay_inventory requires its count assertions. A23 per-symbol C replay completeness is not established here (F3). |
| D5.6 | yes | `wasm_scalar_mapping_inventory` checks all 21 B21 wrapper names/arities; gate Node check-types.mjs verifies both surfaces against declarations; R2 Node scalar command invokes every wrapper in both precisions. |
| D5.7 | yes | `wasm_scalar_mapping_inventory` checks all 23 A23 wrapper names/arities; R2 Node scalar command calls every wrapper and tests fractional/negative/too-large integer orders; gate executes declaration/runtime correspondence and all 44-function ABI replay. |
| D5.8 | yes | R2 Node scalar command checks KIND, SpecialError code/kind/name/position/field/reason, bad/unknown calls, version, names and success-after-error; gate also runs check-types.mjs and replay.mjs. |
| D5.9 | yes | wasm/tests/replay.mjs requires 8,055 rows, 44 functions, both precisions and equal bits; binding_replay_inventory guards these assertions; gate executes Node replay. |
| D5.10 | yes | `go_pure_and_c_have_every_function` now checks all 44 generic Go declarations, not just Erfi; gate compiles both precisions through per-family replay tests and cgo B21 function table. |
| D5.11 | yes | Go per-function replay tests execute in the gate with route bounds; binding_replay_inventory guards their row, oracle and error assertions. |
| D5.12 | yes | Gate Go TestVersionAndModule, TestErrors and per-family input tests: version, Float constraints, errors.Is/As and named invalid inputs; R2 Go probes additionally exercise NoConvergence and reject integer type arguments. |
| D5.13 | yes | go/cgo/specialcgo_test.go::TestAgreement replays the 21-function table in both precisions against route bounds and the Go port, records bit-equality counts and exercises invalidInputs concurrently; it does not require universal Go/Rust bit identity. |
| D5.14 | yes | Gate cgo TestAgreement exercises typed InvalidInput/NoValue paths and concurrent calls; statusError reviewed for all three variants; R2 Go probe checks NoConvergence witness and sentinel meanings through cgo. |
| D5.15 | yes | python/tests/test_replay.py::test_fixture_rows_replay and test_every_function_covered require bits/errors and all B21 functions/types; gate runs them. |
| D5.16 | yes | Gate Python test_errors, test_missing_library, test_failing_calls_keep_their_own_details; R2 Python probe checks all three concrete exceptions under SpecialError and code/position/name/reason from a real NoConvergence call. |
| D5.17 | partial | C sentinel/thread replay, cgo concurrent TestAgreement, Python thread replay, Go endpoint-precedence tests, R2 wasm instance/error/rounding checks and all f32 fixture replay run. Complete per-binding endpoint-pair and wasm worker-thread sweeps remain unproved; no claim of exhaustive coverage. |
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

F1 (grade B, narrowed): A23 fresh-point coverage is now present, and D2–D4 have explicit evidence or residual findings below. D1/D5 are rechecked in the R2 recheck below; D6/D7 were checked in the D6/D7 recheck below.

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
F3 stays open (grade B): adjacent-representable sweeps now exist for the partial rows of D3 and D4 (`adjacent_sweeps_are_fresh`); the sweeps are sampled around poles, roots and switch values, not exhaustive.
F4 (environment) is not rechecked here; it needs a box where Wine can create its server directory.
At Recheck 1, D1/D5/D6/D7 checks were unchanged. The R2 recheck below supersedes the D1/D5 entries; the D6/D7 recheck below supersedes the D6/D7 results.

SVERIF: B 2026-12-06 d1714f0

F2 is fixed (grade B closed): `binomial(-1.0_f64, 0.0)` now returns `InvalidInput { name: "n", ... }`, and `binomial_invalid_n_names_n` no longer has an ignore.

## D6/D7 recheck

F5 (documentation): the public-function heading check passes, but headings do not prove the D6.1 fields. The later erfi/normal and distribution functions omit explicit dimensionless units, as do zetac and dirichlet_eta. Most items omit an explicit f32 computation rule; even erfcx only discusses f32 range, not computation. See-also links name related APIs rather than mathematical citations. The 21 specs provide source records with honest missing locators, but the public item docs do not consistently link them. Binding docs share domains and precision rules globally rather than documenting every support item. D6.2's distinction for published-f64-coefficient formulas has no documented classification on this base; the algorithms inspected use generic T arithmetic and constants converted with from_f64. The rounding witness test prevents misreporting these as blanket f64 computation. These are documentation findings; no production changes were made.

F6 (examples): every public numeric Rust function has an Examples section. Workspace doctests pass 42 examples (40 numeric items and two crate examples); the four distribution items have inline examples rather than doctest blocks. `inline_distribution_documentation_examples` executes those four documented endpoint examples in both types. The gate compiles/runs C static/shared and wasm examples, runs Python/Go/Perl examples, and checks their documented output. This does not map every public support item to a documented example: Float's associated operations/constants and VERSION have no dedicated documented example; Error variants and binding KIND/SpecialError/error-detail support surfaces are not all exercised by documented examples. D6.3 therefore remains a finding even when the commands pass.

F7 (scope documentation): PLAN.md cut 7 and the release-0.1 crate overview predate implemented zeta, higher polygamma and dilog specs. README.md retains the original 21-function table and does not describe beta_inc_c, while spec/beta_inc_c.yaml and docs/c-api.md do. README.md and several binding documents say every input must be finite; spec/erfi_normal.yaml explicitly permits ln_erfc(+infinity) to produce NoValue. Positive-domain cuts and the ln_gamma/gamma_sign pairing are present in PLAN.md/README.md. Older later-language sentences describe documentation drift, not missing implementations or unknown task status.

F8 (validation limits): the shared replay helper uses the fixture's k*eps*scale bound and compensates route X by its oracle discrepancy. The normal-quantile replay has a separate generated kx bound; dilog and several later suites use a coarse X allowance. These must not be described as identical precision guarantees. The new targeted mutation test rejects gross value/sign/NaN/name errors for eight inverse/tail functions in both types; `replay_rejects_subtle_factor_mutations_in_both_types` rejects a 1e-6 (f64) and 1e-3 (f32) factor on the same eight functions; existing replay_guard tests reject subtle factors and incorrect error kinds. No exhaustive per-assertion tolerance/nonvacuity proof or support-type O/X/P mapping was established, and F2 remains the named ignored error-order proof. D7.2-D7.4 retain explicit partial results rather than claiming a complete verification.


D6/D7 focused validation: `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passed 35 tests with the pre-existing F2 proof ignored; the complete run took 1.23 s. Six new tests cover the report, checklist structure, explicit citation records, caller-type rounding, inline documentation examples and 64 inverse/tail replay mutations. `nice -n 10 cargo test --offline --locked -j 2 --doc --workspace` passed all 42 core doctests (C/wasm crates have none). The first gate attempt stopped at Clippy's cast_possible_truncation lint in the new rounding witness; the test now uses Float::from_f64, and the gate was restarted.

## R2 recheck: D1 and D5

The regression `report_has_no_unexplained_api_or_binding_skips` first failed on
D1.9 before the report changed. The new API/version and scalar-mapping tests pass.
No production code, fixture, generated constant or dependency was changed.

Scope reconciliation (D1.12–13):

| Older PLAN.md cut 7 | Current explicit scope |
|---|---|
| Polygamma order two and above deferred | spec/polygamma_n.yaml implements orders 0–64; src/polygamma.rs and its Rust tests cover both types. |
| Zeta deferred | spec/zeta.yaml implements zeta, zetac and hurwitz_zeta; spec/dilog.yaml also implements dirichlet_eta. |
| Polylog deferred | spec/dilog.yaml implements only real dilog (order two, x <= 1); general polylog remains excluded. |
| Incomplete gamma at a <= 0 deferred | spec/expint.yaml implements E_n for integer orders 0–1000, not unrestricted negative-shape regularized gamma. |
| Bessel, Airy, elliptic, hypergeometric, complex deferred | Still excluded; no corresponding public module/spec. |

Named reference mapping (D1.15; this is not an exhaustive upstream inventory):

| Reference name | Local mapping or explicit restriction |
|---|---|
| gamma / loggamma | gamma / ln_gamma (real log absolute value) |
| psi | digamma, trigamma, polygamma (bounded integer orders) |
| beta | beta / ln_beta |
| gammaprod | gamma_ratio (one positive numerator and denominator), not arbitrary products |
| rf | pochhammer / ln_pochhammer (positive x, real nonnegative n) |
| erf / erfc / erfi | erf / erfc / erfcx / erfi / ln_erfc |
| erfinv | erf_inv / erfc_inv (their stated real probability domains) |
| gammainc | gamma_p / gamma_q (regularized, positive shape); inverses solve these functions |
| betainc | beta_inc / beta_inc_c (regularized, positive shapes); beta_inc_inv solves lower tail |
| expint | expint_en / expint_e1 (bounded integer order and stated real domain) |
| binomial | binomial / ln_binomial (stated nonnegative real domain) |
| zeta | zeta / zetac / hurwitz_zeta (stated real domains) |
| polylog | dilog for order two and real x <= 1; other orders excluded |
| altzeta | dirichlet_eta (finite real s) |

D1.9 external rustc metadata probes used the locally built rlib: a positive generic
Result<T, Error> example for f32/f64 and core::error::Error compiled; an external
Local implementation failed with the private Sealed bound, gamma(i32) failed its
Float bound, and a three-arm Error match failed the non-exhaustive check.

D1.10 independent constant check used mpmath at 100 digits and the AST-extracted
`bernoulli` / `method_constants` definitions from tools/oracle/formulas.py, without
importing scipy or calling the crate. All 59 stored f64 values equal float(reference),
and every reference lies strictly between the adjacent-f64 midpoints. The native
f32 cast in src/float.rs supplies the documented conversion; fixtures retain their
original hashes. Pinned upstream documentation inventories remain unavailable;
upstream completeness is SKIPPED, rather than inferred from these local mappings.

Runtime probe commands used for D5 (run after the gate builds the C/wasm artifacts):

```javascript
// node --input-type=module (stdin), from repository root
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, KIND, SpecialError } from './wasm/js/special.js';
const module = await WebAssembly.compile(await readFile('target/wasm32-unknown-unknown/release/ricemath_special_wasm.wasm'));
const m = await load(module);
const other = await load(module);
const source = await readFile('tests/sverif.rs', 'utf8');
const names = [...source.matchAll(/\(\s*"([a-z_0-9]+)",\s*"([A-Z][A-Za-z0-9]+)"\s*,?\s*\)/g)]
  .map(([, name, go]) => [name, go[0].toLowerCase() + go.slice(1)]);
assert.equal(names.length, 44);
const fresh = (await readFile('tests/sverif/generated/fresh_points.tsv', 'utf8')).split('\n');
assert.deepEqual(KIND, { OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NO_CONVERGENCE: 3,
  NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100 });
assert.deepEqual([...m.functionNames].sort(), names.map(([name]) => name).sort());
const cargo = await readFile('Cargo.toml', 'utf8');
assert.equal(m.version, cargo.match(/^version = "([^"]+)"/m)[1]);
for (const type of ['f64', 'f32']) {
  const f = m[type];
  for (const [name, member] of names) {
    const row = fresh.find(line => line.startsWith(name + '\t')).split('\t');
    const args = row.slice(1, 4).filter(v => v !== '-').map(Number);
    assert.equal(f[member](...args), f.call(name, args)[0], `${type}.${member}`);
  }
  for (const [run, code, field] of [
    [() => f.gamma(NaN), 257, 'x'],
    [() => f.gamma(0), 2, ''],
    [() => f.gammaP(1e12, 1e12), type === 'f64' ? 3 : 2, ''],
    [() => f.gammaP(0, 0), 257, 'a'],
    [() => f.betaInc(NaN, 1, 0), 257, 'a'],
    [() => f.gammaP(1, NaN), 513, 'x'],
    [() => f.call('absent', []), 100, ''],
    [() => f.gamma(), 100, ''],
    [() => f.call('gamma', []), 100, ''],
  ]) {
    assert.throws(run, error => error instanceof SpecialError && error.name === 'SpecialError'
      && error.code === code && error.kind === (code & 255)
      && error.position === (code >> 8) - 1 && error.field === field
      && typeof error.kindName === 'string' && error.kindName.length > 0
      && typeof error.reason === 'string' && error.reason.length > 0);
    assert.equal(f.gamma(1), 1);
    assert.equal(other[type].gamma(1), 1);
  }
  for (const member of ['expintEn', 'polygamma']) {
    for (const order of [-1, 0.5, Infinity, 1001]) {
      assert.throws(() => f[member](order, 1), error => error.code === 257 && error.field === 'n');
    }
  }
}
const x = 0.5 + 2 ** -26;
assert.equal(m.f32.gamma(x), m.f32.gamma(Math.fround(x)));
assert.equal(m.f32.gamma(x), Math.fround(m.f32.gamma(x)));
console.log('D5 wasm: 88 scalar calls plus metadata/error/order/instance/rounding checks passed');
```

```go
// From go/: GOTOOLCHAIN=local GOPROXY=off go run ../target/sverif_probe.go
package main
import (
  "errors"
  "fmt"
  s "github.com/ricemath/ricemath-special-rust/go"
  c "github.com/ricemath/ricemath-special-rust/go/cgo"
)
func main() {
  for _, gamma := range []func(float64)(float64,error){s.Gamma[float64], c.Gamma} {
    _, invalid := gamma(-0.0 / 1.0)
    var noValue *s.NoValueError
    if !errors.Is(invalid, s.ErrNoValue) || !errors.As(invalid, &noValue) { panic(invalid) }
    value, err := gamma(1)
    if err != nil || value != 1 { panic("success after failure") }
  }
  for _, gp := range []func(float64,float64)(float64,error){s.GammaP[float64], c.GammaP} {
    _, err := gp(0,0)
    var invalid *s.InvalidInputError
    if !errors.Is(err,s.ErrInvalidInput) || !errors.As(err,&invalid) || invalid.Name != "a" { panic(err) }
    _, err = gp(1e12,1e12)
    var exhausted *s.NoConvergenceError
    if !errors.Is(err,s.ErrNoConvergence) || !errors.As(err,&exhausted) || exhausted.Reason == "" { panic(err) }
  }
  fmt.Println("D5 Go pure/cgo: typed/sentinel/domain/NoConvergence probes passed")
}
```

```python
# PYTHONPATH=python RICEMATH_SPECIAL_LIB=$PWD/target/release/libricemath_special_capi.so python3 (stdin)
import ricemath_special as s
for suffix in ('', '_f32'):
    for name, args, cls, code, field in (
        ('gamma', (float('nan'),), s.InvalidInputError, 257, 'x'),
        ('gamma', (0,), s.NoValueError, 2, ''),
        ('gamma_p', (1e12, 1e12), s.NoValueError if suffix else s.NoConvergenceError, 2 if suffix else 3, ''),
        ('gamma_p', (0, 0), s.InvalidInputError, 257, 'a'),
        ('beta_inc', (float('nan'), 1, 0), s.InvalidInputError, 257, 'a'),
    ):
        try:
            getattr(s, name + suffix)(*args)
        except cls as error:
            assert isinstance(error, s.SpecialError)
            assert (error.code, error.kind, error.position, error.name) == (code, code & 255, (code >> 8) - 1, field)
            assert error.reason and error.kind_name
        else:
            raise AssertionError((name, suffix))
        assert getattr(s, 'gamma' + suffix)(1) == 1
print('D5 Python: all core errors, details, precedence and success-after-error passed')
```

R2 command results: the Node probe above passed 88 scalar calls plus its metadata,
error, integer-order, instance-isolation and f32-rounding checks. The Go pure/cgo
probe and Python probe above passed. A separate `go run` negative probe using
`Gamma[int](1)` failed with the Float constraint as expected. The 1e12 gamma-P
witness is NoConvergence in f64 and NoValue (overflow) in f32; both are preserved.

Focused validation: `nice -n 10 cargo test --offline --locked -j 2 --test sverif`
passed **32 tests, one ignored** (existing finding F2), in 0.04 seconds test time.
The full gate's first run passed Rust/C/wasm/Python checks but could not write the
staticcheck cache outside the checkout. Retried with
`XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh`.

## Recheck 2

Command: `cargo test --offline --test sverif` ran 40 tests: 40 passed, 0 failed, 0 ignored (1.34 s). No test carries an `#[ignore]`.
F2: closed (yes). `binomial_invalid_n_names_n` passes without an ignore; it was closed by the fix row R2-1.
F3: still open (grade B). `adjacent_sweeps_are_fresh` passes, but the sweeps are sampled around poles, roots and switch values; D3.4 to D3.20, D4.6, D4.7 and D5.5 stay partial.
F3 (R3-1 sweep widening): `tools/sverif/fresh_points.py --append` added the 2nd and 3rd f32 neighbour on each side of the old centers, and new centers, for D3.4 to D3.20, D4.6 (negative erfcx), D4.7 and the D5.5 replay (`fresh_points_f64`/`fresh_points_f32`). `adjacent_sweeps_are_fresh` now needs at least 20 rows per function. This is a wider sample, not an exhaustive proof; the rows stay partial.
F5, F6, F7, F8: still open (grade B). They are documentation and validation-limit findings; no fix row has changed them.
F4 (environment): not rechecked; it needs a box where Wine can create its server directory.
D1.14: still SKIPPED. mpmath 1.4.1 is present in the check environment, but the pinned upstream documentation inventories (mpmath 1.3.0, scipy 1.16.3, numpy 2.3.5) are not available offline, so no exhaustive upstream claim is made.
No code was changed in this row.

Recheck R3-2 (documentation): README.md now lists beta_inc_c and ln_erfc, states the ln_erfc(+infinity) NoValue case, and states that values are dimensionless and that f32 computes in f32. Test readme_states_scope_and_f32_rule in tests/sverif.rs checks this. Item-level doc comments in src/ were not changed (outside the allowed paths of this row); F5 item-level citations and F6 Float and VERSION examples stay open.

SVERIF: B 2026-12-06 1856c27

## Recheck 3

Base: 2a51169 (after the fix rows R3-1, R3-2 and R3-3). Date: 2026-12-06.
Command: `cargo test --offline --test sverif` ran 42 tests: 42 passed, 0 failed, 0 ignored (1.51 s). No test carries an `#[ignore]`, so no ignore had to be removed.
F1: closed (yes). Its residual gaps are the separate findings F3 and F5 to F9 below; D1 to D7 each have a result row.
F2: closed (yes), as in Recheck 2.
F3: still open (grade B). R3-1 widened the sample (`adjacent_sweeps_are_fresh` needs at least 20 fresh rows per function and passes), but the sweeps stay sampled around poles, roots and switch values, not exhaustive; A23 per-symbol C replay (D5.5) is still not proved. D3.4 to D3.20, D4.6, D4.7 and D5.5 stay partial.
F4 (environment): closed (yes). `bash tools/gate.sh` ran on the base of this row to the end, through the Wine XLL harness ("XLL replay: 4057 f64 rows, 0 unregistered, 7196 total R lines, 0 differences"; "XLL: 45 registrations, 0 failures"), and its last line is `GATE GREEN`.
F5: still open (grade B). `grep -rn 'computes in f32' src` finds 0 lines: item docs in src/ state no f32 computation rule, and `grep -rl dimensionless src` finds 11 files for 62 `pub fn` lines. R3-2 changed README.md only.
F6: still open (grade B). The doc block of `pub const VERSION` in src/lib.rs has no Examples section or code block; Float operations have no dedicated example.
F7: still open (grade B, narrowed). README.md now lists beta_inc_c and the ln_erfc(+infinity) NoValue case (`readme_states_scope_and_f32_rule`). docs/c-api.md line 47 still says "Every numeric argument must be finite"; docs/python.md, docs/wasm.md and docs/excel.md also keep the finite-input rule without the ln_erfc exception.
F8: still open (grade B, narrowed). `replay_rejects_subtle_factor_mutations_in_both_types` passes and rejects a 1e-6 (f64) and 1e-3 (f32) factor on eight inverse and tail functions; no per-assertion nonvacuity proof exists for the other replay suites, and the support-type O/X/P mapping is not written. D7.2 to D7.4 stay partial.
F9 (new, grade B): D1.14 is no longer blocked by a missing tool. The pinned upstream packages import offline (mpmath 1.3.0: 367 public callables; scipy.special 1.16.3: 363), but no row has classified them. This is work to add, not a skip.
No code was changed in this row.

SVERIF: B 2026-12-06 2a51169

## Open-finding repair evidence

The current repair record is [followups.md](followups.md). It supersedes historical
source-availability skips and records the remaining scope limits without assigning
a new grade. The original checklist is unchanged.

D5.5 now has direct fresh O replay through each of the 44 scoped C symbols, in
both precisions (`capi/tests/sverif_fresh.rs`). D4.6 and D4.7 now have independently
generated reflection and derivative probes (`fresh_negative_reflection_and_dawson_derivative`).
D3's universal rounding/pole/switch claims remain limited to the named finite
corpus; this repair does not label a sampled sweep exhaustive.

D7.2–D7.4 support-type route mapping:

| Support type | O | X | P / structural proof |
|---|---|---|---|
| Float f32/f64 | Fresh references rounded from mpmath; generated constants independently evaluated | Existing scipy fixture rows and caller-type conversion | `shared_api_and_version`, `generic_computation_uses_the_callers_type`, both-type replay |
| u32 orders | mpmath expint/psi at the exact integer order | Existing scipy expn/polygamma fixture rows | Domain/order bounds and order-first error precedence; orders are not differentiated or rounded float inputs |
| Error / Result | Not numerical oracle outputs | Not numerical oracle outputs | Named error, precedence, endpoint and all-three-variant witnesses in `domain_errors`, `non_finite_is_invalid_input`, C replay detail checks |
| VERSION | Not a numerical oracle output | Not a numerical oracle output | Cargo package-version equality in `shared_api_and_version` and the VERSION doctest |
| Binding error details | Not a special-function value | Not a special-function value | C field/code/output sentinel/thread tests, wrapper typed-exception and instance-isolation checks documented in D5 |

The new factor-mutation checks prove rejection at the suite/function level, not
that each individual assertion detects every mutation. The normal-tail oracle's
huge old multipliers masked cancellation and legitimate subnormal rounding alike.
The generator now treats one smallest subnormal as an explicit absolute rounding
budget, and computes a positive logarithmic CDF via log1p of its opposite tail.
The Rust and Go implementations were corrected only after tighter oracle replay
failed at x=6. The output change is recorded in CHANGELOG.d/sverif-open-findings.md.
