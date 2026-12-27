Resolve retained review findings while preserving bulk statistics implementation and tests.
Check Cargo package exclusions against the declared source head and owner authorization.
Correct Go formatting and run affected gate steps; the factory runs the complete gate.
Reproduced gofumpt failure in go/cgo/bulk_stats.go; applied gofumpt without changing behavior.
Cargo.toml contains only the three owner-authorized package exclusions; all statistics tests remain in the repository and gate.
Both Go formatters now report no files. All 22 focused Rust statistics tests pass; page checks and fixture integrity pass.
Building the C library for Go race tests and Java statistics replay; checking crate package exclusions next.
Java bulk/statistics/plain-overload tests pass. Staticcheck hit a read-only home cache; rerunning with a workspace cache.
Go lint found excessive complexity and a signed-to-unsigned conversion in the retained statistics test. Split assertions into subtests and subtract unsigned counts; all assertions remain.
Verified Cargo.toml against raw declared-base blob: only the three explicitly authorized repository-test exclusions differ. No dependency or implementation change.
Subtests still counted toward gocyclo complexity, so moved histogram and statistics-only assertions to a test helper; no assertion was removed.
Offline crate packaging passes; running the packaged core-statistics test and final Go checks.
