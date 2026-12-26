"""Add the distribution function sections to a language page from docs/pages/functions.md.

Run from the repository root: python3 -I tools/docs_gen/dist_sections.py java|python
A section is added only when the page lacks it. The script is safe to run again.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
FUNCS = [
    ("chi2_cdf", "x, k"),
    ("chi2_sf", "x, k"),
    ("chi_square_quantile", "p, k"),
    ("chi_square_quantile_upper", "q, k"),
    ("poisson_cdf", "k, mean"),
    ("poisson_sf", "k, mean"),
    ("student_t_sf", "t, df"),
    ("student_t_ppf", "p, df"),
    ("student_t_two_sided_quantile", "confidence, df"),
    ("gamma_dist_cdf", "x, shape, scale"),
    ("gamma_dist_sf", "x, shape, scale"),
    ("gamma_dist_quantile", "p, shape, scale"),
    ("f_quantile", "p, d1, d2"),
    ("f_quantile_upper", "q, d1, d2"),
    ("binomial_sf", "k, n, p"),
    ("neg_binomial_cdf", "k, r, p"),
]
LABELS = ("In plain words", "Inputs", "Result", "It fails when")


def camel(text: str) -> str:
    first, *rest = text.split("_")
    return first + "".join(p.capitalize() for p in rest)


def fields(base: str) -> str:
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    found = re.search(rf"^### {base}\n\n(.*?)(?=^#{{2,3}} |\Z)", text, re.MULTILINE | re.DOTALL)
    assert found, base
    out = []
    for label in LABELS:
        hit = re.search(rf"^\*\*{label}:\*\* (.+)$", found.group(1), re.MULTILINE)
        assert hit, (base, label)
        out.append(f"**{label}:** {hit.group(1)}")
    return "\n\n".join(out)


def python_section(base: str, args: str) -> str:
    """One section of python/README.md in the layout of the page (example output is computed, not typed)."""
    import contextlib
    import io
    import runpy
    import tempfile

    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    body = re.search(
        rf"^### {base}\n\n(.*?)(?=^#{{2,3}} |\Z)", text, re.MULTILINE | re.DOTALL
    ).group(1)

    def field(label: str) -> str:
        return re.search(rf"^\*\*{label}:\*\* (.+)$", body, re.MULTILINE).group(1)

    names = [a.strip() for a in args.split(",")]
    rows = [
        f"  | `{n}` | `float` | none, except as the line above says | Argument `{n}`. | As the line above says. |"
        for n in names
    ]
    call = re.search(r"`(%s\([^`]*\))`" % base, field("Example")).group(1)
    code = f"import pyrmathspecial as special\n\nprint(special.{call})\n"
    with tempfile.TemporaryDirectory() as tmp:
        script = Path(tmp) / "example.py"
        script.write_text(code, encoding="utf-8")
        buf = io.StringIO()
        sys.path.insert(0, str(ROOT / "python"))
        with contextlib.redirect_stdout(buf):
            runpy.run_path(str(script), run_name="__main__")
    out = buf.getvalue()
    indent = "".join("  " + line + "\n" if line else "\n" for line in code.splitlines())
    sig = ", ".join(f"{n}: float" for n in names)
    return (
        f"### `{base}`\n\n- **In plain words:** {field('In plain words')}\n\n"
        f"- **Call:** `def {base}({sig}) -> float`. The f32 form is `{base}_f32` with the same arguments.\n"
        "- **Inputs:** "
        + field("Inputs")
        + "\n\n  | Name | Type | Unit | Meaning | Limits |\n  | --- | --- | --- | --- | --- |\n"
        + "\n".join(rows).replace("see the meaning", "see below")
        + "\n\n"
        f"- **Result:** `float`. {field('Result')}\n"
        "- **Errors:**\n  - `InvalidInputError` (also `ValueError`): an input is not in the limits; the exception names the argument. Pass a value that is in the limits.\n"
        "  - `NoValueError` (also `ArithmeticError`): the result is not finite.\n"
        f"- **Example:**\n\n  ```python\n{indent}  ```\n\n  ```text\n  {out}  ```\n\n"
        f"- **Method:** {re.search(r'^[*][*]Method:[*][*] (.+)$', body, re.MULTILINE).group(1)}\n"
    )


def main() -> int:
    lang = sys.argv[1]
    if lang == "java":
        path, marker = ROOT / "java/README.md", "\n## Numbers with an uncertainty"
    elif lang == "python":
        path, marker = ROOT / "python/README.md", "\n## Errors\n"
    else:
        return 2
    text = path.read_text(encoding="utf-8")
    add = ""
    for base, args in FUNCS:
        if lang == "java":
            name = camel(base)
            if f"### {name}\n" in text:
                continue
            types = ", ".join(f"double {a}" for a in args.split(", "))
            head = f"### {name}\n\n`double {name}({types})` and a `float` overload with float arguments.\n\n"
        else:
            if f"### `{base}`" in text:
                continue
            head = python_section(base, args)
            add += head + "\n"
            continue
        add += head + fields(base) + "\n\n\n"
    if not add:
        return 0
    if marker:
        text = (
            text.replace(marker, "\n" + add.rstrip("\n") + "\n\n" + marker, 1)
            if marker in text
            else text + add
        )
    else:
        text = text.rstrip("\n") + "\n\n" + add
    path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
