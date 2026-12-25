"""Generate the C99 interface from capi/src/lib.rs using only the standard library."""

import argparse
import re
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
HEADER = Path("capi/include/ricemath_special.h")
TYPES = {"i32": "int32_t", "u32": "uint32_t", "u64": "uint64_t", "f64": "double"}
FIXED = {
    "rm_special_error_kind(code: i32) -> i32":
        "int32_t rm_special_error_kind(int32_t code);",
    "rm_special_error_kind_name(code: i32) -> *const c_char":
        "const char *rm_special_error_kind_name(int32_t code);",
    "rm_special_version() -> *const c_char": "const char *rm_special_version(void);",
    "$lse(x: *const $t, len: u64, out: *mut $t, detail: *mut RmSpecialErrorDetail) -> i32": (
        "/* stable helpers: x points to len values; a null x needs len 0 */\n"
        "int32_t rm_special_logsumexp(const double *x, uint64_t len, double *out, "
        "rm_special_error_detail *detail);\n"
        "int32_t rm_special_logsumexp_f32(const float *x, uint64_t len, float *out, "
        "rm_special_error_detail *detail);"),
    ("$lsew(x: *const $t, w: *const $t, len: u64, out: *mut $t, sign: *mut $t, "
     "detail: *mut RmSpecialErrorDetail) -> i32"): (
        "/* out gets ln|sum(w e^x)|; sign gets the sign of the sum (may be null) */\n"
        "int32_t rm_special_logsumexp_weighted(const double *x, const double *w, uint64_t len, "
        "double *out, double *sign, rm_special_error_detail *detail);\n"
        "int32_t rm_special_logsumexp_weighted_f32(const float *x, const float *w, uint64_t len, "
        "float *out, float *sign, rm_special_error_detail *detail);"),
}
GROUPS = {
    "gamma": "gamma", "digamma": "polygamma", "beta": "beta",
    "gamma_ratio": "gamma ratio", "erf": "error function", "erfcx": "erfcx and Dawson",
    "erf_inv": "inverse error function", "gamma_p": "incomplete gamma",
    "gamma_p_inv": "inverse incomplete gamma", "beta_inc": "incomplete beta",
    "beta_inc_inv": "inverse incomplete beta",
}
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
    dict.fromkeys(["bessel_" + n for n in BESSEL] + ["spherical_bessel_j", "spherical_bessel_y"]
                  + ["bessel_" + n + "_fill" for n in ("j", "y", "i", "ie", "k", "ke")], "bessel")
    | dict.fromkeys(["airy_" + n for n in AIRY] + ["airy", "airy_scaled"], "airy")
    | dict.fromkeys(["erfi", "ln_erfc", "normal_cdf", "ln_normal_cdf"], "erfcx")
    | dict.fromkeys(["normal_quantile", "normal_quantile_upper", "ln_normal_quantile"], "erf_inv")
    | dict.fromkeys(["binomial", "ln_binomial", "ln_pochhammer"], "gamma_ratio")
    | dict.fromkeys(
        ["beta_inc_c", "student_t_cdf", "f_cdf", "f_sf", "binomial_cdf"], "incomplete_beta")
    | dict.fromkeys(["expint_en", "expint_e1"], "incomplete_gamma")
    | dict.fromkeys(
        ["polygamma", "hurwitz_zeta", "zeta", "zetac", "dilog", "dirichlet_eta"], "polygamma")
        elif re.match(r"f(?:\d+|_order|_int|_fill|_zeros|_quad|_ok\d)!\((?!@)", line):
