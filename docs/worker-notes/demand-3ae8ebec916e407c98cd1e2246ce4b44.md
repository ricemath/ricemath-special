This attempt addresses the reported wasm number-form generator typing and duplicate-body findings.
I will inspect repository rules and the existing generator, then reuse its shared entry point where appropriate.
I will check generated output stability and run focused tests and lint commands; the full gate is reserved for the factory.
