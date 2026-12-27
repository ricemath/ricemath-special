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
The exact XLL gate block now cross-builds with -Werror and is running clang-tidy/cppcheck. Both coverage suites also pass in no_std mode, and changelog assertions confirm both entries and no conflict markers.
Clang found the same dispatcher width issue in scalar-zero tests and rejected two nested conditional expressions. Padded scalar arguments and replaced nested expressions with simple assignments; rerunning the XLL block.
Final source and documentation checks find no conflict markers or whitespace errors. Rebuilt the Windows DLL and harness; waiting for lint and Wine runtime results before final handoff.
XLL build, clang-tidy, cppcheck, coverage and all fixture replays pass. Wine harness reports two assertion failures in new checks; added assertion line diagnostics to locate and correct them.
Both failures came from assuming all pair boundary cases return #NUM!. Replaced those assumptions with exact C-result comparisons, including the C error-kind mapping; running the complete focused XLL gate block again.
Complete: all focused XLL gate steps pass, including Windows build, clang-tidy, cppcheck and Wine (183 registrations, zero failures; all reference replays zero differences). Rust coverage passes in std/no_std; nine C binding and 25 Rust Bessel tests pass; fixture manifest and whitespace checks pass. Full gate intentionally left to the factory as instructed.
