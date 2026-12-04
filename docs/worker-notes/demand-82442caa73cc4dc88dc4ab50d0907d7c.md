Review the existing XLL documentation harness and reduce the C change to the 400-line budget.
Preserve example comparison, registered-function coverage, and negative checks.
Run focused XLL checks and the declared project gate; leave all edits on disk for the launcher.
Merged block comparison helpers and folded prose checks into the document scan; retained mismatch diagnostics and EOF handling.
Reduced docs.c from 109 to 93 lines (16 removed); focused compile and full gate are running.
Focused C compile passes; runtime hit Wine runtime-directory permissions, and gate hit staticcheck cache permissions. Retrying with writable local caches.
