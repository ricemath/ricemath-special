"""Add the airy, bessel and stable-helper wrappers to fortran/src/ricemath_special.f90.

Run once from the repository root. The script refuses to run twice: it stops
when the module has the marker comment. Standard library only.
"""

import sys
from pathlib import Path

PATH = Path("fortran/src/ricemath_special.f90")
MARK = "! airy, bessel and stable helpers"

SINGLE = [
    "airy_ai", "airy_aip", "airy_bi", "airy_bip", "airy_aie", "airy_aipe", "airy_bie", "airy_bipe",
    "bessel_j0", "bessel_j1", "bessel_y0", "bessel_y1", "bessel_i0", "bessel_i1", "bessel_i0e",
    "bessel_i1e", "bessel_k0", "bessel_k1", "bessel_k0e", "bessel_k1e",
    "cosm1", "expit", "exprel", "log1mexp", "log1pexp", "log1pmx", "log_expit",
]
SPEC: dict[str, tuple[list[str], str | None]] = {n: (["x"], None) for n in SINGLE}
SPEC["logit"] = (["p"], None)
SPEC["logaddexp"] = (["a", "b"], None)
SPEC["hypot3"] = (["x", "y", "z"], None)
for n in ("airy", "airy_scaled"):
    SPEC[n] = (["x"], "out4")
for k in ("j", "y", "i", "ie", "k", "ke"):
    SPEC[f"bessel_{k}_fill"] = (["x"], "fill")
for n in ("ai", "aip", "bi", "bip"):
    SPEC[f"airy_{n}_zeros"] = ([], "fill")

KINDS = [("f64", "c_double", ""), ("f32", "c_float", "_f32")]


def main() -> None:
    """Insert the generated Fortran bindings into the module file."""
    s = PATH.read_text()
    if MARK in s:
        sys.exit("already generated")
    ifc, pub, wr = "", "", ""
    for n, (ins, arr) in SPEC.items():
        for tag, kt, suf in KINDS:
            decl = "".join(f"      real({kt}), value :: {i}\n" for i in ins)
            decl += f"      real({kt}), intent(out) :: out{'(*)' if arr else ''}\n"
            cargs = [*ins, "out"]
            if arr == "fill":
                decl += "      integer(c_int64_t), value :: len\n"
                cargs.append("len")
            cargs.append("detail")
            joined = ", ".join(cargs)
            ifc += (
                f"    function c_{n}{suf}({joined}) "
                f"bind(c, name='rm_special_{n}{suf}') result(code)\n"
                "      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail\n"
                f"{decl}      type(rm_error_detail), optional :: detail\n"
                "      integer(c_int32_t) :: code\n"
                f"    end function c_{n}{suf}\n"
            )
            d = "".join(f"    real({kt}), intent(in) :: {i}\n" for i in ins)
            if arr == "out4":
                d += f"    real({kt}), intent(out) :: result(4)\n"
                call_list = [*ins, "result"]
            elif arr == "fill":
                d += f"    real({kt}), intent(out) :: result(:)\n"
                call_list = [*ins, "result", "int(size(result), c_int64_t)"]
            else:
                d += f"    real({kt}), intent(out) :: result\n"
                call_list = [*ins, "result"]
            call = ", ".join(call_list)
            sig = ", ".join([*ins, "result", "status", "detail"])
            wr += (
                f"\n  subroutine rm_{n}_{tag}({sig})\n{d}"
                "    integer, intent(out) :: status\n"
                "    type(rm_error_detail), optional, intent(inout) :: detail\n"
                "    integer(c_int32_t) :: code\n"
                "    result = 0\n"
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
    a = "  end interface\n\n  interface rm_gamma\n"
    assert a in s
    new = ifc + "  end interface\n\n  " + MARK + "\n" + pub + "  interface rm_gamma\n"
    s = s.replace(a, new, 1)
    s = s.replace("\nend module ricemath_special", wr + "\nend module ricemath_special")
    PATH.write_text(s)
    print(len(SPEC), "functions")


main()
