Resolve retained review findings while preserving bulk statistics implementation and tests.
Check Cargo package exclusions against the declared source head and owner authorization.
Correct Go formatting and run affected gate steps; the factory runs the complete gate.
Reproduced gofumpt failure in go/cgo/bulk_stats.go; applied gofumpt without changing behavior.
Cargo.toml contains only the three owner-authorized package exclusions; all statistics tests remain in the repository and gate.
