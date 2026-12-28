"""Write the Swift wrappers and the function table of swift/README.md from the C headers.

Run `python3 -I tools/gen_swift.py` to write, or add `--check` to fail on any difference.
"""

import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("capi/include/ricemath_special.h", "capi/include/ricemath_special_uncertain.h")
OUT = "swift/Sources/RiceMathSpecial/"
BEGIN = "<!-- swift-functions:begin -->"
END = "<!-- swift-functions:end -->"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
KEYWORDS = {
    "in", "is", "as", "default", "repeat", "func", "let", "var", "for", "case", "where", "init",
    "self", "operator", "subscript", "extension", "protocol", "internal", "import", "return",
    "switch", "throw", "try", "catch", "nil", "true", "false", "while", "if", "else", "do",
    "break", "continue", "guard", "defer", "class", "struct", "enum", "public", "private",
    "static", "super", "Type", "out", "detail", "code",
}
INTS = {"int32_t": "Int32", "uint32_t": "UInt32"}


class Param(NamedTuple):
    """One C parameter."""

    ctype: str
    name: str


class Func(NamedTuple):
    """One C function."""

    name: str
    ret: str
    params: tuple[Param, ...]


def read_functions(root: Path) -> list[Func]:
    """Read every rm_special function of the headers."""
    funcs = []
    for header in HEADERS:
        text = re.sub(r"/\*.*?\*/", "", (root / header).read_text(encoding="utf-8"), flags=re.S)
        pattern = r"^\s*((?:const )?[\w ]+?\s*\*?)\s*(rm_special_\w+)\(([^;]*?)\);"
        for ret, name, args in re.findall(pattern, text, flags=re.M):
            params = []
            for raw in " ".join(args.split()).split(","):
                match = re.match(r"^(.*?)(\w+)$", raw.strip())
                if match and raw.strip() != "void":
                    params.append(Param(match.group(1).strip().replace(" *", "*"), match.group(2)))
            funcs.append(Func(name, ret.strip(), tuple(params)))
    return funcs


def camel(snake: str) -> str:
    """Turn snake_case into lowerCamelCase."""
    first, *rest = snake.split("_")
    return first + "".join(part[:1].upper() + part[1:] for part in rest)


def pname(name: str) -> str:
    """Return a Swift parameter name that is not a keyword."""
    return name + "Value" if name in KEYWORDS else name


def real(f32: bool) -> str:
    """Return the Swift real type."""
    return "Float" if f32 else "Double"


def kinds(func: Func) -> list[str]:
    """Return the C type of each parameter, with the real types as T and M."""
    out = []
    for par in func.params:
        ctype = re.sub(r"\b(double|float)\b", "T", par.ctype)
        ctype = re.sub(r"rm_measured_out(_f32)?", "MO", ctype)
        ctype = re.sub(r"rm_measured(_f32)?", "M", ctype)
        out.append(ctype)
    return out


def classify(func: Func) -> str:
    """Name the wrapper shape of a function, or 'none'."""
    shape = " ".join(kinds(func))
    det = "rm_special_error_detail*"
    ints = r"(?:u?int32_t )*"
    table = {
        "scalar": rf"^{ints}(?:T )+(?:T\* )+{det}$",
        "measured": rf"^{ints}(?:M )+MO\* {det}$",
        "propagate": rf"^{ints}(?:T )*const M\* const T\* MO\* T\* {det}$",
        "reduce": rf"^const T\* uint64_t T\* {det}$",
        "reduce2": rf"^const T\* const T\* uint64_t T\* T\* {det}$",
        "fill": rf"^{ints}(?:T )?T\* uint64_t {det}$",
    }
    for key, pattern in table.items():
        if re.match(pattern, shape + " " if not shape.endswith("*") else shape):
            return key
    if re.match(rf"^{ints}(?:T )+(?:T\* )+{det}$", shape):
        return "scalar"
    return "none"


def base_of(name: str) -> tuple[str, str, bool]:
    """Split a C name into the base, the form (plain, u or propagate) and the float flag."""
    stem = name.removeprefix("rm_special_")
    f32 = stem.endswith("_f32")
    stem = stem.removesuffix("_f32")
    for form in ("_u", "_propagate"):
        if stem.endswith(form):
            return stem.removesuffix(form), form[1:], f32
    return stem, "plain", f32
