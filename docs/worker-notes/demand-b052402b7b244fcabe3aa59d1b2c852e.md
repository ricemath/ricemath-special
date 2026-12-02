Implement the authorized ctypes package and one-argument bindings over the existing C ABI.
Read the plan and C contract, then begin with failing package tests.
Keep changes within the named package, gate, and AGENTS paths; preserve generated fixtures.
Run focused Python checks and the full project gate; record results here.
Initial package test failed on the missing module as intended. Added ABI declarations, per-call errors, generated wrappers and public stubs; next validate lint and Rust bits.
Focused ctypes checks now include Rust-captured bit comparisons, documented output, error detail, public stubs, version and missing-library subprocess behavior. Resolving strict ruff findings before the full gate.
All 28 focused pytest cases pass in 0.31 seconds. Compacting declarations to keep the entire change below 400 added lines, then running the full gate.
Strict ruff lint passes; pytest verifies all 22 wrappers, and the full gate has passed fixture, spec, Rust formatting/clippy and initial lint checks.
Full gate has passed Rust tests and validation report comparison; no_std checks are running. Extended invalid-input coverage to both precisions and checked keyword calls.
Complete: full tools/gate.sh exited 0 with GATE GREEN; both Python steps ran and all 29 pytest cases passed in 0.27 seconds. No Cargo or generated-fixture changes were made.
