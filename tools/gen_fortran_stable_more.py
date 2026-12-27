"""Add the rest of the stable helpers, the sinc and spherical Bessel functions to Fortran.

The target is fortran/src/ricemath_special.f90.

Run once from the repository root. The script refuses to run twice: it stops when the module has
the marker comment. Standard library only.
"""

import sys
from pathlib import Path

PATH = Path("fortran/src/ricemath_special.f90")
MARK = "! stable helpers, part 2"

# kind: one value ("x"), two values ("xy"), integer order and value ("nx"), array ("arr"),
# weighted array ("warr").
SPEC = {
    "sinc": "x",
    "sinc_pi": "x",
    "sqrt1pm1": "x",
    "entr": "x",
    "logsubexp": "ab",
    "xlogy": "xy",
    "xlog1py": "xy",
    "rel_entr": "xy",
    "powm1": "xy",
    "spherical_bessel_j": "nx",
    "spherical_bessel_y": "nx",
    "logsumexp": "arr",
    "logsumexp_weighted": "warr",
}
KINDS = [("f64", "c_double", ""), ("f32", "c_float", "_f32")]


def args_of(kind: str) -> list[tuple[str, str]]:
    """Return (name, role) for the C arguments before out."""
    table = {
        "x": [("x", "real")],
        "ab": [("a", "real"), ("b", "real")],
        "xy": [("x", "real"), ("y", "real")],
        "nx": [("n", "int"), ("x", "real")],
        "arr": [("x", "arr")],
        "warr": [("x", "arr"), ("w", "arr")],
    }
    return table[kind]


def c_decl(ins: list[tuple[str, str]], kt: str) -> tuple[str, list[str]]:
    """Return the C interface declarations and argument names of the inputs."""
    decl, cargs = "", []
    for a, role in ins:
        if role == "real":
            decl += f"      real({kt}), value :: {a}\n"
        elif role == "int":
            decl += f"      integer(c_int32_t), value :: {a}\n"
        else:
            decl += f"      real({kt}), intent(in) :: {a}(*)\n"
        cargs.append(a)
    return decl, cargs


def wrap_decl(ins: list[tuple[str, str]], kt: str) -> tuple[str, str, list[str], list[str]]:
    """Return the wrapper declarations, checks, call list and signature of the inputs."""
    d, pre, call_list, sig = "", "", [], []
    for a, role in ins:
        if role == "real":
            d += f"    real({kt}), intent(in) :: {a}\n"
        elif role == "int":
            d += f"    integer(c_int32_t), intent(in) :: {a}\n"
            pre += (
                f"    if ({a} < 0) then\n"
                "      status = rm_invalid_input + 256 * 1\n"
                "      return\n    end if\n"
            )
        else:
            d += f"    real({kt}), intent(in) :: {a}(:)\n"
        call_list.append(a)
        sig.append(a)
    return d, pre, call_list, sig


def main() -> None:
    """Insert the generated Fortran bindings into the module file."""
    s = PATH.read_text()
    if MARK in s:
        sys.exit("already generated")
    ifc, pub, wr = "", "", ""
    for n, kind in SPEC.items():
        ins = args_of(kind)
        for tag, kt, suf in KINDS:
            decl, cargs = c_decl(ins, kt)
            if kind in ("arr", "warr"):
                decl += "      integer(c_int64_t), value :: len\n"
                cargs.append("len")
            # the C order is: inputs, len, out, sign, detail
            outs = ["out"] + (["sign"] if kind == "warr" else [])
            for o in outs:
                decl += f"      real({kt}), intent(out) :: {o}\n"
            cargs = [*cargs, *outs, "detail"]
            ifc += (
                f"    function c_{n}{suf}({', '.join(cargs)}) "
                f"bind(c, name='rm_special_{n}{suf}') result(code)\n"
                "      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail\n"
                f"{decl}      type(rm_error_detail), optional :: detail\n"
                "      integer(c_int32_t) :: code\n"
                f"    end function c_{n}{suf}\n"
            )
            d, pre, call_list, sig = wrap_decl(ins, kt)
            if kind in ("arr", "warr"):
                call_list.append("int(size(x), c_int64_t)")
            if kind == "warr":
                pre += (
                    "    if (size(w) /= size(x)) then\n"
                    "      status = rm_invalid_input + 256 * 2\n"
                    "      return\n    end if\n"
                )
            for o in outs:
                d += f"    real({kt}), intent(out) :: {'result' if o == 'out' else o}\n"
                call_list.append("result" if o == "out" else o)
                sig.append("result" if o == "out" else o)
            call = ", ".join(call_list)
            zero = "    result = 0\n" + ("    sign = 0\n" if kind == "warr" else "")
            wr += (
                f"\n  subroutine rm_{n}_{tag}({', '.join([*sig, 'status', 'detail'])})\n{d}"
                "    integer, intent(out) :: status\n"
                "    type(rm_error_detail), optional, intent(inout) :: detail\n"
                "    integer(c_int32_t) :: code\n"
                f"{zero}{pre}"
                "    if (present(detail)) then\n"
                f"      code = c_{n}{suf}({call}, detail)\n"
                "    else\n"
                f"      code = c_{n}{suf}({call})\n"
                "    end if\n"
                "    status = int(code)\n"
                f"  end subroutine rm_{n}_{tag}\n"
            )
        pub += (
            f"  interface rm_{n}\n    module procedure rm_{n}_f64, rm_{n}_f32\n"
            f"  end interface rm_{n}\n"
            f"  public :: rm_{n}, rm_{n}_f64, rm_{n}_f32\n"
        )
    a = "  end interface\n\n  ! airy, bessel and stable helpers\n"
    assert a in s
    s = s.replace(a, ifc + a, 1)
    b = "  interface rm_gamma\n"
    s = s.replace(b, "  " + MARK + "\n" + pub + b, 1)
    s = s.replace("\nend module ricemath_special", wr + "\nend module ricemath_special")
    PATH.write_text(s)
    print(len(SPEC), "functions")


main()
