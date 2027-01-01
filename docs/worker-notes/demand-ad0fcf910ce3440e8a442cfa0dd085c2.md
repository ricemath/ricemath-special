I will inspect the Fortran bindings, generators, and replay coverage for the 34 requested functions.
I will preserve the C ABI and core results, and make generated changes through their generators.
I will run focused Fortran, coverage, page, and generator checks; the full gate is reserved for factory validation.
The existing generators append C bindings and measured overloads; coverage currently excludes all requested nominal families. I will remove those exceptions first and verify failure, then extend the generators and replay tests.
The strengthened coverage test failed for all 26 nominal functions as expected. Added generator entries for their C ABI shapes and direct measured wrappers; compiling the generated module now before replay tests.
The generated module compiles and nominal/propagation coverage now passes. Added a Fortran replay program for all requested families, registry boundaries, invalid inputs and measured outputs; building the C library for execution.
Recognizing public subroutines also exposed a stale exception for the already implemented bulk_stats_merge; removed that exception to strengthen coverage. Next run replays and update the Fortran usage page.
Language coverage and page checks pass; all 34 names left the generated gap list. First replay execution stopped on table parsing, so added explicit parse diagnostics and bounds checks before continuing numerical validation.
Generator and page checks remain green. Generated the native fixture-results input required by the existing Fortran suite; running the full Fortran package tests next with the release C library.
Replay reached documented unsupported Kummer regions. Matched the existing Rust test contract: those rows must return NoValue with the documented unsupported reason; supported rows retain numerical checks. Packing now includes each final table point too.
The new replay passes 5,920 oracle rows, including expected unsupported regions. Page/self-tests pass. Addressing generator formatting warnings and checking all existing Fortran tests and generator reproducibility next.
Re-running the Fortran package without the accidental dummy path argument. The new replay is green; generator lint is clean. Running the Rust Fortran page/example and language-parity tests with mw-test as well.
The existing Fortran replay, uncertain, error, Airy/Bessel and stable tests pass with gate inputs. The Airy generator intentionally exits with “already generated”; the append generators are being checked separately for byte-identical replay.
