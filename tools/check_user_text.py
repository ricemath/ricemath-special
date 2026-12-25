"""Check that the text a user reads has no words from the work on the library.

Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "SPECIAL-" followed by at least three more words in capitals joined by "-";
  - "Row " or "task " before a word that starts with "SPECIAL-".

Checked text: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/ (source, via, read, locator, note) and the
doc comments of src/. Fenced code blocks are skipped.

Not checked: cobol/, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/, docs/sources/
(names such as RM-...-OK are real COBOL names there). The key "row:" of a spec file is not
checked: no page shows it. UNLINKED_NOTES lists work notes in docs/ that no page links to,
each with a reason; a listed file is not checked.

Usage: python3 -I tools/check_user_text.py [--root DIR]
       python3 -I tools/check_user_text.py --self-test
"""

import argparse
import re
import sys
import tempfile
from pathlib import Path

# Work notes in docs/ that no page links to, with the reason each is not user text.
UNLINKED_NOTES: dict[str, str] = {}

PATTERNS = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "plan row"),
    (re.compile(r"\bSPECIAL-[A-Z0-9]+(?:-[A-Z0-9]+){2,}\b"), "task name"),
    (re.compile(r"\b(?:Row|task) `?SPECIAL-"), "task name after Row or task"),
]

SPEC_FIELD = re.compile(r"^\s*-?\s*(source|via|read|locator|note):")
RUST_DOC = re.compile(r"^\s*(//!|///)")
SKIP_DIRS = ("cobol", "docs", ".git", "target", ".codegraph")
DOC_FOLDERS = ("docs/pages", "docs/guide", "docs/validation")


def fenced_lines(lines: list[str]) -> list[tuple[int, str]]:
    """Return (number, text) for lines outside fenced code blocks."""
    result = []
    inside = False
    for number, text in enumerate(lines, 1):
        if text.lstrip().startswith("```"):
            inside = not inside
            continue
        if not inside:
            result.append((number, text))
    return result


def selected_lines(path: Path, root: Path) -> list[tuple[int, str]]:
    """Return (number, text) of the checked text of one file."""
    rel = path.relative_to(root).as_posix()
    if rel in UNLINKED_NOTES:
        return []
    lines = path.read_text(encoding="utf-8").splitlines()
    if path.suffix == ".yaml":
        return [(n, t) for n, t in enumerate(lines, 1) if SPEC_FIELD.match(t)]
    if path.suffix == ".rs":
        return [(n, t) for n, t in enumerate(lines, 1) if RUST_DOC.match(t)]
    return fenced_lines(lines)


def top_level_readmes(root: Path) -> list[Path]:
    """Return the README.md of each top-level folder that is not skipped."""
    return [
        sub / "README.md"
        for sub in root.iterdir()
        if sub.is_dir() and sub.name not in SKIP_DIRS and (sub / "README.md").is_file()
    ]


def doc_pages(root: Path) -> list[Path]:
    """Return the page files under the documentation folders."""
    found = []
    for folder in DOC_FOLDERS:
        base = root / folder
        if base.is_dir():
            found.extend(
                p for p in base.rglob("*") if p.is_file() and p.suffix in (".md", ".html", ".txt")
            )
    return found


def checked_files(root: Path) -> list[Path]:
    """Return the files that the check reads, in sorted order."""
    found: set[Path] = set()
    for name in ("README.md", "CHANGELOG.md"):
        if (root / name).is_file():
            found.add(root / name)
    found.update(top_level_readmes(root))
    if (root / "docs").is_dir():
        found.update((root / "docs").glob("*.md"))
    found.update(doc_pages(root))
    if (root / "spec").is_dir():
        found.update((root / "spec").rglob("*.yaml"))
    if (root / "src").is_dir():
        found.update((root / "src").rglob("*.rs"))
    return sorted(found)


def check(root: Path) -> list[str]:
    """Return the problems as 'file:line: message' strings."""
    problems = []
    for path in checked_files(root):
        rel = path.relative_to(root).as_posix()
        for number, text in selected_lines(path, root):
            for pattern, label in PATTERNS:
                if pattern.search(text):
                    problems.append(f"{rel}:{number}: {label}: {text.strip()[:120]}")
    return problems


def self_test() -> int:
    """Show that the check fails on plan row and on a task name, and passes on a COBOL name."""
    cases = [
        ("README.md", "The plan row sets the size.\n", 1),
        ("CHANGELOG.md", "- 2026-12-24 SPECIAL-BESSEL-ZEROS-RS: new functions.\n", 1),
        ("CHANGELOG.md", "- see Row SPECIAL-AIRY-FUNCTIONS-RS for this.\n", 1),
        ("CHANGELOG.md", "- the RM-ADD-OK check passes.\n", 0),
        ("docs/guide/a.md", "```\nplan row in code is not checked\n```\n", 0),
    ]
    for name, text, expected in cases:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            target = root / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8")
            found = len(check(root))
            if (found > 0) != (expected > 0):
                print(f"self-test: {name}: expected {expected} problem(s), found {found}",
                      file=sys.stderr)
                return 1
    print("self-test: ok")
    return 0


def main() -> int:
    """Run the check on the repository, or the self-test."""
    parser = argparse.ArgumentParser(description="Check user-facing text for internal words.")
    parser.add_argument("--root", default=None)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    root = Path(args.root) if args.root else Path(__file__).resolve().parent.parent
    problems = check(root)
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        print(f"check_user_text: {len(problems)} problem(s)", file=sys.stderr)
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
