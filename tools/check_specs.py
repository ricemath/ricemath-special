"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs, has the keys below, a `read:` value
for each citation, the routes O, X and P with a test file, and a fixture `<file> <key>` whose
key has rows in that file (or `all`); each function of the spec has rows in that file. Each
`pub fn` of a function module is in the `functions` list of exactly one spec of that module,
and each function of the fixture file is in a spec. A spec has status `implemented` exactly
when all its functions exist (a part is an error), and then its test file exists.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = [
    "expint_ei",
    "gamma",
    "polygamma",
    "beta",
    "gamma_ratio",
    "erf",
    "erfcx",
    "erf_inv",
    "incomplete_gamma",
    "gamma_inv",
    "incomplete_beta",
    "beta_inc_inv",
    "struve",
    "bessel",
    "bessel_real",
    "bessel_zeros",
    "airy",
    "lambert_w",
    "faddeeva",
    "hyp1f1",
    "hyp2f1",
    "distributions",
    "polylog",
    "fresnel",
    "trig_integrals",
    "stable",
    "zeta_complex",
    "bulk",
]
KEYS = [
    "name",
    "module",
    "status",
    "row",
    "functions",
    "signatures",
    "summary",
    "fixture",
    "formula",
    "range_note",
    "citations",
    "validation",
    "types",
]
READ = {"direct", "via", "none"}


def keys_of(fixture_file: str) -> set[str] | None:
    """Return fixture function keys, or None if the file is missing."""
    path = ROOT / "tests" / "fixtures" / fixture_file
    if not path.is_file():
        # A module with its own table in tests/data (for example tests/data/stable.dat).
        path = ROOT / "tests" / "data" / fixture_file
    if not path.is_file():
        return None
    return {
        line.split("\t", 1)[0]
        for line in path.read_text(encoding="utf-8").splitlines()
        if not line.startswith("#")
    }


def module_functions(errors: list[str]) -> dict[str, str]:
    """Collect public functions of the declared function modules."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file():
            path = ROOT / "src" / mod / "mod.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE):
            fns[name] = mod
    return fns


def check_fixture(
    top: dict[str, str],
    where: pathlib.Path,
    listed: list[str],
    fixture_functions: set[str],
    errors: list[str],
) -> None:
    """Check fixture membership and accumulate its function keys."""
    parts = top["fixture"].split()
    if len(parts) != 2:
        errors.append(f"{where}: fixture must be '<file> <key>'")
    else:
        ks = keys_of(parts[0])
        if ks is None:
            errors.append(f"{where}: fixture file {parts[0]} missing")
        elif parts[1] != "all" and parts[1] not in ks:
            errors.append(f"{where}: fixture key {parts[1]} has no rows in {parts[0]}")
        else:
            fixture_functions.update(ks)
            # `no_rows: [names]` (optional) lists functions that the table does not cover.
            none = [f.strip() for f in top.get("no_rows", "").strip("[]").split(",") if f.strip()]
            errors += [
                f"{where}: {f} has no rows in {parts[0]}"
                for f in listed
                if f not in ks and f not in none
            ]


def check_validation(text: str, where: pathlib.Path, errors: list[str]) -> list[str]:
    """Check citations and routes, returning the named test files."""
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    via_reads = re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)
    via_lines = re.findall(r"^\s+via:", text, re.MULTILINE)
    if len(via_reads) != len(via_lines):
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "X"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, X and P, each with a test")
    return tests


def check_status(
    top: dict[str, str],
    where: pathlib.Path,
    listed: list[str],
    fns: dict[str, str],
    errors: list[str],
) -> bool:
    """Check function status; return whether test files must exist."""
    status, mod = top["status"], top["module"]
    exist = [fns.get(f) == mod for f in listed]
    if status not in ("planned", "implemented"):
        errors.append(f"{where}: status must be planned or implemented")
    elif any(exist) and not all(exist):
        errors.append(f"{where}: only some of {listed} exist in src/{mod}.rs")
    elif all(exist) != (status == "implemented"):
        errors.append(
            f"{where}: status {status}, but the functions in src/{mod}.rs exist: {all(exist)}"
        )
    elif status == "implemented":
        return True
    return False


def check_ownership(
    listed: list[str],
    where: pathlib.Path,
    text: str,
    owner: dict[str, pathlib.Path],
    errors: list[str],
) -> None:
    """Check unique spec ownership and the presence of function signatures."""
    for f in listed:
        if f in owner:
            errors.append(f"{where}: {f} is also in {owner[f]}")
        owner[f] = where
        if f"pub fn {f}<" not in text and f"pub fn {f}(" not in text:
            errors.append(f"{where}: signatures do not name pub fn {f}")


def covered(name: str, owner: dict[str, pathlib.Path]) -> bool:
    """Tell whether a name has a spec, or is the uncertain form of a function that has one."""
    if name in owner:
        return True
    for suffix in ("_u_f32", "_propagate", "_u"):
        if name.endswith(suffix) and name[: -len(suffix)] in owner:
            return True
    return False


def main() -> None:
    """Check spec ownership, validation routes, and implementation status."""
    errors = []
    fns = module_functions(errors)
    owner = {}
    fixture_functions = set()
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        text = spec.read_text(encoding="utf-8")
        top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
        where = spec.relative_to(ROOT)
        missing = [k for k in KEYS if k not in top]
        if missing:
            errors.append(f"{where}: missing keys {missing}")
            continue
        name, mod = top["name"], top["module"]
        if spec.stem != name:
            errors.append(f"{where}: file name differs from name {name}")
        if mod not in MODULES:
            errors.append(f"{where}: module {mod} is not a function module")
        listed = [f.strip() for f in top["functions"].strip("[]").split(",") if f.strip()]
        if not listed:
            errors.append(f"{where}: functions list is empty")
        check_ownership(listed, where, text, owner, errors)
        check_fixture(top, where, listed, fixture_functions, errors)
        tests = check_validation(text, where, errors)
        if check_status(top, where, listed, fns, errors):
            errors += [
                f"{where}: test file {t} missing" for t in set(tests) if not (ROOT / t).is_file()
            ]
    errors += [
        f"src/{mod}.rs: pub fn {n} is in no spec" for n, mod in fns.items() if not covered(n, owner)
    ]
    errors += [
        f"tests/fixtures: function {n} is in no spec"
        for n in sorted(fixture_functions - {"function"})
        if not covered(n, owner)
    ]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(
        f"check_specs: {len(specs)} specs, {len(owner)} functions, "
        f"{len(fns)} implemented, all consistent"
    )


if __name__ == "__main__":
    main()
