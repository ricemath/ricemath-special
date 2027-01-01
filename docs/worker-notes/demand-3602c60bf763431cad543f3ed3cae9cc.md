I will inspect the verification followups and retained binding failure.
I will reproduce the failure before changing the relevant test or implementation.
I will preserve the existing scope and use focused checks; the factory runs the full gate.
The retained failure is an unrounded oracle below the f32 range; Rust replay already handles absolute underflow rounding. I will require exact rounded values for Python subnormal references and keep normal-value bounds unchanged.
The first pytest run could not collect because the C shared library had not been built. The offline release build is running; the new underflow regression is ready against the original comparison before applying the repair.
