"""Add the distribution function sections to a language page from docs/pages/functions.md.

Run from the repository root: python3 -I tools/docs_gen/dist_sections.py java|python
A section is added only when the page lacks it. The script is safe to run again.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
FUNCS = [
    ("chi2_cdf", "x, k"), ("chi2_sf", "x, k"), ("chi_square_quantile", "p, k"),
    ("chi_square_quantile_upper", "q, k"), ("poisson_cdf", "k, mean"), ("poisson_sf", "k, mean"),
    ("student_t_sf", "t, df"), ("student_t_ppf", "p, df"), ("student_t_two_sided_quantile", "confidence, df"),
    ("gamma_dist_cdf", "x, shape, scale"), ("gamma_dist_sf", "x, shape, scale"),
    ("gamma_dist_quantile", "p, shape, scale"), ("f_quantile", "p, d1, d2"),
    ("f_quantile_upper", "q, d1, d2"), ("binomial_sf", "k, n, p"), ("neg_binomial_cdf", "k, r, p"),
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


def main() -> int:
    lang = sys.argv[1]
    if lang == "java":
        path, marker = ROOT / "java/README.md", "\n## Numbers with an uncertainty"
    elif lang == "python":
        path, marker = ROOT / "python/README.md", None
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
            head = (f"### `{base}`\n\n- **Call:** `def {base}({', '.join(a + ': float' for a in args.split(', '))}) -> float`. "
                    f"The f32 form is `{base}_f32` with the same arguments.\n\n")
        add += head + fields(base) + "\n\n\n"
    if not add:
        return 0
    if marker:
        text = text.replace(marker, "\n" + add.rstrip("\n") + "\n\n" + marker, 1) if marker in text else text + add
    else:
        text = text.rstrip("\n") + "\n\n" + add
    path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
