# SPECIAL-X01-STRUVE-FUNCTIONS-OLD-PLAN-SE-ADAPL

Review failed because `tools/gate.sh` exits 1: `gnatformat --check` reports `ricemath_special-struve.adb` is not correctly formatted. The expansion doc already lists H0, H1, L0, L1 as built, and Ada/Perl files are already in the tree.

Plan: reformat the Ada Struve body to match gnatformat, confirm the Ada and Perl Struve tests still agree with the existing fixtures, then rerun the gate until its last line is GATE GREEN. Do not change the Petri net, gate steps, or fixtures by hand.
Rewrote ada/ricemath_special-struve.adb from gnatformat --pipe. gnatformat --check -P ada/ricemath_special.gpr now exits 0. Next: gnatcheck, Ada tests, Perl tidy, then tools/gate.sh.
