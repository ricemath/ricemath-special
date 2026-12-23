I will resolve the retained uncertainty API review findings within the existing packet scope.
I will first check the spec coverage for the implemented public functions and reproduce the failure.
I will preserve the plain API and generated fixtures, then run focused checks and the declared project gate.
Reproduced 30 missing-spec errors; added four uncertainty specs and generated named oracle rows for both public forms without weakening the checker. Expanded replay to check every measured wrapper and exact-input bits; focused Rust checks are running.
All eight uncertainty tests and spec checker regressions pass. Full gate reaches lint but reports oracle diagnostics; plain API scope coverage also exposed missing generated inventory entries for the new wrappers. I will fix those without changing the plain pins or relaxing checks.
Focused checks now pass: 8 gate-checker tests, 5 plain-API tests and 8 uncertainty tests. Regenerated the scope inventory from its generator and fixed oracle docstring/line-length lints; full gate now passes spec, page, Rustdoc, formatting, clippy and lint-standard checks and continues into C validation.
