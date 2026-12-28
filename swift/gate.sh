#!/usr/bin/env bash
# Swift package gate: generator check, build with warnings as errors, tests, example against the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

echo "Swift: generated files are current"
python3 -I tools/gen_swift.py --check

echo "Swift: build the C library"
cargo build --release --offline --locked -p ricemath-special-capi
ROOT="$PWD"
LIB="$ROOT/target/release"
test -f "$LIB/libricemath_special_capi.so"
mkdir -p target/swift

FLAGS=(--package-path swift --scratch-path "$ROOT/target/swift" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$LIB" -Xlinker -rpath -Xlinker "$LIB")

echo "Swift: tests"
swift test "${FLAGS[@]}" 2>&1 | tee target/swift/test.log
count=$(grep -Eo 'Executed [0-9]+ tests?' target/swift/test.log | tail -n 1 | grep -Eo '[0-9]+' || true)
if [ -z "$count" ] || [ "$count" -lt 1 ]; then echo "Swift: no test ran" >&2; exit 1; fi
if grep -Eq 'with [1-9][0-9]* failures?|skipped' target/swift/test.log; then
  echo "Swift: a test failed or was skipped" >&2; exit 1
fi
echo "Swift: $count tests ran"

echo "Swift: example against the page"
swift build "${FLAGS[@]}" --product RiceMathSpecialExample
python3 -I - <<'PY'
import re
import subprocess
import sys
from pathlib import Path

page = Path("swift/README.md").read_text(encoding="utf-8")
code = re.search(r"<!-- example:begin -->\s*```swift\n(.*?)```", page, re.S)
want = re.search(r"<!-- output:begin -->\s*```text\n(.*?)```", page, re.S)
if not code or not want:
    sys.exit("Swift: the page has no example or no output block")
source = Path("swift/Sources/RiceMathSpecialExample/main.swift").read_text(encoding="utf-8")
if source != code.group(1):
    sys.exit("Swift: the example program differs from the example of the page")
run = subprocess.run(
    ["target/swift/debug/RiceMathSpecialExample"], capture_output=True, text=True, check=False,
    env={"LD_LIBRARY_PATH": "target/release"})
if run.returncode != 0 or run.stdout != want.group(1):
    sys.exit(f"Swift: example output differs from the page:\n{run.stdout}{run.stderr}")
print("Swift: example output equals the page")
PY
echo "Swift: ok"
