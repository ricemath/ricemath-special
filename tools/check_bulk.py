"""Gate check of the bulk table (standard library only): python3 -I tools/check_bulk.py [--root D].

1. A public function of a covered module that has one or two real inputs and one real result
   (`pub fn f<T: Float>(a: T[, b: T]) -> Result<T, Error>`) must be in the table of src/bulk.rs.
   The check names each one that is not.
2. A function in the table must have a citation in its spec (a citation entry whose `read` is
   direct or via), or be on docs/missing-citations.txt. A name on the list that has a citation,
   or is not in the table, is an error (the list must not go stale). The check names each one.
"""

import pathlib
import re
import sys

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


def main() -> None:
    """Run the check; with --list, print the functions that need a list entry."""
    args = sys.argv[1:]
    root = pathlib.Path(__file__).resolve().parent.parent
    if "--root" in args:
        root = pathlib.Path(args[args.index("--root") + 1])
    if "--list" in args:
        cited = spec_has_citation(root)
        for name in table_names(root):
            if not cited.get(name):
                print(name)
        return
    errors = check(root)
    for e in errors:
        print(f"check_bulk: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_bulk: {len(table_names(root))} table functions, all consistent")


if __name__ == "__main__":
    main()
