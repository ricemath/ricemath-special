This attempt addresses the reported wasm number-form generator typing and duplicate-body findings.
I will inspect repository rules and the existing generator, then reuse its shared entry point where appropriate.
I will check generated output stability and run focused tests and lint commands; the full gate is reserved for the factory.
Inspected both generators; wasm duplicated the C write/check loop and used possibly missing numeric parses. Added a checked Fraction parser and delegated wasm CLI handling to the parameterized C entry point, preserving generated contents.
Focused wasm tests passed for 173 functions and 534 indexed calls, including coverage and exact-input errors. Pyright now reports zero errors or warnings for both generators, and both generated-output checks pass. Running repository lint checks and fixture replay next.
