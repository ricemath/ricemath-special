"""Make the PHP declarations, wrappers and function table: python3 -I tools/gen_php.py [--check]."""

import importlib
import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_special.h", "ricemath_special_uncertain.h")
DECL_PATH = "php/src/declarations.h"
SPECIAL_PATH = "php/src/Special.php"
PAGE_PATH = "php/README.md"
TSV_PATH = "php/not-in-this-package.tsv"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
PREFIX = "rm_special_"
BANNER = "// DO NOT EDIT. Made by python3 -I tools/gen_php.py from the C headers.\n"

# Functions that a hand-written class wraps: C name -> PHP call and result.
HAND = {
    "error_kind": ("Meta::errorKind", "int"),
    "error_kind_name": ("Meta::errorKindName", "string"),
    "version": ("Meta::version", "string"),
    "note_text": ("Meta::noteText", "string"),
    "function_id": ("Batch::functionId", "int"),
    "function_count": ("Batch::count", "int"),
    "function_arity": ("Batch::arity", "int"),
    "function_name": ("Batch::name", "string"),
    "call_batch": ("Batch::call", "BatchResult"),
}
SCALARS = {"double": "float", "float": "float", "int32_t": "int", "uint32_t": "int",
           "uint64_t": "int", "size_t": "int"}


@dataclass
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str


@dataclass
class Func:
    """One C function."""

    name: str
    ret: str
    params: list[Param]


def read_headers() -> list[str]:
    """Return the header texts without comments."""
    texts = []
    for name in HEADERS:
        text = (ROOT / "capi/include" / name).read_text(encoding="utf-8")
        texts.append(re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL))
    return texts


def parse_param(text: str) -> Param:
    """Split one parameter text into a type and a name."""
    text = " ".join(text.split())
    match = re.match(r"^(.*?)([A-Za-z_]\w*)$", text)
    if match is None or text == "void":
        return Param("void", "")
    return Param(match.group(1).strip().replace(" *", " *").rstrip(), match.group(2))


def parse_functions(texts: list[str]) -> list[Func]:
    """Return the functions of the headers in order."""
    funcs = []
    for text in texts:
        text = re.sub(r"typedef struct[^{]*\{.*?\}\s*\w+;", "", text, flags=re.DOTALL)
        text = re.sub(r"^#.*$", "", text, flags=re.MULTILINE)
        for match in re.finditer(r"^[A-Za-z_][^;{}]*?\(.*?\);", text, re.MULTILINE | re.DOTALL):
            flat = " ".join(match.group(0).split())
            head = re.match(r"^(.*?)\b(rm_special_\w+)\((.*)\);$", flat)
            if head is None:
                continue
            args = [] if head.group(3).strip() == "void" else head.group(3).split(",")
            funcs.append(Func(head.group(2), head.group(1).strip(),
                              [parse_param(a) for a in args]))
    return funcs


def declarations(texts: list[str]) -> str:
    """Return the declaration text for FFI::cdef: each type once, no preprocessor lines."""
    seen: dict[str, str] = {}
    for text in texts:
        for match in re.finditer(r"typedef struct[^{]*\{.*?\}\s*(\w+);", text, re.DOTALL):
            body = re.sub(r"[ \t]+", " ", match.group(0))
            body = re.sub(r"\n\s*\n", "\n", body)
            seen.setdefault(match.group(1), body)
    lines = [seen[key] for key in seen]
    for func in parse_functions(texts):
        args = ", ".join(f"{p.ctype} {p.name}".replace("* ", "*") if p.name else "void"
                         for p in func.params) or "void"
        lines.append(f"{func.ret} {func.name}({args});")
    return "\n".join(lines) + "\n"


def camel(snake: str) -> str:
    """Return lowerCamelCase of a snake_case name."""
    head, *rest = snake.split("_")
    return head + "".join(part[:1].upper() + part[1:] for part in rest)


def php_params(func: Func) -> tuple[list[str], list[str], list[str]]:
    """Return the PHP parameter list, the set-up lines and the C argument list."""
    sig: list[str] = []
    setup: list[str] = []
    args: list[str] = []
    has_array = any(p.ctype.startswith("const ") and "rm_measured" not in p.ctype
                    and "*" in p.ctype for p in func.params)
    for par in func.params[:-1]:
        var = "$" + camel(par.name)
        ctype = par.ctype
        base = ctype.replace("const ", "").replace("*", "").strip()
        if ctype in SCALARS and par.name == "len" and has_array:
            args.append("$_len")
        elif ctype in SCALARS:
            sig.append(f"{SCALARS[ctype]} {var}")
            args.append(var)
        elif ctype.startswith("rm_measured") and "*" not in ctype:
            setup.append(f"{var}C = Native::measured($_ffi, {var}, '{ctype}');")
            sig.append(f"Measured {var}")
            args.append(f"{var}C")
        elif ctype.startswith("const rm_measured") and par.name == "in":
            setup.append(f"$_count = count({var});")
            setup.append(f"{var}C = Native::measuredArray($_ffi, {var}, '{base}');")
            sig.append(f"array {var}")
            args.append(f"{var}C")
        elif par.name == "correlation":
            setup.append(f"{var}C = Native::numbers($_ffi, '{base}', {var}, $_count * $_count);")
            sig.append(f"?array {var} = null")
            args.append(f"{var}C")
        elif ctype.startswith("const "):
            setup.append(f"$_len = count({var});")
            setup.append(f"{var}C = Native::numbers($_ffi, '{base}', {var});")
            sig.append(f"array {var}")
            args.append(f"{var}C")
        else:
            args.append(f"{var}C")
    return sig, setup, args


def out_lines(func: Func) -> tuple[list[str], str, str]:
    """Return the output set-up lines, the return type and the return expression."""
    setup: list[str] = []
    values: list[str] = []
    ret = "float"
    pars = func.params[:-1]
    names = [p.name for p in pars]
    for par in pars:
        var = "$" + camel(par.name)
        base = par.ctype.replace("const ", "").replace("*", "").strip()
        if par.ctype.startswith("const ") or "*" not in par.ctype:
            continue
        if par.name == "gradient":
            setup.append(f"{var}C = $_ffi->new('{base}[' . max($_count, 1) . ']');")
        elif par.ctype.startswith("rm_measured_out"):
            setup.append(f"{var}C = $_ffi->new('{base}');")
        elif par.name == "props":
            setup.append(f"{var}C = $_ffi->new('uint32_t[4]');")
            values.append(f"Native::list({var}C, 4)")
        elif par.name == "out" and "len" in names and "x" not in names[:1] + [""] or (
                par.name == "out" and "len" in names and not any(
                    p.ctype.startswith("const ") for p in pars)):
            setup.append(f"{var}C = $_ffi->new('{base}[' . max($len, 1) . ']');")
            values.append(f"Native::list({var}C, $len)")
        else:
            setup.append(f"{var}C = $_ffi->new('{base}[1]');")
            values.append(f"{var}C[0]")
    if "gradient" in names:
        return setup, "PropagateResult", "Native::propagate($outC, $gradientC, $_count)"
    if any(p.ctype.startswith("rm_measured_out") for p in pars):
        return setup, "MeasuredResult", "Native::result($outC)"
    if any(v.startswith("Native::list") for v in values):
        ret = "array"
    elif len(values) > 1:
        ret = "array"
    return setup, ret, values[0] if len(values) == 1 else "[" + ", ".join(values) + "]"


def method(func: Func) -> list[str]:
    """Return the PHP source lines of the wrapper of one function."""
    sig, setup, args = php_params(func)
    outs, ret, expr = out_lines(func)
    # An output pointer is passed as its C value; a measured out struct by address.
    call_args = []
    for arg, par in zip(args, [p for p in func.params[:-1]
                               if not (p.name == "len" and p.ctype in SCALARS
                                       and any(q.ctype.startswith("const ") for q in func.params))
                               or True], strict=False):
        call_args.append(arg)
    out_args = []
    for par in func.params[:-1]:
        if par.ctype.startswith("rm_measured_out") and par.name == "out":
            out_args.append("FFI::addr($outC)")
        elif par.ctype.endswith("*") and not par.ctype.startswith("const ") \
                and par.name not in ("in", "correlation"):
            out_args.append("$" + camel(par.name) + "C")
        elif par.ctype in SCALARS and par.name == "len" and any(
                q.ctype.startswith("const ") for q in func.params):
            out_args.append("$_len")
        elif par.ctype in SCALARS:
            out_args.append("$" + camel(par.name))
        elif par.ctype.startswith("rm_measured") and "*" not in par.ctype:
            out_args.append("$" + camel(par.name) + "C")
        else:
            out_args.append("$" + camel(par.name) + "C")
    name = camel(func.name.removeprefix(PREFIX))
    lines = [f"    /** Call `{func.name}`. */",
             f"    public static function {name}({', '.join(sig)}): {ret}",
             "    {",
             "        $_ffi = Native::ffi();",
             "        $_detail = $_ffi->new('rm_special_error_detail');"]
    lines += [f"        {s}" for s in setup + outs]
    lines.append(f"        $_code = $_ffi->{func.name}({', '.join([*out_args, 'FFI::addr($_detail)'])});")
    lines.append("        Native::check($_code, $_detail);")
    lines.append(f"        return {expr};")
    lines.append("    }")
    del call_args
    return lines


def wrappers(funcs: list[Func]) -> str:
    """Return the text of php/src/Special.php."""
    out = ["<?php", BANNER.rstrip(), "declare(strict_types=1);", "",
           "namespace RiceMath\\Special;", "", "use FFI;", "",
           "/** The special functions: one static method for each C function. */",
           "final class Special", "{"]
    for func in funcs:
        if func.name.removeprefix(PREFIX) in HAND or not is_generated(func):
            continue
        out += method(func)
        out.append("")
    out[-1:] = ["}"]
    return "\n".join(out) + "\n"


def is_generated(func: Func) -> bool:
    """Tell whether the generator wraps this function."""
    return not any(p.ctype.startswith(("rm_special_bulk", "rm_special_summary", "const char",
                                       "char", "rm_special_limit")) for p in func.params) \
        and func.name.removeprefix(PREFIX) not in TSV_NAMES


TSV_NAMES = {"call_batch_stats", "summary_init", "summary_values_get", "summary_merge",
             "bulk_stats_merge"}


def read_tsv() -> dict[str, str]:
    """Return the functions that this package does not wrap, with the reason."""
    path = ROOT / TSV_PATH
    rows = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.strip() and not line.startswith("#"):
            name, _, reason = line.partition("\t")
            rows[name] = reason
    return rows


def first_sentence(text: str) -> str:
    """Return the text up to its first full stop followed by a space."""
    text = " ".join(text.split())
    return re.split(r"(?<=[a-z0-9`)])\. ", text, maxsplit=1)[0].rstrip(".")


def reference() -> tuple[dict[str, dict[str, str]], list[str]]:
    """Return the parts of docs/pages/functions.md for each function, and the root names."""
    sys.path.insert(0, str(ROOT / "tools"))
    pages = importlib.import_module("check_pages")
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    parts: dict[str, dict[str, str]] = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        head, _, body = part.partition("\n")
        found = re.search(r"[A-Za-z_][A-Za-z0-9_]*", head)
        if not found:
            continue
        info = {}
        for key in ("In plain words", "Inputs", "Result"):
            match = re.search(rf"\*\*{key}:\*\*[ \t]*(.*?)(?:\n\s*\n\*\*|\Z)", body, re.DOTALL)
            info[key] = match.group(1).strip() if match else ""
        parts.setdefault(pages.norm(found.group(0)), info)
    lib = (ROOT / "src/lib.rs").read_text(encoding="utf-8")
    return parts, pages.root_functions(lib)


def unit_text(info: dict[str, str]) -> tuple[str, str]:
    """Return the inputs text and the result text of one function."""
    items = []
    for line in info.get("Inputs", "").splitlines():
        match = re.match(r"^- `(\w+)`: (.*)$", line.strip())
        if match:
            items.append(f"`{match.group(1)}` {first_sentence(match.group(2))}")
    return "; ".join(items) or "none", first_sentence(info.get("Result", "")) or "a number"


def page_block(funcs: list[Func]) -> str:
    """Return the table and the function sections of the page."""
    parts, roots = reference()
    tsv = read_tsv()
    groups: dict[str, list[Func]] = {}
    for func in funcs:
        base = func.name.removeprefix(PREFIX)
        base = re.sub(r"(_u)?(_propagate)?(_f32)?$", "", base) if is_generated(func) else base
        groups.setdefault(base, []).append(func)
    rows = ["| PHP call | C function | Inputs (with unit) | Result (with unit) |",
            "| --- | --- | --- | --- |"]
    for base, members in groups.items():
        calls = []
        for func in members:
            short = func.name.removeprefix(PREFIX)
            if short in HAND:
                calls.append(f"`{HAND[short][0]}`")
            elif short in tsv or short in TSV_NAMES:
                calls.append(f"not in this package: {tsv.get(short, '')}")
            else:
                calls.append(f"`Special::{camel(short)}`")
        key = re.sub("_", "", base)
        inputs, result = unit_text(parts.get(key, {}))
        rows.append(f"| {'<br>'.join(calls)} | `{base}` | {inputs} | {result} |")
    known = {n.replace("_", "") for n in groups}
    secs = ["", "### Details of each function", ""]
    left = []
    for name in roots:
        key = name.replace("_", "")
        if name.endswith("_f32") or key not in known:
            if not name.endswith("_f32"):
                left.append(name)
            continue
        plain = parts.get(key, {}).get("In plain words", "")
        secs += [f"### {camel(name)}", "", f"**In plain words:** {plain}", ""]
    if left:
        secs += ["Not in this language: " + ", ".join(left), ""]
    return "\n".join(["## Functions", "", *rows, *secs])


def page_text(funcs: list[Func]) -> str:
    """Return the page with the generated block put between the marker lines."""
    page = (ROOT / PAGE_PATH).read_text(encoding="utf-8")
    head, _, rest = page.partition(BEGIN)
    _, _, tail = rest.partition(END)
    return f"{head}{BEGIN}\n{page_block(funcs)}\n{END}{tail}"


def outputs() -> dict[str, str]:
    """Return every generated file as a path and its text."""
    texts = read_headers()
    funcs = parse_functions(texts)
    return {DECL_PATH: declarations(texts), SPECIAL_PATH: wrappers(funcs),
            PAGE_PATH: page_text(funcs)}


def main() -> int:
    """Write the generated files, or with --check compare them."""
    bad = 0
    for path, text in outputs().items():
        target = ROOT / path
        if "--check" in sys.argv:
            if not target.exists() or target.read_text(encoding="utf-8") != text:
                sys.stderr.write(f"{path} is not up to date: run python3 -I tools/gen_php.py\n")
                bad = 1
        else:
            target.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())
