"""Generate the C99 interface from capi/src/lib.rs using only the standard library."""

import argparse
import re
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
HEADER = Path("capi/include/ricemath_special.h")
TYPES = {"i32": "int32_t", "u32": "uint32_t", "u64": "uint64_t", "f64": "double"}
FIXED = {
    "rm_special_error_kind(code: i32) -> i32": "int32_t rm_special_error_kind(int32_t code);",
    "rm_special_error_kind_name(code: i32) -> *const c_char": (
        "const char *rm_special_error_kind_name(int32_t code);"
    ),
    "rm_special_version() -> *const c_char": "const char *rm_special_version(void);",
    "$lse(x: *const $t, len: u64, out: *mut $t, detail: *mut RmSpecialErrorDetail) -> i32": (
        "/* stable helpers: x points to len values; a null x needs len 0 */\n"
        "int32_t rm_special_logsumexp(const double *x, uint64_t len, double *out, "
        "rm_special_error_detail *detail);\n"
        "int32_t rm_special_logsumexp_f32(const float *x, uint64_t len, float *out, "
        "rm_special_error_detail *detail);"
    ),
    (
        "$lsew(x: *const $t, w: *const $t, len: u64, out: *mut $t, sign: *mut $t, "
        "detail: *mut RmSpecialErrorDetail) -> i32"
    ): (
        "/* out gets ln|sum(w e^x)|; sign gets the sign of the sum (may be null) */\n"
        "int32_t rm_special_logsumexp_weighted(const double *x, const double *w, uint64_t len, "
        "double *out, double *sign, rm_special_error_detail *detail);\n"
        "int32_t rm_special_logsumexp_weighted_f32(const float *x, const float *w, uint64_t len, "
        "float *out, float *sign, rm_special_error_detail *detail);"
    ),
    ("$name(re: $ty, im: $ty, q: u32, n: u32, out: *mut $ty, "
     "detail: *mut RmSpecialErrorDetail) -> i32"): "\n".join(
        "/* Dirichlet L-function; the character has the Conrey label q, n; "
        "out points to two values: the real and the imaginary part */\n"
        f"int32_t rm_special_dirichlet_l{sfx}({k} re, {k} im, uint32_t q, uint32_t n, {k} *out, "
        "rm_special_error_detail *detail);" for sfx, k in (("", "double"), ("_f32", "float"))),
    ("$name(q: u32, n: u32, m: u32, out: *mut $ty, "
     "detail: *mut RmSpecialErrorDetail) -> i32"): "\n".join(
        "/* the value chi(m) of the character with the Conrey label q, n; "
        "out points to two values: the real and the imaginary part */\n"
        f"int32_t rm_special_dirichlet_character_value{sfx}(uint32_t q, uint32_t n, uint32_t m, "
        f"{k} *out, rm_special_error_detail *detail);"
        for sfx, k in (("", "double"), ("_f32", "float"))),
    ("rm_special_dirichlet_character_info(q: u32, n: u32, props: *mut u32, "
     "detail: *mut RmSpecialErrorDetail) -> i32"): (
        "/* props points to four values: 1 if principal, 1 if even, the order, the conductor */\n"
        "int32_t rm_special_dirichlet_character_info(uint32_t q, uint32_t n, uint32_t *props, "
        "rm_special_error_detail *detail);"),
}
GROUPS = {
    "gamma": "gamma",
    "digamma": "polygamma",
    "beta": "beta",
    "gamma_ratio": "gamma ratio",
    "erf": "error function",
    "erfcx": "erfcx and Dawson",
    "erf_inv": "inverse error function",
    "gamma_p": "incomplete gamma",
    "gamma_p_inv": "inverse incomplete gamma",
    "beta_inc": "incomplete beta",
    "beta_inc_inv": "inverse incomplete beta",
    "chi2_cdf": "distribution functions",
    "fresnel_c": "Fresnel integrals",
    "sin_integral": "sine and cosine integrals",
    "expint_ein": "exponential integral Ei and logarithmic integral",
    "bessel_j_nu": "Bessel functions of real order; nu and x are dimensionless",
    "bessel_j_zero": "zeros of J_n, Y_n and J_n' (n <= 100, 1 <= k <= 1000, else not supported)",
}
PAIRS = {
<<<<<<< HEAD
    "fresnel": "S, C",
    "sin_cos_integral": "Si, Ci",
    "bessel_jy_nu": "J_nu, Y_nu",
    "bessel_ik_nu": "I_nu, K_nu",
}
KINDS = "_order|_int|_fill|_pair_nu|_zero_nk|_zeros_n|_zeros|_quad|_pair|_cpair_a|_cpair|_idx"
=======
    "fresnel": "S, C", "sin_cos_integral": "Si, Ci",
    "bessel_jy_nu": "J, Y", "bessel_ik_nu": "I, K",
}
>>>>>>> 63b2ba3e3133c8a6215fe4d6cf31f9f83326955f
ORDER_TYPES = {"_order": "uint32_t", "_int": "int32_t"}
REAL_BESSEL = ["j_nu", "y_nu", "i_nu", "k_nu", "i_nu_scaled", "k_nu_scaled", "jy_nu", "ik_nu"]

BESSEL = [
    *("j0", "j1", "y0", "y1", "i0", "i1", "i0e", "i1e", "k0", "k1", "k0e", "k1e"),
    *("jn", "yn", "in", "ine", "kn", "kne"),
]
AIRY = [
    *("ai", "aip", "bi", "bip", "aie", "aipe", "bie", "bipe"),
    *("ai_zeros", "aip_zeros", "bi_zeros", "bip_zeros"),
]
STABLE = [
    *("log1pexp", "log1mexp", "logaddexp", "logsubexp", "logit", "expit", "log_expit", "xlogy"),
    *("xlog1py", "entr", "rel_entr", "sinc", "sinc_pi", "cosm1", "exprel", "powm1", "sqrt1pm1"),
    *("log1pmx", "hypot3"),
]
EXTRA_MODULES = (
    dict.fromkeys(["bessel_" + n for n in REAL_BESSEL], "bessel_real")
    | dict.fromkeys(
        ["bessel_" + n for n in ("j_zero", "y_zero", "j_prime_zero", "j_zeros")],
        "bessel_zeros",
    )
    | dict.fromkeys(
        ["bessel_" + n for n in BESSEL]
        + ["spherical_bessel_j", "spherical_bessel_y"]
        + ["bessel_" + n + "_fill" for n in ("j", "y", "i", "ie", "k", "ke")],
        "bessel",
    )
    | dict.fromkeys(["airy_" + n for n in AIRY] + ["airy", "airy_scaled"], "airy")
    | dict.fromkeys(["erfi", "ln_erfc", "normal_cdf", "ln_normal_cdf"], "erfcx")
    | dict.fromkeys(["normal_quantile", "normal_quantile_upper", "ln_normal_quantile"], "erf_inv")
    | dict.fromkeys(["binomial", "ln_binomial", "ln_pochhammer"], "gamma_ratio")
    | dict.fromkeys(
        ["zeta_complex", "hurwitz_zeta_complex", "riemann_siegel_theta", "hardy_z", "gram_point",
         "zeta_zero", "stieltjes_gamma"], "zeta_complex")
    | dict.fromkeys(
        ["beta_inc_c", "student_t_cdf", "f_cdf", "f_sf", "binomial_cdf"], "incomplete_beta"
    )
    | dict.fromkeys(
        [
            "chi2_cdf",
            "chi2_sf",
            "chi_square_quantile",
            "chi_square_quantile_upper",
            "poisson_cdf",
            "poisson_sf",
            "student_t_sf",
            "student_t_ppf",
            "student_t_two_sided_quantile",
            "gamma_dist_cdf",
            "gamma_dist_sf",
            "gamma_dist_quantile",
            "f_quantile",
            "f_quantile_upper",
            "binomial_sf",
            "neg_binomial_cdf",
        ],
        "distributions",
    )
    | dict.fromkeys(["expint_en", "expint_e1"], "incomplete_gamma")
    | dict.fromkeys(
        ["polygamma", "hurwitz_zeta", "zeta", "zetac", "dilog", "dirichlet_eta"], "polygamma"
    )
    | dict.fromkeys(["hyp1f1", "hyp1f1_regularized", "hyperu", "ln_hyp1f1"], "hyp1f1")
    | dict.fromkeys(["hyp2f1", "hyp2f1_regularized"], "hyp2f1")
    | dict.fromkeys(
        ["polylog", "fermi_dirac", "fermi_dirac_minus_half", "fermi_dirac_half",
         "fermi_dirac_three_halves", "bose_einstein"], "polylog"
    )
    | dict.fromkeys(["fresnel_c", "fresnel_s", "fresnel_f", "fresnel_g", "fresnel"], "fresnel")
    | dict.fromkeys(
        [
            "sin_integral",
            "sin_integral_si",
            "cos_integral",
            "cos_integral_cin",
            "sinh_integral",
            "cosh_integral",
            "trig_integral_f",
            "trig_integral_g",
            "sin_cos_integral",
        ],
        "trig_integrals",
    )
    | dict.fromkeys(
        ["expint_ein", "expint_ei", "expint_ei_scaled", "log_integral", "log_integral_offset"],
        "expint_ei",
    )
    | dict.fromkeys(
        [
            "bessel_" + n
            for n in (
                "j_nu",
                "y_nu",
                "i_nu",
                "k_nu",
                "i_nu_scaled",
                "k_nu_scaled",
                "jy_nu",
                "ik_nu",
            )
        ],
        "bessel_real",
    )
    | dict.fromkeys(
        ["bessel_j_zero", "bessel_y_zero", "bessel_j_prime_zero", "bessel_j_zeros"], "bessel_zeros"
    )
    | dict.fromkeys(STABLE, "stable")
    | dict.fromkeys(["struve_h0", "struve_h1", "struve_l0", "struve_l1"], "struve")
    | dict.fromkeys(
        [
            "lambert_w0",
            "lambert_wm1",
            "wright_omega",
            "lambert_w0_prime",
            "lambert_wm1_prime",
            "wright_omega_prime",
            "lambert_w0_branch",
            "lambert_wm1_branch",
            "lambert_w0_prime_branch",
            "lambert_wm1_prime_branch",
        ],
        "lambert_w",
    )
    | dict.fromkeys(
        [
            "faddeeva_w",
            "erf_complex",
            "erfc_complex",
            "erfi_complex",
            "voigt_profile",
            "voigt_profile_dx",
            "voigt_profile_dsigma",
            "voigt_profile_dgamma",
        ],
        "faddeeva",
    )
)
BULK = """
/* bulk: one call for a whole array (capi/src/bulk.rs).
 * rm_special_call_batch runs table function `function` for `rows` rows in f64.
 * inputs: n_inputs pointers to rows values each; outputs: n_outputs (1) pointers to rows
 * values each; row_status: rows entries. A bad row gets NaN and a status that is not 0.
 * An error in the call itself returns 1 (unknown id or wrong column count) or 4 (null pointer)
 * and writes nothing. rm_special_function_id writes *id and returns 0, or returns 1 for an
 * unknown name and writes nothing. rm_special_function_name copies the NUL-terminated name. */
int32_t rm_special_function_id(const char *name, int32_t *id);
int32_t rm_special_function_count(void);
int32_t rm_special_function_arity(int32_t function);
int32_t rm_special_function_name(int32_t function, char *buffer, size_t capacity);
int32_t rm_special_call_batch(int32_t function, size_t rows, size_t n_inputs,
                              const double *const *inputs, size_t n_outputs,
                              double *const *outputs, int32_t *row_status);

/* bulk statistics (capi/src/bulk.rs). rm_special_call_batch_stats is the call above with a first
 * row number, an optional result column (NULL when only statistics are wanted), an optional
 * status column and a pointer to rm_special_bulk_stats (NULL means no statistics). The first
 * field of the structure is its own size: set it to sizeof(rm_special_bulk_stats). A size that
 * the library does not support returns 1 (bad argument) and writes nothing. Each summary
 * (the summary and the group summaries) must be set with rm_special_summary_init first; the
 * counts of limits and bins must start at 0. A pointer in the structure is NULL when the part
 * is not wanted. At most 16 limits and 256 bins. group_ids has one number for each row of the
 * whole file (row r uses group_ids[r]) and each number is below n_groups. Statistics describe
 * the results of the formula, not the uncertainty of the inputs. A failed row (status not 0 or
 * a result that is not finite) is counted and left out of the other statistics. A percentile
 * from the bins is a range between two bin edges. */
typedef struct rm_special_summary {
    uint64_t state[10];
} rm_special_summary;
typedef struct rm_special_summary_values {
    uint64_t count;
    uint64_t failed;
    double mean;      /* NaN when count is 0 */
    double std_dev;   /* NaN when count is below 2 */
    uint64_t min_row; /* the row in the whole file; 0 when count is 0 */
    double min;       /* NaN when count is 0 */
    uint64_t max_row;
    double max;
} rm_special_summary_values;
typedef struct rm_special_limit {
    double limit;
    uint64_t below;       /* finite values below the limit */
    uint64_t at_or_above; /* finite values at the limit or above */
} rm_special_limit;
typedef struct rm_special_bulk_stats {
    size_t size; /* sizeof(rm_special_bulk_stats) */
    rm_special_summary *summary;
    size_t n_limits;
    rm_special_limit *limits;
    size_t n_bins;
    double hist_low;
    double hist_high;
    uint64_t *bin_counts; /* n_bins entries */
    uint64_t hist_below;
    uint64_t hist_above;
    size_t n_groups;
    rm_special_summary *groups; /* n_groups entries */
    size_t n_group_ids;
    const uint32_t *group_ids;
} rm_special_bulk_stats;
int32_t rm_special_call_batch_stats(int32_t function, size_t rows, uint64_t first_row,
                                    size_t n_inputs, const double *const *inputs,
                                    double *output, int32_t *row_status,
                                    rm_special_bulk_stats *stats);
int32_t rm_special_summary_init(rm_special_summary *summaries, size_t n);
int32_t rm_special_summary_values_get(const rm_special_summary *summary,
                                      rm_special_summary_values *values);
int32_t rm_special_summary_merge(rm_special_summary *into, const rm_special_summary *other);
int32_t rm_special_bulk_stats_merge(rm_special_bulk_stats *into,
                                    const rm_special_bulk_stats *other);
"""
PREAMBLE = """/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */
#ifndef RICEMATH_SPECIAL_H
#define RICEMATH_SPECIAL_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

/* Codes: 0 success; otherwise kind + 256 * (position + 1) for the argument
 * named by the error (positions start at 0), or the kind alone.
 * Kinds: 1 invalid_input, 2 no_value, 3 no_convergence, 4 null_pointer,
 * 5 panic, 6 unknown_error. Use rm_special_error_kind and
 * rm_special_error_kind_name to decode a code.
 * Output: *out is written only on code 0. A null out gives kind 4 with
 * the position of out. This null rule applies only to out.
 * Null detail is allowed; otherwise the whole struct is written on every
 * outcome, all zero on success. Code identifies the C argument; field keeps
 * the core argument name. This crate leaves set and all numeric fields at 0.
 * Pointers must be aligned and writable; detail must not overlap out.
 * Each _f32 function calls the core function in f32.
 * No state: calls may run on any thread at the same time, using separate
 * output and detail storage for each call in progress.
 * Returned strings are static and must not be freed.
 */
"""


def fail(number: int, line: str) -> NoReturn:
    """Stop at an unsupported Rust source line."""
    message = f"capi/src/lib.rs:{number}: cannot map: {line}"
    print(message)
    raise SystemExit(2)


def field(line: str, number: int) -> str:
    """Map one public repr(C) field, rejecting unknown types."""
    match = re.fullmatch(r"pub (\w+): (.+),", line)
    if match:
        name, kind = match.groups()
        if kind in TYPES:
            return f"    {TYPES[kind]} {name};"
        array = re.fullmatch(r"\[c_char; (32|128)\]", kind)
        if array:
            return f"    char {name}[{array[1]}];"
    fail(number, line)
    return ""


MORE_SIGNATURES = (
    "$name(x: $ty, out_a: *mut $ty, out_b: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32",
    (
        "$name(nu: $ty, x: $ty, out_a: *mut $ty, out_b: *mut $ty, "
        "detail: *mut RmSpecialErrorDetail) -> i32"
    ),
    "$name(n: u32, k: u32, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32",
    "$name(n: u32, out: *mut $ty, len: u64, detail: *mut RmSpecialErrorDetail) -> i32",
    "$name(n: u32, x: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32",
)


def export(line: str, number: int) -> str:
    """Validate direct exports and both macro expansion signatures."""
    match = re.fullmatch(r'pub (?:unsafe )?extern "C" fn (.+) \{', line)
    if not match:
        fail(number, line)
    signature = match[1]
    if signature in FIXED:
        return FIXED[signature]
    for name, kind in (("$name", "f64"), ("$f32", "f32")):
        expected = (
            f"{name}($($arg: {kind},)+ out: *mut {kind}, detail: *mut RmSpecialErrorDetail) -> i32"
        )
        if signature == expected:
            return ""
    extra = (
        "$name(n: u32, k: u32, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32",
        "$name(n: u32, out: *mut $ty, len: u64, detail: *mut RmSpecialErrorDetail) -> i32",
        "$name(n: i32, x: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32",
        "$name(x: $ty, out: *mut $ty, len: u64, detail: *mut RmSpecialErrorDetail) -> i32",
        "$name(out: *mut $ty, len: u64, detail: *mut RmSpecialErrorDetail) -> i32",
        "$name(x: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32",
        "$name($a: $ty, $b: $ty, $c: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32",
        "$name(a: $ty, b: $ty, x: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32",
        "$name(re: $ty, im: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32",
        "$name(re: $ty, im: $ty, a: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32",
        "$name($arg: $argty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32",
    )
<<<<<<< HEAD
    if signature in (*extra, *MORE_SIGNATURES):
=======
    if signature in extra:
        return ""
    if signature == (
        "$name($($arg: $ty,)+ out_a: *mut $ty, out_b: *mut $ty, "
        "detail: *mut RmSpecialErrorDetail) -> i32"
    ):
        return ""
    ordered = "$name(n: u32, x: $ty, out: *mut $ty, detail: *mut RmSpecialErrorDetail) -> i32"
    if signature == ordered:
>>>>>>> 63b2ba3e3133c8a6215fe4d6cf31f9f83326955f
        return ""
    fail(number, line + " (expected final argument detail)")
    return ""


def bessel_decl(form: str, symbol: str, kind: str, short: str) -> list[str]:
    """Return the declaration of a real-order pair, a zero or a zeros fill, or an empty list."""
    tail = "rm_special_error_detail *detail);"
    if form == "_pair_nu":
        return [
            "/* out_a and out_b receive the pair (" + PAIRS[short] + ") */",
            f"int32_t {symbol}({kind} nu, {kind} x, {kind} *out_a, {kind} *out_b, {tail}",
        ]
    if form in ("_fill", "_zeros"):
        lead = kind + " x, " if form == "_fill" else ""
        return [f"int32_t {symbol}({lead}{kind} *out, uint64_t len, {tail}"]
    if form == "_zero_nk":
        return [f"int32_t {symbol}(uint32_t n, uint32_t k, {kind} *out, {tail}"]
    if form == "_zeros_n":
        return [f"int32_t {symbol}(uint32_t n, {kind} *out, uint64_t len, {tail}"]
    return []


def split_functions(line: str, number: int) -> list[str] | None:
    """Map an fs3 or fs3_pair invocation; give None when the line is another form."""
    split = re.fullmatch(
        r'fs3(_pair)?!\("(?:[^"\\]|\\.)*", (\w+), (\w+), ([\w:]+), ([\w:]+), '
        r"(\w+), (\w+), (\w+)\);",
        line)
    if not split:
        return None
    pair, name, single, core, core32, *args = split.groups()
    short = name.removeprefix("rm_special_")
    expected = "ricemath_special::" + EXTRA_MODULES.get(short, "") + "::" + short
    if (single != name + "_f32" or core != expected or core32 != expected + "_f32"
            or not name.startswith("rm_special_")):
        fail(number, line)
    result = []
    if pair:
        result.append("/* out points to two values: ln |M|, sign of M */")
    for symbol, kind in ((name, "double"), (single, "float")):
        inputs = ", ".join(kind + " " + arg for arg in args)
        result.append(
            f"int32_t {symbol}({inputs}, {kind} *out, rm_special_error_detail *detail);")
    return result


def group_comment(short: str) -> list[str]:
    """Give the group comment that leads the exports of one function."""
    if short == "log1pexp":
        return ["/* stable helpers */"]
    return [f"/* {GROUPS[short]} */"] if short in GROUPS else []


def functions(line: str, number: int) -> list[str]:
    """Map a supported f1, f2 or f3 invocation in source order."""
    split = split_functions(line, number)
    if split is not None:
        return split
    pattern = (
<<<<<<< HEAD
        r"f([1234]|" + KINDS + r'|_ok[123])!\("(?:[^"\\]|\\.)*", '
=======
        r'f([1234]|_order_zeros|_zero|_order|_int|_fill|_zeros|_quad|_pair|_cpair_a|_cpair|_idx|_ok[123])'
        r'!\("(?:[^"\\]|\\.)*", '
>>>>>>> 63b2ba3e3133c8a6215fe4d6cf31f9f83326955f
        r"(\w+, \w+, [\w:]+(?:, \w+)*)\);"
    )
    match = re.fullmatch(pattern, line)
    if not match:
        fail(number, line)
    name, single, core, *args = match[2].split(", ")
    short = name.removeprefix("rm_special_")
    module = EXTRA_MODULES.get(short)
    expected_core = "ricemath_special::" + (module + "::" if module else "") + short
    if match[1] == "_cpair":
        args = ["re", "im"]
    if match[1] == "_cpair_a":
        args = ["re", "im", "a"]
    index_type = ""
    if match[1] == "_idx":
        index_type, args = args[0], [args[1]]
    counts = {
        "_cpair": 2,
        "_cpair_a": 3,
        "_idx": 1,
        "_ok1": 1,
        "_ok2": 2,
        "_ok3": 3,
        "_order": 2,
        "_int": 2,
        "_fill": 1,
        "_zeros": 1,
        "_quad": 1,
<<<<<<< HEAD
        "_pair": 1,
        "_pair_nu": 2,
        "_zero_nk": 2,
        "_zeros_n": 1,
=======
        "_pair": 2 if short.startswith("bessel_") else 1,
        "_zero": 2,
        "_order_zeros": 1,
>>>>>>> 63b2ba3e3133c8a6215fe4d6cf31f9f83326955f
    }
    wanted = counts[match[1]] if match[1] in counts else int(match[1])
    if (
        len(args) != wanted
        or single != name + "_f32"
        or core != expected_core
        or not all(re.fullmatch(r"[a-z][a-z0-9_]*", arg) for arg in args)
        or not name.startswith("rm_special_")
    ):
        fail(number, line)
    result = group_comment(short)
    for symbol, kind in ((name, "double"), (single, "float")):
        bessel = bessel_decl(match[1], symbol, kind, short)
        if bessel:
            result.extend(bessel)
            continue
        result.extend(declare(match[1], symbol, kind, args, (index_type, short)))
    return result


def declare(form: str, symbol: str, kind: str, args: list[str],
            extra: tuple[str, str]) -> list[str]:
    """Return the C declaration lines of one export of one floating type."""
    index_type, short = extra
    tail = kind + " *out, rm_special_error_detail *detail);"
    head = "int32_t " + symbol + "("
    cpair = "/* out points to two values: the real and the imaginary part */"
    fixed = {
        "_cpair": [cpair, head + kind + " re, " + kind + " im, " + tail],
        "_cpair_a": [cpair, head + kind + " re, " + kind + " im, " + kind + " a, " + tail],
        "_quad": ["/* out points to four values: Ai, Ai', Bi, Bi' */",
                  head + kind + " x, " + tail],
        "_fill": [head + kind + " x, " + kind + " *out, uint64_t len, "
                  "rm_special_error_detail *detail);"],
        "_zeros": [head + kind + " *out, uint64_t len, rm_special_error_detail *detail);"],
    }
    if form in fixed:
        return fixed[form]
    if form == "_zero":
        return [head + "uint32_t n, uint32_t k, " + tail]
    if form == "_order_zeros":
        return [head + "uint32_t n, " + kind + " *out, uint64_t len, "
                "rm_special_error_detail *detail);"]
    if form == "_idx":
        ctype = {"i32": "int32_t", "u32": "uint32_t"}[index_type]
        return [head + ctype + " " + args[0] + ", " + tail]
    if form == "_pair":
        return ["/* out_a and out_b receive the pair (" + PAIRS[short] + ") */",
                head + ", ".join(kind + " " + arg for arg in args)
                + ", " + kind + " *out_a, " + kind
                + " *out_b, rm_special_error_detail *detail);"]
    inputs = ", ".join(
        (ORDER_TYPES.get(form, kind) if arg == "n" else kind) + " " + arg for arg in args)
    return [f"{head}{inputs}, {tail}"]


def constant(line: str, number: int) -> str:
    """Translate a supported integer constant without changing its value."""
    match = re.fullmatch(r"pub const (RM_SPECIAL_\w+): (i32|u32) = (\d+);", line)
    if not match:
        fail(number, line)
    return f"#define {match[1]} {match[3]}" + ("u" if match[2] == "u32" else "")


def generate(source: str) -> str:
    """Translate public constants, detail fields and every C export."""
    output = [PREAMBLE.rstrip()]
    in_struct = False
    pending_export = False
    # rustfmt may split a macro call over lines (arguments end with a comma, `);` closes).
    source = re.sub(
        r"^(f\w*!\()\n((?:[ \t]+.*\n)+?)\);",
        lambda m: m[1] + " ".join(p.strip() for p in m[2].splitlines()).rstrip(",") + ");",
        source,
        flags=re.MULTILINE,
    )
    source = re.sub(
        r"^([ \t]*pub (?:unsafe )?extern \"C\" fn [^\n]*\()\n"
        r"((?:[ \t]+[^\n]*\n)+?)([ \t]*\) -> i32 \{)",
        lambda m: m[1] + " ".join(p.strip() for p in m[2].splitlines()).rstrip(",") + m[3].strip(),
        source,
        flags=re.MULTILINE,
    )
    for number, raw in enumerate(source.splitlines(), 1):
        line = raw.strip()
        if in_struct:
            if line == "}":
                output.append("} rm_special_error_detail;\n")
                in_struct = False
            elif line and not line.startswith("///"):
                output.append(field(line, number))
        elif line.startswith("pub const RM_SPECIAL_"):
            output.append(constant(line, number))
        elif line == "pub struct RmSpecialErrorDetail {":
            output.append("\ntypedef struct rm_special_error_detail {")
            in_struct = True
        elif line == "#[unsafe(no_mangle)]":
            pending_export = True
        elif pending_export:
            output.extend(filter(None, [export(line, number)]))
            pending_export = False
        elif re.match(
<<<<<<< HEAD
            r"fs?(?:\d+(?:_pair)?|" + KINDS + r"|_ok\d)!\((?!@)", line
=======
            r"fs?(?:\d+(?:_pair)?|_order_zeros|_zero|_order|_int|_fill|_zeros|_quad|_pair|_cpair_a|_cpair|_idx|_ok\d)!\((?!@)",
            line,
>>>>>>> 63b2ba3e3133c8a6215fe4d6cf31f9f83326955f
        ):
            output.extend(functions(line, number))
    return "\n".join([*output, BULK, "\n#ifdef __cplusplus\n}\n#endif\n#endif\n"])


def main() -> int:
    """Write the header, or check its exact generated contents without writing."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    generated = generate((ROOT / "capi/src/lib.rs").read_text(encoding="utf-8"))
    path = ROOT / HEADER
    if args.check:
        if not path.is_file() or path.read_text(encoding="utf-8") != generated:
            print(f"stale: {HEADER}")
            return 1
    else:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(generated, encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
