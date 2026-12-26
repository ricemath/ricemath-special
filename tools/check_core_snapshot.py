"""Check vendor/generated/num-core against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match a regular file. A missing, extra,
changed or linked file fails the check and the message names the file.
"""
import hashlib
import os
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def _listed(snap: Path) -> dict:
    """Read the `file <sha256> <path>` lines of SNAPSHOT as a path to digest map."""
    listed = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            listed[parts[2]] = parts[1]
    return listed


def _listed_errors(folder: Path, listed: dict) -> list:
    """Name each listed file that is missing, linked or changed."""
    errors = []
    for rel, digest in sorted(listed.items()):
        path = folder / rel
        if path.is_symlink() or not path.is_file():
            errors.append(f"{rel}: missing or not a regular file")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            errors.append(f"{rel}: changed")
    return errors


def _extra_errors(folder: Path, listed: dict) -> list:
    """Name each link or file that SNAPSHOT does not list."""
    errors = []
    for dirpath, dirnames, filenames in os.walk(folder):
        for name in dirnames + filenames:
            full = Path(dirpath) / name
            rel = full.relative_to(folder).as_posix()
            if full.is_symlink():
                errors.append(f"{rel}: link")
            elif full.is_file() and rel != "SNAPSHOT" and rel not in listed:
                errors.append(f"{rel}: extra file")
    return errors


def check(folder: Path) -> list:
    """Return one message for each difference between the folder and its SNAPSHOT."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file():
        return [f"{snap}: SNAPSHOT is missing"]
    listed = _listed(snap)
    return _listed_errors(folder, listed) + _extra_errors(folder, listed)


def self_test() -> int:
    """Run the checker on copies below target/ and return the exit code."""
    work = ROOT / "target" / "core-snapshot-selftest"
    ok = True

    def fresh() -> Path:
        if work.exists():
            shutil.rmtree(work)
        shutil.copytree(DEFAULT, work, symlinks=True)
        return work

    def names(errors: list, rel: str) -> bool:
        return any(e.startswith(rel) for e in errors)

    if check(fresh()):
        print("self-test: clean copy fails")
        ok = False
    victim = "src/measured.rs"
    f = fresh()
    (f / victim).write_bytes((f / victim).read_bytes() + b" ")
    if not names(check(f), victim):
        print("self-test: changed file not named")
        ok = False
    f = fresh()
    (f / victim).unlink()
    if not names(check(f), victim):
        print("self-test: missing file not named")
        ok = False
    f = fresh()
    (f / "src" / "extra.rs").write_text("//\n")
    if not names(check(f), "src/extra.rs"):
        print("self-test: extra file not named")
        ok = False
    f = fresh()
    (f / "src" / "link.rs").symlink_to("measured.rs")
    if not names(check(f), "src/link.rs"):
        print("self-test: link not named")
        ok = False
    if work.exists():
        shutil.rmtree(work)
    print("self-test: " + ("ok" if ok else "FAILED"))
    return 0 if ok else 1


def main(argv: list) -> int:
    """Run the command line."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = Path(argv[1]) if len(argv) > 1 else DEFAULT
    errors = check(folder)
    for e in errors:
        print(f"check_core_snapshot: {e}")
    if errors:
        return 1
    print("check_core_snapshot: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
