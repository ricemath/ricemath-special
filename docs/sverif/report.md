# SVERIF-2 report

Base: 74247fe. Date: 2026-12-06. Statements: `docs/sverif/dod.md`.
Evidence: `tests/sverif.rs` and `tests/sverif/generated/fresh_points.tsv` (21 functions of the first slice, 3 to 5 fresh points each, route O, mpmath 1.3.0, upstream none).

Result key: yes = proved by the named test or command; SKIPPED = not checked in this run (see finding F1).

| ID | Result | Evidence |
|---|---|---|
| D1.1 | yes | `call()` in tests/sverif.rs builds each function; `pub use` lines of src/lib.rs |
| D1.2 | yes | same as D1.1 |
| D1.3 | yes | same as D1.1 |
| D1.4 | yes | same as D1.1 |
| D1.5 | SKIPPED | first-slice dispatch does not check these additional signatures (F1) |
| D1.6 | SKIPPED | first-slice dispatch does not check these additional signatures (F1) |
| D1.7 | SKIPPED | first-slice dispatch does not check these additional signatures (F1) |
| D1.8 | SKIPPED | first-slice dispatch does not check these additional signatures (F1) |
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
| D2.10 | SKIPPED | no fresh points for beta_inc_c (F1) |
| D2.11 | SKIPPED | no fresh points for erfi, ln_erfc, normal_cdf, ln_normal_cdf (F1) |
| D2.12 | SKIPPED | no fresh points for the normal quantiles (F1) |
| D2.13 | SKIPPED | no fresh points (F1) |
| D2.14 | SKIPPED | no fresh points (F1) |
| D2.15 | SKIPPED | no fresh points (F1) |
| D2.16 | SKIPPED | no fresh points (F1) |
| D2.17 | SKIPPED | no fresh points (F1) |
| D2.18 | SKIPPED | no fresh points (F1) |
| D2.19 | SKIPPED | not checked (F1) |
| D3.1 | SKIPPED | `non_finite_is_invalid_input` checks variants, but not argument names (F1) |
| D3.2 | SKIPPED | not checked (F1) |
| D3.3 | SKIPPED | not checked (F1) |
| D3.4 | SKIPPED | not checked (F1) |
| D3.5 | SKIPPED | not checked (F1) |
| D3.6 | SKIPPED | not checked (F1) |
| D3.7 | SKIPPED | not checked (F1) |
| D3.8 | SKIPPED | not checked (F1) |
| D3.9 | SKIPPED | not checked (F1) |
| D3.10 | SKIPPED | not checked (F1) |
| D3.11 | SKIPPED | not checked (F1) |
| D3.12 | SKIPPED | not checked (F1) |
| D3.13 | SKIPPED | not checked (F1) |
| D3.14 | SKIPPED | not checked (F1) |
| D3.15 | SKIPPED | not checked (F1) |
| D3.16 | SKIPPED | not checked (F1) |
| D3.17 | SKIPPED | not checked (F1) |
| D3.18 | SKIPPED | not checked (F1) |
| D3.19 | SKIPPED | not checked (F1) |
| D3.20 | SKIPPED | not checked (F1) |
| D3.21 | SKIPPED | not checked (F1) |
| D3.22 | SKIPPED | not checked (F1) |
| D3.23 | SKIPPED | not checked (F1) |
| D3.24 | SKIPPED | not checked (F1) |
| D3.25 | SKIPPED | not checked (F1) |
| D4.1 | SKIPPED | `domain_errors`, `exact_special_values` cover only part of the statement (F1) |
| D4.2 | SKIPPED | not checked (F1) |
| D4.3 | SKIPPED | not checked (F1) |
| D4.4 | SKIPPED | not checked (F1) |
| D4.5 | SKIPPED | not checked (F1) |
| D4.6 | SKIPPED | not checked (F1) |
| D4.7 | SKIPPED | not checked (F1) |
| D4.8 | SKIPPED | not checked (F1) |
| D4.9 | SKIPPED | not checked (F1) |
| D4.10 | SKIPPED | not checked (F1) |
| D4.11 | SKIPPED | not checked (F1) |
| D4.12 | SKIPPED | not checked (F1) |
| D4.13 | SKIPPED | not checked (F1) |
| D4.14 | SKIPPED | not checked (F1) |
| D4.15 | SKIPPED | not checked (F1) |
| D4.16 | SKIPPED | not checked (F1) |
| D4.17 | SKIPPED | not checked (F1) |
| D4.18 | SKIPPED | not checked (F1) |
| D4.19 | SKIPPED | not checked (F1) |
| D4.20 | SKIPPED | not checked (F1) |
| D4.21 | SKIPPED | not checked (F1) |
| D5.1 | yes | base has capi, wasm, go, go/cgo, python/ricemath_special; no pyo3 or SIMD directory |
| D5.2 | yes | `go_pure_and_c_have_every_function`: header declares every `rm_special_` name |
| D5.3 | SKIPPED | replay tests not read in this run (F1) |
| D5.4 | SKIPPED | not checked (F1) |
| D5.5 | SKIPPED | not checked (F1) |
| D5.6 | SKIPPED | not checked (F1) |
| D5.7 | SKIPPED | not checked (F1) |
| D5.8 | SKIPPED | not checked (F1) |
| D5.9 | SKIPPED | not checked (F1) |
| D5.10 | SKIPPED | `go_pure_and_c_have_every_function` checks only Erfi in Go (F1) |
| D5.11 | SKIPPED | not checked (F1) |
| D5.12 | SKIPPED | not checked (F1) |
| D5.13 | SKIPPED | not checked (F1) |
| D5.14 | SKIPPED | not checked (F1) |
| D5.15 | SKIPPED | not checked (F1) |
| D5.16 | SKIPPED | not checked (F1) |
| D5.17 | SKIPPED | not checked (F1) |
| D6.1 | SKIPPED | not checked (F1) |
| D6.2 | SKIPPED | not checked (F1) |
| D6.3 | SKIPPED | not checked (F1) |
| D6.4 | SKIPPED | not checked (F1) |
| D6.5 | SKIPPED | not checked (F1) |
| D7.1 | SKIPPED | not checked (F1) |
| D7.2 | SKIPPED | not checked (F1) |
| D7.3 | SKIPPED | not checked (F1) |
| D7.4 | SKIPPED | not checked (F1) |
| D7.5 | SKIPPED | not checked (F1) |
| D7.6 | SKIPPED | not checked (F1) |
| D7.7 | SKIPPED | not checked (F1) |

## Findings

F1 (grade B): the statements marked SKIPPED were not checked. The final Wine harness is blocked by the read-only runtime directory; the full gate cannot complete in this environment. Fresh points cover the 21 first-slice functions only; the 23 later functions (D1.5 to D1.8) have no fresh oracle points. The binding replay tests, the docs lint (D6), the API list and the coverage run were not done. No wrong result was found in what was checked.

Binding note: the Python ctypes and Go cgo bindings expose the 21 first-slice functions (D5.13, D5.15). The 23 later functions belong to open binding rows, so their absence is not a finding.

## Retained review corrections

The helper module is used through fixture replay and the recurrence tolerance helper; no new lint exception is needed. The fresh-point generator now passes the existing Ruff policy without a baseline change. Its optional upstream imports occur before fallback modules are installed, and the header reports the scipy version rather than the numpy version. The generated data is unchanged. The optional import stand-ins now inherit `types.ModuleType`, and dynamic module attributes are installed through module dictionaries. `pyright tools/sverif/fresh_points.py` reports `0 errors, 0 warnings, 0 informations`; Ruff also passes. A standard-library smoke check verifies module identity, attribute lookup, constructor calls and union aliases.

Validation: `cargo test --offline --locked -j 2 --test sverif` passes 8 tests (0.06 s); `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings` passes; `python3 -I tools/lint/check_lints.py` reports `lint standard v1: ok, 3 baseline exceptions`. All 110 checklist IDs have report rows. Partial evidence above is explicitly SKIPPED. The 79 retained fresh input tuples are absent from both fixture files after rounding to either float type; seeded input sampling remains identical across all generator regions.

The prescribed in-repository `TMPDIR` caused the unchanged MATLAB packaging test to fail with `package output directory must be outside the repository`; replay itself matched all 8,055 rows. The gate is rerun with a unique temporary directory under `/tmp` and the run-local `target/sverif-cache` cache, preserving the packaging isolation rule. The final Wine harness is SKIPPED for execution evidence: wineserver cannot create its server directory in the read-only default runtime location. Setting a private `XDG_RUNTIME_DIR` did not redirect it. The final full gate exits 1 there, after every earlier stage passes, including MATLAB (0 failures), Excel (21 tests), and XLL cross-build/static analysis. `GATE GREEN` was not reached. No binding source was changed for either environment constraint. The type-check correction was validated by rerunning both gate configurations: the prescribed local temporary directory again exits 1 in MATLAB; the private external temporary directory passes MATLAB, Excel and XLL static analysis, then exits 1 with the Wine server error `Read-only file system`. `GATE GREEN` remains unverified.

## Ignored tests

None. `cargo test --offline --test sverif -- --ignored` runs 0 tests.

## Tools missing

- `cargo public-api`: not installed; the `pub use` lines of src/lib.rs were used.
- Upstream source (route X): not available; the upstream column is `-`.
- Generator rerun: SKIPPED; the current Python environment lacks mpmath (`ModuleNotFoundError`). Retained generated values were replayed unchanged. No network download was tried under the session restriction.
- Coverage summary: SKIPPED; cargo llvm-cov is installed, but no coverage run was made. Coverage is not correctness evidence.

SVERIF: B 2026-12-06 74247fe
