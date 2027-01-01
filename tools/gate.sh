#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; fi
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ cargo cc clang-tidy cppcheck g++ gcc gnat gnatcheck gnatformat gnatprove go gofumpt goimports golangci-lint gprbuild mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 2>/dev/null || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 2>/dev/null || fail "required Perl module Test2::V0 is missing"
python3 -c 'import pytest' 2>/dev/null || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "checked copy of the shared number crate matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs
step "workflow actions are pinned by full commit hash"
node .github/workflows/gate-prerequisites.mjs --check-workflows .github/workflows

step "user package install lines do not pin registry versions"
python3 -I tools/check_install_lines.py --self-test
python3 -I tools/check_install_lines.py

step "workflows name no retired macOS runner (macos-13, macos-14)"
if grep -rnE 'macos-1[34]([^0-9]|$)' .github/workflows; then
  fail "a workflow under .github/workflows names a retired macOS runner (macos-13 or macos-14); use macos-15-intel or macos-15"
fi

step "action pins: full commit hashes, no nonexistent publish pin (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "workflows: before-script-linux changes the directory only in a subshell (standard-library check)"
python3 -I tools/check_before_script.py --self-test
python3 -I tools/check_before_script.py .github/workflows

step "npm.yml: tag-only publish with environment npm, manual run is a dry run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "wheels.yml: py-v tag trigger, PyPI publish job with trusted publishing (standard-library check)"
python3 -I - <<'PY'
import re
from pathlib import Path

PATH = ".github/workflows/wheels.yml"


def require(condition, message):
    if not condition:
        raise SystemExit(f"wheels.yml: {message}")


try:
    text = Path(PATH).read_text(encoding="utf-8")
except OSError as error:
    raise SystemExit(f"wheels.yml: {error}") from error

require(re.search(r"^on:\n  push:\n    tags: \['py-v\*'\]\n  workflow_dispatch:\n", text, re.M),
        "trigger must be tags py-v* and workflow_dispatch only")
require("'v*'" not in text and '"v*"' not in text, "the v* tag trigger must be removed")
require(text.count("id-token: write") == 1, "id-token: write must appear once, in publish only")

jobs_at = text.index("\njobs:\n")
parts = re.split(r"^  ([A-Za-z][\w-]*):\n", text[jobs_at:], flags=re.M)
jobs = dict(zip(parts[1::2], parts[2::2]))
require("publish" in jobs, "job publish is missing")
publish = jobs["publish"]
build_jobs = [name for name in jobs if name != "publish"]
require(build_jobs, "build jobs are missing")
for name in jobs:
    if name != "publish":
        require("id-token" not in jobs[name], f"job {name} must not use id-token")
require(re.search(r"^    needs: wheels$", publish, re.M), "publish must need the build job wheels")
require("if: startsWith(github.ref, 'refs/tags/py-v')" in publish, "publish must run only on refs/tags/py-v")
require("    environment:\n      name: pypi\n      url: https://pypi.org/p/pyrmathspecial\n" in publish,
        "publish environment must be pypi with url https://pypi.org/p/pyrmathspecial")
require("    permissions:\n      id-token: write\n      contents: read\n" in publish,
        "publish permissions must be id-token: write and contents: read")
require("pattern: wheels-*" in publish and "merge-multiple: true" in publish,
        "publish must download the wheels-* artifacts")
require("python/pyproject.toml" in publish and 'GITHUB_REF_NAME#py-v' in publish,
        "publish must check the version against the tag")
require("pyrmathspecial-*" in publish, "publish must check the dist file names")
require("pypa/gh-action-pypi-publish@" in publish and "packages-dir: dist" in publish,
        "publish must use pypa/gh-action-pypi-publish with packages-dir dist")
for number, line in enumerate(text.splitlines(), 1):
    if re.match(r"^\s*(?:-\s*)?uses:", line):
        require(re.search(r"uses: \S+/\S+@[0-9a-f]{40} # \S", line),
                f"line {number} is not pinned to a 40-hex commit with a version comment")
print("wheels.yml: publish job and pins checked")
PY

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise ValueError(message)


try:
    zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
    citation = Path("CITATION.cff").read_text(encoding="utf-8")
    fields = {}
    for line in citation.splitlines():
        match = re.fullmatch(
            r'\s*(?:-\s*)?(cff-version|title|license|orcid|doi|date-released):\s*(.*?)\s*',
            line,
        )
        if not match:
            continue
        key, value = match.groups()
        if key in {"orcid", "doi", "date-released"}:
            require(value == '""', f"CITATION.cff {key} must be empty")
        else:
            require(key not in fields, f"CITATION.cff repeats {key}")
            fields[key] = json.loads(value) if value.startswith('"') else value
    require(fields.get("cff-version") == "1.2.0", "CITATION.cff cff-version must be 1.2.0")
    require(bool(fields.get("title")), "CITATION.cff title is required")
    require(fields.get("license") == "MIT OR Apache-2.0", "CITATION.cff license mismatch")
    require(zenodo["title"] == fields["title"], "release titles must match")
    require(zenodo["license"] == "MIT OR Apache-2.0", "Zenodo license mismatch")
    for key in ("doi", "publication_date"):
        require(zenodo[key] == "", f"Zenodo {key} must be empty")
    require(isinstance(zenodo["creators"], list) and zenodo["creators"], "Zenodo needs creators")
    for creator in zenodo["creators"]:
        require(creator["orcid"] == "", "Zenodo creator orcid must be empty")
except (OSError, ValueError, KeyError, TypeError) as error:
    raise SystemExit(f"release files: {error}") from error
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import subprocess
import tarfile
import tempfile
from pathlib import Path

FIXED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/", "benches/")
# Paths outside the fixed list that a test or the build reads (the include key of Cargo.toml).
EXTRA = ("docs/guide/bulk-data.md",)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def allowed(path):
    if path in FIXED or path.startswith(FOLDERS):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


try:
    listed = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    raise SystemExit(f"crates.io package: cannot run cargo: {error}") from error
if listed.returncode != 0:
    raise SystemExit(f"crates.io package: cargo package --list failed:\n{listed.stderr}")
paths = [line.strip() for line in listed.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        raise SystemExit(f"crates.io package: path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        raise SystemExit(f"crates.io package: required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = Path(archive).stat().st_size
finally:
    Path(archive).unlink()
if size > LIMIT:
    raise SystemExit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: tests of the unpacked package, with only cargo, rustc and the C tool chain on PATH"
# A user who downloads the crate and runs `cargo test` in it must see green tests. ricemath-core 0.1.3
# is not on crates.io yet and cargo ignores [patch.crates-io] of a packaged manifest, so each call gets
# the patch with --config. The copy of vendor/generated/num-core into the unpacked folder is only for this test.
pkg_patch='patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
pkg_version=
while IFS= read -r pkg_line; do
  case "$pkg_line" in
    'version = "'*) pkg_version=${pkg_line#'version = "'}; pkg_version=${pkg_version%'"'}; break ;;
  esac
done < Cargo.toml
test -n "$pkg_version" || fail "cannot read the version of Cargo.toml"
cargo package --no-verify --allow-dirty --offline $J --config "$pkg_patch"
pkg_file="target/package/ricemath-special-$pkg_version.crate"
test -f "$pkg_file" || fail "$pkg_file was not made"
pkg_tmp=$(mktemp -d)
tar -xzf "$pkg_file" -C "$pkg_tmp"
pkg_dir="$pkg_tmp/ricemath-special-$pkg_version"
test -f "$pkg_dir/Cargo.toml" || fail "the unpacked package has no Cargo.toml"
mkdir -p "$pkg_dir/vendor/generated"
cp -R vendor/generated/num-core "$pkg_dir/vendor/generated/num-core"
mkdir "$pkg_tmp/bin"
for pkg_tool in cargo rustc cc gcc ld as ar; do
  case "$pkg_tool" in
    cargo | rustc) pkg_real=$(rustup which "$pkg_tool") ;;
    *) pkg_real=$(command -v "$pkg_tool") ;;
  esac
  test -n "$pkg_real" || fail "cannot find $pkg_tool for the package test"
  ln -s "$pkg_real" "$pkg_tmp/bin/$pkg_tool"
done
pkg_log="$pkg_tmp/test.log"
pkg_root=$PWD
# The target folder is named by the compiler version: build output of another compiler gives E0514.
pkg_rustc_id=$("$(rustup which rustc)" -vV | awk '/^(release|commit-hash):/ { printf "%s-", $2 }')
pkg_rustc_id=${pkg_rustc_id%-}
test -n "$pkg_rustc_id" || fail "cannot read the rustc version for the package test"
(
  cd "$pkg_dir"
  env PATH="$pkg_tmp/bin" CARGO_TARGET_DIR="$pkg_root/target/package-test-$pkg_rustc_id" RUSTDOC="$(rustup which rustdoc)" \
    cargo test --offline $J --config "$pkg_patch"
) 2>&1 | tee "$pkg_log"
awk '/^test result: ok\./ { n += $4 } END { exit !(n > 0) }' "$pkg_log" \
  || fail "the unpacked package ran no test"
rm -rf "$pkg_tmp"

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "NOTICE holds the licence texts of the crates in the compiled packages (standard-library check)"
python3 -I tools/third_party_notices.py --check

step "bulk table: every fitting function is in it, every entry has a citation or a listed gap (standard-library check)"
python3 -I tools/check_bulk.py
python3 -I tools/check_bulk.py --self-test

step "bibliography: register of sources and methods (standard-library check)"
python3 -I tools/bibliography.py --check

step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check

step "Uncertainty forms of the rest group: generated source and tests are current"
python3 -I tools/gen_uncertain_rest.py --check

step "python/pyproject.toml version equals the root Cargo.toml version (standard-library check)"
python3 -I tools/check_version.py

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$({ find capi -name '*.c' 2>/dev/null || true; } | sort)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$({ find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null || true; } | sort)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else for f in $JS_FILES; do node --check "$f"; done; fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
# Each old-prefix literal is split in two so this file does not name it; case-sensitive.
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo check at the minimum Rust version (rust-version of Cargo.toml)"
# The version is read from Cargo.toml; it is not written here a second time.
msrv=$(sed -n 's/^rust-version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
[ -n "$msrv" ] || fail "Cargo.toml has no rust-version"
if rustup toolchain list | awk '{print $1}' | grep -Eq "^${msrv}(\.[0-9]+)?-"; then
  RUSTUP_TOOLCHAIN="$msrv" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
  echo "minimum Rust version $msrv: cargo check was run"
elif [ "${CI:-}" = "true" ]; then
  fail "Rust toolchain $msrv (rust-version of Cargo.toml) is not installed; CI requires it"
else
  echo "minimum Rust version $msrv: toolchain not installed, cargo check was NOT run"
fi

step "cargo test"
cargo test --offline --locked $J --workspace
step "Go: every uncertainty form of the C header has a Go form (coverage test)"
cargo test --offline --locked $J --test go_uncertain_coverage

step "validation report equals docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_capi_uncertain.py --check
python3 -I tools/gen_capi_bessel.py --check
python3 -I tools/check_capi_uncertain.py --self-test
python3 -I tools/check_capi_uncertain.py
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-special-capi
mkdir -p target/capi
step "C library: header names against the shared library"
nm --dynamic --defined-only --format=posix target/release/libricemath_special_capi.so \
  | python3 -I tools/check_language_functions.py --exports
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_special_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: Bessel example and documented output"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/bessel.c target/release/libricemath_special_capi.a -ldl -lpthread -lm -o target/capi/bessel
awk 'f==0 && /^<!-- expected output of capi\/examples\/bessel.c -->$/ {f=1; next} f==1 && /^```text$/ {f=2; next} f==2 && /^```$/ {exit} f==2 {print}' docs/c-api.md > target/capi/bessel.expected
test -s target/capi/bessel.expected
target/capi/bessel > target/capi/bessel.actual
diff -u target/capi/bessel.expected target/capi/bessel.actual
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-special-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_special_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_special_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_special_capi -lm -o target/capi/example-shared
awk 'f==0 && /^<!-- expected output of capi\/examples\/example.c -->$/ {f=1; next} f==1 && /^```text$/ {f=2; next} f==2 && /^```$/ {exit} f==2 {print}' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.out
diff -u target/capi/example.expected target/capi/example.out
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.out
diff -u target/capi/example.expected target/capi/example-shared.out

step "basics: files, versions, workflows, links, words, package (standard-library check)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list and pkg-config file of the C archive"
BASICS_DIR=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-special-capi "$BASICS_DIR/capi.cdx.json"
test -s "$BASICS_DIR/capi.cdx.json"
mkdir -p "$BASICS_DIR/pkg/include" "$BASICS_DIR/pkg/lib"
cp capi/include/*.h "$BASICS_DIR/pkg/include/"
cp target/release/libricemath_special_capi.so "$BASICS_DIR/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_DIR/pkg" ricemath_special_capi
PKG_CONFIG_PATH="$BASICS_DIR/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_special_capi > "$BASICS_DIR/flags"
# shellcheck disable=SC2046
cc -std=c99 capi/examples/example.c $(cat "$BASICS_DIR/flags") -o "$BASICS_DIR/example"
LD_LIBRARY_PATH="$BASICS_DIR/pkg/lib" "$BASICS_DIR/example" > "$BASICS_DIR/example.out"
diff -u target/capi/example.expected "$BASICS_DIR/example.out"

# Java tools are required at the binding step, as with the other language-specific tools.
for tool in javac java javadoc jar; do
  require_tool "$tool"
done
step "Java: release 22, all compiler warnings as errors"
mkdir -p target/java/classes target/java/javadoc
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/special/*.java java/src/test/java/com/ricemath/special/*.java
step "Java: Javadoc with all documentation warnings as errors"
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/javadoc -sourcepath java/src/main/java com.ricemath.special
step "Java: C reference, header coverage, fixture replay, errors and four threads"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include java/src/test/c/reference.c -L target/release -lricemath_special_capi -lm -o target/java/reference
LD_LIBRARY_PATH=target/release target/java/reference > target/java/reference.tsv
java --enable-native-access=ALL-UNNAMED -Dricemath.special.lib="$PWD/target/release/libricemath_special_capi.so" -cp target/java/classes com.ricemath.special.BindingTest target/java/reference.tsv
step "Java: hypergeometric and polylog replay of the reference files, one invalid input"
java --enable-native-access=ALL-UNNAMED -Dricemath.special.lib="$PWD/target/release/libricemath_special_capi.so" -cp target/java/classes com.ricemath.special.HypergeometricTest
step "Java: uncertainty core types and Propagate methods"
java --enable-native-access=ALL-UNNAMED -Dricemath.special.lib="$PWD/target/release/libricemath_special_capi.so" -cp target/java/classes com.ricemath.special.UncertaintyCoreTest
java --enable-native-access=ALL-UNNAMED -Dricemath.special.lib="$PWD/target/release/libricemath_special_capi.so" -cp target/java/classes com.ricemath.special.UncertaintyOverloadTest
step "Java: reference table replay and plain-call overload resolution"
java --enable-native-access=ALL-UNNAMED -Dricemath.special.lib="$PWD/target/release/libricemath_special_capi.so" -cp target/java/classes com.ricemath.special.UncertaintyReferenceTest tests/data/uncertain_reference.tsv tests/data/uncertain_reference_newer.tsv 2>/dev/null
java --enable-native-access=ALL-UNNAMED -Dricemath.special.lib="$PWD/target/release/libricemath_special_capi.so" -cp target/java/classes com.ricemath.special.PlainAmbiguityTest
step "Java: bulk call, bad row, constant column"
java --enable-native-access=ALL-UNNAMED -Dricemath.special.lib="$PWD/target/release/libricemath_special_capi.so" -cp target/java/classes com.ricemath.special.BulkTest
java --enable-native-access=ALL-UNNAMED -Dricemath.special.lib="$PWD/target/release/libricemath_special_capi.so" -cp target/java/classes com.ricemath.special.BulkStatisticsTest
step "Java: loader precedence, packed jar, system path and missing-library diagnostics"
java --enable-native-access=ALL-UNNAMED -cp target/java/classes com.ricemath.special.LoaderTest "$PWD/target/release/libricemath_special_capi.so"
step "Java: Maven metadata and jar replay without loader overrides"
case "$(uname -m)" in
  x86_64|amd64) java_arch=x86_64 ;;
  aarch64|arm64) java_arch=aarch64 ;;
  *) fail "unsupported Java gate architecture" ;;
esac
mkdir -p "target/java/resources/native/linux-$java_arch"
cp target/release/libricemath_special_capi.so "target/java/resources/native/linux-$java_arch/"
bash java/package.sh
java_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml)
env -u RICEMATH_SPECIAL_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS \
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp "target/java/ricemath-special-$java_version.jar:target/java/tests" \
  com.ricemath.special.BindingTest target/java/reference.tsv
step "Java: complete user-page example, exact output"
awk '/^```java$/ {f=1; next} f && /^```$/ {exit} f {print}' java/README.md > target/java/Example.java
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/classes target/java/Example.java
awk '/^```text$/ {f=1; next} f && /^```$/ {exit} f {print}' java/README.md > target/java/example.expected
java --enable-native-access=ALL-UNNAMED -Dricemath.special.lib="$PWD/target/release/libricemath_special_capi.so" -cp target/java/classes Example > target/java/example.actual
diff -u target/java/example.expected target/java/example.actual

# The .NET SDK is required at the C# binding step. The gate installs nothing and uses no package source.
require_tool dotnet
export DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
step "C#: restore without a package source, build with warnings as errors (output under target/csharp)"
mkdir -p target/csharp
awk '/^```csharp$/ {f=1; next} f && /^```$/ {exit} f {print}' csharp/README.md > target/csharp/Program.cs
mkdir -p target/csharp/uncertain
awk '/^```csharp uncertain$/ {f=1; next} f && /^```$/ {exit} f {print}' csharp/README.md > target/csharp/uncertain/Program.cs
for project in csharp/src/RiceMath.Special.csproj csharp/tests/RiceMath.Special.Tests.csproj csharp/example/Example.csproj csharp/example-uncertain/ExampleUncertain.csproj; do
  dotnet restore "$project" --nologo -v q
  dotnet build "$project" -c Release --no-restore --no-incremental --nologo -v q
done
step "C#: dotnet format finds no change"
for project in csharp/src/RiceMath.Special.csproj csharp/tests/RiceMath.Special.Tests.csproj csharp/example/Example.csproj csharp/example-uncertain/ExampleUncertain.csproj; do
  dotnet format "$project" --verify-no-changes --no-restore
done
step "C#: header coverage, fixture replay, errors, loader message and four threads"
RICEMATH_SPECIAL_LIB="$PWD/target/release/libricemath_special_capi.so" \
  dotnet target/csharp/RiceMath.Special.Tests/bin/Release/net10.0/RiceMath.Special.Tests.dll
step "C#: complete user-page example, exact output"
awk '/^```text$/ {f=1; next} f && /^```$/ {exit} f {print}' csharp/README.md > target/csharp/example.expected
RICEMATH_SPECIAL_LIB="$PWD/target/release/libricemath_special_capi.so" \
  dotnet target/csharp/Example/bin/Release/net10.0/Example.dll > target/csharp/example.actual
diff -u target/csharp/example.expected target/csharp/example.actual
step "C#: uncertain user-page example, exact output"
awk '/^```text uncertain$/ {f=1; next} f && /^```$/ {exit} f {print}' csharp/README.md > target/csharp/uncertain.expected
RICEMATH_SPECIAL_LIB="$PWD/target/release/libricemath_special_capi.so" \
  dotnet target/csharp/ExampleUncertain/bin/Release/net10.0/ExampleUncertain.dll > target/csharp/uncertain.actual
diff -u target/csharp/uncertain.expected target/csharp/uncertain.actual
step "C#: NuGet package for this platform, version equal to Cargo.toml, replay from the local package folder only"
bash csharp/pack.sh
step "C#: no build output is tracked"
if git ls-files csharp | grep -E '(^|/)(obj|bin)/' ; then fail "a file of an obj or bin folder is tracked"; fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-special-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_special_wasm.wasm target/wasm/ricemath_special_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_special_wasm.wasm
node wasm/tests/measured.mjs target/wasm/ricemath_special_wasm.wasm
node wasm/tests/bulk.mjs target/wasm/ricemath_special_wasm.wasm
node wasm/tests/bulk-stats.mjs target/wasm/ricemath_special_wasm.wasm
node wasm/tests/airy-bessel.mjs target/wasm/ricemath_special_wasm.wasm
node wasm/tests/stable.mjs target/wasm/ricemath_special_wasm.wasm
node wasm/tests/distributions.mjs target/wasm/ricemath_special_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-special-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_special_wasm.wasm < target/wasm/fixture_results.tsv
node wasm/tests/fresnel_trig.mjs target/wasm/ricemath_special_wasm.wasm
RICEMATH_SPECIAL_WASM="$PWD/target/wasm/ricemath_special_wasm.wasm" node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_special_wasm.wasm > target/wasm/example.actual
awk 'f==0 && /^<!-- expected output of wasm\/js\/example.mjs -->$/ {f=1; next} f==1 && /^```text$/ {f=2; next} f==2 && /^```$/ {exit} f==2 {print}' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-special-wasm --example fixture_results > target/python/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-special-wasm --example fixture_results -- --struve > target/python/struve_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SPECIAL_LIB="$PWD/target/release/libricemath_special_capi.so" RICEMATH_SPECIAL_STRUVE_RESULTS="$PWD/target/python/struve_results.tsv" RICEMATH_SPECIAL_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "Python: maturin wheel (pyo3 module and ctypes layer) build, install, import and replay"
# maturin is required here, not in the tool list at the top: that list is the fixed set of
# gate-prerequisites.mjs. A missing maturin fails the gate; it is never a skip.
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is not installed (wheel step)"
WHEEL_ROOT=$PWD
rm -rf target/wheels target/wheel-venv target/wheel-run python/pyrmathspecial/_lib
# The wheel holds the C library of capi/ for the ctypes layer; python/.gitignore ignores this copy.
cargo build --offline --locked $J --quiet --release -p ricemath-special-capi
mkdir -p python/pyrmathspecial/_lib
cp target/release/libricemath_special_capi.so python/pyrmathspecial/_lib/
cp NOTICE python/NOTICE
(cd python && maturin build --quiet --release --offline --locked $J --target-dir "$WHEEL_ROOT/target/pyo3" --out "$WHEEL_ROOT/target/wheels")
rm -f python/NOTICE
rm -rf python/pyrmathspecial/_lib
WHEELS=$(find target/wheels -name 'pyrmathspecial-0.1.2-cp311-abi3-*.whl')
[ "$(printf '%s\n' "$WHEELS" | grep -c .)" = 1 ] || fail "expected exactly one pyrmathspecial abi3 wheel, found: $WHEELS"
[ "$(find target/wheels -name '*.whl' | wc -l)" = 1 ] || fail "unexpected extra wheel in target/wheels"
WHEEL_LIST=$(python3 -m zipfile -l "$WHEELS")
printf '%s\n' "$WHEEL_LIST" | grep '^pyrmathspecial/_lib/libricemath_special_capi' >/dev/null || fail "wheel has no pyrmathspecial/_lib/ C library"
printf '%s\n' "$WHEEL_LIST" | grep '^pyrmathspecial/_native_pyo3\.abi3\.so ' >/dev/null || fail "wheel has no pyo3 module"
printf '%s\n' "$WHEEL_LIST" | grep '^pyrmathspecial/_functions\.py ' >/dev/null || fail "wheel has no ctypes layer"
python3 -I - "$WHEELS" <<'PY' || fail "wheel licence files differ from the root files"
import sys
import zipfile
from pathlib import Path

archive = zipfile.ZipFile(sys.argv[1])
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    hits = [n for n in archive.namelist() if n.endswith(".dist-info/licenses/" + name)]
    if len(hits) != 1:
        sys.exit(f"wheel has no licenses/{name}")
    if archive.read(hits[0]) != Path(name).read_bytes():
        sys.exit(f"wheel {name} differs from the root file")
PY
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index "$WHEELS"
mkdir -p target/wheel-run
(cd target/wheel-run && env -u RICEMATH_SPECIAL_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
  "$WHEEL_ROOT/target/wheel-venv/bin/python" -c 'import pyrmathspecial as p, struct, sys; n = p._NATIVE_PYO3; sys.exit(0 if "/wheel-venv/" in p.__file__ and p._BACKEND_NAME == "pyo3" and n is not None and "/wheel-venv/" in n.__file__ and struct.pack("d", p.gamma(3.5)) == struct.pack("d", n.gamma(3.5)) else "installed compiled module is not in use")') || fail "installed compiled module is not in use"
# RICEMATH_SPECIAL_REQUIRE_PYO3=1: the pyo3 tests fail, not skip, when the compiled module is missing.
(cd target/wheel-run && env -u RICEMATH_SPECIAL_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 RICEMATH_SPECIAL_REQUIRE_PYO3=1 \
  RICEMATH_SPECIAL_RESULTS="$WHEEL_ROOT/target/python/fixture_results.tsv" \
  "$WHEEL_ROOT/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir . \
  "$WHEEL_ROOT/python/tests/test_replay.py" "$WHEEL_ROOT/python/tests/test_pyo3_wheel.py")

step "Python: pyo3 module pyrmathspecial._native_pyo3 (python/pyo3): fmt, clippy, build, import, error classes"
# Its own Cargo.lock; the root workspace excludes python/pyo3. Build output stays under target/.
(cd python/pyo3 && cargo fmt --check)
(cd python/pyo3 && cargo clippy --offline --locked $J --target-dir "$WHEEL_ROOT/target/pyo3" --all-targets -- -D warnings)
(cd python/pyo3 && cargo build --offline --locked $J --release --target-dir "$WHEEL_ROOT/target/pyo3")
rm -rf target/pyo3-run target/pyo3-venv
mkdir -p target/pyo3-run/site
cp -R python/pyrmathspecial target/pyo3-run/site/pyrmathspecial
cp target/pyo3/release/lib_native_pyo3.so target/pyo3-run/site/pyrmathspecial/_native_pyo3.abi3.so
python3 -m venv --system-site-packages target/pyo3-venv
(cd target/pyo3-run && env -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 PYTHONPATH="$WHEEL_ROOT/target/pyo3-run/site" \
  RICEMATH_SPECIAL_LIB="$WHEEL_ROOT/target/release/libricemath_special_capi.so" \
  "$WHEEL_ROOT/target/pyo3-venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir . "$WHEEL_ROOT/python/pyo3/tests")

step "Python: keep.rs lists every C function, free-threaded feature checks, source package installs with no C library"
python3 -I tools/gen_keep.py --check
(cd python/pyo3 && cargo check --offline --locked $J --target-dir "$WHEEL_ROOT/target/pyo3-ft" --no-default-features --features free-threaded)
rm -rf target/sdist-out target/sdist-check
(cd python && maturin sdist --out "$WHEEL_ROOT/target/sdist-out")
python3 -I - target/sdist-out <<'PY'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    raise SystemExit(f"source package: expected one .tar.gz, found {archives}")
with tarfile.open(archives[0]) as tar:
    names = [member.name.split("/", 1)[1] for member in tar.getmembers() if "/" in member.name]
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd")) or "/_lib/" in n]
if bad:
    raise SystemExit(f"source package holds built files: {bad}")
for want in ("Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs", "capi/Cargo.toml",
             "capi/src/lib.rs", "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
             "python/pyo3/src/keep.rs"):
    if want not in names:
        raise SystemExit(f"source package lacks {want}")
for folder in ("src/", "capi/src/", "python/pyo3/src/"):
    if not any(n.startswith(folder) and n.endswith(".rs") for n in names):
        raise SystemExit(f"source package has no Rust source under {folder}")
print("source package contents checked")
PY
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath RICEMATH_REPO_TESTS=1
step "R: package of r/ over the C library, installed and tested under testthat"
bash r/tools/gate_step.sh

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/$(basename "$copy")"
  cmp -s "$copy" "$original" || fail "$copy differs from $original"
done
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
# golangci-lint needs a writable cache; fall back to target/ when the home cache is not writable.
if ! mkdir -p "${GOLANGCI_LINT_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/golangci-lint}" 2>/dev/null; then
  export GOLANGCI_LINT_CACHE="$PWD/target/golangci-lint-cache"
  mkdir -p "$GOLANGCI_LINT_CACHE"
fi
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
go_alone=$(mktemp -d)
git archive --format=tar --output="$go_alone/source.tar" HEAD go
tar -xf "$go_alone/source.tar" -C "$go_alone"
(cd "$go_alone/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 &&
  test "$(go list -m)" = ricemath.com/special &&
  go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$go_alone"

# Ada tools are required (see the require_tool loop at the top).
export RICEMATH_ADA_OBJ="$PWD/target/ada"
step "Ada: build with warnings as errors (ada/)"
gprbuild -j2 -P ada/ricemath_special.gpr -q
step "Ada: gnatformat --check"
gnatformat --check -P ada/ricemath_special.gpr
step "Ada: gnatcheck"
gnatcheck -P ada/ricemath_special.gpr -rules -from="$PWD/ada/gnatcheck.rules"
step "Ada: gnatprove level 2 (silver) on the SPARK units"
gnatprove -P ada/ricemath_special.gpr --level=2 --report=fail -j2
step "Ada: AUnit tests for Float and Long_Float"
# Resolve AUnit through the harness project: gprls uses a different search path.
# A missing AUnit dependency fails this build with the project name.
gprbuild -j2 -P ada/tests/ricemath_special_tests.gpr -q
"$RICEMATH_ADA_OBJ/bin/test_runner"

step "Ada: every uncertainty function of the C header has an Ada form"
cargo test --offline --locked $J --test ada_uncertain_coverage

step "Perl: perl -c and podchecker (perl/)"
while IFS= read -r -d '' f; do
  perl -Iperl/lib -c "$f"
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0)
while IFS= read -r -d '' f; do
  perl_pod_output=$(podchecker -warnings -warnings "$f" 2>&1) || {
    printf '%s\n' "$perl_pod_output"
    exit 1
  }
  printf '%s\n' "$perl_pod_output"
  if printf '%s\n' "$perl_pod_output" | grep -Eq '(WARNING|ERROR):'; then exit 1; fi
done < <(find perl -type f -name '*.pm' -print0)

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Validate lint exception reasons.
while IFS= read -r -d '' f; do
  perl -ne 'if (/\#\#\s*no\s+critic\b/ && !/\#\# no critic \([A-Za-z]\w*(?:::\w+)+\) -- \S.*$/) { die "$ARGV:$.: lint exception needs a named policy and a reason\n" }' "$f"
done < <(find perl -type f -print0)
perlcritic --quiet --profile perl/.perlcriticrc perl

step "Perl: perltidy -st shows no change"
while IFS= read -r -d '' f; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0)

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-special-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-special-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_SPECIAL_LIB="$PWD/target/release/libricemath_special_capi.so" RICEMATH_SPECIAL_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball outside the repository"
python3 -I - <<'PY_PERL_DIST'
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path.cwd()
libraries = [root / "target/release" / name for name in (
    "libricemath_special_capi.so", "libricemath_special_capi.dylib",
    "ricemath_special_capi.dll", "libricemath_special_capi.dll")]
library = next(path for path in libraries if path.is_file())
env = {key: value for key, value in os.environ.items()
       if not (key.startswith("RICEMATH_") and key.endswith("_RESULTS"))}
env["RICEMATH_SPECIAL_LIB"] = str(library)
with tempfile.TemporaryDirectory(prefix="ricemath-cpan-build-") as build:
    source = Path(build) / "perl"
    shutil.copytree(root / "perl", source)
    for command in (["perl", "Makefile.PL"], ["make", "distcheck"], ["make", "dist"]):
        subprocess.run(command, cwd=source, env=env, check=True)
    archive = source / "Math-RiceMath-Special-v0.1.2.tar.gz"
    with tempfile.TemporaryDirectory(prefix="ricemath-cpan-test-") as unpack:
        shutil.unpack_archive(str(archive), unpack)
        dist = Path(unpack) / "Math-RiceMath-Special-v0.1.2"
        for command in (["perl", "Makefile.PL"], ["make", "test"]):
            subprocess.run(command, cwd=dist, env=env, check=True)
PY_PERL_DIST

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style *$|mh:ignore_style *--? *$|pragma Justify *\([^,)]*(, *"[^"]*")? *\)' --include='*.m' matlab; then
  echo "a lint exception has no reason"; exit 1
fi
for t in mh_style mh_lint mh_metric; do
  # Only mh_metric accepts --ci; style and lint already fail on findings.
  if [ "$t" = mh_metric ]; then "$t" --ci matlab
  else "$t" matlab; fi
done

step "MATLAB: MEX gateway C lint"
OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -isystem "$OCT_INC" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$OCT_INC"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet --suppress="*:$OCT_INC/*" --suppress=missingIncludeSystem $M_INC -I "$OCT_INC" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-special-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_special_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_special_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-special-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_SPECIAL_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"


step "Excel: functions.json matches the JSDoc"
if [ ! -f excel/tools/addin.mjs ]; then
  echo "SKIPPED: excel/tools/addin.mjs is not present; functions.json check"
else
  node excel/tools/addin.mjs functions-json --check
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
else
  fail "required Office.js package @types/node is not installed"
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
require_tool eslint
require_tool prettier
# Require a named rule and a reason.
while IFS= read -r -d '' f; do
  awk '/eslint-disable/ && !/\/\/ eslint-disable-next-line [@a-zA-Z0-9_\/-]+(, *[@a-zA-Z0-9_\/-]+)* -- [^[:space:]].*$/ { print FILENAME ":" FNR ": lint exception needs a named rule and a reason"; bad=1 } END { exit bad }' "$f"
done < <(find excel -type f -print0)
if [ ! -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  fail "required Office.js package typescript-eslint is not installed"
else
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
fi
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ ! -f excel/manifest.xml ]; then
  echo "SKIPPED: excel/manifest.xml is not present; manifest check"
else
  node excel/tools/addin.mjs check-manifest
fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_SPECIAL_WASM="$PWD/target/wasm/ricemath_special_wasm.wasm" RICEMATH_SPECIAL_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ ! -f excel/tools/addin.mjs ]; then
  echo "SKIPPED: excel/tools/addin.mjs is not present; add-in build"
else
  node excel/tools/addin.mjs build target/excel/dist
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-special-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-special-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1) || { printf '%s\n' "$NATIVE_OUTPUT"; exit 1; }
NATIVE=$(printf '%s\n' "$NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_special_capi.a"
# Keep the thread-local storage runtime inside the XLL; Excel does not ship libgcc.
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_special.xll
$XLL_CC $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYS=$($XLL_CC -print-sysroot)
if [ -z "$XLL_SYS" ]; then XLL_SYS="/usr/$($XLL_CC -dumpmachine)"; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- -std=c11 --target=x86_64-w64-mingw32 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYS/include"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: every uncertainty function of the C header has a _U form (coverage test)"
cargo test --offline --locked $J --test xll_uncertain_coverage
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-special-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_special.xll target/xll/fixture_results.tsv tests/fixtures

step "Fortran and COBOL: tests of fortran/ and cobol/ against the C library"
cargo build --offline --locked $J --release -p ricemath-special-capi
mkdir -p target/langs
cargo run --offline --locked $J --release --quiet -p ricemath-special-wasm --example fixture_results > target/langs/fixture_results.tsv
export PATH="$PATH:$HOME/.local/rlang/bin"
for tool in fpm gfortran cobc cc python3; do
  command -v "$tool" >/dev/null || { echo "ERROR: required tool $tool is missing"; exit 1; }
done
COBC_MAJOR=$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\.[0-9].*/\1/p')
if [ -z "$COBC_MAJOR" ] || [ "$COBC_MAJOR" -lt 3 ]; then echo "ERROR: GnuCOBOL 3 or later is required"; exit 1; fi
LANG_LIB="$PWD/target/release"
step "Fortran: fpm test (replay, uncertain, errors, airy_bessel, stable, coverage)"
(cd fortran && LIBRARY_PATH="$LANG_LIB" LD_LIBRARY_PATH="$LANG_LIB" RICEMATH_FIXTURES="$PWD/../tests/fixtures" RICEMATH_SPECIAL_RESULTS="$PWD/../target/langs/fixture_results.tsv" RICEMATH_SPECIAL_UNCERTAIN_REFERENCE="$PWD/../tests/data/uncertain_reference.tsv" RICEMATH_SPECIAL_DATA="$PWD/../tests/data" fpm test --profile release)
step "Fortran: the complete program of fortran/README.md compiles, runs and prints its output block"
cargo test --offline --locked $J --test fortran_readme_example
cargo test --offline --locked $J --test fortran_page_frame
step "COBOL: replay and uncertain tests with cobc"
python3 -I cobol/tools/gen_dispatch.py capi/include/ricemath_special.h target/langs/cobol
cc -c -Icapi/include target/langs/cobol/rmcob_f32.c -o target/langs/cobol/shim.o
for t in replay uncertain bessel_real; do
  cobc -x -Wall -fstatic-call -I cobol/copy -I target/langs/cobol -o "target/langs/cobol/$t" "cobol/tests/$t.cob" target/langs/cobol/shim.o "$LANG_LIB/libricemath_special_capi.a" -lpthread -ldl -lm
done
target/langs/cobol/replay target/langs/fixture_results.tsv | tee target/langs/cobol/replay.out
grep -q "replay: ok" target/langs/cobol/replay.out
target/langs/cobol/uncertain tests/data/uncertain_reference.tsv | tee target/langs/cobol/uncertain.out
grep -q "uncertain: ok" target/langs/cobol/uncertain.out
target/langs/cobol/bessel_real tests/data | tee target/langs/cobol/bessel_real.out
grep -q "bessel_real: ok" target/langs/cobol/bessel_real.out
cobc -x -Wall -fstatic-call -I cobol/copy -o target/langs/cobol/special_extra cobol/tests/special_extra.cob "$LANG_LIB/libricemath_special_capi.a" -lpthread -ldl -lm
target/langs/cobol/special_extra tests/data/airy/airy.tsv tests/data/bessel/bessel.tsv tests/data/stable.dat | tee target/langs/cobol/special_extra.out
grep -q "specialx: ok" target/langs/cobol/special_extra.out

step "user text: no plan row, task name or Row/task before a task name (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "user-facing text: no plan row, no task name in pages, citations or doc comments (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "languages: each function of the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
step "user pages: plain words, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
step "lint of the languages other than Rust and Python (tools/lint.sh)"
sh tools/lint.sh --all

step "assistant descriptions: self-test, then entries, examples and word search (Python package)"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SPECIAL_LIB="$PWD/target/release/libricemath_special_capi.so" python3 tools/check_assistant.py pyrmathspecial --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_SPECIAL_LIB="$PWD/target/release/libricemath_special_capi.so" python3 tools/check_assistant.py pyrmathspecial

printf '\nGATE GREEN\n'
