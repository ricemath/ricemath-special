I will inspect the six missed boundary mutations and the six timeout mutations.
I will add tests only where observable behavior differs, and document equivalent cases from code facts.
I will use the repository fixtures or exact mathematics and leave production code unchanged.
I will run focused Rust tests and the declared project gate.
Inspected all listed locations; four boundary mutations are unreachable equalities, and the ratio test combined both operand directions. Split it into independent exact recurrence checks; focused tests and the first mutation sweep are running.
Both independent gamma-ratio recurrence tests pass on the real code. Added public signed-zero contracts and documented four equivalent mutations plus the six loops without explicit iteration caps; the full mutation sweep and gate are running.
All four new tests passed in 0.01 seconds per focused binary. The mutation tool enumerates 623 mutants, so I am also running just the two threshold operators to establish the kills promptly while the sweep continues.
The first gate stopped in a prerequisite regression test with ENOSPC. The focused mutation regex matched no entries, so I am correcting it using the tool's enumerated names and checking filesystem capacity before rerunning validation.
The no_std unit tests also pass. The temporary filesystem is nearly full, but the checkout disk has ample room; rerunning the gate and exact threshold mutation checks with TMPDIR under target avoids unrelated temporary-space failures.
Stopped the broad sweep after eight outcomes because its observed runtime exceeds the session budget; a sandbox launch also failed with temporary-space exhaustion. Waiting for the focused mutation checks and the gate rerun.
The gate rerun passed all 66 prerequisite tests after moving temporary files to target. The full sweep is stopped; focused threshold mutation builds and the full Rust test suite are still running.
- 2026-12-13T19:48:43Z launcher: no commit for 61 s; 480 s elapsed. Files changed so far: docs/mutants/13-polygamma-gamma-ratio.md, docs/worker-notes/demand-6e67bd32e86f40ac8c71cf4ae4559dbe.md, src/gamma_ratio.rs, tests/mutants_13_polygamma_gamma_ratio.rs.
- 2026-12-13T19:50:00Z launcher: no commit for 64 s; 556 s elapsed. Files changed so far: docs/mutants/13-polygamma-gamma-ratio.md, docs/worker-notes/demand-6e67bd32e86f40ac8c71cf4ae4559dbe.md, src/gamma_ratio.rs, tests/mutants_13_polygamma_gamma_ratio.rs.
Verified the source diff against the named baseline: changes are confined to gamma_ratio's test module. The rerun passed specs, fixture integrity, rustdoc and formatting, and is waiting on the Cargo build lock; the broad mutation sweep still needs an extended run.
- 2026-12-13T19:52:10Z launcher: no commit for 61 s; 686 s elapsed. Files changed so far: docs/mutants/13-polygamma-gamma-ratio.md, docs/worker-notes/demand-6e67bd32e86f40ac8c71cf4ae4559dbe.md, src/gamma_ratio.rs, tests/mutants_13_polygamma_gamma_ratio.rs.
