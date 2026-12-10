"""Gate check: a `before-script-linux` value must not change the directory outside a subshell.

The maturin action runs the before script and `maturin build` in one shell, so a bare `cd`
moves the build out of python/. Standard library only.

Usage: check_before_script.py --self-test | check_before_script.py FILE_OR_FOLDER...
"""

import re
import sys
from collections.abc import Iterator
from pathlib import Path

KEY = re.compile(r"^(\s*)before-script-linux:\s*[|>][-+]?\s*$")
CD = re.compile(r"(?:^|[;&|(]|\bthen\b|\bdo\b|\belse\b)\s*cd(?:\s|$)")


def scripts(text: str) -> Iterator[tuple[int, list[str]]]:
    """Yield (first line number, lines) of each block value of before-script-linux."""
    lines = text.splitlines()
    index = 0
    while index < len(lines):
        match = KEY.match(lines[index])
        index += 1
        if not match:
            continue
        indent = len(match.group(1))
        start = index
        block = []
        while index < len(lines):
            line = lines[index]
            if line.strip() and len(line) - len(line.lstrip()) <= indent:
                break
            block.append(line)
            index += 1
        yield start + 1, block


def bad_cd(text: str) -> list[int]:
    """Return the line numbers of a `cd` outside a subshell in each before-script-linux value."""
    found = []
    for first, block in scripts(text):
        depth = 0
        for offset, raw in enumerate(block):
            line = raw.split("#", 1)[0] if raw.lstrip().startswith("#") else raw
            stripped = line.strip()
            if stripped.startswith("("):
                depth += 1
                stripped = stripped[1:].strip()
            if depth == 0 and CD.search(stripped):
                found.append(first + offset)
            if stripped.startswith(")"):
                depth = max(0, depth - 1)
    return found


BASE = """    steps:
      - with:
          before-script-linux: |
            echo a
            cd .. && cargo build
            mkdir -p x
          other: 1
"""

HEAD = """    steps:
      - with:
          before-script-linux: |
            echo a
            (
              set -eu
              cd ..
              cargo build
            ) || exit 1
          other: 1
"""


def self_test() -> None:
    """Check the check: base fails, head passes, other scripts are ignored."""
    problems = []
    if bad_cd(BASE) != [5]:
        problems.append("a cd outside a subshell is not found")
    if bad_cd(HEAD):
        problems.append("a cd inside a subshell is reported")
    if bad_cd("run: |\n  cd ..\n"):
        problems.append("a script that is not before-script-linux is checked")
    if problems:
        sys.exit("self-test: " + "; ".join(problems))
    print("check_before_script: self-test passed")


def main(argv: list[str]) -> int:
    """Run the self-test or check the given files and folders."""
    if argv == ["--self-test"]:
        self_test()
        return 0
    if not argv:
        print(__doc__, file=sys.stderr)
        return 2
    files = []
    for name in argv:
        path = Path(name)
        if path.is_dir():
            files += sorted(p for p in path.rglob("*") if p.suffix in (".yml", ".yaml"))
        else:
            files.append(path)
    status = 0
    for path in files:
        for number in bad_cd(path.read_text(encoding="utf-8")):
            print(f"{path}:{number}: before-script-linux: cd outside a subshell", file=sys.stderr)
            status = 1
    if status == 0:
        print("check_before_script: no cd outside a subshell")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
