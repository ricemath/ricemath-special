Review the existing Bessel bindings and the reported Python wheel API mismatch.
Preserve the current branch, generated fixtures, and core Rust implementation.
Fix only demonstrated gaps and run the affected gate steps, including the wheel step.
Leave the full gate to the factory as required by this run’s time limit.
Inspected the Rust API notes and located the wheel gate step; checking whether the reported API test fix is already present.
The supplied base lacks all reported Bessel binding files. Implementing the C boundary first; the stale wheel finding cannot be applied until Python exports exist.
Added a failing C boundary test before implementation; next add exports using existing panic-catching helpers.
Plain C exports now compile and the missing-export regression passes. Adding reference replay and checking generated binding compatibility before selecting a safe stopping boundary.
Added common-table replay for plain C functions, both precisions, pair outputs, and zero buffers. Running focused C tests, strict clippy, and page/header checks.
Corrected the empty-buffer expectation to match the C contract and split replay from edge checks for the lint limit. Wheel build and installation are running offline.
- 2026-12-27T10:08:11Z launcher: no commit for 60 s; 456 s elapsed. Files changed so far: capi/include/ricemath_special.h, capi/src/lib.rs, capi/tests/bessel_real_zeros.rs, docs/worker-notes/demand-83058eeb81fe48068cd2ffff8d40abc4.md, matlab/generated/+ricemath/+special/bessel_i_nu.m, matlab/generated/+ricemath/+special/bessel_i_nu_scaled.m, matlab/generated/+ricemath/+special/bessel_j_nu.m, matlab/generated/+ricemath/+special/bessel_j_prime_zero.m, matlab/generated/+ricemath/+special/bessel_j_zero.m, matlab/generated/+ricemath/+special/bessel_k_nu.m, matlab/generated/+ricemath/+special/bessel_k_nu_scaled.m, matlab/generated/+ricemath/+special/bessel_y_nu.m.
Recovered the prior C implementation, including all six uncertainty exports and their reference tests, while preserving current-base changes. Earlier complete language work is also available in history but exceeds a narrow wheel-only fix.
Recovered exact Git blobs after the command-output compressor truncated an attempted restoration; all affected files now contain complete source. The C stage includes every plain and uncertainty export; validating before handoff.
The complete C expansion passes nine reference and boundary tests in 0.10 seconds, strict clippy, lint policy, header consistency and page checks. Added a regression check for the documented C example output; language integration remains a continuation.
All existing C-library tests passed; the new ten-test Bessel suite finishes in 0.10 seconds. The host no_std check requires a different panic profile, so running the gate’s microcontroller static-library build instead. Final wheel rebuild is in progress.
Final wheel gate block passed all 16 tests against the rebuilt C library. No core, spec, oracle or fixture files were changed; checking remaining generated-wrapper and no_std results before stopping.
