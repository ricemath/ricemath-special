"""Write the function sections of vb/README.md from csharp/README.md.

Run: python3 -I vb/tools/gen_vb_readme.py.
"""
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TYPES = {
    "double": "Double", "float": "Single", "uint": "UInteger",
    "int": "Integer", "string": "String", "bool": "Boolean",
}


def vb_type(text: str) -> str:
    """Convert one C# type to Visual Basic."""
    text = text.strip()
    if text.endswith("[]"):
        return vb_type(text[:-2]) + "()"
    if text.startswith("ReadOnlySpan<"):
        return "ReadOnlySpan(Of " + vb_type(text[13:-1]) + ")"
    return TYPES.get(text, text)


def vb_tuple(text: str) -> str:
    """Convert a C# tuple type to Visual Basic."""
    parts = []
    for item in text[1:-1].split(","):
        words = item.split()
        parts.append(f"{words[1]} As {vb_type(words[0])}" if len(words) == 2 else vb_type(words[0]))
    return "(" + ", ".join(parts) + ")"


def vb_signature(match: re.Match) -> str:
    """Convert `RET Name(args)` to Visual Basic."""
    ret, name, args = match.group(1), match.group(2), match.group(3)
    ret = vb_tuple(ret) if ret.startswith("(") else vb_type(ret)
    out = []
    for arg in filter(None, (a.strip() for a in args.split(","))):
        kind, ident = arg.rsplit(" ", 1)
        out.append(f"{ident} As {vb_type(kind)}")
    return f"`Function {name}({', '.join(out)}) As {ret}`"


def convert_line(line: str) -> str:
    """Convert a signature line; other lines stay."""
    if line.startswith("`"):
        line = re.sub(r"^`(\([^)]*\)|[\w\[\]]+) (\w+)\(([^)]*)\)`", vb_signature, line)
        line = line.replace("`float`", "`Single`")
    return line.replace("a C# `uint`", "a `UInteger`").replace("C# `uint`", "`UInteger`")


def main() -> None:
    """Rebuild the page between its head and the Release notes."""
    cs = (ROOT / "csharp/README.md").read_text(encoding="utf-8").split("\n")
    start = cs.index("## Functions")
    measured = cs.index("## Numbers with an uncertainty")
    bulk = cs.index("## Bulk call")
    notes = cs.index("## Release notes")
    funcs = [convert_line(x) for x in cs[start:measured]]
    first = next(i for i in range(bulk, notes) if cs[i].startswith("### "))
    tail = [convert_line(x) for x in cs[first:notes]]
    head = (ROOT / "vb/tools/readme_head.md").read_text(encoding="utf-8")
    middle = (ROOT / "vb/tools/readme_middle.md").read_text(encoding="utf-8")
    page = (ROOT / "vb/README.md").read_text(encoding="utf-8")
    foot = page[page.index("## Release notes"):]
    text = (head + "\n".join(funcs).rstrip("\n") + "\n\n" + middle
            + "\n".join(tail).rstrip("\n") + "\n\n" + foot)
    text = text.replace(
        "The C# binding provides",
        "The Visual Basic page uses the C# assembly. It provides",
    )
    (ROOT / "vb/README.md").write_text(text, encoding="utf-8")


main()
