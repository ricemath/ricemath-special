Implement Perl part 3 using the existing FFI table and error records.
Read the repository plan, provenance, C exports, and earlier Perl tests before edits.
Write failing coverage first, then add the 21 functions and their f32 twins with POD.
Check missing C exports against the row exception and run the focused tests and project gate.
Found 13 missing C functions; the explicit exact-fix exception permits appended exports, generator/header/docs and C smoke checks. Integer orders require typed ABI handling.
- 2026-12-03T10:48:50Z launcher: no commit for 61 s; 216 s elapsed. Files changed so far: docs/worker-notes/demand-eec7f0327f95419fb11b3b0fd2b279fc.md, perl/t/03-part3.t.
Wrote failing export-count coverage first. Direct rustc could not resolve cached libm, so switched core-bit capture to a temporary cargo example. Added table entries, typed integer exports, generated-header support and C smoke checks.
Reference capture needed crate documentation on the temporary example; corrected it. Formatting tools need the same PERL5LIB as the gate. Focused Perl tests are running after the release C build.
Focused Perl tests passed: 726 assertions across parts 2 and 3 in under one second wall-clock as reported by prove. Direct Rust bits now cover all 21 functions twice in both precisions. Full gate started.
C smoke passed 128 checks. First gate stopped on new Python generator formatting diagnostics; correcting those without changing the lint baseline, then rerunning the gate.
Generator lint now passes and the rerun passed the lint-standard checks. Scope review against the actual checkout base shows 282 additions across the binding and explicitly permitted C support files, below the 400-line limit.
C lint rejected the expanded existing smoke helper for complexity; split the part 3 checks into a separate helper, preserving all checks and the existing lint threshold.
Perl critic passed for changed Perl files. The C helper split is complete; rerunning the unchanged full gate command to validate the final source.
- 2026-12-03T10:52:29Z launcher: no commit for 60 s; 435 s elapsed. Files changed so far: capi/include/ricemath_special.h, capi/src/lib.rs, capi/tests/smoke.c, docs/c-api.md, docs/worker-notes/demand-eec7f0327f95419fb11b3b0fd2b279fc.md, perl/MANIFEST, perl/lib/Math/RiceMath/Special.pm, perl/t/02-part2.t, perl/t/03-part3.t, tools/gen_capi.py.
Waiting for the full gate after the C smoke helper split; focused binding tests and Rust/C checks completed so far remain successful.
Full gate has passed C, JavaScript, Python and shell lint and moved into workspace tests. No lint baseline or gate changes were needed.
Workspace tests passed, including reference replay; the gate continued to no_std tests and remaining binding/package checks.
Gate passed Rust no_std, C smoke, WebAssembly replay (7196 rows), and all 66 Python package tests; it is now checking Go and Perl.
Gate stopped on staticcheck cache writes outside the sandbox, not a source diagnostic. Rerun with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/ and GOMAXPROCS=2, keeping the gate unchanged.
Full gate is rerunning with writable cache directories; code, tests, documentation and the generated header are complete.
Writable caches resolved the environment failure: Go staticcheck and golangci-lint now report zero issues. Gate is running race tests and final Perl checks.
Go race tests passed for the pure Go and cgo packages; cross builds are populating the fresh writable cache before the final Perl stage.
Finished: full tools/gate.sh exited 0 with final line GATE GREEN using writable cache paths. All 740 Perl assertions passed; changed Perl files passed syntax, POD, critic and tidy checks. No gate, fixture, core algorithm or dependency changes; no git writes or publication performed.
