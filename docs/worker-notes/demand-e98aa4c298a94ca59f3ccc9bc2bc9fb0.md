Inspect the repository rules and current merge state.
Resolve CHANGELOG.md while preserving both entries.
Reproduce the Bessel and C binding failures with focused gate steps.
Fix the observed cause, then run checks for affected callers; do not run the full gate.
Verified checkout path; CodeGraph index has no code symbols, so file discovery will use literal searches. The merge also carries base changes in integer Bessel, wasm and the gate.
Resolved the changelog conflict by retaining both Bessel binding announcements and the MSRV fix. Started the R gate step; reported bessel-real lines resemble progress rather than assertion failures.
R gate step is building from scratch. Running C Bessel/zero replay and generator checks independently; no numerical changes are justified without a failing assertion.
