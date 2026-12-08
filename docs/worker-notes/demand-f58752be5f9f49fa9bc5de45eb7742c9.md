# Worker notes: SPECIAL-MUTANTS-9 (second run)
Prior run left tests/mutants_9_erf_incomplete_gamma.rs and the doc: 1 killed, 6 equivalent, 2 not caught.
Plan: try to kill erf.rs:56 and incomplete_gamma.rs:221 (step count via test module or f64 bits), else
document them precisely; then rerun cargo mutants on the files and tools/gate.sh.
