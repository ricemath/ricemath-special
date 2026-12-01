I will inspect the merged beta complement implementation, tests, spec, and oracle generator.
I will preserve the incomplete beta behavior and restrict changes to the task's named files.
I will run the focused Rust tests, resolve any failures, and run tools/gate.sh.
Focused complement, incomplete-beta, and inverse tests passed (19 tests); base already has the exact midpoint shortcut. Updated complement guidance to the new API; next verify base failure and full gate.
Confirmed the new test fails on the base because beta_inc_c is absent; restored the implementation immediately. Regenerated both oracle files with the specified isolated interpreter; both reproduce exactly. Gate formatting, clippy, and lint checks passed; Rust suite is running.
Finished: tools/gate.sh ended GATE GREEN, including default/no_std tests, documentation, validation-report comparison, and thumbv7em-none-eabihf build. Protected paths and original incomplete-beta/inverse tests equal the merged base; no implementation failures remained.
