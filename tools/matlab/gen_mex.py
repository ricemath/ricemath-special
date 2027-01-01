"""Generate the MEX gateway table and the ricemath.special wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list]
Without an option the files under matlab/generated/ are written.
"""

import difflib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_special.h"
OUT = ROOT / "matlab" / "generated"
PKG = "+ricemath/+special"
DECL = re.compile(
    r"^int32_t rm_special_(\w+)\(((?!const ).*), (?:double|float) \*out, "
    r"rm_special_error_detail \*detail\);$"
)
UNCERTAIN_HEADER = ROOT / "capi" / "include" / "ricemath_special_uncertain.h"
PROPAGATE = re.compile(
    r"^int32_t rm_special_(\w+?)(_f32)?\(((?:\w+ \w+, )*)const rm_measured(?:_f32)? \*in, "
)
MEASURED_ONLY = re.compile(
    r"^int32_t rm_special_(\w+?)_u(_f32)?\(((?:rm_measured(?:_f32)? \w+, )+)"
    r"rm_measured_out(?:_f32)? \*out, "
)
GROUP = re.compile(r"^/\* (.+) \*/$")


# Functions whose C export takes a pointer and a length: name -> (kind, arguments, summary).
VECTOR = {
    "logsumexp": ("sum", ["x"], "ln of the sum of exp(x), without overflow"),
    "logsumexp_weighted": ("weighted", ["x", "w"], "ln of the absolute weighted sum of exp(x)"),
}
for _k, _what in (
    ("j", "J"),
    ("y", "Y"),
    ("i", "I"),
    ("ie", "exponentially scaled I"),
    ("k", "K"),
    ("ke", "exponentially scaled K"),
):
    VECTOR[f"bessel_{_k}_fill"] = (
        "fill",
        ["x", "len"],
        f"Bessel {_what} of the orders 0 to len - 1",
    )
for _z, _what in (("ai", "Ai"), ("aip", "Ai'"), ("bi", "Bi"), ("bip", "Bi'")):
    VECTOR[f"airy_{_z}_zeros"] = ("zeros", ["len"], f"the first len negative zeros of {_what}")


def vector_wrapper(name: str, copyright_line: str) -> str:
    """Return the text of one wrapper of a pointer-and-length function."""
    kind, names, summary = VECTOR[name]
    arglist = ", ".join(names)
    weighted = kind == "weighted"
    outs = "[y, sign, err]" if weighted else "[y, err]"
    lines = [
        f"function {outs} = {name}({arglist})",
        f"%{name.upper()} Special function {name}: {summary}.",
        f"%   Y = ricemath.special.{name}({arglist}) calls the ricemath special C library.",
        "%",
        "%   Inputs (real numeric, dimensionless):",
    ]
    detail = {
        "x": "real numeric vector" if kind in ("sum", "weighted") else "real numeric scalar",
        "w": "real numeric vector of the size of x",
        "len": "integer scalar, 0 to 16777216; the number of values",
    }
    lines += [f"%     {a}  {detail[a]}" for a in names]
    lines += ["%", "%   Outputs:"]
    if kind in ("sum", "weighted"):
        lines.append("%     y  scalar; double, or single when any input is single.")
    else:
        lines.append(
            "%     y  row vector of len values; double, or single when any input is single."
        )
    if weighted:
        lines.extend(
            (
                "%     sign  scalar, the sign of the weighted sum (-1, 0 or 1).",
                "%     err  third output: empty on success, C status and detail on failure.",
            )
        )
    else:
        lines.append("%     err  empty on success; C status and detail on failure (y is empty).")
    lines += [
        "%",
        "%   Errors:",
        "%     ricemath:special:<kind name>  with the error detail text of the C library",
        "%     (invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error).",
        "%",
        f"% {copyright_line}",
        "",
    ]
    want = "nargout >= 3" if weighted else "nargout >= 2"
    call = f"ricemath_special_vector_call('{name}', {want}, {arglist})"
    if weighted:
        lines.append(f"    [y, sign, err] = {call};")
    else:
        lines.append(f"    [y, ~, err] = {call};")
    lines += ["end", ""]
    return "\n".join(lines)


def parse_header() -> list[dict]:
    """Return the bound functions: name, group and the list of (type, name) arguments."""
    found: dict[str, dict] = {}
    group = ""
    pending = False
    for line in HEADER.read_text().splitlines():
        match = DECL.match(line)
        if match is None:
            # The notes of the pointer exports name no group.
            note = line.startswith(("/* stable helpers:", "/* out gets"))
            if GROUP.match(line) and not line.startswith("/* Generated") and not note:
                group = GROUP.match(line).group(1)
                pending = "out points to two values" in group
            continue
        args = [tuple(a.rsplit(" ", 1)) for a in match.group(2).split(", ")]
        found[match.group(1)] = {"group": group, "args": args, "pair": pending}
        if pending:
            group = ""
        pending = False
    funcs = []
    for name, info in found.items():
        if any(kind in ("rm_ratio", "int64_t") for kind, _ in info["args"]):
            continue  # the forms of this language come with its own task
        if name.endswith("_f32"):
            continue
        if info["pair"]:
            # A pair result does not fit the one-value gateway; docs/matlab.md names these.
            continue
        if name + "_f32" not in found:
            sys.exit(f"gen_mex: {name} has no _f32 export")
        funcs.append({"name": name, **info})
    return funcs


def parse_propagate(funcs: list[dict]) -> list[dict]:
    """Return the measured calls: name, leading exact arguments (f64 and f32 types), count."""
    plain = {f["name"]: f["args"] for f in funcs}
    found: dict[str, dict] = {}
    for line in UNCERTAIN_HEADER.read_text().splitlines():
        match = PROPAGATE.match(line)
        if match is None or not match.group(1).endswith("_propagate"):
            continue
        lead = [tuple(a.split(" ")) for a in match.group(3).split(", ") if a]
        form = "f32" if match.group(2) else "f64"
        found.setdefault(match.group(1)[: -len("_propagate")], {})[form] = lead
    rows = []
    for name, forms in found.items():
        if name not in plain or set(forms) != {"f64", "f32"}:
            continue
        rows.append(
            {
                "name": name,
                "lead": forms["f64"],
                "lead32": forms["f32"],
                "count": len(plain[name]) - len(forms["f64"]),
                "names": [n for _, n in plain[name]],
            }
        )
    return rows


def parse_measured_only(funcs: list[dict], with_propagate: set[str]) -> list[dict]:
    """Return the functions that have the _u call (f64 and f32) but no _propagate call."""
    plain = {f["name"] for f in funcs}
    found: dict[str, dict[str, int]] = {}
    for line in UNCERTAIN_HEADER.read_text().splitlines():
        match = MEASURED_ONLY.match(line)
        if match is None:
            continue
        form = "f32" if match.group(2) else "f64"
        found.setdefault(match.group(1), {})[form] = match.group(3).count(",")
    rows = []
    for name, forms in found.items():
        only_u = name in plain and name not in with_propagate
        if only_u and len(set(forms.values())) == 1 and len(forms) == 2:
            names = [n for _, n in next(f["args"] for f in funcs if f["name"] == name)]
            rows.append(
                {
                    "name": name,
                    "lead": [],
                    "lead32": [],
                    "count": forms["f64"],
                    "names": names,
                    "u_only": True,
                }
            )
    return rows


def measured_only_adaptor(row: dict) -> str:
    """Return the C adaptor of one `_u` call: no gradient exists, so each slope is NaN."""
    name, count = row["name"], row["count"]
    parts = []
    for tag, suffix in (("32", "_f32"), ("64", "")):
        args = ", ".join([*(f"b.in[{i}]" for i in range(count)), "&b.out", "detail"])
        parts.append(
            f"        rm_ubuf{tag} b;\n"
            f"        rm_ufill{tag}(&b, v, s, {count}U);\n"
            f"        code = rm_special_{name}_u{suffix}({args});\n"
            f"        rm_ufinish{tag}(code, &b, {count}U, r);\n"
        )
    return (
        f"static int32_t rm_uadapt_{name}(const double *lead, const double *v,"
        " const double *s,\n"
        "                                int single, rm_uresult *r,"
        " rm_special_error_detail *detail)\n"
        "{\n    int32_t code;\n    (void)lead;\n    if (single != 0) {\n"
        + parts[0]
        + "    } else {\n"
        + parts[1]
        + f"    }}\n    if (code == 0) {{\n        for (size_t i = 0; i < {count}U; i++) {{\n"
        "            r->grad[i] = rm_unan();\n        }\n    }\n    return code;\n}\n"
    )


def lead_cast(kind: str, index: int, *, single: bool) -> str:
    """Return the C cast of one leading exact argument."""
    if kind == "uint32_t":
        return f"(uint32_t)lead[{index}]"
    return f"(float)lead[{index}]" if single else f"lead[{index}]"


def measured_adaptor(row: dict) -> str:
    """Return the C adaptor of one measured call: f64 or f32 propagate export."""
    name, count = row["name"], row["count"]
    parts = []
    for single in (True, False):
        kinds = row["lead32"] if single else row["lead"]
        casts = [lead_cast(k, i, single=single) for i, (k, _) in enumerate(kinds)]
        tag = "32" if single else "64"
        suffix = "_f32" if single else ""
        args = ", ".join([*casts, "b.in", "NULL", "&b.out", "b.grad", "detail"])
        parts.append(
            f"        rm_ubuf{tag} b;\n"
            f"        rm_ufill{tag}(&b, v, s, {count}U);\n"
            f"        code = rm_special_{name}_propagate{suffix}({args});\n"
            f"        rm_ufinish{tag}(code, &b, {count}U, r);\n"
        )
    return (
        f"static int32_t rm_uadapt_{name}(const double *lead, const double *v,"
        " const double *s,\n"
        "                                int single, rm_uresult *r,"
        " rm_special_error_detail *detail)\n"
        "{\n    int32_t code;\n    (void)lead;\n    if (single != 0) {\n"
        + parts[0]
        + "    } else {\n"
        + parts[1]
        + "    }\n    return code;\n}\n"
    )


MEASURED_HELPERS = """static double rm_unan(void)
{
    const uint64_t bits = UINT64_C(0x7FF8000000000000);
    double nan_value;
    memcpy(&nan_value, &bits, sizeof nan_value);
    return nan_value;
}

typedef struct rm_uresult {
    double value, sd, grad[4];
    int32_t note;
} rm_uresult;

typedef struct rm_ubuf64 {
    rm_measured in[4];
    rm_measured_out out;
    double grad[4];
} rm_ubuf64;

typedef struct rm_ubuf32 {
    rm_measured_f32 in[4];
    rm_measured_out_f32 out;
    float grad[4];
} rm_ubuf32;

static void rm_ufill64(rm_ubuf64 *b, const double *v, const double *s, size_t n)
{
    (void)memset(b, 0, sizeof(*b));
    for (size_t i = 0; i < n; i++) {
        b->in[i].value = v[i];
        b->in[i].std_dev = s[i];
    }
}

static void rm_ufill32(rm_ubuf32 *b, const double *v, const double *s, size_t n)
{
    (void)memset(b, 0, sizeof(*b));
    for (size_t i = 0; i < n; i++) {
        b->in[i].value = (float)v[i];
        b->in[i].std_dev = (float)s[i];
    }
}

static void rm_ufinish64(int32_t code, const rm_ubuf64 *b, size_t n, rm_uresult *r)
{
    if (code == 0) {
        r->value = b->out.value;
        r->sd = b->out.std_dev;
        r->note = b->out.note;
        for (size_t i = 0; i < n; i++) {
            r->grad[i] = b->grad[i];
        }
    }
}

static void rm_ufinish32(int32_t code, const rm_ubuf32 *b, size_t n, rm_uresult *r)
{
    if (code == 0) {
        r->value = (double)b->out.value;
        r->sd = (double)b->out.std_dev;
        r->note = b->out.note;
        for (size_t i = 0; i < n; i++) {
            r->grad[i] = (double)b->grad[i];
        }
    }
}
"""


def measured_table(rows: list[dict]) -> str:
    """Return the table of measured calls."""
    out = [
        MEASURED_HELPERS,
        (
            "typedef int32_t (*rm_uadaptor)(const double *lead, const double *v, const double *s,\n"
            "                               int single, rm_uresult *r,"
            " rm_special_error_detail *detail);\n"
        ),
        (
            "typedef struct rm_uentry {\n    const char *name;\n    int nlead;\n    int count;\n"
            "    unsigned uint_mask;\n    const char *names;\n    rm_uadaptor call;\n} rm_uentry;\n"
        ),
    ]
    out += [measured_only_adaptor(r) if r.get("u_only") else measured_adaptor(r) for r in rows]
    entries = []
    for r in rows:
        mask = sum(1 << i for i, (t, _) in enumerate(r["lead"]) if t == "uint32_t")
        names = ",".join(r["names"])
        entries.append(
            f'    {{"{r["name"]}", {len(r["lead"])}, {r["count"]}, {mask}u, '
            f'"{names}", rm_uadapt_{r["name"]}}},\n'
        )
    out.extend(
        (
            "static const rm_uentry rm_utable[] = {\n" + "".join(entries) + "};\n",
            f"enum {{ RM_UTABLE_SIZE = {len(rows)} }};\n",
        )
    )
    return "\n".join(out)


def license_line() -> str:
    """Return the copyright line of LICENSE-MIT."""
    for line in (ROOT / "LICENSE-MIT").read_text().splitlines():
        if line.startswith("Copyright"):
            return line
    sys.exit("gen_mex: no copyright line in LICENSE-MIT")


def adaptor(func: dict) -> str:
    """Return the C adaptor of one function: arguments as doubles, f64 or f32 export."""
    name = func["name"]
    kinds = [t for t, _ in func["args"]]
    exact = ("uint32_t", "int32_t")
    cast = [f"({t})a[{i}]" if t in exact else f"a[{i}]" for i, t in enumerate(kinds)]
    cast32 = [c if c.startswith(("(uint32_t)", "(int32_t)")) else f"(float){c}" for c in cast]
    four = name in ("airy", "airy_scaled")  # these exports write four values; keep Ai
    if four:
        return (
            f"static int32_t rm_adapt_{name}(const double *a, int single, double *out,\n"
            "                               rm_special_error_detail *detail)\n"
            "{\n"
            "    int32_t code;\n"
            "    if (single != 0) {\n"
            "        float r[4] = {0.0F, 0.0F, 0.0F, 0.0F};\n"
            f"        code = rm_special_{name}_f32({', '.join(cast32)}, r, detail);\n"
            "        if (code == 0) {\n"
            "            *out = (double)r[0];\n"
            "        }\n"
            "    } else {\n"
            "        double r[4] = {0.0, 0.0, 0.0, 0.0};\n"
            f"        code = rm_special_{name}({', '.join(cast)}, r, detail);\n"
            "        if (code == 0) {\n"
            "            *out = r[0];\n"
            "        }\n"
            "    }\n"
            "    return code;\n"
            "}\n"
        )
    return (
        f"static int32_t rm_adapt_{name}(const double *a, int single, double *out,\n"
        "                               rm_special_error_detail *detail)\n"
        "{\n"
        "    int32_t code;\n"
        "    if (single != 0) {\n"
        "        float r = 0.0F;\n"
        f"        code = rm_special_{name}_f32({', '.join(cast32)}, &r, detail);\n"
        "        if (code == 0) {\n"
        "            *out = (double)r;\n"
        "        }\n"
        "    } else {\n"
        f"        code = rm_special_{name}({', '.join(cast)}, out, detail);\n"
        "    }\n"
        "    return code;\n"
        "}\n"
    )


def table(funcs: list[dict]) -> str:
    """Return the text of ricemath_special_mex_table.h."""
    out = [
        "/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */\n",
        "#ifndef RICEMATH_SPECIAL_MEX_TABLE_H\n#define RICEMATH_SPECIAL_MEX_TABLE_H\n",
        (
            "#include <stddef.h>\n#include <stdint.h>\n#include <string.h>\n"
            '#include "ricemath_special.h"\n#include "ricemath_special_uncertain.h"\n'
        ),
        (
            "typedef int32_t (*rm_adaptor)(const double *a, int single, double *out,\n"
            "                              rm_special_error_detail *detail);\n"
        ),
        (
            "typedef struct rm_entry {\n    const char *name;\n    int nargs;\n"
            "    unsigned uint_mask;\n    unsigned int_mask;\n    rm_adaptor call;\n} rm_entry;\n"
        ),
    ]
    out += [adaptor(f) for f in funcs]
    out.append("static const rm_entry rm_table[] = {\n")
    for f in funcs:
        mask = sum(1 << i for i, (t, _) in enumerate(f["args"]) if t == "uint32_t")
        imask = sum(1 << i for i, (t, _) in enumerate(f["args"]) if t == "int32_t")
        head = f'    {{"{f["name"]}", {len(f["args"])}, {mask}u, {imask}u, '
        out.append(f"{head}rm_adapt_{f['name']}}},\n")
    out.append("};\n")
    out.append(f"enum {{ RM_TABLE_SIZE = {len(funcs)} }};\n")
    measured = parse_propagate(funcs)
    measured += parse_measured_only(funcs, {r["name"] for r in measured})
    out.extend((measured_table(measured), "#endif\n"))
    return "\n".join(out)


def wrapper(func: dict, copyright_line: str) -> str:
    """Return the text of one wrapper function file."""
    name = func["name"]
    names = [n for _, n in func["args"]]
    arglist = ", ".join(names)
    lines = [
        f"function [y, err] = {name}({arglist})",
        f"%{name.upper()} Special function {name} (group: {func['group']}), element by element.",
        f"%   Y = ricemath.special.{name}({arglist}) calls the ricemath special C library.",
        "%",
        "%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):",
    ]
    for kind, arg in func["args"]:
        extra = ""
        if kind == "uint32_t":
            extra = "; integer-valued, 0 to 4294967295"
        elif kind == "int32_t":
            extra = "; integer-valued, -2147483648 to 2147483647"
        lines.append(f"%     {arg}  real numeric array{extra}")
    lines += [
        "%",
        "%   Outputs:",
        "%     y  array of the input shape; double, or single when any input is single.",
        "%     err  empty on success; C status and detail on failure (y is empty).",
        "%",
        "%   Errors:",
        "%     ricemath:special:<kind name>  with the error detail text of the C library",
        "%     (invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error).",
        "%",
        f"% {copyright_line}",
        "",
        f"    [y, err] = ricemath_special_call('{name}', nargout, {arglist});",
        "end",
        "",
    ]
    return "\n".join(lines)


def version_wrapper(copyright_line: str) -> str:
    """Return the text of version.m."""
    return (
        "function v = version()\n"
        "%VERSION Version text of the ricemath special C library.\n"
        "%   V = ricemath.special.version() returns the version as a character vector.\n"
        "%\n"
        "%   Outputs:\n"
        "%     v  character vector, for example 0.1.2.\n"
        "%\n"
        "%   Errors: none.\n"
        "%\n"
        f"% {copyright_line}\n\n"
        "    v = ricemath_special_mex('version');\n"
        "end\n"
    )


def call_array_wrapper(copyright_line: str) -> str:
    """Return the text of call_array.m, the bulk call."""
    return (
        "function [y, status, stats] = call_array(name, varargin)\n"
        "%CALL_ARRAY One C call for a whole array of a function of the bulk table.\n"
        "%   [Y, STATUS] = ricemath.special.call_array(NAME, X1, ...) "
        "calls the C library one time\n"
        "%   for all rows. A scalar input is used for every row. The other inputs have one size.\n"
        "%   [Y, STATUS, STATS] = ricemath.special.call_array(NAME, X1, ..., 'Statistics', S)\n"
        "%   also counts the results in the C library. S comes from ricemath.special.bulk_stats\n"
        "%   or is the STATS of an earlier call. Without the Statistics option the call works\n"
        "%   as before.\n"
        "%\n"
        "%   Inputs:\n"
        "%     name  character vector, the name of a function of the bulk table\n"
        "%     x1... real numeric arrays, one for each input of the function\n"
        "%     Statistics  struct from bulk_stats (name-value argument, optional)\n"
        "%     FirstRow  number of the first row in the whole file, default 0 (optional)\n"
        "%     Values  false leaves y empty when only the statistics are wanted (optional)\n"
        "%\n"
        "%   Outputs:\n"
        "%     y  double array of the input shape; NaN for a bad row\n"
        "%     status  int32 array of the input shape; 0 for a good row, 1 invalid input,\n"
        "%             2 no value, 3 no convergence\n"
        "%     stats  struct with the fields summary, limits, histogram and groups\n"
        "%\n"
        "%   Errors:\n"
        "%     ricemath:special:usage  an unknown name, a wrong column count, sizes that differ\n"
        "%                             or a bad option\n"
        "%\n"
        f"% {copyright_line}\n\n"
        "    first = find(cellfun(@ischar, varargin), 1);\n"
        "    options = {};\n"
        "    if ~isempty(first)\n"
        "        options = varargin(first:end);\n"
        "        varargin = varargin(1:first - 1);\n"
        "    end\n"
        "    for k = 1:numel(varargin)\n"
        "        v = varargin{k};\n"
        "        if ~((isnumeric(v) || islogical(v)) && isreal(v))\n"
        "            error('ricemath:special:usage', 'inputs must be real numeric arrays');\n"
        "        end\n"
        "        varargin{k} = full(double(v));\n"
        "    end\n"
        "    if isempty(options)\n"
        "        [y, status] = ricemath_special_mex('batch', name, varargin{:});\n"
        "        return;\n"
        "    end\n"
        "    opt = read_options(options);\n"
        "    [y, status, stats] = ricemath_special_mex('stats_batch', name, opt.FirstRow, ...\n"
        "                                              opt.Values, opt.Statistics, varargin{:});\n"
        "end\n"
        "\n"
        "function opt = read_options(options)\n"
        "    opt = struct('Statistics', [], 'FirstRow', 0, 'Values', true);\n"
        "    if mod(numel(options), 2) ~= 0\n"
        "        error('ricemath:special:usage', 'options are name-value pairs');\n"
        "    end\n"
        "    for k = 1:2:numel(options)\n"
        "        if ~ischar(options{k}) || ~isfield(opt, options{k})\n"
        "            error('ricemath:special:usage', 'unknown option');\n"
        "        end\n"
        "        opt.(options{k}) = options{k + 1};\n"
        "    end\n"
        "    if ~isstruct(opt.Statistics)\n"
        "        error('ricemath:special:usage', ...\n"
        "              'the Statistics option needs a struct from bulk_stats');\n"
        "    end\n"
        "end\n"
    )


def bulk_stats_wrapper(copyright_line: str) -> str:
    """Return the text of bulk_stats.m, empty statistics for the bulk call."""
    return (
        "function stats = bulk_stats(varargin)\n"
        "%BULK_STATS Empty statistics for ricemath.special.call_array.\n"
        "%   S = ricemath.special.bulk_stats('Limits', L, 'Histogram', [low high bins], ...\n"
        "%   'Groups', IDS, 'Summary', TF) makes empty statistics with the parts that are named.\n"
        "%\n"
        "%   Inputs:\n"
        "%     Summary  true (default) or false\n"
        "%     Limits  up to 16 numbers; each is counted as below and at or above\n"
        "%     Histogram  [low high bins] with low < high and 1 to 256 bins\n"
        "%     Groups  one whole number of 0 or more for each row of the whole file\n"
        "%\n"
        "%   Outputs:\n"
        "%     stats  struct with the fields summary, limits, histogram, groups, group_ids\n"
        "%\n"
        "%   Errors:\n"
        "%     ricemath:special:usage  a bad option or a bad value\n"
        "%\n"
        f"% {copyright_line}\n\n"
        "    opt = struct('Summary', true, 'Limits', [], 'Histogram', [], 'Groups', []);\n"
        "    if mod(numel(varargin), 2) ~= 0\n"
        "        error('ricemath:special:usage', 'options are name-value pairs');\n"
        "    end\n"
        "    for k = 1:2:numel(varargin)\n"
        "        if ~ischar(varargin{k}) || ~isfield(opt, varargin{k})\n"
        "            error('ricemath:special:usage', 'unknown option');\n"
        "        end\n"
        "        opt.(varargin{k}) = double(varargin{k + 1});\n"
        "    end\n"
        "    stats = ricemath_special_mex('stats_new', double(opt.Summary), opt.Limits(:), ...\n"
        "                                 opt.Histogram(:), opt.Groups(:));\n"
        "end\n"
    )


def bulk_stats_merge_wrapper(copyright_line: str) -> str:
    """Return the text of bulk_stats_merge.m."""
    return (
        "function joined = bulk_stats_merge(a, b)\n"
        "%BULK_STATS_MERGE Join two statistics structs with the same parts.\n"
        "%   J = ricemath.special.bulk_stats_merge(A, B) gives the counts of both.\n"
        "%\n"
        "%   Inputs:\n"
        "%     a, b  structs from bulk_stats or from call_array, with the same parts\n"
        "%\n"
        "%   Outputs:\n"
        "%     joined  a new struct; a and b do not change\n"
        "%\n"
        "%   Errors:\n"
        "%     ricemath:special:usage  the two structs have different parts, limits or bins\n"
        "%\n"
        f"% {copyright_line}\n\n"
        "    joined = ricemath_special_mex('stats_merge', a, b);\n"
        "end\n"
    )


def render() -> dict[Path, str]:
    """Return every generated file with its text."""
    funcs = parse_header()
    line = license_line()
    files = {
        OUT / "ricemath_special_mex_table.h": table(funcs),
        OUT / "miss_hit.cfg": "enable: false\n",
        OUT / PKG / "version.m": version_wrapper(line),
        OUT / PKG / "call_array.m": call_array_wrapper(line),
        OUT / PKG / "bulk_stats.m": bulk_stats_wrapper(line),
        OUT / PKG / "bulk_stats_merge.m": bulk_stats_merge_wrapper(line),
    }
    for func in funcs:
        files[OUT / PKG / f"{func['name']}.m"] = wrapper(func, line)
    for name in VECTOR:
        files[OUT / PKG / f"{name}.m"] = vector_wrapper(name, line)
    return files


def check(files: dict[Path, str]) -> int:
    """Compare the files in memory with the disk; print a diff and return 1 on a difference."""
    bad = False
    for path, text in files.items():
        old = path.read_text() if path.exists() else ""
        if old != text:
            bad = True
            diff = difflib.unified_diff(
                old.splitlines(keepends=True),
                text.splitlines(keepends=True),
                f"disk/{path}",
                f"generated/{path}",
            )
            sys.stdout.writelines(diff)
    for path in OUT.rglob("*"):
        if path.is_file() and path not in files:
            bad = True
            print(f"stale generated file: {path}")
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    """Run the generator."""
    if argv == ["--list"]:
        print("\n".join([f["name"] for f in parse_header()] + list(VECTOR)))
        return 0
    files = render()
    if argv == ["--check"]:
        return check(files)
    if argv:
        sys.exit("usage: gen_mex.py [--check | --list]")
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
