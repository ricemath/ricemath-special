# Changelog

Release notes for users of ricemath-special.

## Unreleased

- Excel add-in: `tools/gate.sh` now checks that each C function with an uncertainty form has a `_U` function in the add-in (`tests/xll_uncertain_coverage.rs`). See docs/excel-xll.md.
- Go: every function with a `_u` or `_propagate` form in the C header has a `U` or `Propagate` form in `go/`. The gate runs `tests/go_uncertain_coverage.rs`, which fails when one form is missing.
