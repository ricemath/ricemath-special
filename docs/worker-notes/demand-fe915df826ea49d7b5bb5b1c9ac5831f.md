# SPECIAL-X01-STRUVE-FUNCTIONS-OLD-PLAN-SE-ADAPL

Review failed because `tools/gate.sh` exits 1: `gnatformat --check` reports `ricemath_special-struve.adb` is not correctly formatted. The expansion doc already lists H0, H1, L0, L1 as built, and Ada/Perl files are already in the tree.

Plan: reformat the Ada Struve body to match gnatformat, confirm the Ada and Perl Struve tests still agree with the existing fixtures, then rerun the gate until its last line is GATE GREEN. Do not change the Petri net, gate steps, or fixtures by hand.
Rewrote ada/ricemath_special-struve.adb from gnatformat --pipe. gnatformat --check -P ada/ricemath_special.gpr now exits 0. Next: gnatcheck, Ada tests, Perl tidy, then tools/gate.sh.
gnatcheck exits 0. Library and test builds succeed. Perl Special.pm already matches perltidy; 04-struve.t was rewritten to match it.
Ada Struve test raised CONSTRAINT_ERROR in fixture_reader Replay: the table has a1 only, and Row(0) was used for missing a2 and a3. Treating a missing argument column as absent. Rebuilding the tests next.
- 2026-12-17T16:37:09Z launcher: no commit for 61 s; 195 s elapsed. Files changed so far: .gitignore, AGENTS.md, README.md, ada/ricemath_special-struve.adb, docs/ada.md, docs/c-api.md, docs/excel.md, docs/logs/gate-run.log, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md.
- 2026-12-17T16:38:11Z launcher: no commit for 60 s; 257 s elapsed. Files changed so far: .gitignore, AGENTS.md, README.md, ada/ricemath_special-struve.adb, docs/ada.md, docs/c-api.md, docs/excel.md, docs/logs/gate-run.log, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md.
- 2026-12-17T16:39:50Z launcher: no commit for 60 s; 355 s elapsed. Files changed so far: .gitignore, AGENTS.md, README.md, ada/ricemath_special-struve.adb, docs/ada.md, docs/c-api.md, docs/excel.md, docs/logs/gate-run.log, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md, docs/perl.md.
- 2026-12-17T16:41:57Z launcher: no commit for 63 s; 483 s elapsed. Files changed so far: .gitignore, AGENTS.md, README.md, ada/ricemath_special-struve.adb, ada/tests/fixture_reader.adb, docs/ada.md, docs/c-api.md, docs/excel.md, docs/logs/gate-run.log, docs/matlab.md, docs/pages/functions.md, docs/pages/under-construction.md.
