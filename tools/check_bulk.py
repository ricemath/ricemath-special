"""Gate check of the bulk table (standard library only): python3 -I tools/check_bulk.py [--root D].

1. A public function of a covered module that has one or two real inputs and one real result
   (`pub fn f<T: Float>(a: T[, b: T]) -> Result<T, Error>`) must be in the table of src/bulk.rs.
   The check names each one that is not.
2. A function in the table must have a citation in its spec (a citation entry whose `read` is
   direct or via), or be on docs/missing-citations.txt. A name on the list that has a citation,
   or is not in the table, is an error (the list must not go stale). The check names each one.
"""

import json
import pathlib
import re
import shutil
import sys
import tempfile

COVERED = [
    "gamma",
    "gamma_ratio",
    "gamma_inv",
    "incomplete_gamma",
    "incomplete_beta",
    "beta",
    "erf",
    "erf_inv",
    "erfcx",
    "bessel",
    "bessel_real",
]
FIT = re.compile(
    r"^pub fn (\w+)<T: Float>\(([^)]*)\) -> Result<T, Error>", re.MULTILINE
)


def table_names(root: pathlib.Path) -> list[str]:
    """Return the function names of the table lines in src/bulk.rs."""
    text = (root / "src" / "bulk.rs").read_text(encoding="utf-8")
    return re.findall(r"^\s*(?:one|two)!\(\w+::(\w+),", text, re.MULTILINE)


def fitting(root: pathlib.Path) -> list[tuple[str, str]]:
    """Return (module, name) of each public function that fits the table."""
    found = []
    for mod in COVERED:
        path = root / "src" / f"{mod}.rs"
        if not path.is_file():
            continue
        for name, args in FIT.findall(path.read_text(encoding="utf-8")):
            parts = [a.strip() for a in args.split(",") if a.strip()]
            if 1 <= len(parts) <= 2 and all(re.fullmatch(r"\w+: T", a) for a in parts):
                found.append((mod, name))
    return found


def spec_has_citation(root: pathlib.Path) -> dict[str, bool]:
    """Map each function of each spec to whether the spec has a read citation."""
    result = {}
    for spec in sorted((root / "spec").glob("*.yaml")):
        text = spec.read_text(encoding="utf-8")
        m = re.search(r"^functions:\s*\[(.*)\]", text, re.MULTILINE)
        if not m:
            continue
        cite = text.split("\ncitations:", 1)[-1].split("\nvalidation:", 1)[0]
        reads = re.findall(r"^\s+read:\s*(\w+)", cite, re.MULTILINE)
        ok = any(r in ("direct", "via") for r in reads)
        for f in m.group(1).split(","):
            result[f.strip()] = result.get(f.strip(), False) or ok
    return result


def listed(root: pathlib.Path) -> set[str]:
    """Return the names on docs/missing-citations.txt."""
    path = root / "docs" / "missing-citations.txt"
    if not path.is_file():
        return set()
    lines = [
        ln.split("#", 1)[0].strip()
        for ln in path.read_text(encoding="utf-8").splitlines()
    ]
    return {ln for ln in lines if ln}


def check(root: pathlib.Path) -> list[str]:
    """Return the error lines."""
    errors = []
    table = table_names(root)
    for mod, name in fitting(root):
        if name not in table:
            errors.append(
                f"src/{mod}.rs: pub fn {name} fits the bulk table and is not in it"
            )
    cited = spec_has_citation(root)
    gaps = listed(root)
    for name in table:
        if name not in cited:
            errors.append(f"{name}: in the bulk table and in no spec")
        elif not cited[name] and name not in gaps:
            errors.append(
                f"{name}: no citation in its spec and not on docs/missing-citations.txt"
            )
    for name in sorted(gaps):
        if name not in table:
            errors.append(
                f"docs/missing-citations.txt: {name} is not in the bulk table"
            )
        elif cited.get(name):
            errors.append(
                f"docs/missing-citations.txt: {name} has a citation; remove it"
            )
    return errors


LANGUAGE_MARKERS = {
    "rust": ("src/bulk.rs", "pub fn call_batch("),
    "c": ("capi/src/bulk.rs", "fn rm_special_call_batch("),
    "python": ("python/pyrmathspecial/_bulk.py", "def call_batch("),
    "r": ("r/src/ricemath.c", "rm_special_call_batch("),
    "matlab": ("matlab/src/mex_core.c", "rm_special_call_batch("),
    "go": ("go/bulk.go", "func CallArray("),
    "javascript": ("wasm/js/special.js", "function callArray("),
    "java": ("java/src/main/java/com/ricemath/special/Native.java", "static BulkResult callBatch("),
    "csharp": (
        "csharp/src/BulkCall.cs",
        "public static unsafe (double[] Value, int[] Status) CallArray(",
    ),
    "fortran": ("fortran/src/ricemath_special.f90", "subroutine rm_call_array("),
}


def code_languages(root: pathlib.Path) -> list[str]:
    """Return the sorted languages whose source has the bulk call."""
    found = []
    for lang, (rel, marker) in LANGUAGE_MARKERS.items():
        path = root / rel
        if path.is_file() and marker in path.read_text(encoding="utf-8"):
            found.append(lang)
    return sorted(found)


def check_facts(root: pathlib.Path) -> list[str]:
    """Compare docs/bulk-facts.json with the code; return the error lines."""
    path = root / "docs" / "bulk-facts.json"
    if not path.is_file():
        return ["docs/bulk-facts.json: missing"]
    facts = json.loads(path.read_text(encoding="utf-8"))
    errors = []
    table = table_names(root)
    if facts.get("functions_with_bulk_call") != len(table):
        errors.append(
            f"docs/bulk-facts.json: functions_with_bulk_call is "
            f"{facts.get('functions_with_bulk_call')}, the table has {len(table)}"
        )
    if facts.get("languages") != code_languages(root):
        errors.append(
            f"docs/bulk-facts.json: languages {facts.get('languages')} differ from "
            f"the code {code_languages(root)}"
        )
    for k, m in enumerate(facts.get("measurements", [])):
        if m.get("function") not in table:
            errors.append(f"docs/bulk-facts.json: measurement {k} has no known function")
        if not isinstance(m.get("rows"), int) or not isinstance(m.get("ns_per_row"), float):
            errors.append(f"docs/bulk-facts.json: measurement {k} needs rows and ns_per_row")
    text = path.read_text(encoding="utf-8").lower()
    errors.extend(
        f"docs/bulk-facts.json: names a machine ('{word}')"
        for word in ("machine", "hostname", "cpu")
        if word in text
    )
    return errors


def check_sources(root: pathlib.Path) -> list[str]:
    """Each table function needs a ``Sources`` line in its section of docs/pages/functions.md."""
    page = (root / "docs" / "pages" / "functions.md").read_text(encoding="utf-8")
    errors = []
    for name in table_names(root):
        pattern = rf"^#{{3,4}} {re.escape(name)}\n(.*?)(?=^#{{2,4}} |\Z)"
        m = re.search(pattern, page, re.MULTILINE | re.DOTALL)
        if not m or "**Sources:**" not in m.group(1):
            errors.append(f"docs/pages/functions.md: {name} has no Sources line")
    return errors


def self_test() -> list[str]:
    """Check that a wrong count and a wrong language list fail (on a copy of the facts)."""
    root = pathlib.Path(__file__).resolve().parent.parent
    errors = []
    with tempfile.TemporaryDirectory() as tmp:
        copy = pathlib.Path(tmp)
        files = ["docs/bulk-facts.json", "src/bulk.rs"]
        files += [v[0] for v in LANGUAGE_MARKERS.values()]
        for rel in files:
            (copy / rel).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(root / rel, copy / rel)
        if check_facts(copy):
            errors.append("self-test: the unchanged facts fail")
        facts_path = copy / "docs" / "bulk-facts.json"
        facts = json.loads(facts_path.read_text(encoding="utf-8"))
        for key, bad in (("functions_with_bulk_call", 1), ("languages", ["rust"])):
            changed = facts | {key: bad}
            facts_path.write_text(json.dumps(changed), encoding="utf-8")
            if not check_facts(copy):
                errors.append(f"self-test: a wrong {key} passes")
    return errors


def main() -> None:
    """Run the check; with --list, print the functions that need a list entry."""
    args = sys.argv[1:]
    root = pathlib.Path(__file__).resolve().parent.parent
    if "--root" in args:
        root = pathlib.Path(args[args.index("--root") + 1])
    if "--self-test" in args:
        problems = self_test()
        for e in problems:
            print(f"check_bulk: {e}", file=sys.stderr)
        sys.exit(1 if problems else 0)
    if "--list" in args:
        cited = spec_has_citation(root)
        for name in table_names(root):
            if not cited.get(name):
                print(name)
        return
    errors = check(root)
    if "--root" not in args or "--docs" in args:
        errors += check_facts(root) + check_sources(root)
    for e in errors:
        print(f"check_bulk: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_bulk: {len(table_names(root))} table functions, all consistent")


if __name__ == "__main__":
    main()
