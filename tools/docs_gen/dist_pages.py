"""Add the distribution function text to the MATLAB, R, Fortran, COBOL and XLL pages.

Run from the repository root: python3 -I tools/docs_gen/dist_pages.py matlab|r|fortran|cobol|xll
The text comes from docs/pages/functions.md and the spreadsheet table of docs/c-api.md. The example output
of the MATLAB page is computed with Octave (the MEX file folder is the second argument). Safe to run again.
"""

import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from dist_sections import FUNCS, ROOT, fields

NAMES = [b for b, _ in FUNCS]


def fmt(lang: str, name: str) -> str:
    return {
        "matlab": f"ricemath.special.{name}",
        "r": f"rm_{name}",
        "fortran": f"rm_{name}",
        "cobol": f"rm_special_{name}",
        "xll": f"SPECIAL.{name.upper()}",
    }[lang]


def spreadsheet(lang: str) -> str:
    text = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    found = re.search(r"### Spreadsheet names\n\n(.*?)\n## ", text, re.DOTALL)
    assert found is not None
    block = found.group(1)
    names = sorted(
        set(NAMES + ["student_t_cdf", "f_cdf", "f_sf", "beta_inc", "beta_inc_inv", "binomial_cdf"]),
        key=len,
        reverse=True,
    )
    pattern = re.compile(r"(?<![\w.])(" + "|".join(names) + r")(?=\()")
    out = []
    for line in block.splitlines():
        if line.startswith("|") and "---" not in line and "Spreadsheet name" not in line:
            head, call, notes = line.split("|")[1:4]
            call = pattern.sub(lambda m: fmt(lang, m.group(1)), call)
            line = f"|{head}|{call}|{notes}|"
        out.append(line)
    extra = {
        "fortran": " Each name is a subroutine: `call rm_name(arguments, result, status)`.",
        "cobol": " Each name is a CALL with the arguments BY VALUE, then the result and the detail BY REFERENCE.",
    }.get(lang, "")
    return (
        "### Spreadsheet names\n\n"
        + "\n".join(out).replace("of this library, with", "of this library, with", 1).rstrip()
        + ("\n" + extra + "\n" if extra else "\n")
    )


def fld(base: str, index: int) -> str:
    """The text of one labelled field of functions.md: 0 plain words, 1 inputs, 2 result, 3 failures."""
    return fields(base).split("\n\n")[index].split(":** ", 1)[1]


def example_call(base: str) -> str:
    page = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    sec = re.search(rf"^### {base}\n\n(.*?)(?=^#{{2,3}} |\Z)", page, re.MULTILINE | re.DOTALL)
    assert sec is not None
    ex = re.search(rf"\*\*Example:\*\* `({base}\([^`]*\))`", sec.group(1))
    assert ex is not None
    return ex.group(1)


def matlab_section(base: str, args: str, mex: str) -> str:
    call = example_call(base).replace(base, f"ricemath.special.{base}", 1)
    code = f"fprintf('%.12g\\n', {call});\n"
    run = subprocess.run(
        [
            "octave",
            "--no-gui",
            "--no-window-system",
            "--norc",
            "--quiet",
            "--eval",
            f"addpath('matlab/src', 'matlab/generated', '{mex}'); " + code,
        ],
        capture_output=True,
        text=True,
        check=True,
        cwd=ROOT,
    )
    names = args.split(", ")
    rows = "\n".join(
        f"| `{n}` | `double` or `single` array | none, except as the line above says | Argument `{n}`. | As the line above says. |"
        for n in names
    )
    return (
        f"### `{base}`\n\n- **In plain words:** " + fld(base, 0) + "\n\n"
        f"- **Call:** `y = ricemath.special.{base}({args})`, or `[y, err] = ricemath.special.{base}({args})`.\n"
        "- **Inputs:** each input is a real numeric or logical array. Scalars broadcast; other sizes must agree.\n\n"
        "| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n"
        + rows
        + "\n\n"
        + "- **Limits:** "
        + fld(base, 1)
        + "\n"
        + "- **Result:** "
        + fld(base, 2)
        + "\n"
        "- **Errors:** MATLAB throws `ricemath:special:invalid_input` for an input outside the limits and `ricemath:special:no_value` for a result that is not finite. With two outputs, `y` is empty and `err.status` holds the code. Correct the input to fit the limits.\n"
        f"- **Example:**\n\n<!-- function example -->\n```matlab\n{code}```\n```text\n{run.stdout}```\n\n"
    )


def table(lang: str) -> str:
    rows = ["| Call | What it does | Inputs |", "|---|---|---|"]
    for base, args in FUNCS:
        what = fld(base, 0)
        inputs = fld(base, 1)
        if lang == "fortran":
            call = f"`call rm_{base}({args}, result, status)`"
        elif lang == "cobol":
            call = f'`CALL "rm_special_{base}"` with `{args}`'
        elif lang == "xll":
            call = f"`SPECIAL.{base.upper()}({args})`"
        else:
            call = f"`rm_{base}({args})`"
        rows.append(f"| {call} | {what} | {inputs} |")
    return "\n".join(rows) + "\n"


def main() -> int:
    lang = sys.argv[1]
    marker = "<!-- distribution functions -->"
    path = {
        "matlab": "docs/matlab.md",
        "r": "r/README.md",
        "fortran": "fortran/README.md",
        "cobol": "cobol/README.md",
        "xll": "docs/excel-xll.md",
    }[lang]
    p = ROOT / path
    text = p.read_text(encoding="utf-8")
    if marker in text:
        return 0
    if lang == "matlab":
        add = (
            marker
            + "\n\n### Distribution functions\n\nThese functions give the tail and quantile of a named distribution. The plain call comes first in each section. Each has a `single` form with the same name.\n\n"
        )
        add += (
            "".join(matlab_section(b, a, sys.argv[2]) for b, a in FUNCS) + spreadsheet(lang) + "\n"
        )
        where = "\n## Errors\n"
        text = text.replace(where, "\n" + add + where, 1)
    else:
        intro = {
            "r": "These functions give the tail and quantile of a named distribution. Each has an `_f32` form with the same arguments. An error raises an R condition of class `ricemath_invalid_input` or `ricemath_no_value`.",
            "fortran": "These subroutines give the tail and quantile of a named distribution. Each has a `real(c_double)` and a `real(c_float)` form under one generic name. The status is 0 when the call works. `detail` is optional.",
            "cobol": "The library gives the tail and quantile of a named distribution with these calls. Each has an `_f32` form with the same name and `COMP-1` arguments. The status is 0 when the call works. The test `cobol/tests/distributions.cob` replays the reference file.",
            "xll": "These worksheet functions give the tail and quantile of a named distribution. They take plain numbers. They have no `_U` form: a later task adds it. A bad input gives `#NUM!`.",
        }[lang]
        add = f"{marker}\n\n## Distribution functions\n\n{intro}\n\n{table(lang)}\n{spreadsheet(lang)}\n"
        if lang == "r":
            where = "\n## How to read an error\n"
            text = (
                text.replace(where, "\n" + add + where, 1)
                if where in text
                else text.rstrip("\n") + "\n\n" + add
            )
        elif lang == "xll":
            where = "\n## Uncertainty\n"
            text = text.replace(where, "\n" + add + where, 1)
        else:
            where = "\n## Numbers with an uncertainty (optional)\n"
            text = text.replace(where, "\n" + add + where, 1)
    p.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
