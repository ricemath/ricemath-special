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
        "float *out, float *sign, rm_special_error_detail *detail);"),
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
}
PAIRS = {"fresnel": "S, C", "sin_cos_integral": "Si, Ci"}
ORDER_TYPES = {"_order": "uint32_t", "_int": "int32_t"}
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
    dict.fromkeys(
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
    | dict.fromkeys(["polylog", "fermi_dirac", "fermi_dirac_minus_half", "fermi_dirac_half",
                     "fermi_dirac_three_halves", "bose_einstein"], "polylog")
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
        ["bessel_" + n for n in ("j_nu", "y_nu", "i_nu", "k_nu", "i_nu_scaled",
                                  "k_nu_scaled", "jy_nu", "ik_nu")], "bessel_real")
    | dict.fromkeys(
        ["bessel_" + n for n in ("j_zero", "y_zero", "j_prime_zero", "j_zeros")], "bessel_zeros")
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
#include <
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 11691 bytes)
