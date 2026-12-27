#!/usr/bin/env python3
"""Reject pinned registry versions on public pip and npm install lines."""

from __future__ import annotations

import re
import sys
from pathlib import Path

VERSION = re.compile(r"(?<![0-9])v?[0-9]+\.[0-9]+\.[0-9]+(?![0-9])")
COMMAND = re.compile(r"\b(?:pip|npm)\s+install\b", re.IGNORECASE)
PAGES = (
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "perl/README.md",
    "docs",
)


def violations(text: str) -> list[tuple[int, str]]:
    """Return install lines that pin a three-part registry version."""
    return [
        (number, line.strip())
        for number, line in enumerate(text.splitlines(), 1)
        if COMMAND.search(line) and VERSION.search(line)
    ]


def check(paths: tuple[str, ...] = PAGES) -> int:
    """Print stale install pins in the user-facing package pages."""
    failed = False
    for name in paths:
        path = Path(name)
        files = sorted(path.rglob("*.md")) if path.is_dir() else [path]
        for file in files:
            for number, line in violations(file.read_text(encoding="utf-8")):
                print(f"{file}:{number}: registry version on install line: {line}", file=sys.stderr)
                failed = True
    return int(failed)


def self_test() -> int:
    """Check that pinned pip/npm installs fail and unpinned installs pass."""
    pinned = "pip install pyrmathspecial==0.1.0"
    pinned_npm = "npm install @ricemath/special@0.1.0"
    plain = "npm install @ricemath/special"
    if len(violations(pinned)) != 1 or len(violations(pinned_npm)) != 1:
        print("self-test failed to detect pinned registry versions", file=sys.stderr)
        return 1
    if violations(plain):
        print("self-test rejected an unpinned install line", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    if len(sys.argv) == 2 and sys.argv[1] == "--self-test":
        raise SystemExit(self_test())
    if len(sys.argv) != 1:
        raise SystemExit(2)
    raise SystemExit(check())
