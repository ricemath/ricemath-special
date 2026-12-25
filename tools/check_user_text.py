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
checked: no page shows it. Work notes in docs/ that no page links to are listed in
UNLINKED_NOTES, each with a reason.

Usage: python3 -I tools/check_user_text.py [--root DIR]
       python3 -I tools/check_user_text.py --self-test
"""

import argparse
import re
import sys
import tempfile
from pathlib import Path

# Work notes under docs/ that no page links to. They are not user text, so they are not
# checked. Each entry gives the reason.
UNLINKED_NOTES = {
    "docs/validation-notes.md": "internal validation log; no page links to it",
}

PATTERNS = [
    (re.compile(r"\bplan rows?\b", re.IGNORECASE), "plan row"),
    (re.compile(r"\bSPECIAL-[A-Z0-9]+(?:-[A-Z0-9]+){2,}\b"), "task name"),
    (re.compile(r"\b(?:Row|task) `?SPECIAL-"), "task name after Row or task"),
]

SPEC_FIELD = re.compile(r"^\s*-?\s*(source|via|read|locator|note):")
RUST_DOC = re.compile(r"^\s*(//!|///)")


def fenced_lines(lines):
    """Yield (number, text) for lines outside fenced code blocks."""
    inside = False
    for number, text in enumerate(lines, 1):
        if text.lstrip().startswith("```"):
            inside = not inside
            continue
        if not inside:
            yield number, text


def selected_lines(path, root):
    """Yield (number, text) of the checked text of one file."""
    rel = path.relative_to(root).as_posix()
    lines = path.read_text(encoding="utf-8").splitlines()
    if rel in UNLINKED_NOTES:
        return
    if path.suffix == ".yaml":
        for number, text in enumerate(lines, 1):
            if SPEC_FIELD.match(text):
                yield number, text
    elif path.suffix == ".rs":
        for number, text in enumerate(lines, 1):
            if RUST_DOC.match(text):
                yield number, text
    else:
        yield from fenced_lines(lines)


def checked_files(root):
    """Return the files that the check reads, in sorted order."""
    found = set()
    for name in ("README.md", "CHANGELOG.md"):
        if (root / name).is_file():
            found.add(root / name)
    for sub in root.iterdir():
        if sub.is_dir() and sub.name not in ("cobol", "docs", ".git", "target", ".codegraph"):
            readme = sub / "README.md"
            if readme.is_file():
                found.add(readme)
    for md in (root / "docs").glob("*.md"):
        found.add(md)
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        base = root / folder
        if base.is_dir():
            found.update(p for p in base.rglob("*") if p.is_file() and p.suffix in (".md", ".html", ".txt"))
    if (root / "spec").is_dir():
        found.update((root / "spec").rglob("*.yaml"))
    if (root / "src").is_dir():
        found.update((root / "src").rglob("*.rs"))
    return sorted(found)


def check(root):
    """Return the list of problems as 'file:line: message' strings."""
    problems = []
    for path in checked_files(root):
        rel = path.relative_to(root).as_posix()
        for number, text in selected_lines(path, root):
            for pattern, label in PATTERNS:
                if pattern.search(text):
                    problems.append(f"{rel}:{number}: {label}: {text.strip()[:120]}")
    return problems


def self_test():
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
                print(f"self-test: {name}: expected {expected} problem(s), found {found}", file=sys.stderr)
                return 1
    print("self-test: ok")
    return 0


def main():
    parser = argparse.ArgumentParser()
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
