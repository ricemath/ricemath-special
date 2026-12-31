"""Gate check of the fixtures (standard library only): python3 -I tools/check_fixtures.py.

tests/fixtures/MANIFEST lists the sha256 of each fixture file, of the generated method constants
(src/generated/consts.rs) and of the generator sources (tools/oracle/formulas.py,
tools/oracle/mirror.py, tools/oracle/gen_fixtures.py), and the number of data rows of each
fixture file. A hand edit of a fixture or of the method constants, or a change of a generator
source without a new run of the generator, changes a sha256 and fails this check. Every file
in tests/fixtures/ and in src/generated/ must be listed, and each fixture file must start
with the generator header line.
"""

import hashlib
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FIX = ROOT / "tests" / "fixtures"
GENERATED = ROOT / "src" / "generated"
NEEDED = [
    "src/generated/consts.rs",
    "tools/oracle/formulas.py",
    "tools/oracle/mirror.py",
    "tools/oracle/gen_fixtures.py",
]
HEADER = "# generator: tools/oracle/gen_fixtures.py "


def check_fixture(data: bytes, rows: str, rel: str, errors: list[str]) -> None:
    """Check the generator header and the recorded data row count."""
    text = data.decode("utf-8").splitlines()
    if not text or not text[0].startswith(HEADER):
        errors.append(f"{rel}: first line is not the generator header")
    body = [t for t in text if not t.startswith("#")]
    if len(body) - 1 != int(rows):
        errors.append(f"{rel}: {len(body) - 1} data rows, MANIFEST says {rows}")


def main() -> None:
    """Verify manifest digests, row counts, and complete file coverage."""
    errors, listed = [], set()
    lines = (FIX / "MANIFEST").read_text(encoding="utf-8").splitlines()
    for line in lines:
        if line.startswith("#") or not line.strip():
            continue
        digest, rows, rel = line.split(None, 2)
        path = ROOT / rel
        listed.add(path)
        if not path.is_file():
            errors.append(f"{rel}: listed in MANIFEST but missing")
            continue
        data = path.read_bytes()
        if hashlib.sha256(data).hexdigest() != digest:
            errors.append(f"{rel}: sha256 differs from MANIFEST (hand edit, or generator not run)")
        if path.parent == FIX:
            check_fixture(data, rows, rel, errors)
    errors.extend(
        f"{path.relative_to(ROOT)}: not listed in tests/fixtures/MANIFEST"
        for path in sorted(FIX.iterdir()) + sorted(GENERATED.iterdir())
        # The number-forms tool writes the other files of src/generated/; they are not fixtures.
        if path.name != "MANIFEST" and path not in listed and path != GENERATED / "consts.rs"
        and (path.parent != GENERATED or path.name == "consts.rs")
    )
    errors.extend(
        f"{rel}: must be listed in tests/fixtures/MANIFEST"
        for rel in NEEDED
        if ROOT / rel not in listed
    )
    for e in errors:
        print(f"check_fixtures: {e}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check_fixtures: {len(listed)} files match tests/fixtures/MANIFEST")


if __name__ == "__main__":
    main()
