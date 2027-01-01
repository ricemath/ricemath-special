Check the eleven named language gaps against existing APIs and replay coverage.
Record existing alternate names without duplicating implementations.
Add any missing functions and language-local tests, then regenerate gap lists.
Run focused language and coverage checks; leave the full gate to factory validation.
CodeGraph index is empty. Existing merge and Dirichlet APIs cover five gaps; add six catalogue wrappers and replay tests.
Catalogue wrappers added; initial Go test failed on missing wrappers as required. Gap generator removed all eleven names. mw-test fails passing --collect-only to Cargo; use direct focused language commands.
Go catalogue oracle replay and merge tests pass. Page and language checks pass. Java compile found a field/accessor mismatch in the new test; corrected it. C# build and Rust parity tests underway.
Java BindingTest and BulkStatisticsTest pass, including catalogue oracle replay and summary merge. C# builds with zero warnings; Go cgo package passes. Finishing formatting, documentation and gap monotonicity checks.
C# complete test console passes and both format checks pass. Java strict compilation/Javadoc and all focused language replays pass. Verifying exact base gap bytes: the shell git shim shortens long lines, so use /usr/bin/git for this comparison. Staticcheck needs a writable cache under target/.
Finished: six catalogue wrappers, five documented alternate-name mappings, oracle replay and invalid-id tests, generated README and gap lists. Removed exactly 3 C#, 5 Go and 3 Java gaps; zero additions. Go cgo/Dirichlet tests, vet/staticcheck, Java binding/merge/Javadoc, C# console/format, Rust parity (5 tests), coverage/page checks and diff checks pass. Full gate deliberately left to factory as required.
