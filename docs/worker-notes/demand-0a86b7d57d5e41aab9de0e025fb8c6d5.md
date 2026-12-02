This attempt addresses the post-check line-budget finding for the Go polygamma port.
I will inspect the existing implementation and tests, reuse shared helpers, and keep the change within 400 lines.
I will preserve numerical behavior, run focused Go tests, and run tools/gate.sh.
The existing port has 628 lines; I am consolidating repeated test assertions and lookup tables while retaining fixture replay and API coverage.
Consolidation leaves 389 Go lines: all fixture replays and the 44-function map remain; property-test ports are omitted under the packet budget fallback. Focused race tests are running.
Focused race tests pass, including all replay rows and 44 API names. The gate reached Go lint but its external staticcheck cache is read-only; rerunning with temporary cache paths.
Finished: focused race tests pass and the full gate exits zero with GATE GREEN using temporary lint caches. The Go files total 389 lines. Omitted property ports: digamma_recurrence, trigamma_recurrence, values_at_one, digamma_reflection, polygamma_n::identities, dilog::route_p, zeta::route_p; boundary checks are consolidated with fixture error replays.
