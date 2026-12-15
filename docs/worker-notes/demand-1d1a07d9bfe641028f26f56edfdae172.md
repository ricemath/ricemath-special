I will update the release workflow to use the organisation token only in the publish step.
I will first update the workflow checks and prove they reject the current OIDC form and misplaced tokens.
I will keep changes within the workflow, its tests, and this required work record.
I will run the focused Node checks and the declared project gate without publishing or using the network.
The updated release check failed against the original OIDC workflow as expected; added job-scope and second-step token rejection cases, then applied the requested workflow change.
All 69 prerequisite Node tests passed, including both misplaced-token cases; the full offline gate passed workflow and static checks and is now running build validation.
- 2026-12-15T01:38:41Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/worker-notes/demand-1d1a07d9bfe641028f26f56edfdae172.md.
The gate passed clippy and C/JavaScript/Python/shell lint; Rust test compilation is still in progress with no reported failure.
Standard Rust tests and the validation-report check passed; the gate is compiling the no_std host tests next.
The no_std tests, documentation checks, microcontroller build and C smoke test passed; continuing the gate through bindings and packaging checks.
WebAssembly replay passed all 8055 rows with equal bits; Python package tests passed (83 passed, 3 skipped), and the offline Python wheel build is underway.
The wheel built offline and all 16 installed-wheel tests passed; the gate is now checking the Python native module.
Python native-module checks and all 164 tests passed; the full gate is now running Go validation.
The gate stopped at Go staticcheck because its default cache is read-only; rerunning the same gate with XDG_CACHE_HOME under target so caches stay writable inside the checkout.
The full gate rerun is progressing with the writable target cache; workflow checks and Rust test suites have passed again so far.
The rerun passed Rust, C, WebAssembly and installed-wheel tests again; it is rebuilding the Python native module before Go validation.
The cache adjustment resolved the environment failure: Go staticcheck and golangci-lint passed with zero issues; race-detector tests and benchmarks are next.
Go race-detector tests and benchmarks passed; the gate is checking the platform cross builds next.
Go cross builds passed. The rerun then stopped at the existing standalone-module gate step because git archive produced no usable tar archive; checking the launcher restriction before final reporting.
Final: workflow and tests are complete; all 69 focused tests pass and git diff --check is clean. Full gate remains blocked at the standalone Go check: git archive exits zero but emits an archive with a bad header checksum (also rejected by Python tarfile). No out-of-scope gate change was made and nothing was published.
