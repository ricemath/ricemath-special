"""Enforce lint standard v1 and its counted exception baselines."""

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from collections.abc import Callable, Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SKIP = {"target", ".git", "node_modules", "__pycache__"}
CONFIGS = {
    "tools/lint/clippy.toml": (
        "cognitive-complexity-threshold = 20\n"
        "too-many-lines-threshold = 80\n"
        "too-many-arguments-threshold = 8\n"
        "allow-unwrap-in-tests = true\n"
        "allow-expect-in-tests = true\n"
        "allow-panic-in-tests = true\n"
        "allow-indexing-slicing-in-tests = true\n"
        "allow-print-in-tests = true\n"
    ),
    "tools/lint/ruff.toml": (
        "line-length = 100\n"
        "\n"
        "[lint]\n"
        'select = ["ALL"]\n'
        'ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", '
        '"PLR2004", "CPY001", "INP001", "S101", "T201"]\n'
    ),
    # Keep the empty baseline enforceable without launching the host Ruff binary.
    "tools/lint/ruff-baseline.toml": (
        'extend = "ruff.toml"\n\n[lint.extend-per-file-ignores]\n'
    ),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portabili"
        "ty-*,readability-*,-bugprone-easily-swappable-parameters,-readability-"
        "identifier-length,-readability-magic-numbers,-readability-math-missing"
        "-parentheses,-readability-uppercase-literal-suffix,-cert-err33-c,-clan"
        "g-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'\n"
        "WarningsAsErrors: '*'\n"
        "HeaderFilterRegex: 'capi/'\n"
        "CheckOptions:\n"
        "  readability-function-cognitive-complexity.Threshold: 20\n"
        "  readability-function-size.LineThreshold: 80\n"
    ),
    ".cargo/config.toml": ('[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n'),
}
TABLES = (
    "[workspace.lints.rust]\n"
    'rust_2018_idioms = { level = "deny", priority = -1 }\n'
    'missing_docs = "deny"\n'
    'missing_debug_implementations = "deny"\n'
    'unreachable_pub = "deny"\n'
    'trivial_casts = "deny"\n'
    'trivial_numeric_casts = "deny"\n'
    'unused_qualifications = "deny"\n'
    'unsafe_op_in_unsafe_fn = "deny"\n'
    "\n"
    "[workspace.lints.clippy]\n"
    'all = { level = "deny", priority = -1 }\n'
    'pedantic = { level = "deny", priority = -1 }\n'
    'many_single_char_names = "allow"\n'
    'allow_attributes = "deny"\n'
    'allow_attributes_without_reason = "deny"\n'
    'cognitive_complexity = "deny"\n'
    'dbg_macro = "deny"\n'
    'expect_used = "deny"\n'
    'float_cmp_const = "deny"\n'
    'indexing_slicing = "deny"\n'
    'lossy_float_literal = "deny"\n'
    'multiple_unsafe_ops_per_block = "deny"\n'
    'panic = "deny"\n'
    'print_stderr = "deny"\n'
    'print_stdout = "deny"\n'
    'std_instead_of_core = "deny"\n'
    'todo = "deny"\n'
    'undocumented_unsafe_blocks = "deny"\n'
    'unimplemented = "deny"\n'
    'unreachable = "deny"\n'
    'unwrap_used = "deny"\n'
    "\n"
)
TSCONFIG = {
    "compilerOptions": {
        "strict": True,
        "allowJs": True,
        "checkJs": True,
        "noEmit": True,
        "noUnusedLocals": True,
        "noUnusedParameters": True,
        "noImplicitReturns": True,
        "noFallthroughCasesInSwitch": True,
        "exactOptionalPropertyTypes": True,
        "noImplicitOverride": True,
        "target": "es2022",
        "lib": ["es2022", "dom"],
        "module": "nodenext",
        "moduleResolution": "nodenext",
        "types": [],
    },
    "include": ["../../wasm/js/*.js", "../../wasm/js/*.d.ts"],
}
EXPECT = re.compile(r"\bexpect\s*\((.*?)\)", re.DOTALL)
ATTRIBUTE = re.compile(r"#\s*!?\s*\[(.*?)\]", re.DOTALL)
MARKERS = re.compile(r"\bNOLINTNEXTLINE\b|\bNOLINT\b|\bcppcheck-suppress\b|//\s*nolint:")


def files(root: Path) -> Iterator[Path]:
    """Walk repository files, excluding build products and external packages."""
    for parent, dirs, names in os.walk(root):
        dirs[:] = sorted(d for d in dirs if d not in SKIP)
        for name in sorted(names):
            yield Path(parent) / name


def normalized(text: str) -> list[str]:
    """Ignore blank lines and whole-line comments in fixed configuration."""
    return [
        line.strip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def exceptions(text: str, *, rust: bool = False) -> int:
    """Count each expected lint and each foreign-language suppression marker."""
    count = len(MARKERS.findall(text))
    if rust:
        for attribute in ATTRIBUTE.findall(text):
            for body in EXPECT.findall(attribute):
                names = body.split("reason", 1)[0]
                count += len([name for name in names.split(",") if name.strip()])
    return count


def ruff_pairs(root: Path, paths: list[Path]) -> set[tuple[str, str]]:
    """Read Ruff diagnostics without executing project Python modules."""
    # The POSIX gate uses a fixed command without a shell. Match the repository
    # walk's Python extension and directory exclusions, ignoring VCS ignore rules.
    result = subprocess.run(
        [
            "/usr/bin/env",
            "ruff",
            "check",
            "--config",
            "tools/lint/ruff.toml",
            "--output-format",
            "json",
            "--no-respect-gitignore",
            "--config",
            'include = ["*.py"]',
            "--exclude",
            "target,.git,node_modules,__pycache__",
            "tools",
            "tests",
        ],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode not in (0, 1):
        message = f"ruff failed: {result.stderr.strip()}"
        raise ValueError(message)
    selected = set(paths)
    return {
        (Path(d["filename"]).relative_to(root).as_posix(), d["code"])
        for d in json.loads(result.stdout)
        if Path(d["filename"]) in selected
    }


Fault = Callable[[str, str], None]
Read = Callable[[str], str]


def check_configuration(read: Read, fault: Fault) -> None:
    """Check fixed lint configurations and the core unsafe-code prohibition."""
    cargo = tomllib.loads(read("Cargo.toml"))
    expected = tomllib.loads(TABLES)["workspace"]["lints"]
    if cargo.get("workspace", {}).get("lints") != expected:
        fault("Cargo.toml", "workspace lint tables differ from lint standard v1")
    # Compare the table text as well: the standard fixes ordering and one entry per line.
    source = read("Cargo.toml")
    for table in ("rust", "clippy"):
        heading = f"[workspace.lints.{table}]"
        actual = source.split(heading, 1)[1].split("\n[", 1)[0]
        wanted = TABLES.split(heading, 1)[1].split("\n[", 1)[0]
        if normalized(actual) != normalized(wanted):
            fault("Cargo.toml", f"{heading} text differs")
    for path, expected_text in CONFIGS.items():
        if normalized(read(path)) != normalized(expected_text):
            fault(path, "configuration differs from lint standard v1")
    if json.loads(read("tools/lint/tsconfig.lint.json")) != TSCONFIG:
        fault("tools/lint/tsconfig.lint.json", "configuration differs")
    if "#![forbid(unsafe_code)]" not in read("src/lib.rs"):
        fault("src/lib.rs", "missing forbid(unsafe_code)")


def check_rust(text: str, rel: str, fault: Fault) -> None:
    """Reject forbidden Rust attributes and expectations without reasons."""
    for attr in ATTRIBUTE.findall(text):
        if re.search(r"\ballow\s*\(", attr):
            fault(rel, "allow lint attribute is forbidden")
        for body in EXPECT.findall(attr):
            if not re.search(r'\breason\s*=\s*"', body):
                fault(rel, "expect attribute needs a literal reason")


def check_sources(root: Path, fault: Fault, counts: dict[str, int], python: list[Path]) -> None:
    """Check source suppression rules and collect exception counts and Python paths."""
    for path in files(root):
        rel = path.relative_to(root).as_posix()
        if path.name == "Cargo.toml":
            manifest = tomllib.loads(path.read_text(encoding="utf-8"))
            if "package" in manifest and manifest.get("lints") != {"workspace": True}:
                fault(rel, "package must inherit workspace lints without local tables")
        if path.suffix not in {".rs", ".py", ".c", ".h", ".cpp", ".hpp", ".js", ".mjs"}:
            continue
        text = path.read_text(encoding="utf-8")
        if path.suffix == ".rs":
            check_rust(text, rel, fault)
        if path.suffix == ".py":
            if re.search(r"#\s*noqa\b", text):
                fault(rel, "inline Ruff suppression is forbidden")
            if rel.startswith(("tools/", "tests/")):
                python.append(path)
        else:
            count = exceptions(text, rust=path.suffix == ".rs")
            if count:
                counts[rel] = count


def check_baseline(read: Read, fault: Fault, counts: dict[str, int]) -> None:
    """Compare counted source exceptions with the declared baseline."""
    baseline = {}
    for line in read("tools/lint/baseline.txt").splitlines():
        if line.strip() and not line.lstrip().startswith("#"):
            path, count = line.split()
            if path in baseline or int(count) <= 0:
                fault("tools/lint/baseline.txt", "duplicate or nonpositive entry")
            baseline[path] = int(count)
    if baseline != counts:
        fault("tools/lint/baseline.txt", f"exception counts differ: actual {counts}")


def check_ruff(root: Path, read: Read, fault: Fault, python: list[Path]) -> None:
    """Check the Ruff baseline schema and its exact diagnostic pairs."""
    ruff = tomllib.loads(read("tools/lint/ruff-baseline.toml"))
    if set(ruff) != {"extend", "lint"} or ruff["extend"] != "ruff.toml":
        fault("tools/lint/ruff-baseline.toml", "only extend and lint table are permitted")
    if set(ruff.get("lint", {})) != {"extend-per-file-ignores"}:
        fault("tools/lint/ruff-baseline.toml", "only per-file ignores are permitted")
    ignores = ruff.get("lint", {}).get("extend-per-file-ignores", {})
    pairs = {(path, code) for path, codes in ignores.items() for code in codes}
    if shutil.which("ruff") and pairs != ruff_pairs(root, python):
        fault("tools/lint/ruff-baseline.toml", "Ruff diagnostic pairs differ")


def check(root: Path) -> tuple[list[str], int]:
    """Return every standard violation and the total exception count."""
    faults = []
    counts = {}

    def fault(path: str, message: str) -> None:
        faults.append(f"check_lints: {path}: {message}")

    def read(path: str) -> str:
        return (root / path).read_text(encoding="utf-8")

    try:
        check_configuration(read, fault)
        python = []
        check_sources(root, fault, counts, python)
        check_baseline(read, fault, counts)
        check_ruff(root, read, fault, python)
    except (OSError, ValueError, KeyError, IndexError, TypeError) as error:
        fault("configuration", str(error))
    return faults, sum(counts.values())


def self_test(root: Path) -> list[str]:
    """Given a passing copy, each forbidden mutation must fail independently."""
    with tempfile.TemporaryDirectory(prefix="special-lint-") as directory:
        copy = Path(directory) / "repo"
        shutil.copytree(root, copy, ignore=shutil.ignore_patterns(*SKIP))
        faults, _ = check(copy)
        if faults:
            return faults
        mutations = [
            (
                "src/lib.rs",
                lambda text: text + "\n#[cfg_attr(test, allow(dead_code))]\nfn lint_probe() {}\n",
            ),
            ("src/lib.rs", lambda text: text + "\n#[expect(dead_code)]\nfn lint_probe() {}\n"),
            ("src/lib.rs", lambda text: text + "\n// NOLINTNEXTLINE\n"),
            ("tools/lint/baseline.txt", lambda text: text + "src/nonexistent.rs 1\n"),
            (
                "tools/lint/clippy.toml",
                lambda text: text.replace(
                    "cognitive-complexity-threshold = 20", "cognitive-complexity-threshold = 21"
                ),
            ),
            ("src/lib.rs", lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            (
                "Cargo.toml",
                lambda text: text.replace(
                    'pedantic = { level = "deny", priority = -1 }', 'pedantic = "warn"'
                ),
            ),
            (
                "src/lib.rs",
                lambda text: (
                    text + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'
                ),
            ),
        ]
        for relative, mutate in mutations:
            path = copy / relative
            original = path.read_text(encoding="utf-8")
            path.write_text(mutate(original), encoding="utf-8")
            faults, _ = check(copy)
            path.write_text(original, encoding="utf-8")
            if not faults:
                return [f"check_lints: {relative}: self-test mutation was accepted"]
    return []


def main() -> int:
    """Check the repository and optionally exercise rejection paths."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    faults, total = check(ROOT)
    if not faults and args.self_test:
        faults = self_test(ROOT)
    for fault in faults:
        print(fault)
    if faults:
        return 1
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    sys.exit(main())
