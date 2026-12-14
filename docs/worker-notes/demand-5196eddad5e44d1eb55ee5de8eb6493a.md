Implement the C archive release workflow and document its archive layout and checksum verification.
Read the repository plan, rules, gate, and existing workflow patterns before editing.
Add a Rust workflow contract test first and confirm that it fails before implementation.
Run focused tests and the project gate without network use or publishing.
The gate rejects retired macOS runners; use its supported macos-15-intel and macos-15 runners for the two requested targets. Added the contract test first, then implemented staging, native smoke checks, deterministic packing, and tag-only uploads.
Confirmed the new tests fail on the original tree and pass with the workflow and documentation. Started the full gate; next check archive scripts with isolated synthetic library files and verify repeatable bytes.
Added an offline Rust test that executes the embedded staging and packing scripts for every target, including both Windows static-library cases. It compares archive contents and repeats packing after timestamp changes. Set the macOS dylib install name to @rpath for use after extraction.
Workflow YAML and all bash/Python blocks parse offline. The gate passed action-pin, runner, documentation, lint, and fixture checks and is running workspace tests. No gate script changes are needed.
Offline execution accepted v0.1.1 and c-v0.1.1, rejected mismatches in either Cargo version, verified all five checksum entries, and rejected an empty archive. Archive layout and timestamp-independent bytes passed for every target. Adjusted the test driver to leave its temporary directory before cleanup on Windows.
The archive driver passed directly. Its first Rust run exposed blank-line handling in the script extractor and the lint function-size limit; fixed extraction and moved the driver to a constant. Rerunning focused tests and clippy before a final gate run.
Corrected the extractor with a direct patch after a formatting-sensitive replacement missed it. The first gate run has passed Rust workspace tests, no_std tests, C documentation examples, and rustdoc; native and binding checks continue.
All four focused Rust tests pass in 0.35 seconds and clippy passes. The real Linux libraries also passed static and shared C99 smoke checks after staging, packing, and extraction through the workflow scripts.
The gate has passed WebAssembly fixture replay and Python ctypes tests. The remaining checks cover the packaged Python module and the Go, Perl, MATLAB, Excel, and XLL bindings.
Implementation is complete. Real archive extraction passed 128 checks for each Linux link mode; full gate is still checking the packaged bindings. No tags or releases were created, and no network commands were run.
- 2026-12-14T18:39:45Z launcher: no commit for 60 s; 578 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5196eddad5e44d1eb55ee5de8eb6493a.md.
The packaged wheel passed its 16 import and replay tests. The gate is checking the pyo3 package separately before the remaining language bindings.
The separate pyo3 clippy check passed; its build and tests continue. Focused release tests and the archive scripts remain green, with no further implementation changes.
The pyo3 package passed all 164 tests. The gate has moved to Go and its lint, replay, and race checks.
The gate stopped at staticcheck because its default cache is read-only in this sandbox. Rerun the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE inside target/; this also checks the final four-test version through the full gate.
The final gate rerun uses writable workspace caches. No repository configuration or gate checks were weakened.
- 2026-12-14T18:43:19Z launcher: no commit for 60 s; 792 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5196eddad5e44d1eb55ee5de8eb6493a.md.
The final gate rerun passed workflow contracts, Rust tests, C checks, and WebAssembly checks. It continues with writable caches and no changed gate rules.
The final revision passed Python ctypes and wheel tests again. Waiting for the remaining language-binding gate checks; no files need further changes.
Go staticcheck and golangci-lint passed with zero issues using the writable caches. All 164 pyo3 tests passed on the final revision; Go race tests are now running.
Go race tests and one-pass benchmarks passed. The gate is checking cross builds before the remaining Perl, MATLAB, Excel, and XLL stages.
The second gate run passed Go cross builds but stopped at standalone-module extraction: the launcher git shim emitted an invalid archive. Verified /usr/bin/git emits a valid 60-entry archive for the same HEAD. Select system Git via a task-local PATH entry and rerun the unchanged gate.
- 2026-12-14T18:47:54Z launcher: no commit for 61 s; 1067 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5196eddad5e44d1eb55ee5de8eb6493a.md.
The third gate run uses system Git for valid read-only archives and keeps both lint caches under target/. All source and workflow files are final.
The system-Git rerun passed the cached Rust, C, and WebAssembly stages. Waiting for it to reach the standalone Go archive check and the remaining bindings.
Python ctypes and wheel checks passed in the system-Git rerun. No changes were made while waiting for the full gate.
- 2026-12-14T18:51:28Z launcher: no commit for 60 s; 1281 s elapsed. Files changed so far: .github/workflows/c-release.yml, capi/tests/c_release_workflow.rs, docs/c-api.md, docs/worker-notes/demand-5196eddad5e44d1eb55ee5de8eb6493a.md.
The third run passed pyo3, Go lint, Go race tests, and cross builds. It reached standalone-module testing with system Git selected.
System Git resolved the standalone Go archive failure. Standalone Go and all 867 Perl tests passed; MATLAB lint passed and Octave tests are running.
Octave package tests continue without new output. The gate is still active; no source edits or gate changes were made.
Octave passed 8055 replay rows with zero differences and no test failures. All 22 Excel tests passed; the XLL cross build and final checks are running.
The gate reached its final Wine harness after passing XLL compilation and lint, then Wine failed on read-only /run/user/1000. Set XDG_RUNTIME_DIR to a private directory under target/ and test the existing harness directly before the final full rerun.
Wine still uses read-only /run/user/1000 even with task-local XDG_RUNTIME_DIR and TMPDIR. The direct harness cannot start. This is an execution-environment limit; no repository change can safely fix it within this row.
Final: implementation and all four new tests are complete; focused tests and clippy pass, and extracted Linux archives pass both 128-check C99 link modes. The full gate passed every stage before the final Wine harness but could not print GATE GREEN because Wine cannot create its server directory. No tags, releases, pushes, dependencies, fixtures, or gate rules were changed.
