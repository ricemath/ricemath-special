#!/usr/bin/env bash
# Run from the repository root. Keep all build output under target/ada.
# The tools are required by the require_tool loop of tools/gate.sh; no step is skipped here.
set -euo pipefail
step() { printf '\n== %s\n' "$*"; }

export RICEMATH_ADA_OBJ="$PWD/target/ada"
step "Ada: build with warnings as errors (ada/)"
gprbuild -j2 -P ada/ricemath_special.gpr -q
step "Ada: gnatformat --check"
gnatformat --check -P ada/ricemath_special.gpr
step "Ada: gnatcheck"
gnatcheck -P ada/ricemath_special.gpr -rules -from=ada/gnatcheck.rules
step "Ada: gnatprove level 2 (silver) on the SPARK units"
gnatprove -P ada/ricemath_special.gpr --level=2 --report=fail -j2
step "Ada: AUnit tests for Float and Long_Float"
gprls -P aunit >/dev/null 2>&1 || { echo "gate: ERROR: required library aunit is not installed" >&2; exit 1; }
gprbuild -j2 -P ada/tests/ricemath_special_tests.gpr -q
"$RICEMATH_ADA_OBJ/bin/test_runner"
