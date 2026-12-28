#!/usr/bin/env bash
# Gate of the PHP package: generated files, build of the C library, syntax, tests, page example.
set -euo pipefail
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
here="${BASH_SOURCE[0]}"
case "$here" in */*) cd "${here%/*}/.." ;; *) cd .. ;; esac
fail() { echo "error: $*" >&2; exit 1; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || fail "PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"
php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);' || fail "the PHP extension ffi is not loaded"
echo "== PHP $(php -r 'echo PHP_VERSION;'): generated files are up to date"
python3 -I tools/gen_php.py --check
echo "== PHP: build the C library"
cargo build --release --offline --locked -p ricemath-special-capi
lib="$PWD/target/release/libricemath_special_capi.so"
[ -f "$lib" ] || fail "the C library was not built: $lib"
mkdir -p target/php
# The replay reads the committed tables in tests/data, as the Java replay does: no data step is needed.
echo "== PHP: syntax of each file"
for f in php/src/*.php php/tests/*.php; do php -l "$f" >/dev/null || fail "syntax: $f"; done
export RICEMATH_SPECIAL_LIB="$lib"
for t in coverage errors loader replay page; do
  echo "== PHP: test $t"
  php -d ffi.enable=1 -d error_reporting=E_ALL -d display_errors=stderr "php/tests/$t.php"
done
echo "PHP: all tests passed"
