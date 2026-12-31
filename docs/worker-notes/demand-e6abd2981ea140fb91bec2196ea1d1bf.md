I read PLAN.md and capi/tests/c_release.rs; both reported failures are present in the test source.
I will update archive lookup for CARGO_TARGET_DIR and compile a separate .cpp consumer with c++.
I will inspect mirrored release checks and run only the focused capi release test plus relevant formatting/checks.
Focused capi c_release tests passed with CARGO_TARGET_DIR=/tmp/ricemath-special-target (4 passed); cargo fmt --all -- --check and git diff --check passed.
The task changes are complete: separate .cpp plain consumer and target-dir aware archive discovery; no test was disabled.
