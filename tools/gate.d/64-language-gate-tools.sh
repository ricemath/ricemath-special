set -euo pipefail
bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done
red=0
for pair in 'kotlin/gate.sh kotlinc' 'php/gate.sh php' 'swift/gate.sh swift' 'vb/gate.sh dotnet'; do
  set -- $pair
  script=$1
  tool=$2
  output=$(PATH="$bin" bash "$script" 2>&1) && status=0 || status=$?
  if [ "$status" -ne 1 ] || ! printf '%s\n' "$output" | grep -Fx "MISSING TOOL: $tool" >/dev/null; then
    echo "Language gate missing-tool check failed: $script (status $status)" >&2
    printf '%s\n' "$output" >&2
    red=1
  fi
  if grep -n 'S[K]IPPED' "$script" >/dev/null; then
    echo "Language gate still contains a skipped check: $script" >&2
    red=1
  fi
done
if [ "$red" -ne 0 ]; then exit 1; fi
echo "Language gate missing-tool checks passed"
