#!/usr/bin/env bash
# The R step of tools/gate.sh: build the C library, install r/ outside the tree, run testthat.
set -euo pipefail
cd "$(dirname "$0")/../.."
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
J="-j 2"
mkdir -p target
# A new folder for each run, so that no old object or library is used.
WORK=$(mktemp -d "$PWD/target/r-XXXXXX")
mkdir "$WORK/lib" "$WORK/pkg"
cp -R r/. "$WORK/pkg/"
cargo build --offline --locked $J --quiet --release -p ricemath-special-capi
cargo run --offline --locked $J --quiet -p ricemath-special-wasm --example fixture_results > "$WORK/results.tsv"
cargo run --offline --locked $J --quiet -p ricemath-special-wasm --example fixture_results -- --extra > "$WORK/extra.tsv"
# The R tools. Their folder goes first in PATH only after the cargo commands, because it also holds a
# C compiler, and a system R can be a different installation.
if [ -x "$HOME/.local/rlang/bin/Rscript" ]; then export PATH="$HOME/.local/rlang/bin:$PATH"; fi
# Checked here, not in the tool list of tools/gate.sh: that list is the fixed set of
# gate-prerequisites.mjs.
command -v R >/dev/null 2>&1 || fail "required tool R is not installed"
command -v Rscript >/dev/null 2>&1 || fail "required tool Rscript is not installed"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
RICEMATH_SPECIAL_INCLUDE="$PWD/capi/include" RICEMATH_SPECIAL_LIBRARY="$PWD/target/release/libricemath_special_capi.a" \
  R CMD INSTALL --preclean --library="$WORK/lib" "$WORK/pkg" > "$WORK/install.out" 2>&1 \
  || { cat "$WORK/install.out"; fail "R CMD INSTALL failed"; }
R_LIBS="$WORK/lib" RICEMATH_SPECIAL_RESULTS="$WORK/results.tsv" RICEMATH_SPECIAL_EXTRA="$WORK/extra.tsv" \
  RICEMATH_SPECIAL_DATA="$PWD/tests/data" RICEMATH_SPECIAL_HEADER="$PWD/capi/include/ricemath_special.h" \
  RICEMATH_SPECIAL_README="$PWD/r/README.md" \
  Rscript -e 'library(testthat); library(ricemathspecial); test_dir("r/tests/testthat", package = "ricemathspecial", load_package = "installed", stop_on_failure = TRUE)'
