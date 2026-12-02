Implement the ten remaining C wrappers using the existing export macros and error details.
Read the project plan and wrapper/core contracts before changing capi/src/lib.rs.
Add Rust tests first, confirm they fail for missing exports, then add exports.
Run focused C API tests and the declared project gate; preserve the authorized scope.
- 2026-12-02T09:30:12Z launcher: no commit for 60 s; 366 s elapsed. Files changed so far: docs/worker-notes/demand-36548b46da544aac9ffb5e96595dea1a.md.
Read all C wrapper code and the ten core contracts; existing macros cover both new arities unchanged. Added shared precision tests for grids, errors/details, null precedence, and all 21 export pairs; checking the required missing-export failure next.
The tests failed on the base with missing-export compiler errors as required. Added ten export macro lines without changing the boundary helpers; made reference calls explicitly generic and started the focused C API test run.
All 16 focused C API tests passed in 0.03 seconds. The full gate is running; fixture integrity, spec consistency, function docs, and formatting have passed so far.
The gate passed clippy with warnings denied and all lint checks without a baseline change. Reviewed all ten export lines and both precision tables; the full workspace tests are building/running next.
Workspace tests and doctests passed, and the generated validation report matches the committed report. The gate is compiling the no_std host tests; documentation and target checks follow.
Finished: tools/gate.sh exited 0 with final line GATE GREEN, including workspace tests, clippy, no_std host tests, docs, and the microcontroller build. All requested wrappers and tests are complete; no lint baseline or dependency changes were needed.
