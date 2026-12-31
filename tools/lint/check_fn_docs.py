"""Require section headings in every public function's outer line rustdoc.

Run with python3 -I tools/lint/check_fn_docs.py. Only the standard library is used.
Comments and literals are masked before finding items, so examples are not functions.
Restricted visibility helpers (pub(crate), pub(super)) are not public API.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LITERAL = re.compile(r'\br(\#*)"|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'|//[^\n]*|/\*',
                     re.DOTALL)
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe)\s+)*fn\s+(\w+)\b")


def mask_source(source: str) -> str:
    """Blank comments and literals while preserving offsets and line numbers."""
    pieces = []
    offset = 0
    while match := LITERAL.search(source, offset):
        start, end = match.span()
        if match.group().startswith("/*"):
            depth = 1
            while depth and end < len(source):
                token = re.search(r"/\*|\*/", source[end:])
                if token is None:
                    end = len(source)
                    break
                depth += 1 if token.group() == "/*" else -1
                end += token.end()
        elif match.group(1) is not None:
            closing = '"' + match.group(1)
            finish = source.find(closing, end)
            end = len(source) if finish < 0 else finish + len(closing)
        pieces.extend((source[offset:start], re.sub(r"[^\n]", " ", source[start:end])))
        offset = end
    pieces.append(source[offset:])
    return "".join(pieces)


def doc_lines(source: str, masked: str, start: int) -> list[str]:
    """Collect the attached /// block, crossing whitespace and item attributes."""
    end = start
    docs = []
    while end > 0:
        prefix = masked[:end].rstrip()
        if prefix.endswith("]"):
            cursor, depth = len(prefix) - 1, 1
            while cursor > 0 and depth:
                cursor -= 1
                depth += (prefix[cursor] == "]") - (prefix[cursor] == "[")
            if cursor > 0 and prefix[cursor - 1] == "#":
                end = cursor - 1
                continue
        begin = source.rfind("\n", 0, end) + 1
        line = source[begin:end].strip()
        if line.startswith("///") and not line.startswith("////"):
            docs.append(line[3:].removeprefix(" ").rstrip())
        elif masked[begin:end].strip():
            break
        end = begin - 1
    return list(reversed(docs))


def headings(lines: list[str]) -> set[str]:
    """Read level-one Markdown headings outside fenced and indented examples."""
    found = set()
    fence = ""
    for line in lines:
        marker = re.match(r" {0,3}(`{3,}|~{3,})", line)
        if marker:
            run = marker.group()
            if not fence:
                fence = run
            elif run[0] == fence[0] and len(run) >= len(fence):
                fence = ""
        elif not fence and (heading := re.match(r" {0,3}# (.*)", line)):
            found.add(heading.group(1).strip().rstrip("#").rstrip())
    return found


def check_source(source: str, path: str) -> list[str]:
    """Return file:line diagnostics for missing public function sections."""
    masked = mask_source(source)
    errors = []
    for item in FUNCTION.finditer(masked):
        # The body starts after the signature; a Result in the body is irrelevant.
        signature = re.split(r"[;{]", masked[item.end():], maxsplit=1)[0]
        required = ["Usage", "Examples", "See also"]
        if re.search(r"->\s*(?:\w+\s*::\s*)*Result\s*<", signature):
            required.append("Errors")
        present = headings(doc_lines(source, masked, item.start()))
        missing = [f"# {section}" for section in required if section not in present]
        if missing:
            line = source.count("\n", 0, item.start()) + 1
            errors.append(f"{path}:{line}: {item.group(1)}: missing {', '.join(missing)}")
    return errors


def main() -> int:
    """Check all Rust source files, returning failure if any section is missing."""
    errors = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        name = path.relative_to(ROOT).as_posix()
        found = check_source(path.read_text(encoding="utf-8"), name)
        if name.startswith("src/generated/"):
            # The number-form tool writes the `_f32` and `_ratio` docs from the plain function.
            found = [e for e in found if not re.search(r": \w+_(f32|ratio): missing", e)]
        errors.extend(found)
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("check_fn_docs: all public functions have the required sections")
    return 0


if __name__ == "__main__":
    sys.exit(main())
