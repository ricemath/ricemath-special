"""Add the distribution function sections to docs/perl.md from docs/pages/functions.md.

Run from the repository root with RICEMATH_SPECIAL_LIB set: python3 -I tools/docs_gen/dist_perl_page.py
The example output is made by running the Perl call. The script is safe to run again.
"""

import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools" / "docs_gen"))
from dist_sections import FUNCS


def main() -> int:
    page = ROOT / "docs/perl.md"
    text = page.read_text(encoding="utf-8")
    docs = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    rows = sections = ""
    for base, args in FUNCS:
        if f"### `{base}`" in text:
            continue
        body = re.search(rf"^### {base}\n\n(.*?)(?=^#{{2,3}} |\Z)", docs, re.MULTILINE | re.DOTALL).group(1)

        def field(label: str, body: str = body) -> str:
            return re.search(rf"^\*\*{label}:\*\* (.+)$", body, re.MULTILINE).group(1)

        names = [a.strip() for a in args.split(",")]
        call = re.search(rf"`{base}\(([^`]*)\)`", field("Example")).group(1)
        code = f'printf "%.10g\\n", {base}({call});'
        out = subprocess.run(
            ["perl", f"-I{ROOT}/perl/lib", "-MMath::RiceMath::Special=" + base, "-e", code],
            capture_output=True,
            text=True,
            check=True,
            env=os.environ,
        ).stdout
        scalars = ", ".join("$" + n for n in names)
        trs = "\n".join(
            f"| `{n}` | number | see the line above | Argument `{n}` | As the line above says. |"
            for n in names
        )
        rows += f"| [`{base}`](#{base}) | `{base}_f32` |\n"
        sections += (
            f"### `{base}`\n\n- **In plain words:** {field('In plain words')}\n\n"
            f"- **Call:** `my $result = {base}({scalars});`, after `use Math::RiceMath::Special qw({base});`. Call `{base}_f32({scalars})` for `f32`.\n"
            f"- **Inputs:** {field('Inputs')}\n\n| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n{trs}\n\n"
            f"- **Result:** One number. {field('Result')}\n"
            "- **Errors:** The call throws an exception object. Catch it with `eval`.\n"
            "  - `Math::RiceMath::Special::Error::InvalidInput`: an input is not valid; the error names the argument. Give an input inside the limits above.\n"
            "  - `Math::RiceMath::Special::Error::NoValue`: the result is not finite.\n"
            f"- **Example:**\n\n```perl\n{code}\n```\n\n```text\n{out}```\n\n"
            f"- **Method:** {re.search(r'^[*][*]Method:[*][*] (.+)$', body, re.MULTILINE).group(1)}\n\n"
        )
    if not sections:
        return 0
    row0 = "| [`beta_inc_inv`](#beta_inc_inv) | `beta_inc_inv_f32` |\n"
    text = text.replace(row0, row0 + rows, 1).replace(
        "## Measured inputs", sections + "## Measured inputs", 1
    )
    page.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
