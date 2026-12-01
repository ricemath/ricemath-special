Document the 17 scoped public functions, preserving summaries and all executable code.
Use repository specifications and implementations for domains, errors, and examples.
Validate runnable examples and links, then run the declared project gate.
Checked specifications and existing docs; CodeGraph has no Rust symbols, so scoped reads supply source context.
Added Usage and See also sections for all 17 functions; kept summaries and existing doctest assertions, using root imports.
All 24 doctests passed. Rustdoc found ambiguous root function/module names and redundant targets; corrected link disambiguation.
Verified all 17 functions have the required section order, Usage at most eight lines, and root imports; stripped-rustdoc comparison proves executable source unchanged.
Default-feature tests, fixture checks, formatting, clippy, and validation-report comparison passed; gate is checking no_std next.
Completed: full tools/gate.sh ended GATE GREEN, including default/no_std tests, all 24 doctests, rustdoc warnings denied, and the microcontroller target build. Only scoped function rustdoc and this required work record changed.
