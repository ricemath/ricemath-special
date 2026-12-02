Implement the zeta family in the authorized module using the packet formulas.
Start with Rust tests that fail on the base; generate independent oracle data.
Preserve protected files and dependencies; run focused tests and the project gate.
The session index contains no Rust symbols; graph lookup returned no matches. Read the named module and existing oracle/test patterns directly; no external source code read.
Generated both oracle tables independently at 60 digits. Focused base test fails on missing zeta-family imports as expected; implementation and spec now written.
Focused oracle and property tests pass; generator passes Ruff. Added finite-range edges to check termination, tiny reflected arguments and the pole neighborhood before final gate validation.
A stronger near-zero test exposed cancellation in the reflected pole distance; supplying -s directly fixes it. Subnormal negative arguments now return the correct -1/2 limit. All four focused tests pass again.
Final review confirms protected paths match the original base. The gate is running on the corrected implementation; no dependency, shared helper or existing fixture edits were needed.
Gate reached GATE GREEN, including the microcontroller no_std build. Simplified the Bernoulli recurrence and combined edge tests; all focused tests and Ruff still pass. Re-running the gate after those final edits.
Final gate ends GATE GREEN. Delivered zeta, zetac and Hurwitz zeta, generated f64/f32 oracle tables, Rust identity/error/edge tests and implemented spec; protected paths match base and diff whitespace checks pass.
