#!/usr/bin/env python3
"""Add the airy, bessel and stable-helper wrappers to fortran/src/ricemath_special.f90.

Run once from the repository root. The script refuses to run twice: it stops
when the module has the marker comment. Standard library only.
"""
import sys

PATH = "fortran/src/ricemath_special.f90"
MARK = "! airy, bessel and stable helpers"

SINGLE = [
    "airy_ai", "airy_aip", "airy_bi", "airy_bip", "airy_aie", "airy_aipe", "airy_bie", "airy_bipe",
    "bessel_j0", "bessel_j1", "bessel_y0", "bessel_y1", "bessel_i0", "bessel_i1", "bessel_i0e",
    "bessel_i1e", "bessel_k0", "bessel_k1", "bessel_k0e", "bessel_k1e",
    "cosm1", "expit", "exprel", "log1mexp", "log1pexp", "log1pmx", "log_expit",
]
SPEC = {n: (["x"], None) for n in SINGLE}
SPEC["logit"] = (["p"], None)
SPEC["logaddexp"] = (["a", "b"], None)
SPEC["hypot3"] = (["x", "y", "z"], None)
for n in ("airy", "airy_scaled"):
    SPEC[n] = (["x"], "out4")
for k in ("j", "y", "i", "ie", "k", "ke"):
    SPEC["bessel_%s_fill" % k] = (["x"], "fill")
for n in ("ai", "aip", "bi", "bip"):
    SPEC["airy_%s_zeros" % n] = ([], "fill")

KINDS = [("f64", "c_double", ""), ("f32", "c_float", "_f32")]


def main():
    s = open(PATH).read()
    if MARK in s:
        sys.exit("already generated")
    ifc, pub, wr = "", "", ""
    for n, (ins, arr) in SPEC.items():
        for tag, kt, suf in KINDS:
            decl = "".join("      real(%s), value :: %s\n" % (kt, i) for i in ins)
            decl += "      real(%s), intent(out) :: out%s\n" % (kt, "(*)" if arr else "")
            cargs = ins + ["out"]
            if arr == "fill":
                decl += "      integer(c_int64_t), value :: len\n"
                cargs.append("len")
            cargs.append("detail")
            ifc += (
                "    function c_%s%s(%s) bind(c, name='rm_special_%s%s') result(code)\n"
                "      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail\n"
                "%s      type(rm_error_detail), optional :: detail\n"
                "      integer(c_int32_t) :: code\n"
                "    end function c_%s%s\n"
            ) % (n, suf, ", ".join(cargs), n, suf, decl, n, suf)
            d = "".join("    real(%s), intent(in) :: %s\n" % (kt, i) for i in ins)
            if arr == "out4":
                d += "    real(%s), intent(out) :: result(4)\n" % kt
                call = ins + ["result"]
            elif arr == "fill":
                d += "    real(%s), intent(out) :: result(:)\n" % kt
                call = ins + ["result", "int(size(result), c_int64_t)"]
            else:
                d += "    real(%s), intent(out) :: result\n" % kt
                call = ins + ["result"]
            call = ", ".join(call)
            sig = ", ".join(ins + ["result", "status", "detail"])
            wr += (
                "\n  subroutine rm_%s_%s(%s)\n%s"
                "    integer, intent(out) :: status\n"
                "    type(rm_error_detail), optional, intent(inout) :: detail\n"
                "    integer(c_int32_t) :: code\n"
                "    result = 0\n"
                "    if (present(detail)) then\n"
                "      code = c_%s%s(%s, detail)\n"
                "    else\n"
                "      code = c_%s%s(%s)\n"
                "    end if\n"
                "    status = int(code)\n"
                "  end subroutine rm_%s_%s\n"
            ) % (n, tag, sig, d, n, suf, call, n, suf, call, n, tag)
        pub += (
            "  interface rm_%s\n    module procedure rm_%s_f64, rm_%s_f32\n  end interface rm_%s\n"
            "  public :: rm_%s, rm_%s_f64, rm_%s_f32\n"
        ) % ((n,) * 7)
    a = "  end interface\n\n  interface rm_gamma\n"
    assert a in s
    s = s.replace(a, ifc + "  end interface\n\n  " + MARK + "\n" + pub + "  interface rm_gamma\n", 1)
    s = s.replace("\nend module ricemath_special", wr + "\nend module ricemath_special")
    open(PATH, "w").write(s)
    print(len(SPEC), "functions")


main()
