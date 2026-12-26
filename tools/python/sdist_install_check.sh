#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the source package in a new virtual environment outside the repository, with no built
# C library, checks that the ctypes layer loaded the pyo3 module file, then runs the replay test.
set -euo pipefail
[ "$#" = 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
SDIST_DIR=$(cd "$1" && pwd)
RESULTS=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
ARCHIVES=("$SDIST_DIR"/*.tar.gz)
[ "${#ARCHIVES[@]}" = 1 ] && [ -f "${ARCHIVES[0]}" ] || { echo "expected one .tar.gz in $SDIST_DIR" >&2; exit 1; }
TMP=$(mktemp -d)
trap 'find "$TMP" -mindepth 1 -delete 2>/dev/null; rmdir "$TMP" 2>/dev/null || true' EXIT
unset RICEMATH_SPECIAL_LIB PYTHONPATH
python3 -m venv --system-site-packages "$TMP/venv"
PY="$TMP/venv/bin/python"
# The source package has no vendor/ folder: point each `[patch.crates-io]` path for ricemath-core at the
# checked copy of the repository (absolute path), in a patched copy of the package.
mkdir "$TMP/unpacked" "$TMP/patched"
tar -xzf "${ARCHIVES[0]}" -C "$TMP/unpacked"
CORE="$ROOT/vendor/generated/num-core"
while IFS= read -r manifest; do
  sed -i -E "s|^(ricemath-core = \\{ path = )\"[^\"]*vendor/generated/num-core\"|\\1\"$CORE\"|" "$manifest"
done < <(find "$TMP/unpacked" -name Cargo.toml)
PKG=$(basename "${ARCHIVES[0]}")
(cd "$TMP/unpacked" && tar -czf "$TMP/patched/$PKG" -- *)
ARCHIVES=("$TMP/patched/$PKG")
if "$PY" -c 'import maturin' 2>/dev/null; then
  "$PY" -m pip install --quiet --no-deps --no-build-isolation "${ARCHIVES[0]}"
else
  (cd "$TMP/unpacked"/*/ && maturin build --quiet --release --offline --out "$TMP/wheels")
  "$PY" -m pip install --quiet --no-deps --no-index --find-links "$TMP/wheels" pyrmathspecial
fi
mkdir "$TMP/run"
cd "$TMP/run"
SITE=$("$PY" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
[ ! -e "$SITE/pyrmathspecial/_lib" ] || { echo "the install has _lib/" >&2; exit 1; }
PYTHONDONTWRITEBYTECODE=1 "$PY" -c '
import pathlib
import pyrmathspecial._native as native
module = native._module_file()
assert module is not None and module.is_file(), module
assert "_native_pyo3" in module.name, module
assert pathlib.Path(native.LIB._name) == module, (native.LIB._name, module)
'
PYTHONDONTWRITEBYTECODE=1 RICEMATH_SPECIAL_REQUIRE_PYO3=1 RICEMATH_SPECIAL_RESULTS="$RESULTS" \
  "$PY" -m pytest -q -p no:cacheprovider --rootdir . "$ROOT/python/tests/test_replay.py"
echo "sdist install check: ok"
