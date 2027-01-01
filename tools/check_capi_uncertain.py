"""Check that each public Rust `<name>_u` with a plain C call has its `_u` or `_propagate` C call.

Standard library only. Exit 0 when every such function has a call in the uncertain C header or an
exception with a technical reason. `--self-test` proves that a removed call and a bad reason fail.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PLAIN = Path("capi/include/ricemath_special.h")
UNCERTAIN = Path("capi/include/ricemath_special_uncertain.h")

# name -> technical reason. One line each. "not written yet" is not a reason.
EXCEPTIONS: dict[str, str] = {
    "airy": "Four correlated outputs; the C uncertainty ABI has one scalar output.",
    "airy_scaled": "Four correlated outputs; the C uncertainty ABI has one scalar output.",
    "erf_complex": "Two correlated outputs; the C uncertainty ABI has one scalar output.",
    "erfc_complex": "Two correlated outputs; the C uncertainty ABI has one scalar output.",
    "erfi_complex": "Two correlated outputs; the C uncertainty ABI has one scalar output.",
    "faddeeva_w": "Two correlated outputs; the C uncertainty ABI has one scalar output.",
    "hyp1f1_regularized": (
        "The Rust form measures only x with exact a and b; "
        "the C uncertainty ABI takes a measured value for every real parameter."
    ),
    "logsumexp": (
        "Variable-length measured inputs and caller-owned scratch; "
        "the C uncertainty ABI accepts a fixed number of scalar measured parameters."
    ),
    "logsumexp_weighted": (
        "Variable-length measured inputs and weights with caller-owned scratch; "
        "the C uncertainty ABI accepts a fixed number of scalar measured parameters "
        "and has no separate exact sign output."
    ),
    "sin_cos_integral": (
        "Two correlated outputs; the C uncertainty ABI has one scalar output. "
        "Use sin_integral_si_u and cos_integral_ci_u for the separate scalar outputs."
    ),
    "fresnel": (
        "Two correlated outputs; the C uncertainty ABI has one scalar output. "
        "Use fresnel_s_u and fresnel_c_u for the separate scalar outputs."
    ),
    "bessel_ik_nu": (
        "Two correlated outputs; the C uncertainty ABI has one scalar output. "
        "Use bessel_i_nu_u and bessel_k_nu_u with exact order."
    ),
    "bessel_jy_nu": (
        "Two correlated outputs; the C uncertainty ABI has one scalar output. "
        "Use bessel_j_nu_u and bessel_y_nu_u with exact order."
    ),
}

BAD_REASONS = ("not written yet", "todo", "later")
MIN_REASON = 20

PUB_U = re.compile(r"^pub fn (\w+)_u\b", re.MULTILINE)


def rust_u_names(src: Path) -> set[str]:
    """Names `<name>` of public `<name>_u` functions in the Rust sources."""
    names: set[str] = set()
    for path in sorted(src.glob("*.rs")):
        names.update(PUB_U.findall(path.read_text(encoding="utf-8")))
    return names


def bad_exceptions(exceptions: dict[str, str]) -> list[str]:
    """Names whose exception reason is empty, too short or an excuse."""
    return [
        name
        for name, reason in exceptions.items()
        if len(reason.strip()) < MIN_REASON or any(b in reason.lower() for b in BAD_REASONS)
    ]


def missing(names: set[str], plain: str, header: str, exceptions: dict[str, str]) -> list[str]:
    """Names with a plain C call and neither a `_u` nor a `_propagate` C call."""
    out = []
    for name in sorted(names):
        if f"int32_t rm_special_{name}(" not in plain or name in exceptions:
            continue
        if f"rm_special_{name}_u(" not in header and f"rm_special_{name}_propagate(" not in header:
            out.append(name)
    return out


def check(names: set[str], plain: str, header: str, exceptions: dict[str, str]) -> list[str]:
    """All problems, one text each."""
    problems = [f"exception without a technical reason: {n}" for n in bad_exceptions(exceptions)]
    absent = missing(names, plain, header, exceptions)
    problems += [f"no _u or _propagate C call: {n}" for n in absent]
    return problems


def self_test() -> int:
    """Check that a removed call fails and names the function, and a bad reason fails."""
    names = {"alpha", "beta"}
    plain = "int32_t rm_special_alpha(double x);\nint32_t rm_special_beta(double x);\n"
    header = "int32_t rm_special_alpha_u(rm_measured x);\nint32_t rm_special_beta_propagate(a);\n"
    ok = check(names, plain, header, {})
    cut = check(names, plain, header.replace("rm_special_beta_propagate(", "x("), {})
    weak = check(names, plain, header, {"gamma": "not written yet"})
    skipped = check({"alpha"}, plain, "", {"alpha": "the output has no real value for any input"})
    if ok or cut != ["no _u or _propagate C call: beta"] or len(weak) != 1 or skipped:
        print(f"self-test failed: {ok} {cut} {weak} {skipped}")
        return 1
    return 0


def main() -> int:
    """Run the check on the repository."""
    if "--self-test" in sys.argv:
        return self_test()
    problems = check(
        rust_u_names(ROOT / "src"),
        (ROOT / PLAIN).read_text(encoding="utf-8"),
        (ROOT / UNCERTAIN).read_text(encoding="utf-8"),
        EXCEPTIONS,
    )
    for problem in problems:
        print(problem)
    return 1 if problems else 0


if __name__ == "__main__":
    raise SystemExit(main())
