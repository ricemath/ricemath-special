Port erfcx and inverse erf into the existing generic Ada library.
Read the plan, provenance, source modules, and existing Ada tests first.
Add failing Ada coverage before implementation, then run focused tests and the project gate.
Keep changes in Ada plus this required work record; preserve fixture files and generated data.
Read existing Ada erf helpers and replay harness; Rust modules contain eleven public functions, so the 400-line limit may require the packet's continuation boundary after erfcx.
Added AUnit replay and property tests first, then the six-function erfcx package; fixed a SPARK annotation compile error. The Ada gate skips AUnit discovery here, so build and run its project explicitly.
- 2026-12-15T10:30:41Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: ada/tests/erfcx_tests.adb, ada/tests/erfcx_tests.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-6287bf99de4144fbb9ad134c8d2d4af5.md.
