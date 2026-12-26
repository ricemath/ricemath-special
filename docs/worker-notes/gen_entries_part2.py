"""One-time helper of SPECIAL-BIBLIOGRAPHY-2: append the register entries of 14 modules.

Run once from the repository root: python3 -I docs/worker-notes/gen_entries_part2.py
It appends to docs/bibliography/works.toml and functions.toml and rewrites the lines of these
functions in docs/missing-citations.txt. The method pages in docs/methods are written by hand.
"""

import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
BIB = ROOT / "docs" / "bibliography"

H3 = [
    ("abramowitz1964", "missing", "none", "formula"),
    ("dlmf", "missing", "none", "formula"),
    ("scipy-special", "missing", "none", "see-also"),
]
H1 = [
    ("handbooks-unnamed", "missing", "none", "formula"),
    ("scipy-special", "missing", "none", "see-also"),
]
H0 = [("handbooks-unnamed", "missing", "none", "formula")]

REASON_HANDBOOK = (
    "no source was read for this method (read: none or no locator); "
    "only the handbook family is named"
)
REASON_DERIVED = (
    "no source was read for this method (read: none or no locator); "
    "the method is derived from the definition and was not checked against a text"
)


def via(work: str, locator: str, role: str = "formula"):
    """A read-through-another-work ref."""
    return ("dlmf", locator, "via", role, work)


# module -> list of (function, kind, refs, reason)
MODULES = {
    "erf_inv": [
        (f, "algorithm", H3, REASON_HANDBOOK)
        for f in (
            "erf_inv",
            "erfc_inv",
            "normal_quantile",
            "normal_quantile_upper",
            "ln_normal_quantile",
        )
    ],
    "erfcx": [
        (f, "algorithm", H3, REASON_HANDBOOK)
        for f in ("erfcx", "dawson", "erfi", "ln_erfc", "normal_cdf", "ln_normal_cdf")
    ],
    "expint_ei": [
        (
            f,
            "algorithm",
            [via("task-text-expint-ei", "6.2.3 to 6.2.8")],
            "",
        )
        for f in (
            "expint_ein",
            "expint_ei",
            "expint_ei_scaled",
            "log_integral",
            "log_integral_offset",
        )
    ],
    "faddeeva": [
        (f, "algorithm", H0, REASON_DERIVED)
        for f in (
            "faddeeva_w",
            "erf_complex",
            "erfc_complex",
            "erfi_complex",
            "voigt_profile",
            "voigt_profile_dx",
            "voigt_profile_dsigma",
            "voigt_profile_dgamma",
        )
    ],
    "fresnel": [
        (f, "algorithm", [via("task-text-fresnel", "7.2.7-7.2.11")], "")
        for f in ("fresnel_c", "fresnel_s", "fresnel", "fresnel_f", "fresnel_g")
    ],
    "gamma": [
        (f, "algorithm", H3, REASON_HANDBOOK)
        for f in ("gamma", "ln_gamma", "gamma_sign")
    ],
    "gamma_inv": [
        (f, "algorithm", H3, REASON_HANDBOOK) for f in ("gamma_p_inv", "gamma_q_inv")
    ],
    "gamma_ratio": [
        (f, "algorithm", H3, REASON_HANDBOOK)
        for f in ("gamma_ratio", "pochhammer", "binomial", "ln_binomial", "ln_pochhammer")
    ],
    "hyp1f1": [
        (
            f,
            "algorithm",
            [via("task-text-hyp1f1", "13.2.2, 13.2.39")],
            "",
        )
        for f in ("hyp1f1", "hyp1f1_regularized", "ln_hyp1f1")
    ]
    + [
        (
            "hyperu",
            "algorithm",
            [via("task-text-hyperu", "13.2.6, 13.2.7, 13.2.40, 13.2.42")],
            "",
        )
    ],
    "hyp2f1": [
        (
            f,
            "algorithm",
            [
                via("task-text-hyp2f1", "15.2.1, 15.2.2"),
                ("dlmf", "missing", "none", "algorithm"),
            ],
            "",
        )
        for f in ("hyp2f1", "hyp2f1_regularized")
    ],
    "incomplete_beta": [
        (f, "algorithm", H3, REASON_HANDBOOK)
        for f in (
            "beta_inc",
            "beta_inc_c",
            "student_t_cdf",
            "f_cdf",
            "f_sf",
            "binomial_cdf",
        )
    ],
    "incomplete_gamma": [
        ("expint_en", "algorithm", H1, REASON_HANDBOOK),
        ("expint_e1", "algorithm", H1, REASON_HANDBOOK),
        ("gamma_p", "algorithm", H3, REASON_HANDBOOK),
        ("gamma_q", "algorithm", H3, REASON_HANDBOOK),
    ],
    "lambert_w": [
        (f, "algorithm", H0, REASON_DERIVED)
        for f in (
            "lambert_w0",
            "lambert_wm1",
            "lambert_w0_branch",
            "lambert_wm1_branch",
            "lambert_w0_prime",
            "lambert_wm1_prime",
            "lambert_w0_prime_branch",
            "lambert_wm1_prime_branch",
            "wright_omega",
            "wright_omega_prime",
        )
    ],
    "polygamma": [
        (f, "algorithm", H3, REASON_HANDBOOK)
        for f in (
            "digamma",
            "trigamma",
            "polygamma",
            "hurwitz_zeta",
            "zeta",
            "zetac",
            "dilog",
            "dirichlet_eta",
        )
    ],
}

NEW_WORKS = {
    "task-text-expint-ei": (
        "Task text that asked for the exponential integral Ei, Ein and li; it quotes "
        "the definitions DLMF 6.2.3 to 6.2.8 (the DLMF page was not opened)"
    ),
    "task-text-fresnel": (
        "Task text that asked for the Fresnel integrals; it quotes DLMF equations "
        "7.2.7 to 7.2.11 (the series are derived, not read)"
    ),
    "task-text-hyp1f1": (
        "Task text that asked for Kummer's function M(a, b, x); it quotes DLMF 13.2.2 "
        "and 13.2.39 (the DLMF page was not opened in the row)"
    ),
    "task-text-hyperu": (
        "Task text that asked for Tricomi's function U(a, b, x); it quotes DLMF 13.2.6, "
        "13.2.7, 13.2.40 and 13.2.42 (confirmed on 2960 generator points; page not read)"
    ),
    "task-text-hyp2f1": (
        "Task text that asked for the Gauss hypergeometric function; it quotes the "
        "definitions DLMF 15.2.1 and 15.2.2 (the DLMF page was not opened)"
    ),
}

NOTES = {
    "hyp1f1": "the module comment says DLMF 13.2 was read on 2026-12-24; the spec says read: via the task text; the register keeps via",
    "hyp1f1_regularized": "the module comment says DLMF 13.2 was read on 2026-12-24; the spec says read: via the task text; the register keeps via",
    "ln_hyp1f1": "the module comment says DLMF 13.2 was read on 2026-12-24; the spec says read: via the task text; the register keeps via",
    "hyperu": "the doc comment says DLMF 13.2 was read on 2026-12-24; the spec says read: via the task text; the register keeps via",
    "hyp2f1": "DLMF 15.8 (Pfaff and the 1-x form) was confirmed with the generator and not read; the spec gives it read: via with locator missing, the register gives read: none because a via ref needs a locator",
    "hyp2f1_regularized": "DLMF 15.8 was confirmed with the generator and not read; see hyp2f1",
}

SUFFIXES = ("_propagate", "_u", "_f32")


def public(module: str) -> list[str]:
    """The top-level pub fn names of a module."""
    text = (ROOT / "src" / f"{module}.rs").read_text(encoding="utf-8")
    return re.findall(r"^pub fn (\w+)", text, re.MULTILINE)


def ref_line(r) -> str:
    """One ref as a TOML inline table."""
    if len(r) == 5:
        work, loc, read, role, via_key = r
        return (
            f'  {{ work = "{work}", locator = "{loc}", read = "{read}", '
            f'via = "{via_key}", role = "{role}" }},'
        )
    work, loc, read, role = r
    return f'  {{ work = "{work}", locator = "{loc}", read = "{read}", role = "{role}" }},'


def complete(refs) -> bool:
    """True when a ref is read (direct or via) with a locator."""
    return any(r[2] in ("direct", "via") and r[1] != "missing" for r in refs)


def main() -> None:
    """Write the register."""
    works = ""
    for key, title in NEW_WORKS.items():
        works += (
            f'\n[{key}]\nkind = "report"\nauthors = ["Project owner"]\n'
            f'title = "{title}"\nyear = 2026\nchecked = "no"\n'
        )
    funcs = ""
    reasons = {}
    done = set()
    for module, items in MODULES.items():
        base_info = {}
        for name, kind, refs, reason in items:
            base_info[name] = (refs, reason)
            funcs += f'\n["{name}"]\nkind = "{kind}"\nmethod = "docs/methods/{module}.md#{name}"\n'
            if name in NOTES:
                funcs += f'note = "{NOTES[name]}"\n'
            funcs += "refs = [\n" + "\n".join(ref_line(r) for r in refs) + "\n]\n"
            if complete(refs):
                done.add(name)
            else:
                reasons[name] = reason
        for name in public(module):
            if name in base_info:
                continue
            base = name
            for suf in SUFFIXES:
                if name.endswith(suf):
                    base = name[: -len(suf)]
                    break
            if base not in base_info:
                raise SystemExit(f"{module}: no base entry for {name}")
            funcs += (
                f'\n["{name}"]\nkind = "same-as"\nof = "{base}"\n'
                'note = "uncertainty or f32 form: the plain function with a propagated '
                'standard deviation or rounded to f32"\n'
            )
            if complete(base_info[base][0]):
                done.add(name)
            else:
                reasons[name] = base_info[base][1]
    with (BIB / "works.toml").open("a", encoding="utf-8") as fh:
        fh.write(works)
    with (BIB / "functions.toml").open("a", encoding="utf-8") as fh:
        fh.write(funcs)
    gaps = ROOT / "docs" / "missing-citations.txt"
    out = []
    for line in gaps.read_text(encoding="utf-8").splitlines():
        name = line.split("\t", 1)[0]
        if name in done:
            continue
        if name in reasons and not line.startswith("#"):
            line = f"{name}\t{reasons[name]}"
        out.append(line)
    gaps.write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"entries written; {len(done)} complete, {len(reasons)} in the gap list")


main()
