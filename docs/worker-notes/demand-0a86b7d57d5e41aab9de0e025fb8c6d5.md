This attempt addresses the post-check line-budget finding for the Go polygamma port.
I will inspect the existing implementation and tests, reuse shared helpers, and keep the change within 400 lines.
I will preserve numerical behavior, run focused Go tests, and run tools/gate.sh.
The existing port has 628 lines; I am consolidating repeated test assertions and lookup tables while retaining fixture replay and API coverage.
