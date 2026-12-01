Implement the beta row using the existing module method and gamma helpers.
Write replay and property tests first and confirm they fail on the stub.
Keep edits within the beta module, beta tests, spec status, and required worker notes.
Run focused Rust tests and the declared gate; preserve generated fixtures and shared code.
Confirmed the new beta tests fail with unresolved imports on the stub; implemented the three documented cases and spec status, then moved to focused verification.
Focused beta tests passed: all four replay counts matched and all five property/input tests passed in 0.02 seconds; full gate is checking both feature modes and documentation.
Finished: tools/gate.sh exited 0 with GATE GREEN, including default/no_std tests, doctests, clippy, fixture/spec checks, and the installed microcontroller target build. Protected shared paths have no diff; only beta files and this required notes file were edited.
