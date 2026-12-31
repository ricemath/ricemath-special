"""Write the Kotlin wrapper from the Java sources: python3 -I tools/gen_kotlin.py [--check].

The tool reads the public static methods of the Java class Special and writes the Kotlin object
Special, the file kotlin/not-in-this-package.tsv and the function table of kotlin/README.md.
With --check it writes nothing and fails when a file differs. With --example DIR it writes the
example of the page and its output to DIR.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/special"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/special/kotlin"
HEADERS = ("capi/include/ricemath_special.h", "capi/include/ricemath_special_uncertain.h")
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
NOT_JAVA = "The Java package has no call for this C function."
TYPES = {
    "double": "Double", "float": "Float", "long": "Long", "int": "Int", "boolean": "Boolean",
    "double[]": "DoubleArray", "float[]": "FloatArray", "long[]": "LongArray",
    "double[][]": "Array<DoubleArray>", "String": "String", "Measured": "Measured",
    "MeasuredResult": "MeasuredResult", "BulkResult": "BulkResult",
    "BulkStatistics": "BulkStatistics",
    "SpecialException.Kind": "com.ricemath.special.SpecialException.Kind",
}
KEYWORDS = {
    "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in",
    "interface", "is", "null", "object", "package", "return", "super", "this", "throw", "true",
    "try", "typealias", "typeof", "val", "var", "when", "while",
}
DEFAULTS = {
    "correlation": "null", ("callArrayStats", "firstRow"): "0L",
    ("callArrayStats", "values"): "true",
}
FLAGS = re.MULTILINE


@dataclass
class Method:
    """A public static method of the Java class Special."""

    name: str
    ret: str
    params: list[tuple[str, str, bool]]
    doc: str
    cnames: list[str] = field(default_factory=list)


def kname(name: str) -> str:
    """Return a Kotlin name, in back quotes when it is a keyword."""
    return f"`{name}`" if name in KEYWORDS else name


def split_params(text: str) -> list[tuple[str, str, bool]]:
    """Split a Java parameter list into (type, name, is_vararg)."""
    out = []
    for raw in " ".join(text.split()).split(","):
        part = raw.strip()
        if not part:
            continue
        kind, _, name = part.rpartition(" ")
        vararg = kind.endswith("...")
        out.append((kind.removesuffix("...") + ("[]" if vararg else ""), name, vararg))
    return out


def body_end(text: str, start: int) -> int:
    """Return the index after the brace that closes the block that opens before start."""
    depth = 1
    pos = start
    while depth:
        pos += 1
        depth += {"{": 1, "}": -1}.get(text[pos - 1], 0)
    return pos


def parse(text: str) -> list[Method]:
    """Read the public static methods of Special.java."""
    pattern = re.compile(
        r"^    public static (?P<ret>[\w.]+(?:\[\])*) (?P<name>\w+)\((?P<params>[^)]*)\)\s*\{",
        FLAGS,
    )
    methods = []
    for match in pattern.finditer(text):
        before = text[: match.start()].rstrip()
        doc = before[before.rfind("/**") :] if before.endswith("*/") else ""
        end = body_end(text, match.end())
        names = sorted(set(re.findall(r"rm_special_\w+", text[match.end() : end])))
        params = split_params(match.group("params"))
        methods.append(Method(match.group("name"), match.group("ret"), params, doc, names))
    return methods


def kdoc_text(java: str) -> str:
    """Turn the text of a Javadoc line into KDoc text."""
    code = re.sub(r"\{@code ([^}]*)\}", r"`\1`", java)
    return (
        re.sub(r"\{@link (?:[\w.]*#)?([^} ]*)[^}]*\}", r"`\1`", code)
        .replace("/*", "/ *")
        .replace("*/", "* /")
    )


def kdoc_lines(doc: str) -> list[str]:
    """Return the lines of the KDoc comment for a Javadoc comment."""
    body = doc.removeprefix("/**").removesuffix("*/")
    lines = [re.sub(r"^\s*\* ?", "", line).strip() for line in body.split("\n")]
    return [kdoc_text(line) for line in lines if line.strip()]


def ktype(java: str) -> str:
    """Map a Java type name to its Kotlin name."""
    if java not in TYPES:
        message = f"unknown Java type {java}"
        raise ValueError(message)
    return TYPES[java]


def param_text(method: Method) -> tuple[str, str]:
    """Return the Kotlin parameter list and the argument list of the call."""
    decl = []
    args = []
    for kind, name, vararg in method.params:
        default = DEFAULTS.get((method.name, name), DEFAULTS.get(name))
        base = ktype(kind.removesuffix("[]") if vararg else kind)
        mark = "?" if default == "null" else ""
        prefix = "vararg " if vararg else ""
        tail = f" = {default}" if default else ""
        decl.append(f"{prefix}{kname(name)}: {base}{mark}{tail}")
        args.append(("*" if vararg else "") + kname(name))
    return ", ".join(decl), ", ".join(args)


def render_method(method: Method) -> list[str]:
    """Return the source lines of one Kotlin function."""
    lines = ["    /**"]
    lines += [f"     * {text}".rstrip() for text in kdoc_lines(method.doc)]
    if method.cnames:
        lines += ["     *", "     * C functions: " + ", ".join(f"`{n}`" for n in method.cnames)]
    lines.append("     */")
    decl, args = param_text(method)
    lines.append(
        f"    fun {kname(method.name)}({decl}): {ktype(method.ret)} =\n"
        f"        JavaSpecial.{kname(method.name)}({args})",
    )
    return lines


def bulk_stats_names() -> list[str]:
    """Return the C names that the Java classes BulkStatistics and Native call."""
    names: set[str] = set()
    for file in ("BulkStatistics.java", "Native.java"):
        names |= set(re.findall(r"rm_special_\w+", (JAVA / file).read_text(encoding="utf-8")))
    return sorted(names)


def kotlin_source(methods: list[Method], extra: list[str]) -> str:
    """Return the text of Special.kt."""
    lines = [
        "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.",
        "// Run python3 -I tools/gen_kotlin.py to write it again.",
        "",
        "package com.ricemath.special.kotlin",
        "",
        "import com.ricemath.special.BulkResult",
        "import com.ricemath.special.BulkStatistics",
        "import com.ricemath.special.Measured",
        "import com.ricemath.special.MeasuredResult",
        "import com.ricemath.special.Special as JavaSpecial",
        "",
        "/**",
        " * Real special functions. Each function calls the Java class `Special`.",
        " * Arguments and results have no unit. A failed call throws `SpecialException`.",
        " * Use the argument names, for example `Special.beta(a = 2.0, b = 3.0)`.",
        " */",
        "object Special {",
    ]
    for method in methods:
        lines += [*render_method(method), ""]
    lines += [
        "    /**",
        "     * Make empty statistics for a bulk call with the parts that are asked for.",
        "     * The Java class `BulkStatistics` does the work; close the result when it is done.",
        "     *",
        "     * C functions: " + ", ".join(f"`{n}`" for n in extra),
        "     *",
        "     * @param withSummary whether the summary of all rows is wanted",
        "     * @param limits up to 16 limits, each counted as below and at or above",
        "     * @param bins the number of histogram bins (1 to 256), or 0 for no histogram",
        "     * @param low the low edge of the histogram",
        "     * @param high the high edge of the histogram",
        "     * @param groupIds one group number for each row of the whole file, or null",
        "     * @return the empty statistics",
        "     * @throws SpecialException if a part is wrong",
        "     */",
        "    fun bulkStatistics(",
        "        withSummary: Boolean = true,",
        "        limits: DoubleArray = DoubleArray(0),",
        "        bins: Int = 0,",
        "        low: Double = 0.0,",
        "        high: Double = 0.0,",
        "        groupIds: LongArray? = null,",
        "    ): BulkStatistics = BulkStatistics(withSummary, limits, bins, low, high, groupIds)",
        "}",
        "",
    ]
    return "\n".join(lines)


def header_names() -> list[str]:
    """Return the names of the functions that the C headers declare."""
    names: set[str] = set()
    for header in HEADERS:
        text = (ROOT / header).read_text(encoding="utf-8")
        names |= set(re.findall(r"\b(rm_special_\w+)\s*\(", text))
    return sorted(names)


def tsv_text(covered: set[str]) -> str:
    """Return the text of not-in-this-package.tsv."""
    header = (ROOT / "capi/include/ricemath_special.h").read_text(encoding="utf-8")
    forms = set(re.findall(r"(rm_special_\w+)\([^;]*\b(?:rm_ratio|int64_t)\b[^;]*\);", header))
    reason = "the forms of this language come with its own task"
    rows = [f"{name}\t{reason if name in forms else NOT_JAVA}"
            for name in header_names() if name not in covered]
    return "\n".join(rows) + ("\n" if rows else "")


def group(methods: list[Method]) -> dict[str, list[Method]]:
    """Group the methods by name, in order of first use."""
    out: dict[str, list[Method]] = {}
    for method in methods:
        out.setdefault(method.name, []).append(method)
    return out


def forms_of(items: list[Method]) -> list[str]:
    """Return the names of the forms of one function."""
    forms = []
    if any(m.ret.startswith("double") for m in items):
        forms.append("Double")
    if any(m.ret.startswith("float") for m in items):
        forms.append("Float")
    if any(m.params and m.params[0][0] == "Measured" for m in items):
        forms.append("Measured with standard deviation")
    if any(m.name.endswith("Propagate") for m in items):
        forms.append("arrays with correlation")
    return forms or [ktype(items[0].ret)]


def table_rows(methods: list[Method]) -> list[str]:
    """Return one table line for each function name."""
    rows = ["| Function | Inputs (all without unit) | Result (without unit) | Forms |",
            "| --- | --- | --- | --- |"]
    for name, items in group(methods).items():
        first = next((m for m in items if m.ret == "double"), items[0])
        inputs = ", ".join(f"`{n}: {ktype(k)}`" for k, n, _ in first.params) or "none"
        forms = forms_of(items)
        result = f"`{ktype(first.ret)}`" + (" (and `Float`)" if "Float" in forms else "")
        rows.append(f"| `Special.{name}` | {inputs} | {result} | {', '.join(forms)} |")
    rows.append("| `Special.bulkStatistics` | `withSummary`, `limits`, `bins`, `low`, `high`, "
                "`groupIds` | `BulkStatistics` | statistics for a bulk call |")
    return rows


def root_functions() -> list[str]:
    """Return the names of the functions that the crate root of the library re-exports."""
    text = (ROOT / "src/lib.rs").read_text(encoding="utf-8")
    names: list[str] = []
    for match in re.finditer(r"^pub use [\w:]+::\{?([^;]*?)\}?;", text, FLAGS):
        names += [x.strip() for x in match.group(1).split(",") if x.strip()[:1].islower()]
    return names


def reference_sections(names: list[str]) -> list[str]:
    """Return the page sections of the named functions, from docs/pages/functions.md."""
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    parts = {}
    for part in re.split(r"^### ", text, flags=FLAGS)[1:]:
        head, _, body = part.partition("\n")
        parts[head.strip("`").lower().replace("_", "")] = body
    out: list[str] = []
    for name in names:
        body = parts[name.replace("_", "").lower()].split("**Uncertain form:**")[0]
        camel = re.sub(r"_(\w)", lambda m: m.group(1).upper(), name)
        out += [f"### {camel}", "", f"Call `Special.{camel}` with a `Double` or a `Float`.", "",
                body.strip(), ""]
    return out


def page_block(methods: list[Method]) -> str:
    """Return the generated part of the page, with its two marker comments."""
    lines = [BEGIN, "", *table_rows(methods), "", *reference_sections(root_functions()), END]
    return "\n".join(lines)


def page_text(methods: list[Method]) -> str:
    """Return the page with the generated block in place."""
    text = PAGE.read_text(encoding="utf-8")
    start = text.index(BEGIN)
    end = text.index(END) + len(END)
    return text[:start] + page_block(methods) + text[end:]


def example(text: str) -> tuple[str, str]:
    """Return the example source and its output from the page text."""
    part = text.split("## Complete example", maxsplit=1)[1]
    source = re.search(r"```kotlin\n(.*?)```", part, re.DOTALL)
    output = re.search(r"```text\n(.*?)```", part, re.DOTALL)
    if not source or not output:
        message = "the page has no complete example"
        raise ValueError(message)
    return source.group(1), output.group(1)


def outputs(methods: list[Method]) -> dict[Path, str]:
    """Return the text of each file that the tool writes."""
    jtext = "\n".join(p.read_text(encoding="utf-8") for p in sorted(JAVA.glob("*.java")))
    covered = set(re.findall(r"rm_special_\w+", jtext))
    named = {n for m in methods for n in m.cnames}
    extra = [n for n in bulk_stats_names() if n not in named]
    files = {OUT / "Special.kt": kotlin_source(methods, extra), TSV: tsv_text(covered)}
    if BEGIN in PAGE.read_text(encoding="utf-8"):
        files[PAGE] = page_text(methods)
    return files


def main(argv: list[str]) -> int:
    """Write the files, check them with --check, or write the example with --example."""
    methods = parse((JAVA / "Special.java").read_text(encoding="utf-8"))
    if len(argv) == 3 and argv[1] == "--example":
        source, output = example(PAGE.read_text(encoding="utf-8"))
        Path(argv[2]).mkdir(parents=True, exist_ok=True)
        (Path(argv[2]) / "Example.kt").write_text(source, encoding="utf-8")
        (Path(argv[2]) / "expected.txt").write_text(output, encoding="utf-8")
        return 0
    bad = 0
    for path, text in outputs(methods).items():
        if "--check" in argv:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                sys.stderr.write(f"gen_kotlin: {path.relative_to(ROOT)} differs\n")
                bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv))
