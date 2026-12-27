Review the existing Bessel bindings and the reported Python wheel API mismatch.
Preserve the current branch, generated fixtures, and core Rust implementation.
Fix only demonstrated gaps and run the affected gate steps, including the wheel step.
Leave the full gate to the factory as required by this run’s time limit.
Inspected the Rust API notes and located the wheel gate step; checking whether the reported API test fix is already present.
The supplied base lacks all reported Bessel binding files. Implementing the C boundary first; the stale wheel finding cannot be applied until Python exports exist.
Added a failing C boundary test before implementation; next add exports using existing panic-catching helpers.
Plain C exports now compile and the missing-export regression passes. Adding reference replay and checking generated binding compatibility before selecting a safe stopping boundary.
Added common-table replay for plain C functions, both precisions, pair outputs, and zero buffers. Running focused C tests, strict clippy, and page/header checks.
Corrected the empty-buffer expectation to match the C contract and split replay from edge checks for the lint limit. Wheel build and installation are running offline.
