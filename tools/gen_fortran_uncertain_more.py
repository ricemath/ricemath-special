"""Add the measured forms of 29 more functions to fortran/src/ricemath_special.f90.

Run from the repository root. Existing bindings are preserved and missing bindings
are appended, so repeated runs leave the module unchanged. Standard library only.
"""

from pathlib import Path

PATH = Path("fortran/src/ricemath_special.f90")
MARK = "! measured forms, part 2"

# name: (leading exact arguments as (kind, name), measured argument names)
SPEC = {
    "cos_integral": ([], ["x"]),
    "cosh_integral": ([], ["x"]),
    "expint_ei": ([], ["x"]),
    "expint_ei_scaled": ([], ["x"]),
    "expint_ein": ([], ["x"]),
    "fermi_dirac": ([], ["s", "x"]),
    "bose_einstein": ([], ["s", "x"]),
    "binomial": ([], ["n", "k"]),
    "binomial_cdf": ([("kn", "k"), ("kn", "n")], ["p"]),
    "dilog": ([], ["x"]),
    "dirichlet_eta": ([], ["s"]),
    "erfc_inv": ([], ["q"]),
    "expint_en": ([("int", "n")], ["x"]),
    "f_cdf": ([], ["d1", "d2", "x"]),
    "f_sf": ([], ["d1", "d2", "x"]),
    "hurwitz_zeta": ([], ["s", "q"]),
    "ln_binomial": ([], ["n", "k"]),
    "ln_erfc": ([], ["x"]),
    "ln_normal_cdf": ([], ["x"]),
    "ln_normal_quantile": ([], ["ln_p"]),
    "ln_pochhammer": ([], ["x", "n"]),
    "normal_cdf": ([], ["x"]),
    "normal_quantile": ([], ["p"]),
    "normal_quantile_upper": ([], ["q"]),
    "polygamma": ([("int", "n")], ["x"]),
    "struve_h0": ([], ["x"]),
    "struve_h1": ([], ["x"]),
    "struve_l0": ([], ["x"]),
    "struve_l1": ([], ["x"]),
    "student_t_cdf": ([], ["df", "t"]),
    "zetac": ([], ["s"]),
    "beta_inc_c": ([], ["a", "b", "x"]),
    "erfi": ([], ["x"]),
    "erf_inv": ([], ["p"]),
    "expint_e1": ([], ["x"]),
    "zeta": ([], ["s"]),
}

ABSTRACT = """
  abstract interface
    function c_prop_n_t(n, i, c, o, g, d) bind(c) result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      integer(c_int32_t), value :: n
      type(c_measured) :: i(*)
      type(c_ptr), value :: c
      type(c_measured_out) :: o
      real(c_double) :: g(*)
      type(rm_error_detail) :: d
      integer(c_int32_t) :: code
    end function c_prop_n_t
    function c_prop_kn_t(k, n, i, c, o, g, d) bind(c) result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      real(c_double), value :: k, n
      type(c_measured) :: i(*)
      type(c_ptr), value :: c
      type(c_measured_out) :: o
      real(c_double) :: g(*)
      type(rm_error_detail) :: d
      integer(c_int32_t) :: code
    end function c_prop_kn_t
  end interface
"""


def main() -> None:
    """Insert the generated measured forms into the module file."""
    s = PATH.read_text()
    initial = MARK not in s
    ifc, gen, subs = "", "", ""
    for n, (lead, meas) in SPEC.items():
        if f"    function c_p_{n}(" in s:
            continue
        lead_decl = "".join(
            f"      {'integer(c_int32_t)' if k == 'int' else 'real(c_double)'}, value :: {a}\n"
            for k, a in lead
        )
        lead_names = "".join(f"{a}, " for _, a in lead)
        ifc += (
            f"    function c_p_{n}({lead_names}i, c, o, g, d) "
            f"bind(c, name='rm_special_{n}_propagate') result(code)\n"
            "      import :: c_measured, c_ptr, c_measured_out, c_double, "
            "rm_error_detail, c_int32_t\n"
            f"{lead_decl}"
            "      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o\n"
            "      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code\n"
            f"    end function c_p_{n}\n"
        )
        gen += f"  interface rm_{n}; module procedure rm_{n}_u; end interface rm_{n}\n"
        dummies = [a for _, a in lead] + meas
        decl = ""
        for k, a in lead:
            kind_text = "integer(c_int32_t)" if k == "int" else "real(c_double)"
            decl += f"    {kind_text}, intent(in) :: {a}\n"
        decl += f"    type(measured), intent(in) :: {', '.join(meas)}\n"
        names = ", ".join(f"'{m}'" for m in meas)
        pre = ""
        if lead and lead[0][0] == "int":
            pre = (
                f"    result%n_inputs = {len(meas)}\n"
                f"    if ({lead[0][1]} < 0) then\n"
                "      status = rm_invalid_input + 256 * 1\n      return\n    end if\n"
            )
        if not lead:
            extra = f"f=c_p_{n}"
        elif lead[0][0] == "int":
            extra = f"fn=c_p_{n}, n_lead={lead[0][1]}"
        else:
            extra = f"fkn=c_p_{n}, k_lead=k, n2_lead=n"
        subs += (
            f"\n  subroutine rm_{n}_u({', '.join(dummies)}, result, status, correlation, detail)\n"
            f"{decl}"
            "    type(measured_result), intent(out) :: result\n"
            "    integer, intent(out) :: status\n"
            "    real(c_double), intent(in), optional :: correlation(:, :)\n"
            "    type(rm_error_detail), optional, intent(inout) :: detail\n"
            f"{pre}"
            f"    call run_u(names=[character(len=8) :: {names}], "
            f"inp=[{', '.join(meas)}], res=result, &\n"
            f"               status=status, correlation=correlation, detail=detail, {extra})\n"
            f"  end subroutine rm_{n}_u\n"
        )
    # 1. abstract interfaces after the first one
    a = "    end function c_prop_t\n  end interface\n"
    assert a in s
    if initial:
        s = s.replace(a, a + ABSTRACT, 1)
    # 2. C interfaces
    a = "    function c_note_text(note)"
    assert a in s
    s = s.replace(a, ifc + a, 1)
    # 3. generics
    a = (
        "  interface rm_beta_inc_inv; module procedure rm_beta_inc_inv_u; "
        "end interface rm_beta_inc_inv\n"
    )
    assert a in s
    s = s.replace(a, a + ("  " + MARK + "\n" if initial else "") + gen, 1)
    # 4. run_u
    old = (
        "  subroutine run_u(f, names, inp, res, status, correlation, detail)\n"
        "    procedure(c_prop_t) :: f\n"
    )
    new = (
        "  subroutine run_u(f, names, inp, res, status, correlation, detail, "
        "fn, fkn, n_lead, k_lead, n2_lead)\n"
        "    procedure(c_prop_t), optional :: f\n"
        "    procedure(c_prop_n_t), optional :: fn\n"
        "    procedure(c_prop_kn_t), optional :: fkn\n"
        "    integer(c_int32_t), intent(in), optional :: n_lead\n"
        "    real(c_double), intent(in), optional :: k_lead, n2_lead\n"
    )
    if initial:
        assert old in s
        s = s.replace(old, new, 1)
    old = "    status = int(f(cin, cptr, cout, grad, det))\n"
    new = (
        "    if (present(fn)) then\n"
        "      status = int(fn(n_lead, cin, cptr, cout, grad, det))\n"
        "    else if (present(fkn)) then\n"
        "      status = int(fkn(k_lead, n2_lead, cin, cptr, cout, grad, det))\n"
        "    else\n"
        "      status = int(f(cin, cptr, cout, grad, det))\n"
        "    end if\n"
    )
    if initial:
        assert old in s
        s = s.replace(old, new, 1)
    s = s.replace(
        "\nend module ricemath_special", subs + "\nend module ricemath_special"
    )
    PATH.write_text(s)
    print(len(SPEC), "functions")


main()
