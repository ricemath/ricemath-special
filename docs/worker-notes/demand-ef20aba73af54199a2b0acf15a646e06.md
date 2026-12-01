I will inspect the merged beta complement implementation, tests, spec, and oracle generator.
I will preserve the incomplete beta behavior and restrict changes to the task's named files.
I will run the focused Rust tests, resolve any failures, and run tools/gate.sh.
Focused complement, incomplete-beta, and inverse tests passed (19 tests); base already has the exact midpoint shortcut. Updated complement guidance to the new API; next verify base failure and full gate.
