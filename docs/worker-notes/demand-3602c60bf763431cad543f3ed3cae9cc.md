I will inspect the verification followups and retained binding failure.
I will reproduce the failure before changing the relevant test or implementation.
I will preserve the existing scope and use focused checks; the factory runs the full gate.
The retained failure is an unrounded oracle below the f32 range; Rust replay already handles absolute underflow rounding. I will require exact rounded values for Python subnormal references and keep normal-value bounds unchanged.
The first pytest run could not collect because the C shared library had not been built. The offline release build is running; the new underflow regression is ready against the original comparison before applying the repair.
Both the new regression and retained erfi_normal f32 replay failed with the original comparison. The repair now checks exact f32 rounding for subnormal references; focused Python and Rust verification suites are running.
Rust compatibility, sverif and normal suites pass via mw-test. mw-test does not dispatch this Python test (zero collected), so I switched to the gate's direct pytest invocation. Ruff found three boolean-positional arguments in the regression; changed them to keyword arguments.
The affected Python module passes all 68 tests in 0.70 s; Ruff and formatting pass. Preparing the two generated C/Rust result streams for the complete Python gate step; fixtures match their manifest and Cargo.toml is unchanged from the declared base.
Complete: the Python gate test step passes (213 passed, 5 skipped, 23.35 s), including the repaired replay and regression. Focused Rust tests, Ruff, formatting, fixture hashes and upstream inventory pass. Recorded proof in followups and the changelog; no full gate was run, as instructed.
