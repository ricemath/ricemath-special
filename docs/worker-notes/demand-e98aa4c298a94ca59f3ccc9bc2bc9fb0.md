Inspect the repository rules and current merge state.
Resolve CHANGELOG.md while preserving both entries.
Reproduce the Bessel and C binding failures with focused gate steps.
Fix the observed cause, then run checks for affected callers; do not run the full gate.
Verified checkout path; CodeGraph index has no code symbols, so file discovery will use literal searches. The merge also carries base changes in integer Bessel, wasm and the gate.
Resolved the changelog conflict by retaining both Bessel binding announcements and the MSRV fix. Started the R gate step; reported bessel-real lines resemble progress rather than assertion failures.
R gate step is building from scratch. Running C Bessel/zero replay and generator checks independently; no numerical changes are justified without a failing assertion.
R Bessel tests pass (476 expectations). Actual R replay failures concern complex function routing and export coverage; the optional R generator invocation also exposed unsupported header parsing (i1). Investigating only the R integration touched by the bindings.
Confirmed regression: regenerated C table changed complex C2 entries to scalar D2, risking a two-value write into one allocation. Restoring the existing dispatch shapes in the generator and extending R header coverage for the Bessel bindings.
R generator now handles existing complex and integer signatures and regenerates successfully. Added R reference replay for I/K and both single-precision families so coverage is backed by calls, rather than names alone.
Expanded Bessel reference checks pass (1480 expectations so far). Full C API suite is running. Preserved original float-to-double output conversion and Dirichlet argument error fields while syncing generator templates.
Full R gate step passed: FAIL 0, WARN 0, SKIP 0, PASS 2585 (23.8 s). Running final regression for complex result lengths and the full C API suite; the full project gate remains reserved for the factory.
Full C API suite passed. The final R test used an unsupported expect_length info argument; removed it and rerunning. Optional generator lint finds existing template line lengths; checking new diagnostics before finalizing.
Final validation: R gate step passed with FAIL 0 / WARN 0 / SKIP 0 / PASS 2595 (22.6 s); full ricemath-special-capi cargo test passed. C header generation, R regeneration reproducibility, cargo fmt, user-text check and git diff --check passed.
Optional Ruff check of r/tools/gen_r.py reports template line lengths and its existing multiline string style; this path is outside the gate Python lint file set. No lint suppressions were added.
Completed: preserved both changelog conflict entries, repaired the R source generator and regenerated its files, and backed Bessel export coverage with reference tests in both precisions. The factory must run the full project gate; no git write, publish or deployment was performed.
