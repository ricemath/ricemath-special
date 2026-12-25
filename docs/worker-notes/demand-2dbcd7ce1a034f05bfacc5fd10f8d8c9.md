Start: inspect state vs base, find why gate failed (Cargo.toml missing, plain_bad.c, go lint).
Checked: staticcheck, golangci-lint (0 issues), go test ./... and standalone copy pass at HEAD; ada gprbuild ok; wasm test needs wasm build (not run). No code change needed.
