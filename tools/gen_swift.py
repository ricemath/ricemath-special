"""Write the Swift wrappers and the function table of swift/README.md from the C headers.

Run `python3 -I tools/gen_swift.py` to write, or add `--check` to fail on any difference.
"""

import re
import sys
from pathlib import Path
from typing import NamedTuple

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_pages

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
        raw = (root / header).read_text(encoding="utf-8")
        text = re.sub(r"/\*.*?\*/", "", raw, flags=re.DOTALL)
        pattern = r"^\s*((?:const )?[\w ]+?\s*\*?)\s*(rm_special_\w+)\(([^;]*?)\);"
        for ret, name, args in re.findall(pattern, text, flags=re.MULTILINE):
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


def fname(name: str) -> str:
    """Return the Swift field name of a C output name."""
    return "value" if name == "out" else pname(camel(name))


def real(*, f32: bool) -> str:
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
    shape = " ".join(kinds(func)) + " "
    det = r"rm_special_error_detail\* "
    ints = r"(?:u?int32_t )*"
    table = {
        "scalar": rf"^(?:u?int32_t |T )+(?:T\* )+{det}$",
        "measured": rf"^{ints}(?:M )+MO\* {det}$",
        "propagate": rf"^{ints}(?:T )*const M\* const T\* MO\* T\* {det}$",
        "reduce": rf"^const T\* uint64_t T\* {det}$",
        "reduce2": rf"^const T\* const T\* uint64_t T\* T\* {det}$",
        "fill": rf"^{ints}(?:T )?T\* uint64_t {det}$",
    }
    for key, pattern in table.items():
        if re.match(pattern, shape):
            return key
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


HAND = {
    "error_kind": ("Special.errorKind", "an error code", "the kind of the code"),
    "error_kind_name": ("Special.errorKindName", "an error code", "the name of the kind"),
    "version": ("Special.version", "none", "the version text of the C library"),
    "note_text": ("Special.noteText", "a note code", "the text of the note"),
}
REASONS = (
    (r"^function_|^call_batch", "the call is for tables of functions by number; use the named one"),
    (r"summary|bulk_stats", "the call works on a C summary struct; the package has no form of it"),
    (r"dirichlet_character_info", "the call writes a C array of integers; the package has no form"),
)
HELPERS = """
func check(_ code: Int32, _ detail: rm_special_error_detail) throws {
    if code != 0 { throw SpecialError(code: code, detail: detail) }
}

func invalidInput(_ field: String, _ reason: String) -> SpecialError {
    SpecialError(kind: .invalidInput, position: nil, field: field, reason: reason, code: 1)
}

func text<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { raw in String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self) }
}
"""
SUPPORT = BANNER + """import CRiceMathSpecial

/// The kind of an error of the C library.
public enum ErrorKind: Int32, Sendable {
    case invalidInput = 1
    case noValue = 2
    case noConvergence = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6
    case invalidCorrelation = 7
    case unavailable = 8
}

/// An error of the library: the kind, the input that caused it and the reason.
public struct SpecialError: Error, Sendable, CustomStringConvertible {
    public let kind: ErrorKind
    /// The position of the input, starting at 0, or nil when no input is named.
    public let position: Int?
    public let field: String
    public let reason: String
    public let code: Int32

    init(kind: ErrorKind, position: Int?, field: String, reason: String, code: Int32) {
        self.kind = kind
        self.position = position
        self.field = field
        self.reason = reason
        self.code = code
    }

    init(code: Int32, detail: rm_special_error_detail) {
        let raw = rm_special_error_kind(code)
        let high = Int(code) >> 8
        self.init(
            kind: ErrorKind(rawValue: raw) ?? .unknownError,
            position: high > 0 ? high - 1 : nil,
            field: text(detail.field),
            reason: text(detail.reason),
            code: code)
    }

    public var description: String {
        "\\(kind) (\\(field)): \\(reason)"
    }
}

/// A value with a standard deviation.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(_ value: Double, stdDev: Double) {
        self.value = value
        self.stdDev = stdDev
    }
    /// A value with no uncertainty.
    public static func exact(_ value: Double) -> Measured { Measured(value, stdDev: 0) }
}

/// A value with a standard deviation, in float precision.
public struct MeasuredFloat: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(_ value: Float, stdDev: Float) {
        self.value = value
        self.stdDev = stdDev
    }
    public static func exact(_ value: Float) -> MeasuredFloat { MeasuredFloat(value, stdDev: 0) }
}

/// The result of a call with measured inputs.
public struct MeasuredResult: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let noteCode: Int32
    /// The text of the note, or nil when there is nothing to report.
    public var note: String? { noteCode == 0 ? nil : Special.noteText(noteCode) }
}

/// The result of a call with measured inputs, in float precision.
public struct MeasuredResultFloat: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let noteCode: Int32
    public var note: String? { noteCode == 0 ? nil : Special.noteText(noteCode) }
}

/// A measured result with the partial derivatives of the value.
public struct Propagation: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    public let noteCode: Int32
    public let gradient: [Double]
    public var note: String? { noteCode == 0 ? nil : Special.noteText(noteCode) }
}

/// A measured result with the partial derivatives of the value, in float precision.
public struct PropagationFloat: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let noteCode: Int32
    public let gradient: [Double]
    public var note: String? { noteCode == 0 ? nil : Special.noteText(noteCode) }
}

/// The functions of the library.
public enum Special {
    /// The version text of the C library.
    public static var version: String { String(cString: rm_special_version()) }

    /// The kind of an error code.
    public static func errorKind(_ code: Int32) -> Int32 { rm_special_error_kind(code) }

    /// The name of the kind of an error code.
    public static func errorKindName(_ code: Int32) -> String {
        String(cString: rm_special_error_kind_name(code))
    }

    /// The text of a note code.
    public static func noteText(_ code: Int32) -> String {
        String(cString: rm_special_note_text(code))
    }
}
""" + HELPERS


class Spec(NamedTuple):
    """The Swift view of one C function."""

    sig: str
    pre: list[str]
    args: list[str]
    ret: str
    post: list[str]


def swift_name(func: Func, shape: str) -> str:
    """Return the Swift name of a function. A call with no real input gets a Float suffix."""
    base, form, f32 = base_of(func.name)
    name = camel(base) + ("Propagate" if form == "propagate" else "")
    no_real = not any(k in ("T", "M") for k in kinds(func))
    if shape == "fill" and not any(k == "T" for k in kinds(func)[:-3]):
        no_real = True
    return name + ("Float" if f32 and no_real else "")


def leading(func: Func, *, f32: bool) -> tuple[list[str], list[str]]:
    """Return the Swift parameters and the C arguments of the plain leading inputs."""
    sigs, args = [], []
    for par, kind in zip(func.params, kinds(func), strict=True):
        if kind in INTS:
            sigs.append(f"_ {pname(par.name)}: {INTS[kind]}")
        elif kind == "T":
            sigs.append(f"_ {pname(par.name)}: {real(f32=f32)}")
        else:
            break
        args.append(pname(par.name))
    return sigs, args


def result_struct(func: Func, outs: list[str], *, f32: bool) -> tuple[str, str]:
    """Return the Swift result type and the text of a struct for many outputs."""
    if len(outs) == 1:
        return real(f32=f32), ""
    base = camel(base_of(func.name)[0])
    name = base[:1].upper() + base[1:] + "Result" + ("Float" if f32 else "")
    fields = [fname(o) for o in outs]
    body = "".join(f"    public let {f}: {real(f32=f32)}\n" for f in fields)
    return name, f"public struct {name}: Sendable, Equatable {{\n{body}}}\n\n"


def scalar_spec(func: Func) -> tuple[Spec, str]:
    """Build the wrapper of a call with real outputs."""
    f32 = func.name.endswith("_f32")
    sigs, args = leading(func, f32=f32)
    outs = [p.name for p, k in zip(func.params, kinds(func), strict=True) if k == "T*"]
    ret, struct = result_struct(func, outs, f32=f32)
    pre = [f"var rmOut{i} = {real(f32=f32)}.zero" for i in range(len(outs))]
    call = args + [f"&rmOut{i}" for i in range(len(outs))] + ["&rmDetail"]
    if len(outs) == 1:
        post = ["return rmOut0"]
    else:
        fields = [fname(o) for o in outs]
        init = ", ".join(f"{f}: rmOut{i}" for i, f in enumerate(fields))
        post = [f"return {ret}({init})"]
    return Spec(", ".join(sigs), pre, call, ret, post), struct


def measured_spec(func: Func) -> Spec:
    """Build the wrapper of a call with measured inputs."""
    f32 = func.name.endswith("_f32")
    sigs, args = [], []
    mtype = "MeasuredFloat" if f32 else "Measured"
    ctype = "rm_measured_f32" if f32 else "rm_measured"
    for par, kind in zip(func.params, kinds(func), strict=True):
        if kind in INTS:
            sigs.append(f"_ {pname(par.name)}: {INTS[kind]}")
            args.append(pname(par.name))
        elif kind == "M":
            sigs.append(f"_ {pname(par.name)}: {mtype}")
            nm = pname(par.name)
            args.append(f"{ctype}(value: {nm}.value, std_dev: {nm}.stdDev)")
    ret = "MeasuredResultFloat" if f32 else "MeasuredResult"
    out = "rm_measured_out_f32" if f32 else "rm_measured_out"
    pre = [f"var rmOut = {out}()"]
    post = [f"return {ret}(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note)"]
    return Spec(", ".join(sigs), pre, [*args, "&rmOut", "&rmDetail"], ret, post)


def propagate_spec(func: Func, arity: int) -> Spec:
    """Build the wrapper of a propagation call with a known number of inputs."""
    f32 = func.name.endswith("_f32")
    sigs, args = leading(func, f32=f32)
    mtype = "MeasuredFloat" if f32 else "Measured"
    ctype = "rm_measured_f32" if f32 else "rm_measured"
    rtype = real(f32=f32)
    sigs = [*sigs, f"_ inputs: [{mtype}]", "correlation: [Double]? = nil"]
    if f32:
        sigs[-1] = "correlation: [Float]? = nil"
    ret = "PropagationFloat" if f32 else "Propagation"
    pre = [
        f"guard inputs.count == {arity} else {{",
        f'    throw invalidInput("inputs", "this call needs exactly {arity} inputs")',
        "}",
        "if let matrix = correlation, matrix.count != inputs.count * inputs.count {",
        '    throw invalidInput("correlation", "the matrix must have n * n values")',
        "}",
        f"let rmIn = inputs.map {{ {ctype}(value: $0.value, std_dev: $0.stdDev) }}",
        f"var rmOut = {ctype.replace('measured', 'measured_out')}()",
        f"var rmGrad = [{rtype}](repeating: 0, count: {arity})",
        f"let rmCorr = correlation ?? [{rtype}]()",
    ]
    call = [*args, "ip.baseAddress", "correlation == nil ? nil : cp.baseAddress",
            "&rmOut", "gp.baseAddress", "&rmDetail"]
    post = [
        f"return {ret}(value: rmOut.value, stdDev: rmOut.std_dev, noteCode: rmOut.note,",
        "    gradient: rmGrad.map { Double($0) })",
    ]
    return Spec(", ".join(sigs), pre, call, ret, post)


def array_spec(func: Func, shape: str) -> tuple[Spec, str]:
    """Build the wrapper of a call over arrays."""
    f32 = func.name.endswith("_f32")
    rtype = real(f32=f32)
    if shape == "reduce":
        spec = Spec(f"_ {pname(func.params[0].name)}: [{rtype}]", ["var rmOut = 0 as " + rtype],
                    [], rtype, ["return rmOut"])
        return spec, ""
    if shape == "reduce2":
        outs = [func.params[3].name, func.params[4].name]
        ret, struct = result_struct(func, outs, f32=f32)
        names = [pname(func.params[0].name), pname(func.params[1].name)]
        sig = f"_ {names[0]}: [{rtype}], _ {names[1]}: [{rtype}]"
        pre = [
            f"guard {names[0]}.count == {names[1]}.count else {{",
            f'    throw invalidInput("{names[1]}", "the arrays must have the same length")',
            "}",
            f"var rmOut0 = 0 as {rtype}",
            f"var rmOut1 = 0 as {rtype}",
        ]
        fields = [fname(o) for o in outs]
        post = [f"return {ret}({fields[0]}: rmOut0, {fields[1]}: rmOut1)"]
        return Spec(sig, pre, [], ret, post), struct
    sigs, args = leading(func, f32=f32)
    pre = [f"var rmOut = [{rtype}](repeating: 0, count: count)"]
    spec = Spec(", ".join([*sigs, "count: Int"]), pre, args, f"[{rtype}]", ["return rmOut"])
    return spec, ""


def render(func: Func, shape: str, spec: Spec) -> str:
    """Write the Swift text of one wrapper."""
    name = swift_name(func, shape)
    lines = [f"    public static func {name}({spec.sig}) throws -> {spec.ret} {{"]
    body = [*spec.pre, "var rmDetail = rm_special_error_detail()"]
    cname = func.name
    if shape == "propagate":
        body += [
            "let rmCode: Int32 = rmIn.withUnsafeBufferPointer { ip in",
            "    rmCorr.withUnsafeBufferPointer { cp in",
            "        rmGrad.withUnsafeMutableBufferPointer { gp in",
            f"            {cname}({', '.join(spec.args)})",
            "        }",
            "    }",
            "}",
        ]
    elif shape == "reduce":
        x = pname(func.params[0].name)
        body += [
            "let rmCode: Int32 = " + f"{x}.withUnsafeBufferPointer {{ xp in",
            f"    {cname}(xp.baseAddress, UInt64({x}.count), &rmOut, &rmDetail)",
            "}",
        ]
    elif shape == "reduce2":
        x, w = pname(func.params[0].name), pname(func.params[1].name)
        body += [
            f"let rmCode: Int32 = {x}.withUnsafeBufferPointer {{ xp in",
            f"    {w}.withUnsafeBufferPointer {{ wp in",
            f"        {cname}(xp.baseAddress, wp.baseAddress, UInt64({x}.count),",
            "            &rmOut0, &rmOut1, &rmDetail)",
            "    }",
            "}",
        ]
    elif shape == "fill":
        pos = list(spec.args)
        body += [
            "let rmCode: Int32 = rmOut.withUnsafeMutableBufferPointer { op in",
            f"    {cname}({', '.join([*pos, 'op.baseAddress', 'UInt64(count)', '&rmDetail'])})",
            "}",
        ]
    else:
        body.append(f"let rmCode = {cname}({', '.join(spec.args)})")
    body.append("try check(rmCode, rmDetail)")
    body += spec.post
    lines += [f"        {line}" for line in body]
    lines.append("    }")
    return "\n".join(lines) + "\n"


def reason_for(func: Func) -> str:
    """Return why a function has no Swift wrapper."""
    stem = func.name.removeprefix("rm_special_")
    for pattern, text in REASONS:
        if re.search(pattern, stem):
            return text
    return "the call has an argument shape that the package does not wrap yet"


def wrap(func: Func, shape: str, arity: dict[str, int]) -> tuple[str, str, str]:
    """Return the group, the Swift text and the struct text of one wrapper, or a reason."""
    if shape == "scalar":
        spec, struct = scalar_spec(func)
        return "scalar", render(func, shape, spec), struct
    if shape == "measured":
        return "measured", render(func, shape, measured_spec(func)), ""
    if shape == "propagate":
        sibling = func.name.replace("_propagate", "_u")
        if sibling not in arity:
            return "none", "the arity of the call is not in the headers", ""
        count = arity[sibling] - kinds(func).count("T")
        return "propagate", render(func, shape, propagate_spec(func, count)), ""
    spec, struct = array_spec(func, shape)
    return "arrays", render(func, shape, spec), struct


def build(funcs: list[Func]) -> tuple[dict[str, str], dict[str, str]]:
    """Return the generated files and the not-wrapped functions with their reasons."""
    arity = {f.name: sum(k == "M" for k in kinds(f)) for f in funcs if "_u" in f.name[-6:]}
    parts: dict[str, list[str]] = {k: [] for k in ("scalar", "measured", "propagate", "arrays")}
    structs: dict[str, dict[str, str]] = {k: {} for k in parts}
    skipped: dict[str, str] = {}
    for func in funcs:
        short = func.name.removeprefix("rm_special_")
        if any(p.ctype in ("rm_ratio", "int64_t") for p in func.params):
            skipped[short] = "the forms of this language come with its own task"
            continue
        shape = classify(func)
        if short in HAND:
            continue
        group, text, struct = wrap(func, shape, arity) if shape != "none" else ("none", "", "")
        if group == "none":
            skipped[short] = text or reason_for(func)
            continue
        if struct:
            structs[group][struct] = struct
        parts[group].append(text)
    files = {OUT + "Support.swift": SUPPORT}
    for group, items in parts.items():
        head = BANNER + "import CRiceMathSpecial\n\n" + "".join(structs[group])
        files[f"{OUT}{group.capitalize()}.swift"] = (
            head + "extension Special {\n" + "\n".join(items) + "}\n")
    return files, skipped


def table_rows(funcs: list[Func], skipped: dict[str, str]) -> list[tuple[str, str, str, str]]:
    """Return one (name, forms, base, note) row for each function base, in header order."""
    rows: dict[str, list[str]] = {}
    for func in funcs:
        base, form, f32 = base_of(func.name)
        short = func.name.removeprefix("rm_special_")
        if short in HAND:
            rows.setdefault(base, []).append(HAND[short][0])
            continue
        if short in skipped:
            rows.setdefault(base, []).append("!" + skipped[short])
            continue
        label = {"plain": "Double", "u": "Measured", "propagate": "Propagate"}[form]
        rows.setdefault(base, []).append(label + ("/Float" if f32 else ""))
    out = []
    for base, forms in rows.items():
        notes = [f[1:] for f in forms if f.startswith("!")]
        names = sorted({f for f in forms if not f.startswith("!")})
        out.append((base, ", ".join(names), "", notes[0] if notes else ""))
    return out


def first_sentence(text: str) -> str:
    """Return the text up to the first full stop."""
    cut = re.split(r"(?<=[a-z0-9`)])\.(?:\s|$)", text.strip(), maxsplit=1)[0]
    return cut.replace("|", "/")


def reference(root: Path) -> dict[str, tuple[str, str, str]]:
    """Map a normalised function name to its heading, inputs text and result text."""
    text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    out = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        head, _, body = part.partition("\n")
        name = re.match(r"[A-Za-z_]\w*", head.strip("`"))
        if not name:
            continue
        inputs = re.search(r"\*\*Inputs:\*\*\n((?:- .*\n?)+)", body)
        bullets = re.findall(r"^- (.*)$", inputs.group(1), flags=re.MULTILINE) if inputs else []
        result = re.search(r"\*\*Result:\*\*[ \t]*(.+)", body)
        out[check_pages.norm(name.group(0))] = (
            name.group(0),
            "; ".join(first_sentence(b) for b in bullets) or "see the section below",
            first_sentence(result.group(1)) if result else "see the section below",
        )
    return out


def page_block(root: Path, funcs: list[Func], skipped: dict[str, str]) -> str:
    """Write the text between the markers of the page: the table and the sections."""
    ref = reference(root)
    paras = check_pages.sections((root / "docs/pages/functions.md").read_text(encoding="utf-8"))
    lines = [
        "## Functions", "",
        "Each line is one function. `Double` and `Float` are the plain calls, `Measured` takes",
        "values with a standard deviation, and `Propagate` also gives the partial derivatives.",
        "The `Float` and the uncertain forms use the same unit as the `Double` form.", "",
        "| Function | Forms | Inputs, with units | Result, with unit |", "|---|---|---|---|",
    ]
    names = set()
    for base, plain_forms, _, note in table_rows(funcs, skipped):
        forms = plain_forms
        key = check_pages.norm(base)
        _, inputs, result = ref.get(key, ("", "real numbers", "a real number"))
        if note:
            forms, inputs, result = "none", "-", f"Not in this package: {note}."
        names.add(key)
        lines.append(f"| `{camel(base)}` | {forms} | {inputs} | {result} |")
    lines += ["", "## Function notes", ""]
    for key, (name, _, _) in ref.items():
        if key in names and paras.get(key):
            lines += [f"### {camel(name)}", "", f"**In plain words:** {paras[key]}", ""]
    root_names = check_pages.root_functions((root / "src/lib.rs").read_text(encoding="utf-8"))
    left = [n for n in root_names if check_pages.norm(n) not in names]
    if left:
        lines += [f"Not in this language: {', '.join(left)}", ""]
    return "\n".join(lines)


def tsv(skipped: dict[str, str]) -> str:
    """Write the file of the functions that the package does not wrap."""
    return "".join(f"rm_special_{name}\t{why}\n" for name, why in skipped.items())


def replay_entry(umeasured: Func, prop: Func | None) -> str:
    """Write one entry of the replay table for a function with a measured form."""
    base = base_of(umeasured.name)[0]
    ukinds = kinds(umeasured)
    uargs = []
    for i, kind in enumerate(ukinds[:-2]):
        measured = f"Measured(x[{i}], stdDev: sd[{i}] ?? 0)"
        uargs.append(f"UInt32(x[{i}])" if kind in INTS else measured)
    lines = [f'    "{base}": {{ x, sd in',
             f"        let r = try Special.{camel(base)}({', '.join(uargs)})"]
    if prop is None:
        lines.append("        return (r.value, r.stdDev, [])")
    else:
        pk = kinds(prop)
        lead = pk[: pk.index("const M*")].copy()
        pargs = [f"UInt32(x[{i}])" if k in INTS else f"x[{i}]" for i, k in enumerate(lead)]
        arity = sum(k == "M" for k in ukinds) - lead.count("T")
        first = len(lead)
        ms = ", ".join(f"Measured(x[{first + j}], stdDev: sd[{first + j}] ?? 0)"
                       for j in range(arity))
        pargs.append(f"[{ms}]")
        lines += [f"        let g = try Special.{camel(base)}Propagate({', '.join(pargs)})",
                  f"        let pad = [Double](repeating: 0, count: {first})",
                  "        return (r.value, r.stdDev, pad + g.gradient)"]
    lines.append("    },")
    return "\n".join(lines)


def replay_table(funcs: list[Func]) -> str:
    """Write the table that maps a function name to a call with measured inputs."""
    by_name = {f.name: f for f in funcs}
    entries = []
    for func in funcs:
        if func.name.endswith("_u") and classify(func) == "measured":
            prop = by_name.get(func.name[:-2] + "_propagate")
            if prop is not None and classify(prop) != "propagate":
                prop = None
            entries.append(replay_entry(func, prop))
    head = BANNER + "@testable import RiceMathSpecial\n\n"
    head += "typealias ReplayCall = @Sendable ([Double], [Double?]) throws ->"
    head += " (Double, Double, [Double])\n\n"
    return head + "let replayTable: [String: ReplayCall] = [\n" + "\n".join(entries) + "\n]\n"


def outputs(root: Path) -> dict[str, str]:
    """Return every file that the generator owns, by path."""
    funcs = read_functions(root)
    files, skipped = build(funcs)
    files["swift/not-in-this-package.tsv"] = tsv(skipped)
    files["swift/tests/RiceMathSpecialTests/ReplayTable.swift"] = replay_table(funcs)
    page = (root / "swift/README.md").read_text(encoding="utf-8")
    if BEGIN in page and END in page:
        head, rest = page.split(BEGIN, maxsplit=1)
        tail = rest.split(END, maxsplit=1)[1]
        block = page_block(root, funcs, skipped)
        files["swift/README.md"] = f"{head}{BEGIN}\n{block}\n{END}{tail}"
    return files


def main() -> int:
    """Write the files, or with --check compare them."""
    check = "--check" in sys.argv
    bad = 0
    for path, text in outputs(ROOT).items():
        target = ROOT / path
        if check:
            same = target.exists() and target.read_text(encoding="utf-8") == text
            if not same:
                print(f"gen_swift: {path} differs; run python3 -I tools/gen_swift.py")
                bad = 1
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())
