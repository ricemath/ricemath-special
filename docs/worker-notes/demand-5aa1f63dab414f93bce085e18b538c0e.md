I will check the existing C API documentation, example, smoke checks and gate against the work packet.
I will change only the named task paths and this required worker record.
I will verify the example output, exercise the deliberate mismatch, and run the project gate.
The launcher owns commits; validation results and task exceptions will be recorded here.
The prior head already contains the example, gate step, changelog and PLAN updates; README lost its C section. Added the owner-authorized heading expectation first to demonstrate the missing-section failure, then will restore the section and tighten domain/detail checks.
Correction after inspecting the untruncated README: its C section already exists; only the test expectation was stale. The original heading test fails and the authorized one-line update passes. Documented explicit inverse/beta domains and all detail bit names, and strengthened success checking to cover all 208 bytes after pre-filling them.
