I will compare the current platform workflows with the pinned template copies.
I will preserve the wheel replay and publish job, and resolve platform test issues.
I will run focused tests and the declared project gate, without changing the plan.
The new workflow contract failed on the missing musl job. Copied the pinned templates and retained the existing wheel publish job and replay tests; included the ctypes libraries before wheel builds.
The workflow contract now passes. Updated old layout assertions, added Python launch SKIP handling, and replaced the wasm string-address check with a byte comparison. Focused Rust and Node checks are running.
All 74 Node checks and the 16 Python-checker Rust tests passed. The wasm test exposed an unnecessary qualification; fixed it and started the full gate.
The wasm tests pass, and all three checker test binaries pass with python3 absent while printing SKIP. The full gate found a quote-sensitive PyPI trigger check; adjusting the template trigger spelling to match the repository contract.
The gate now passes workflow, PyPI, fixture, spec, formatting and clippy checks. Verified the wheel publish job is byte-for-byte unchanged from 51cdac296402; corrected the copied documentation to describe the existing crate release job.
The full gate has reached workspace tests after passing the C, JavaScript, Python and shell lint steps. Template copies retain the supplied SHA-256 hashes; no remote runner jobs are executed in this offline run.
Workspace tests, C archive workflow tests, and all wasm tests passed. The gate is checking no_std mode and then the remaining language bindings; waiting for its final status.
The full gate reached Python tests and found one old wheel-matrix assertion: its user-page table lists seven platforms, while the template has nine. Reviewing the test-only adaptation permitted by step 3; the new workflow matrix remains unchanged.
Adapted the wheel-documentation test to check all documented platforms remain supported after matrix renames and expansion. The separate compiled-wheel test still checks the complete nine-platform matrix. Restarted the gate with this final test change.
The final Python package tests passed (87 passed, 4 existing backend skips), and maturin built the wheel. The gate continues with the installed compiled backend replay and the other bindings.
