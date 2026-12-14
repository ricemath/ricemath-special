#!/usr/bin/env bash
# Run from the repository root. Keep all build output under target/ada.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }

# Ada (ada/): every step prints one SKIPPED line when its tool is missing.
# The build output goes to target/ada, so the tree stays clean.
export RICEMATH_ADA_OBJ="$PWD/target/ada"
ada_have() {
  if command -v "$1" >/dev/null 2>&1; then return 0; fi
  printf 'SKIPPED: %s\n' "$1"
  return 1
}
step "Ada: build with warnings as errors (ada/)"
if ada_have gprbuild; then
  gprbuild -j2 -P ada/ricemath_special.gpr -q
fi
step "Ada: gnatformat --check"
if ada_have gnatformat; then
  gnatformat --check -P ada/ricemath_special.gpr
fi
step "Ada: gnatcheck"
if ada_have gnatcheck; then
  gnatcheck -P ada/ricemath_special.gpr -rules -from=ada/gnatcheck.rules
fi
step "Ada: gnatprove level 2 (silver) on the SPARK units"
if ada_have gnatprove; then
  gnatprove -P ada/ricemath_special.gpr --level=2 --report=fail -j2
fi
step "Ada: AUnit tests for Float and Long_Float"
if ada_have gprbuild && { gprls -P aunit >/dev/null 2>&1 || { printf 'SKIPPED: aunit\n'; false; }; }; then
  gprbuild -j2 -P ada/tests/ricemath_special_tests.gpr -q
  "$RICEMATH_ADA_OBJ/bin/test_runner"
fi

