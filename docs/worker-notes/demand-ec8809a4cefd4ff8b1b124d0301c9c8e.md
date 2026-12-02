Implement optional cgo wrappers over the existing C ABI; keep pure Go the default.
Write fixture agreement, error isolation, and benchmark tests before wrappers.
Limit product edits to go/cgo and docs/go.md; preserve fixtures and gate configuration.
Run focused Go checks, benchmarks, and the declared project gate.
Header confirms 21 numeric functions (42 precision variants); wrote table-driven agreement, argument-name, concurrent-call tests and four benchmarks first.
Confirmed tests fail before wrappers with undefined exported functions; implemented all 42 wrappers with per-call detail and encoded argument mapping; building static C library and running race tests.
