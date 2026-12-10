# Contributing

The Go code is a port. The behaviour comes from the Rust crate and from `spec/` in this repository. Start a change there.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh`. It runs all checks and ends with `GATE GREEN`.

## Format and lint

The gate runs `gofumpt -l go`, `goimports -l go`, `staticcheck ./...` and `golangci-lint run ./...`. The lint rules are in `.golangci.yml`. The lists of the format tools must be empty.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository root. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-special/issues.
