Plan: fix Go lint sites (errcheck in tests, gocritic unnamedResult, govet shadow) by reading listed lines, then wrap long Python lines in generators without changing output.
Baselines in tools/lint do not list these files at base (tsc clean, ruff-baseline empty), so no baseline edits expected.
- Start: reading go sites.
- Done: Go sites fixed (named results, pointer receivers, errcheck via must1/mustParseFloat helpers in go/lint_helpers*_test.go, shadow). Python vb/cobol wrapped, gen_r Q001 fixed. Left: gen_r.py E501 (C/R template lines; wrapping changes generated files; generator already raises KeyError i1 at base), exactFirst hugeParam (callers in uncertain_tail.go), zeta_complex hugeParam, fieldalignment. go test/vet/golangci/check_lints/check_fixtures pass.
