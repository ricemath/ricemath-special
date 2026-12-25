# Copyright (c) 2026 Kevin J. Rice
"""Write the stable-helper sections of python/README.md and the rows of docs/python.md.

Run from the repository root: PYTHONPATH=python python3 tools/gen_python_stable_docs.py
The example outputs come from the library, not from this file. A second run changes nothing.
"""

import sys
from pathlib import Path

import pyrmathspecial as special  # pyright: ignore[reportMissingImports]

ROOT = Path(__file__).resolve().parents[1]
ANY = "A real number."
NONE_ERR = (
    "No call raises an exception here. A NaN gives NaN. The error classes of the Errors section, "
    "for example `InvalidInputError` (also `ValueError`), do not occur."
)
# name: (plain words, [(arg, meaning, limits)], result, error text or None, example args, method)
F = {
    "log1pexp": (
        "Gives ln(1 + e^x) without overflow. It is the softplus function.",
        [("x", ANY, "Any.")],
        "ln(1 + e^x).",
        None,
        (30.0,),
        "x + ln(1 + e^-x) above 0, ln(1 + e^x) below.",
    ),
    "log1mexp": (
        "Gives ln(1 - e^x) for x at most 0. It stays exact for small absolute x.",
        [("x", ANY, "At most 0.")],
        "ln(1 - e^x). It is -infinity at 0.",
        ("`InvalidInputError` (also `ValueError`): `x` is more than 0. Pass a value at most 0.",),
        (-1e-10,),
        "ln(-expm1(x)) near 0 and ln_1p(-e^x) far from 0.",
    ),
    "logaddexp": (
        "Gives ln(e^a + e^b) without overflow.",
        [("a", ANY, "Any."), ("b", ANY, "Any.")],
        "ln(e^a + e^b).",
        None,
        (1000.0, 1000.0),
        "The larger argument plus ln_1p of e to the difference.",
    ),
    "logsubexp": (
        "Gives ln(e^a - e^b) for a at least b.",
        [("a", ANY, "At least `b`."), ("b", ANY, "At most `a`.")],
        "ln(e^a - e^b).",
        (
            (
                "`InvalidInputError` (also `ValueError`): `a` is less than `b`. "
                "Swap or change the arguments."
            ),
        ),
        (2.0, 1.0),
        "a + log1mexp(b - a).",
    ),
    "logit": (
        "Gives ln(p / (1 - p)), the inverse of expit.",
        [("p", "A chance.", "From 0 to 1.")],
        "ln(p / (1 - p)). It is -infinity at 0 and +infinity at 1.",
        ("`InvalidInputError` (also `ValueError`): `p` is outside 0 to 1. Pass a chance.",),
        (0.25,),
        "ln_1p of (2p - 1) / (1 - p) near the middle, ln(p) - ln_1p(-p) elsewhere.",
    ),
    "expit": (
        "Gives 1 / (1 + e^-x), the logistic function.",
        [("x", ANY, "Any.")],
        "A value from 0 to 1.",
        None,
        (0.0,),
        "One form for x below 0 and the mirror form above, so e^|x| never overflows.",
    ),
    "log_expit": (
        "Gives ln(expit(x)) without loss for large |x|.",
        [("x", ANY, "Any.")],
        "ln(1 / (1 + e^-x)). It is at most 0.",
        None,
        (-40.0,),
        "-log1pexp(-x).",
    ),
    "xlogy": (
        "Gives x times ln(y), and 0 when x is 0.",
        [("x", ANY, "Any."), ("y", ANY, "Any.")],
        "x ln(y), with 0 when x = 0.",
        None,
        (0.0, 0.0),
        "A check for x = 0 before the product.",
    ),
    "xlog1py": (
        "Gives x times ln(1 + y), and 0 when x is 0.",
        [("x", ANY, "Any."), ("y", ANY, "Any.")],
        "x ln(1 + y), with 0 when x = 0.",
        None,
        (2.0, 1e-20),
        "A check for x = 0 and ln_1p for the logarithm.",
    ),
    "entr": (
        "Gives the entropy term -x ln(x) for x at least 0.",
        [("x", ANY, "Any.")],
        "-x ln(x). It is 0 at 0 and -infinity for x below 0.",
        None,
        (0.5,),
        "A check for x = 0 and for x below 0.",
    ),
    "rel_entr": (
        "Gives the relative entropy term x ln(x / y).",
        [("x", ANY, "Any."), ("y", ANY, "Any.")],
        "x ln(x / y), with 0 when x = y = 0.",
        None,
        (0.5, 0.25),
        "Cases for zero and negative arguments, then x ln(x / y).",
    ),
    "sinc": (
        "Gives sin(x) / x, and 1 at 0.",
        [("x", ANY, "Any.")],
        "sin(x) / x.",
        None,
        (3.0,),
        "A series near 0 and the quotient elsewhere.",
    ),
    "sinc_pi": (
        "Gives sin(pi x) / (pi x), and 1 at 0. It is the NumPy sinc.",
        [("x", ANY, "Any.")],
        "sin(pi x) / (pi x).",
        None,
        (0.5,),
        "A reduction of x modulo 2 so that the zeros are exact.",
    ),
    "cosm1": (
        "Gives cos(x) - 1 without loss for small x.",
        [("x", ANY, "Any.")],
        "cos(x) - 1.",
        None,
        (1e-5,),
        "-2 sin(x / 2)^2.",
    ),
    "exprel": (
        "Gives (e^x - 1) / x, and 1 at 0.",
        [("x", ANY, "Any.")],
        "(e^x - 1) / x.",
        None,
        (1e-10,),
        "expm1(x) / x with a series near 0.",
    ),
    "powm1": (
        "Gives x^y - 1 without loss when x^y is near 1.",
        [("x", ANY, "A negative `x` needs a whole `y`."), ("y", ANY, "Any.")],
        "x^y - 1.",
        (
            (
                "`InvalidInputError` (also `ValueError`): `x` is negative "
                "and `y` is not a whole number. Change `y`."
            ),
        ),
        (1.0000001, 3.0),
        "expm1(y ln(x)) for positive x.",
    ),
    "sqrt1pm1": (
        "Gives sqrt(1 + x) - 1 without loss for small x.",
        [("x", ANY, "At least -1.")],
        "sqrt(1 + x) - 1.",
        ("`InvalidInputError` (also `ValueError`): `x` is less than -1. Pass `x` at least -1.",),
        (1e-10,),
        "x / (sqrt(1 + x) + 1).",
    ),
    "log1pmx": (
        "Gives ln(1 + x) - x without loss for small x.",
        [("x", ANY, "More than -1.")],
        "ln(1 + x) - x.",
        ("`InvalidInputError` (also `ValueError`): `x` is -1 or less. Pass `x` more than -1.",),
        (1e-4,),
        "A series for |x| below 1/2 and ln_1p(x) - x elsewhere.",
    ),
    "hypot3": (
        "Gives sqrt(x^2 + y^2 + z^2) without overflow.",
        [("x", ANY, "Any."), ("y", ANY, "Any."), ("z", ANY, "Any.")],
        "The length of the vector (x, y, z).",
        None,
        (3.0, 4.0, 12.0),
        "Scaling by the largest magnitude.",
    ),
    "logsumexp": (
        "Gives ln(e^x0 + e^x1 + ...) for a list of numbers, without overflow.",
        [
            (
                "x",
                "Any sequence of numbers, or a NumPy array, which is not copied.",
                "Any length. An empty list gives -infinity.",
            )
        ],
        "ln of the sum of e to each item.",
        None,
        ([1.0, 2.0, 3.0],),
        "The largest item plus ln of the sum of e to the differences.",
    ),
    "logsumexp_weighted": (
        "Gives ln|sum(w_i e^x_i)| and the sign of the sum.",
        [
            ("x", "Any sequence of numbers.", "Any length."),
            ("w", "Weights, a sequence of numbers.", "The same length as `x`."),
        ],
        "A tuple (value, sign). The sign is 1, -1 or 0.",
        (
            (
                "`ValueError`: `x` and `w` have different lengths. Pass lists of the same length. "
                "It is not a `SpecialError`; the classes of the Errors section, "
                "for example `InvalidInputError` (also `ValueError`), do not occur."
            ),
        ),
        ([0.0, 0.0], [1.0, -3.0]),
        "The largest item as scale, then a signed sum of the weights.",
    ),
}


def fmt(v: object) -> str:
    """Format one example value."""
    return repr(v)


def section(name: str) -> str:
    """Return the README section of one function."""
    plain, args, result, errors, example, method = F[name]
    seq = name.startswith("logsumexp")
    hint = ", ".join(f"{a[0]}: {'Iterable[float]' if seq else 'float'}" for a in args)
    ret = "tuple[float, float]" if name.endswith("weighted") else "float"
    kind = "sequence of float" if seq else "float"
    out = [
        f"### `{name}`",
        "",
        f"- **In plain words:** {plain}",
        "",
        (
            f"- **Call:** `def {name}({hint}) -> {ret}`. "
            f"The f32 form is `{name}_f32` with the same arguments."
        ),
        "- **Inputs:**",
        "",
        "  | Name | Type | Unit | Meaning | Limits |",
        "  | --- | --- | --- | --- | --- |",
    ]
    for a, meaning, limit in args:
        out.append(f"  | `{a}` | `{kind}` | none | {meaning} | {limit} |")
    out += [
        "",
        f"- **Result:** {'`tuple`' if name.endswith('weighted') else '`float`'}, no unit. {result}",
        "- **Errors:**",
    ]
    if errors:
        out += [f"  - {e}" for e in errors]
    else:
        out.append(f"  - {NONE_ERR}")
    call = f"special.{name}(" + ", ".join(fmt(e) for e in example) + ")"
    value = getattr(special, name)(*example)
    out += [
        "- **Example:**",
        "",
        "  ```python",
        "  import pyrmathspecial as special",
        "",
        f"  print({call})",
        "  ```",
        "",
        "  ```text",
        f"  {value!r}".replace("(", "(", 1),
        "  ```",
        "",
        f"- **Method:** {method}",
        "",
    ]
    return "\n".join(out)


def main() -> None:
    """Write the sections."""
    readme = ROOT / "python/README.md"
    text = readme.read_text()
    if "### `log1pexp`" not in text:
        rows = "\n".join(f"| [`{n}`](#{n}) | `{n}_f32` | {F[n][0]} |" for n in F) + "\n"
        anchor = "| [`struve_l1`](#struve_l1) | `struve_l1_f32` |"
        i = text.index(anchor)
        j = text.index("\n", i) + 1
        text = text[:j] + rows + text[j:]
        marker = "The package also gives `__version__`"
        k = text.index(marker)
        text = text[:k] + "\n".join(section(n) for n in F) + "\n" + text[k:]
        readme.write_text(text)
    guide = ROOT / "docs/python.md"
    g = guide.read_text()
    if "| `log1pexp` |" not in g:
        add = ""
        for n in F:
            c = "rm_special_" + n
            add += f"| `{n}` | `{c}` | `{n}_f32` | `{c}_f32` |\n"
        anchor = (
            "| `struve_l1` | `rm_special_struve_l1` | "
            "`struve_l1_f32` | `rm_special_struve_l1_f32` |\n"
        )
        i = g.index(anchor) + len(anchor)
        guide.write_text(g[:i] + add + g[i:])


if __name__ == "__main__":
    sys.exit(main())
