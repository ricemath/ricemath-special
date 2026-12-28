"""Put the current Languages line of tools/check_pages.py into every user page.

Run from the repository root: python3 -I csharp/tools/set_languages.py
A user page is a Markdown file with the `<!-- user-page -->` mark. The script is safe to run again.
"""

import importlib.util
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
_SPEC = importlib.util.spec_from_file_location(
    "check_pages", ROOT / "tools" / "check_pages.py"
)
assert _SPEC is not None
assert _SPEC.loader is not None
check_pages = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(check_pages)


def main() -> int:
    """Rewrite the Languages line of each user page."""
    changed = 0
    for path in sorted(ROOT.rglob("*.md")):
        if (
            "target" in path.parts
            or "node_modules" in path.parts
            or ".git" in path.parts
        ):
            continue
        text = path.read_text(encoding="utf-8")
        if check_pages.MARK not in text:
            continue
        new = re.sub(
            r"^\*\*Languages:\*\*.*$",
            lambda _: check_pages.LANGUAGES,
            text,
            count=1,
            flags=re.MULTILINE,
        )
        if new != text:
            path.write_text(new, encoding="utf-8")
            changed += 1
            print(f"set_languages: {path.relative_to(ROOT)}")
    print(f"set_languages: {changed} pages changed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
