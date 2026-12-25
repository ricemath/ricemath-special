#!/usr/bin/env python3
"""Check the text that a user reads for words about the work on the library.

Standard library only. Run from anywhere:

    python3 -I tools/check_user_text.py            # check the repository
    python3 -I tools/check_user_text.py --self-test

It reads README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/ (source, via, read, locator, note) and
the doc comments (//! and ///) of src/. It fails, with file and line, on:

  - `plan row` and `plan rows`;
  - a task name: SPECIAL- followed by at least three more words in capitals joined by `-`;
  - `Row ` or `task ` before a word in capitals that starts with SPECIAL-.

It does not read cobol/, fenced code blocks, PROVENANCE.md, PLAN.md, docs/planning/,
docs/expansion/ or docs/sources/: names such as RM-...-OK are real COBOL names there.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# docs/*.md files that no page links to. Each is a work note, not user text.
WORK_NOTES = {
    # (none yet: every docs/*.md file is a page or is linked from one)
}

PLAN_ROW = re.compile(r"plan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bSPECIAL(?:-[A-Z0-9]+){3,}")
TASK_BEFORE = re.compile(r"\b(?:Row|row|task|Task)\s+(?:text\s+)?`?SPECIAL-")
CITATION = re.compile(r"^\s*-?\s*(source|via|read|locator|note):\s*(.*)$")
DOC_COMMENT = re.compile(r"^\s*(//!|///)(.*)$")


def problems(text):
    """Return (line_number, message) for each bad line of a text."""
    found = []
    for n, line in enumerate(text.splitlines(), 1):
        if PLAN_ROW.search(line):
            found.append((n, "plan row"))
        if TASK_NAME.search(line):
            found.append((n, "task name"))
        if TASK_BEFORE.search(line):
            found.append((n, "task name after Row or task"))
    return found


def markdown_prose(text):
    """Blank out fenced code blocks, keeping line numbers."""
    out, fenced = [], False
    for line in text.splitlines():
        if line.lstrip().startswith("```"):
            fenced = not fenced
            out.append("")
        else:
            out.append("" if fenced else line)
    return "\n".join(out)


def citation_text(text):
    """Keep only the value of the citation fields of a spec file."""
    out = []
    for line in text.splitlines():
        m = CITATION.match(line)
        out.append(m.group(2) if m else "")
    return "\n".join(out)


def doc_comment_text(text):
    out = []
    for line in text.splitlines():
        m = DOC_COMMENT.match(line)
        out.append(m.group(2) if m else "")
    return "\n".join(out)


def user_files():
    files = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    files += sorted(p for p in ROOT.glob("*/README.md") if p.parent.name != "cobol")
    files += sorted(p for p in (ROOT / "docs").glob("*.md") if p.name not in WORK_NOTES)
    for sub in ("pages", "guide", "validation"):
        d = ROOT / "docs" / sub
        if d.is_dir():
            files += sorted(p for p in d.rglob("*") if p.is_file() and p.suffix in {".md", ".html", ".txt", ".rst"})
    return [f for f in files if f.is_file()]


def check_repo():
    bad = []
    for path in user_files():
        text = markdown_prose(path.read_text(encoding="utf-8"))
        bad += [(path, n, msg) for n, msg in problems(text)]
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        text = citation_text(path.read_text(encoding="utf-8"))
        bad += [(path, n, msg) for n, msg in problems(text)]
    for path in sorted((ROOT / "src").rglob("*.rs")):
        text = doc_comment_text(path.read_text(encoding="utf-8"))
        bad += [(path, n, msg) for n, msg in problems(text)]
    for path, n, msg in bad:
        print(f"{path.relative_to(ROOT)}:{n}: {msg}")
    return len(bad)


def self_test():
    cases = [
        ("see the plan row for this", 1),
        ("the plan rows say so", 1),
        ("task SPECIAL-BESSEL-ZEROS-RS", 2),
        ("Row SPECIAL-POLYLOG-AND-FERMI-DIRAC-RS writes this", 2),
        ("the text SPECIAL-BESSEL-REAL-ORDER-RS-1 quotes it", 1),
        ("COBOL name RM-PRINT-OK is a real name", 0),
        ("the file cobol/RM-PRINT-OK.cob", 0),
        ("the words row and task are fine", 0),
        ("(via the task)", 0),
    ]
    failed = 0
    for text, want in cases:
        got = len(problems(text))
        if got == 0 and want == 0 or (got > 0 and want > 0):
            continue
        failed += 1
        print(f"self-test FAIL: {text!r}: found {got}, want {'a problem' if want else 'none'}")
    fence = "```\nplan row inside code\n```\n"
    if problems(markdown_prose(fence)):
        failed += 1
        print("self-test FAIL: code block was checked")
    if failed:
        return 1
    print("self-test ok")
    return 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    if self_test():
        return 1
    bad = check_repo()
    if bad:
        print(f"check_user_text: {bad} problem(s)")
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
