"""Add the rest of the stable helpers, the sinc and spherical Bessel functions to Fortran.

The target is fortran/src/ricemath_special.f90.

Run from the repository root. Existing bindings are preserved; missing special-family
bindings are appended. Standard library only.
"""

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


def wrap_decl(
    ins: list[tuple[str, str]], kt: str
) -> tuple[str, str, list[str], list[str]]:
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
        generate_special_gaps(s)
        return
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
    generate_special_gaps(PATH.read_text())
    print(len(SPEC), "functions")


# Additional C ABI shapes: signed integer orders, complex pairs and character metadata.
GAPS = {
    **{
        n: ([("n", "int"), ("x", "real")], 1)
        for n in (
            "bessel_in",
            "bessel_ine",
            "bessel_jn",
            "bessel_kn",
            "bessel_kne",
            "bessel_yn",
        )
    },
    **{
        n: ([("x", "real")], 1)
        for n in (
            "cos_integral",
            "cos_integral_cin",
            "cosh_integral",
            "expint_ei",
            "expint_ei_scaled",
            "expint_ein",
        )
    },
    **{
        n: ([("s", "real"), ("x", "real")], 1) for n in ("fermi_dirac", "bose_einstein")
    },
    **{
        n: ([("re", "real"), ("im", "real")], 2)
        for n in ("erf_complex", "erfc_complex", "erfi_complex", "faddeeva_w")
    },
    **{
        n: ([("x", "real")], 1)
        for n in (
            "fermi_dirac_minus_half",
            "fermi_dirac_half",
            "fermi_dirac_three_halves",
            "fresnel_c",
            "fresnel_s",
            "fresnel_f",
            "fresnel_g",
            "hardy_z",
            "lambert_w0",
            "lambert_wm1",
            "lambert_w0_prime",
            "lambert_wm1_prime",
        )
    },
    **{
        n: ([("p", "real")], 1)
        for n in (
            "lambert_w0_branch",
            "lambert_wm1_branch",
            "lambert_w0_prime_branch",
            "lambert_wm1_prime_branch",
        )
    },
    **{
        n: ([(a, "real") for a in ("a", "b", "x")], 1)
        for n in ("hyp1f1", "hyp1f1_regularized", "hyperu")
    },
    **{
        n: ([(a, "real") for a in ("a", "b", "c", "x")], 1)
        for n in ("hyp2f1", "hyp2f1_regularized")
    },
    "fresnel": ([("x", "real")], 2),
    "sin_cos_integral": ([("x", "real")], 2),
    "ln_hyp1f1": ([(a, "real") for a in ("a", "b", "x")], 1),
    "riemann_siegel_theta": ([("t", "real")], 1),
    "polylog": ([("s", "real"), ("x", "real")], 1),
    "zeta_complex": ([("re", "real"), ("im", "real")], 2),
    "zeta_zero": ([("n", "uint")], 1),
    "stieltjes_gamma": ([("k", "uint")], 1),
    **{
        n: ([("x", "real")], 1)
        for n in (
            "log_integral",
            "log_integral_offset",
            "sin_integral",
            "sin_integral_si",
            "sinh_integral",
            "trig_integral_f",
            "trig_integral_g",
            "wright_omega",
            "wright_omega_prime",
        )
    },
    **{
        n: ([(a, "real") for a in ("x", "sigma", "gamma")], 1)
        for n in (
            "voigt_profile",
            "voigt_profile_dx",
            "voigt_profile_dsigma",
            "voigt_profile_dgamma",
        )
    },
    "hurwitz_zeta_complex": ([(a, "real") for a in ("re", "im", "a")], 2),
    "gram_point": ([("n", "int")], 1),
    "dirichlet_l": ([("re", "real"), ("im", "real"), ("q", "uint"), ("n", "uint")], 2),
    "dirichlet_character_value": ([("q", "uint"), ("n", "uint"), ("m", "uint")], 2),
    "dirichlet_character_info": ([("q", "uint"), ("n", "uint")], 4),
}


PAIRS = ("fresnel", "sin_cos_integral")


def generate_special_gaps(s: str) -> None:
    """Append missing bindings; an unchanged second run writes identical bytes.

    Unsigned C inputs and outputs use c_int32_t storage with their full bit patterns.
    No arithmetic is performed on those representations in the wrappers.
    """
    ifc, pub, wr = "", "", ""
    for n, (ins, count) in GAPS.items():
        if f"  interface rm_{n}\n" in s:
            continue
        info = n == "dirichlet_character_info"
        variants = KINDS[:1] if info else KINDS
        for tag, kt, suf in variants:
            cdecl, wdecl, args = "", "", []
            for a, role in ins:
                typ = f"real({kt})" if role == "real" else "integer(c_int32_t)"
                cdecl += f"      {typ}, value :: {a}\n"
                wdecl += f"    {typ}, intent(in) :: {a}\n"
                args.append(a)
            out_type = "integer(c_int32_t)" if info else f"real({kt})"
            shape = f"({count})" if count > 1 else ""
            cdecl += f"      {out_type}, intent(out) :: out{shape}\n"
            wdecl += f"    {out_type}, intent(out) :: result{shape}\n"
            cargs = ", ".join(
                [*args, *(["out_a", "out_b"] if n in PAIRS else ["out"]), "detail"]
            )
            if n in PAIRS:
                cdecl = cdecl.replace(f"out{shape}", "out_a, out_b")
            ifc += (
                f"    function c_{n}{suf}({cargs}) &\n"
                f"        bind(c, name='rm_special_{n}{suf}') result(code)\n"
                "      import :: c_int32_t, c_double, c_float, rm_error_detail\n"
                f"{cdecl}      type(rm_error_detail), optional :: detail\n"
                "      integer(c_int32_t) :: code\n"
                f"    end function c_{n}{suf}\n"
            )
            call = ", ".join(
                [*args, *(["result(1)", "result(2)"] if n in PAIRS else ["result"])]
            )
            sig = ", ".join([*args, "result", "status", "detail"])
            wr += (
                f"\n  subroutine rm_{n}_{tag}({sig})\n{wdecl}"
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
        procs = ", ".join(f"rm_{n}_{tag}" for tag, _, _ in variants)
        pub += (
            f"  interface rm_{n}\n    module procedure {procs}\n"
            f"  end interface rm_{n}\n  public :: rm_{n}, {procs}\n"
        )
    anchor = "  end interface\n\n  ! airy, bessel and stable helpers\n"
    assert anchor in s
    s = s.replace(anchor, ifc + anchor, 1)
    s = s.replace("  interface rm_gamma\n", pub + "  interface rm_gamma\n", 1)
    s = s.replace("\nend module ricemath_special", wr + "\nend module ricemath_special")
    PATH.write_text(s)
    generate_registry()
    generate_summary_merge()


def generate_summary_merge() -> None:
    """Wrap the C join of two summaries; an unchanged second run writes identical bytes."""
    s = PATH.read_text()
    if "subroutine rm_summary_merge(" in s:
        return
    declaration = """    function c_summary_merge(into, other) &
        bind(c, name='rm_special_summary_merge') result(code)
      import :: c_int32_t, rm_summary
      type(rm_summary), intent(inout) :: into
      type(rm_summary), intent(in) :: other
      integer(c_int32_t) :: code
    end function c_summary_merge
"""
    wrapper = """
  !> Join the summary other into the summary into (the C library does the join).
  subroutine rm_summary_merge(into, other, call_status)
    type(rm_summary), intent(inout) :: into
    type(rm_summary), intent(in) :: other
    integer, intent(out) :: call_status
    call_status = int(c_summary_merge(into, other))
  end subroutine rm_summary_merge
"""
    anchor = "    function c_bulk_stats_merge("
    assert anchor in s
    s = s.replace(anchor, declaration + anchor, 1)
    s = s.replace(
        "  interface rm_gamma\n", "  public :: rm_summary_merge\n  interface rm_gamma\n", 1
    )
    s = s.replace(
        "\nend module ricemath_special", wrapper + "\nend module ricemath_special"
    )
    PATH.write_text(s)


def generate_registry() -> None:
    """Expose the C registry count and bounded name copy without changing its IDs."""
    s = PATH.read_text()
    if "function rm_function_count(" in s:
        return
    declarations = """
    function c_function_count() bind(c, name='rm_special_function_count') result(count)
      import :: c_int32_t
      integer(c_int32_t) :: count
    end function c_function_count
    function c_function_name(id, buffer, capacity) &
        bind(c, name='rm_special_function_name') result(code)
      import :: c_int32_t, c_char, c_size_t
      integer(c_int32_t), value :: id
      character(kind=c_char) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_int32_t) :: code
    end function c_function_name
"""
    wrappers = """
  function rm_function_count() result(count)
    integer(c_int32_t) :: count
    count = c_function_count()
  end function rm_function_count

  subroutine rm_function_name(id, name, status)
    integer(c_int32_t), intent(in) :: id
    character(len=*), intent(out) :: name
    integer, intent(out) :: status
    character(kind=c_char) :: buffer(len(name) + 1)
    buffer = c_null_char
    name = ''
    status = int(c_function_name(id, buffer, size(buffer, kind=c_size_t)))
    if (status == 0) name = chars_to_string(buffer)
  end subroutine rm_function_name
"""
    anchor = "  end interface\n\n  ! airy, bessel and stable helpers\n"
    s = s.replace(anchor, declarations + anchor, 1)
    s = s.replace(
        "  interface rm_gamma\n",
        "  public :: rm_function_count, rm_function_name\n  interface rm_gamma\n",
        1,
    )
    s = s.replace(
        "\nend module ricemath_special", wrappers + "\nend module ricemath_special"
    )
    PATH.write_text(s)


main()
