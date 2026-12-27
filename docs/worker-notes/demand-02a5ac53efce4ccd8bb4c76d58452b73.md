Inspect the reported XLL coverage failures and the branch merge conflict.
Keep the Bessel C binding behavior and both changelog intents.
Change only the coverage integration required by this repair.
Run focused tests and applicable gate steps; the full gate is reserved for the factory.
Reproduced both XLL coverage failures: twelve new Bessel declarations lack worksheet registrations. Resolved CHANGELOG.md by keeping both release notes; next extend existing scalar and array wrappers.
Both Rust XLL coverage suites now pass (six tests). Added scalar zeros, paired arrays and measured real-order wrappers; extending the C harness to verify values, shapes and invalid counts before cross-build and lint.
C binding reference and error suite passes all nine tests in 0.19 seconds. Windows static-library build started; next compile the XLL and run its existing Wine harness with the added Bessel checks.
All 25 focused Rust Bessel tests and fixture manifest check pass. XLL syntax compilation passes with gate warnings; line-range gate extraction hit a shell syntax error, so running the declared XLL commands directly.
First explicit link used fallback native libraries and failed on Windows futex symbols. Retrying with the exact native libraries printed by cargo rustc, including dbghelp and synchronization; source syntax checks remain green.
Cross-link succeeded with cargo native libraries. GCC analyzer caught two-element test arrays passed to the shared three-input dispatcher; padded the new measured test arguments and deviations before retrying all XLL gate steps.
