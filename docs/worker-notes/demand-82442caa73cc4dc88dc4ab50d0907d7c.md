Review the existing XLL documentation harness and reduce the C change to the 400-line budget.
Preserve example comparison, registered-function coverage, and negative checks.
Run focused XLL checks and the declared project gate; leave all edits on disk for the launcher.
Merged block comparison helpers and folded prose checks into the document scan; retained mismatch diagnostics and EOF handling.
Reduced docs.c from 109 to 93 lines (16 removed); focused compile and full gate are running.
Focused C compile passes; runtime hit Wine runtime-directory permissions, and gate hit staticcheck cache permissions. Retrying with writable local caches.
- 2026-12-04T14:35:49Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/worker-notes/demand-82442caa73cc4dc88dc4ab50d0907d7c.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
Also inlined the inventory scan and shortened redundant documentation to leave budget room for required worker notes; all checks remain.
Lint rejected the initial inlining for cognitive complexity; restored scan helpers and kept the unified block comparator. Condensed build prose without dropping required content.
Final C lint passes; six native comparator cases pass, including changed output, bad fences, truncation and EOF. Final Windows harness compile is running; full gate is progressing.
Finished: C compile, clang-tidy, cppcheck, six comparator cases and 44-function inventory pass; full gate reaches Wine but fails on read-only /run/user/1001/wine, so no GATE GREEN.
