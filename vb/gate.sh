#!/usr/bin/env bash
# Visual Basic: build the example and the tests over the C# assembly, run both, compare the page output.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

export DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
lib="$PWD/target/release/libricemath_special_capi.so"

echo "== Visual Basic: C library"
cargo build --release --offline --locked -p ricemath-special-capi
test -f "$lib" || { echo "Visual Basic: $lib is missing" >&2; exit 1; }

# The replay data is committed under tests/data and tests/fixtures: the same files that the C# step reads.
# No command writes them, so this step reads no file that an earlier step left.
echo "== Visual Basic: example from the page"
mkdir -p target/vb target/vb/nosrc
awk '/^```vb$/ {f=1; next} f && /^```$/ {exit} f {print}' vb/README.md > target/vb/Program.vb
awk '/^```text$/ {f=1; next} f && /^```$/ {exit} f {print}' vb/README.md > target/vb/example.expected
test -s target/vb/Program.vb || { echo "Visual Basic: no example on vb/README.md" >&2; exit 1; }
test -s target/vb/example.expected || { echo "Visual Basic: no output on vb/README.md" >&2; exit 1; }

echo "== Visual Basic: restore without a package source, build with warnings as errors"
for project in csharp/src/RiceMath.Special.csproj vb/tests/RiceMath.Special.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$project" --nologo -v q -p:RestoreSources="$PWD/target/vb/nosrc"
  dotnet build "$project" -c Release --no-restore --no-incremental -warnaserror --nologo -v q
done

echo "== Visual Basic: tests"
RICEMATH_SPECIAL_LIB="$lib" \
  dotnet target/vb/RiceMath.Special.Vb.Tests/bin/Release/net10.0/RiceMath.Special.Vb.Tests.dll

echo "== Visual Basic: complete user-page example, exact output"
RICEMATH_SPECIAL_LIB="$lib" \
  dotnet target/vb/Example/bin/Release/net10.0/Example.dll > target/vb/example.actual
diff -u target/vb/example.expected target/vb/example.actual
echo "Visual Basic: gate passed"
