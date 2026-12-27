I will resolve the launcher merge conflicts while preserving both binding additions.
I will inspect the Python public API and stub mismatch and add a regression check if needed.
I will run focused gate steps for the changed files; the full gate is reserved for the factory.
No git metadata writes, external sources, fixtures, or live services will be used.
Resolved six textual conflicts by preserving both additions; keep.rs will be regenerated. Found the wheel API check omits the new shared ctypes Bessel namespace.
Regenerated keep.rs from merged exports; shell syntax passes. Updated API regression to verify shared Bessel exports and stub parameter names; compiling C library and running XLL coverage.
Python lint/format, page checker, user-text checker, keep generator and shell syntax passed. Initial XLL coverage failed for the three documented pair/vector omissions; added explicit scalar alternatives and reran coverage.
Focused Rust checks now pass: gate_checkers (8), XLL family coverage (3), uncertainty coverage (3). C ABI replay is passing so far; wheel build and ctypes suite are running.
C/Python builds continue with two-job limits; checking both merged Fortran/COBOL test paths next. No remaining conflict markers were found.
Fortran/COBOL focused gate steps are running. Reviewing XLL merged declarations before the Windows harness; the launcher snapshots explain why the unstaged diff is small.
ctypes suite passed (208 passed, 5 optional pyo3 skips); C Bessel ABI suite passed all 8 tests. Built the abi3 wheel; now running installed-wheel API, replay, Bessel and pyo3 tests, plus strict XLL compilation and analysis.
Fortran fpm tests and all four COBOL executables passed, including both Bessel and incoming special-extra replays. pyo3 clippy passed; strict XLL compilation/static analysis passed so far; starting Wine harness.
Installed wheel API/stub regression passed, but additional Bessel wheel replay found 3 exception-class failures (621 passed). Shared ctypes Bessel errors must use the advertised pyo3 classes when that backend is active; fixing this before final rerun.
Fixed Bessel error translation with all C fields preserved, and added Bessel replay to the installed-wheel gate step. Wine found three zero-UDF test failures: merged family sweep used fractional zero indices only; routed zero UDFs to integer cases and added invalid-index edges.
Final wheel and Wine reruns are in progress after the two fixes; rerunning ctypes tests and changed-file lint/static analysis to verify fallback behavior and merged harness together.
Installed-wheel replay/API/Bessel/pyo3 suite passed: 624 tests in 6.02 seconds. Wine harness passed with 174 registrations and zero failures. Finishing source fallback, final diagnostics, and optimized C ABI replay.
Final fallback suite passed (208 passed, 5 pyo3-only skips). Python/Rust format, Python lint, XLL clang-tidy/cppcheck, page/user-text checks, shell syntax, and keep.rs generation all passed. All seven launcher conflicts are marker-free; full gate intentionally left to the factory.
Completed: optimized C Bessel ABI replay passed all 8 tests in 5.91s; final gate/XLL Rust checks passed all 14 tests and clippy passed. git diff --check passed. Both merge sides remain represented; all focused checks are green, with the full gate reserved for the factory.
