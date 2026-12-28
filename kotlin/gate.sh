#!/usr/bin/env bash
# Gate of the Kotlin package: build the C library, the Java classes and the Kotlin layer, run the tests.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { echo "FAILED: Kotlin: $*" >&2; exit 1; }
command -v javac >/dev/null 2>&1 || fail "javac is not installed"
command -v java >/dev/null 2>&1 || fail "java is not installed"
kotlinc_real="$(readlink -f "$(command -v kotlinc)")"
stdlib="$(dirname "$(dirname "$kotlinc_real")")/lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $(dirname "$stdlib")"

python3 -I tools/gen_kotlin.py --check || fail "the generated files differ: run python3 -I tools/gen_kotlin.py"

cargo build --release --offline --locked -p ricemath-special-capi
lib="$PWD/target/release/libricemath_special_capi.so"
out=target/kotlin
mkdir -p "$out/java" "$out/classes" "$out/tests" "$out/example"

# The replay data: the same C reference program as the Java step of tools/gate.sh.
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include java/src/test/c/reference.c \
  -L target/release -lricemath_special_capi -lm -o "$out/reference"
LD_LIBRARY_PATH=target/release "$out/reference" > "$out/reference.tsv"

javac --release 22 -d "$out/java" java/src/main/java/com/ricemath/special/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" kotlin/src/main/kotlin/com/ricemath/special/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/tests" kotlin/src/test/kotlin/*.kt

cp="$out/java:$out/classes:$out/tests:$stdlib"
run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.special.lib="$lib" -cp "$cp" "$@"
}
run TestMainKt coverage
run TestMainKt replay "$out/reference.tsv"
run TestMainKt errors
run TestMainKt page

# The example of the page: compile it, run it and compare its output with the page.
python3 -I tools/gen_kotlin.py --example "$out/example"
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example" "$out/example/Example.kt"
run -cp "$cp:$out/example" ExampleKt > "$out/example/actual.txt"
diff "$out/example/expected.txt" "$out/example/actual.txt" || fail "the example of the page gives other output"
echo "Kotlin: tests and the example of the page passed"
