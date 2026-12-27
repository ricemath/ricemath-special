Inspect the repository rules and current merge state.
Resolve CHANGELOG.md while preserving both entries.
Reproduce the Bessel and C binding failures with focused gate steps.
Fix the observed cause, then run checks for affected callers; do not run the full gate.
Verified checkout path; CodeGraph index has no code symbols, so file discovery will use literal searches. The merge also carries base changes in integer Bessel, wasm and the gate.
