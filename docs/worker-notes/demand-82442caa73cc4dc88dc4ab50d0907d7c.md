Task: document the Excel XLL and check its documented names and example through the C harness.
Read repository rules and existing XLL interfaces before edits.
Write the failing documentation check first, then the guide and single README bullet.
Run focused harness checks and tools/gate.sh; leave changes on disk for the launcher.
Read XLL registration, ABI, replay and gate: 44 UDFs; gate includes C checks through harness.c. CodeGraph has no matching indexed source, so read the named files directly. Windows compiler, Rust target and wine are installed.
Wrote docs.c first and included it in harness.c; building focused Windows harness before the guide exists to prove the missing-document failure.
Initial manual link omitted Rust native synchronization libraries; switched to the gate native-static-libs discovery. No protected files changed.
Focused Windows harness compiles with strict gate flags. Wine cannot create its server directory under read-only /run/user/1001; XDG_RUNTIME_DIR override did not help. Checking a sandbox-local runtime route.
Added guide with all 44 registered names, units, errors, owner unblock steps, declaration licence and exact gate routes. README gains only its XLL bullet. Bubblewrap can bind a workspace runtime directory over read-only /run/user/1001 without changing the host.
Focused Wine run prints the example from exported UDFs and rejects an empty output block at its first line. Added prose checks for unsigned/unblock/owner/declaration requirements. Running full gate and negative document checks.
Positive, altered-example and missing-guide Wine checks pass. Full gate stops at fixed lint suppression count because a second include suppression was added; removing unnecessary suppression and checking clang-tidy before continuing.
Confirmed README differs from dependency base only by the requested bullet. Full gate advances through fixed lint baseline, C/JS/Python/shell lint and Rust tests. The documentation fragment uses a named preprocessor include without adding a lint exception.
Named include also triggers clang-tidy. Kept the existing replay routines verbatim inside harness.c and used its one permitted include exception for docs.c; no baseline or replay.c edits.
Moved replay functions verbatim into the allowed harness file; clang-tidy checked again. Full gate has passed Rust/std/no_std/docs, C smoke, C examples, wasm type/fixture replay, and is running remaining binding checks.
Full gate reached Go lint, then staticcheck attempted to write its read-only home cache. Retrying unchanged gate with XDG_CACHE_HOME and Go lint caches under target/. Strict XLL clang-tidy passes; replay routines verified unchanged.
Retry uses only environment overrides for writable tool caches and a process-local Wine runtime bind; gate script and project configuration remain unchanged. All requested source and document changes are written.
Go lint now passes with target-local caches; full gate is running race-detector tests and benchmarks. No source changes needed for the cache or Wine environment restrictions.
- 2026-12-04T14:29:39Z launcher: no commit for 60 s; 518 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/worker-notes/demand-82442caa73cc4dc88dc4ab50d0907d7c.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
Gate passed Go cross-builds, all 778 Perl tests, MATLAB lint and 8055 MATLAB fixture rows with zero differences. Excel checks and final XLL checks remain.
XLL gcc and clang-tidy pass. Cppcheck flagged the compact comparison/error-report expression as always false on its reporting branch; replaced it with an explicit branch and will rerun the gate.
Cppcheck now passes after the explicit branch. Repeated full gate passes the cached core and binding checks and is approaching Excel/XLL again; no additional changes made.
Completed: unchanged tools/gate.sh exits 0 with last line GATE GREEN using workspace-local caches and process-local Wine runtime bind. XLL replay: 4057 f64 rows, zero differences. Final altered-example, missing/duplicate-function, unfinished-text and missing-unblock checks reject their mutations; restored guide passes. README has only its bullet; scope and whitespace checks pass. Changes left on disk for launcher.
