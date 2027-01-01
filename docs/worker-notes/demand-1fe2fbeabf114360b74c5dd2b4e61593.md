Check the eleven named language gaps against existing APIs and replay coverage.
Record existing alternate names without duplicating implementations.
Add any missing functions and language-local tests, then regenerate gap lists.
Run focused language and coverage checks; leave the full gate to factory validation.
CodeGraph index is empty. Existing merge and Dirichlet APIs cover five gaps; add six catalogue wrappers and replay tests.
Catalogue wrappers added; initial Go test failed on missing wrappers as required. Gap generator removed all eleven names. mw-test fails passing --collect-only to Cargo; use direct focused language commands.
Go catalogue oracle replay and merge tests pass. Page and language checks pass. Java compile found a field/accessor mismatch in the new test; corrected it. C# build and Rust parity tests underway.
Java BindingTest and BulkStatisticsTest pass, including catalogue oracle replay and summary merge. C# builds with zero warnings; Go cgo package passes. Finishing formatting, documentation and gap monotonicity checks.
