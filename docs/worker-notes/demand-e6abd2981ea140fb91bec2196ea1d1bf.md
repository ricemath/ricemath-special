I will inspect the C release integration test and any repository copies named by it.
I will correct the macOS C++ input and target-directory lookup while preserving the checks.
I will run the focused test and relevant lint/build checks, not the full gate due to the session limit.
The plain C++ compile call already uses the generated .cpp file in this checkout; I kept that correct behavior.
The library lookup now prioritizes CARGO_TARGET_DIR and checks both target-triple layouts after building.
Next I will run formatting, the focused C release integration test, and focused clippy.
The explicit CARGO_TARGET_DIR focused run passed all four c_release tests; target lookup worked outside repository target/.
Focused clippy and rustfmt checks pass; the complete gate was not run because this session explicitly forbids it.
Final: preserve the already-correct .cpp consumer path, record focused evidence, and leave gate execution to the factory.
