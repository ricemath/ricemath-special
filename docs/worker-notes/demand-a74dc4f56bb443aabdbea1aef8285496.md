Continue SPECIAL-UNCERTAIN-REST-2 from the declared base without changing its plan.
Reproduce retained C tuple-coverage and uncertainty-guide failures, then repair their causes.
Keep plain function results and existing uncertainty methods unchanged; use focused Rust and generator checks.
Do not run the full gate in this session; report concrete acceptance evidence and remaining merge validation.
The C checker already includes the tuple-output exceptions from the retained review; focused reproduction is running. The function guide still gives hyp1f1_regularized_u an inaccurate measured-parameter description and omits its warning/corner fields.
Reproduction: gate_checkers passed all 14 tests; uncertainty_guide failed at hyp1f1_regularized. Added the missing warning/corner descriptions to the rest-group guide lines and corrected the exact a/b parameters. Next: rerun the guide and numerical uncertainty tests with mw-test.
Generator check reports 87 forms tested with zero stale files; bibliography and page checks pass. The first mw-test invocation duplicated its configured --offline flag, so reran using only explicit Rust test paths and --full. Checking downstream generated language pages for drift.
mw-test now passes: 14 checker regressions, 4 guide tests, 87 fixed-seed Monte Carlo/bit-identity tests, and 2 analytic-slope checks. No numerical implementation change was needed. Running relevant documentation/coverage regressions plus formatting and focused clippy.
Formatting and focused clippy pass; generator, number-form, spec, bibliography, and page checks pass. Documentation examples found a missing release C shared library prerequisite, not a source regression; build that library locally, then rerun the focused documentation/coverage set.
