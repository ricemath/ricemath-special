Start: fix gate failures (pyo3 count 156!=132, R tests 2 fail, perlcritic, ruff baseline). Plan: inspect each.
R step: running r/tools/gate_step.sh to see 2 failures
perl 06 test rewritten for perlcritic; R step passes; checking ruff baseline
- 2026-12-25T17:19:53Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: CHANGELOG.md, README.md, ada/ricemath_special-stable.adb, ada/ricemath_special-stable.ads, ada/tests/stable_tests.adb, ada/tests/stable_tests.ads, ada/tests/test_runner.adb, cobol/README.md, csharp/README.md, docs/ada.md, docs/c-api.md, docs/excel.md.
final: perl 06 fixed; R, pyo3, ruff, lint, gen_keep verified locally; full gate not run
