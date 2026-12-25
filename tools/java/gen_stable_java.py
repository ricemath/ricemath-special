"""Add the stable helper methods to java/ (Special.java, README.md); run from the root."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
HEADER = (ROOT / "capi/include/ricemath_special.h").read_text(encoding="utf-8")
FUNCS = ROOT / "docs/pages/functions.md"
SCALAR = re.compile(r"int32_t rm_special_(\w+)_f32\(float ([^*]*?), float \*out", re.DOTALL)


def camel(text: str) -> str:
    """snake_case to camelCase."""
    first, *rest = text.split("_")
    return first + "".join(p.capitalize() for p in rest)


def scalars() -> list[tuple[str, list[str]]]:
    """(name, argument names) of each f32 scalar export that has only float inputs."""
    found = []
    for line in HEADER.splitlines():
        m = re.match(r"int32_t rm_special_(\w+)_f32\(([^)]*)\);", line)
        if not m or "logsumexp" in m.group(1):
            continue
        params = [p.strip() for p in m.group(2).split(",")]
        if not all(p.startswith("float ") for p in params[:-2]) or not params[-2].startswith(
            "float *out"
        ):
            continue
        found.append((m.group(1), [p.split()[-1] for p in params[:-2]]))
    return found


def stable_names() -> list[str]:
    """Return the names under the Stable helper functions heading."""
    text = FUNCS.read_text(encoding="utf-8").split("## Stable helper functions", 1)[1]
    return re.findall(r"^#### (\w+)$", text, re.MULTILINE)


def plain(name: str) -> str:
    """Return the In plain words paragraph of functions.md."""
    text = FUNCS.read_text(encoding="utf-8")
    found = re.search(rf"^#### {name}\n\n\*\*In plain words:\*\* (.+)$", text, re.MULTILINE)
    if found is None:
        message = f"no plain-words text for {name}"
        raise SystemExit(message)
    return found.group(1)


def main() -> None:
    """Write the methods and the page sections."""
    names = set(stable_names())
    methods, sections = [], []
    for name, args in scalars():
        if name not in names:
            continue
        j = camel(name)
        for single, ty, suffix, word in (
            (False, "double", "", "double"),
            (True, "float", "_f32", "float"),
        ):
            params = ", ".join(f"{ty} {a}" for a in args)
            docs = "".join(f"     * @param {a} real argument, dimensionless\n" for a in args)
            call = ", ".join(args)
            getter = "floatValue" if single else "doubleValue"
            methods.append(
                f"    /** Calculate {{@code {name}}} in {word} precision.\n{docs}"
                f"     * @return function value\n"
                f"     * @throws SpecialException if the C library rejects an input\n     */\n"
                f"    public static {ty} {j}({params}) {{\n"
                f'        return Native.call("rm_special_{name}{suffix}", '
                f"{str(single).lower()}, {call}).{getter}();\n    }}\n"
            )
        sig = ", ".join(f"double {a}" for a in args)
        sections.append(
            f"### {j}\n\n`double {j}({sig})` and a `float` overload with float arguments.\n\n"
            f"**In plain words:** {plain(name)}\n\n**It fails when:** the input is outside "
            f"the domain "
            f"(invalid input); see the Stable helper functions part of the function list for "
            f"the domain.\n\n"
        )
    for single, ty, suffix in ((False, "double", ""), (True, "float", "_f32")):
        methods.extend(
            (
                (
                    f"    /** Calculate {{@code logsumexp}}: ln of the sum of e^x, without "
                    f"overflow.\n"
                    f"     * @param x the values; an empty array gives negative infinity\n"
                    f"     * @return function value\n     * @throws SpecialException if the "
                    f"C library rejects an input\n     */\n"
                    f"    public static {ty} logsumexp({ty}[] x) {{\n"
                    f'        return Native.stable("rm_special_logsumexp{suffix}", '
                    f"{str(single).lower()}, x, null)[0];\n    }}\n"
                ),
                (
                    f"    /** Calculate {{@code logsumexp_weighted}}: ln|sum(w e^x)| and the "
                    f"sign of the sum.\n"
                    f"     * @param x the exponents\n     * @param w the weights, as many as x\n"
                    f"     * @return an array of two values: the log of the absolute value, "
                    f"and the sign\n"
                    f"     * @throws SpecialException if the C library rejects an input\n     */\n"
                    f"    public static {ty}[] logsumexpWeighted({ty}[] x, {ty}[] w) {{\n"
                    f'        return Native.stable("rm_special_logsumexp_weighted{suffix}", '
                    f"{str(single).lower()}, x, w);\n    }}\n"
                ),
            )
        )
    sections.append(
        "### logsumexp\n\n`double logsumexp(double[] x)` and a `float` overload. The array "
        "goes to C as a pointer and a length.\n\n"
        "**In plain words:** Gives ln(sum of e^x) without overflow. An empty array gives "
        "negative infinity.\n\n"
        "### logsumexpWeighted\n\n`double[] logsumexpWeighted(double[] x, double[] w)` and a "
        "`float` overload. The result holds the log of the absolute value and the sign.\n\n"
        "**In plain words:** Gives ln|sum of w e^x| and the sign of the sum. The arrays must "
        "have the same length.\n\n"
    )
    special = ROOT / "java/src/main/java/com/ricemath/special/Special.java"
    text = special.read_text(encoding="utf-8")
    end = text.rstrip().rfind("}")
    special.write_text(text[:end] + "\n" + "\n".join(methods) + "}\n", encoding="utf-8")
    page = ROOT / "java/README.md"
    text = page.read_text(encoding="utf-8")
    marker = "## Numbers with an uncertainty"
    page.write_text(text.replace(marker, "".join(sections) + marker, 1), encoding="utf-8")


main()
