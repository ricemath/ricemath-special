#include <stddef.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include "ricemath_special.h"
#include "ricemath_special_uncertain.h"
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef XLOPER12 * (WINAPI *unary_udf)(double);
typedef XLOPER12 * (WINAPI *binary_udf)(double, double);
typedef XLOPER12 * (WINAPI *ternary_udf)(double, double, double);
#define CALL_unary(name, a, out) rm_special_##name((a)[0], (out), NULL)
#define CALL_binary(name, a, out) rm_special_##name((a)[0], (a)[1], (out), NULL)
#define CALL_ternary(name, a, out) rm_special_##name((a)[0], (a)[1], (a)[2], (out), NULL)
#define CALL_zero(name, a, out) rm_special_##name((uint32_t)(a)[0], (uint32_t)(a)[1], (out), NULL)
#define CALL_order(name, a, out) rm_special_##name((uint32_t)(a)[0], (a)[1], (out), NULL)
#define UDF(name, id, shape, help) \
    static int32_t core_##name(const double *args, double *out) { return CALL_##shape(name, args, out); }
#include "udf_list.h"
#undef UDF
#define ARITY_unary 1
#define ARITY_binary 2
#define ARITY_ternary 3
#define ARITY_order 2
#define ARITY_zero 2
/* List functions (udf_list_array.h): each core fills a buffer of `count` values, the same call as the UDF. */
#define CALLL_airy(name, a, out, count) ((void)(count), rm_special_##name((a)[0], (out), NULL))
#define CALLL_zeros(name, a, out, count) ((void)(a), rm_special_##name((out), (count), NULL))
#define CALLL_fill(name, a, out, count) rm_special_##name((a)[0], (out), (count), NULL)
#define CALLL_pair(name, a, out, count) ((void)(count), rm_special_##name((a)[0], (a)[1], (out), NULL))
#define CALLL_order_zeros(name, a, out, count) rm_special_##name((uint32_t)(a)[0], (out), (count), NULL)
#define KIND_pair 3
#define KIND_order_zeros 4
#define KIND_airy 0
#define KIND_zeros 1
#define KIND_fill 2
#define LIST(name, id, kind, help) \
    static int32_t lcore_##name(const double *args, double *out, uint64_t count) { \
        return CALLL_##kind(name, args, out, count); }
#include "udf_list_array.h"
#undef LIST
typedef int (WINAPI *auto_fn)(void);
typedef XLOPER12 * (WINAPI *info_fn)(const XLOPER12 *);
static struct {
    const char *procedure;
    const char *name;
    const char *help;
    int32_t (*core)(const double *, double *);
    const char *type;
    const char *names;
    unsigned arity;
    unsigned seen;
} entries[] = {
#define UDF(name, id, shape, help) {"xll_" #name, "SPECIAL." #id, help, core_##name, TYPE_##shape, NAMES_##shape, ARITY_##shape, 0},
#include "udf_list.h"
#undef UDF
};
static struct {
    const char *procedure;
    const char *name;
    const char *help;
    int32_t (*core)(const double *, double *, uint64_t);
    const char *type;
    const char *names;
    unsigned arity;
    unsigned kind;
    unsigned seen;
} lentries[] = {
#define LIST(name, id, kind, help) \
    {"xll_" #name, "SPECIAL." #id, help, lcore_##name, TYPE_##kind, NAMES_##kind, ARITY_##kind, KIND_##kind, 0},
#include "udf_list_array.h"
#undef LIST
};
/* The measured (_U) rows: procedure, Excel name, help, argument types and names, and the inputs. */
#include "udf_list_shapes_u.h"
static struct {
    const char *procedure;
    const char *name;
    const char *help;
    const char *type;
    const char *names;
    unsigned inputs;
    unsigned seen;
} uentries[] = {
#define UDFU(name, id, shape, help) \
    {"xll_" #name "_u", "SPECIAL." #id "_U", help U_HELP_TAIL, TYPE_##shape##_u, NAMES_##shape##_u, INPUTS_##shape##_u, 0},
#include "udf_list_u.h"
#undef UDFU
};
static unsigned failures;
static unsigned registrations;
static unsigned frees;
static int reject_registration;
static XCHAR module_name[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
static void check_at(int condition, unsigned line) {
    if (condition == 0) { (void)printf("XLL check failed at line %u\n", line); ++failures; }
}
#define check(condition) check_at((condition), __LINE__)
static int equals(const XLOPER12 *value, const char *text) {
    XCHAR expected[256];
    int count = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, text, -1, expected, 256);
    if (count < 1 || value == NULL || value->xltype != xltypeStr || value->val.str == NULL ||
        value->val.str[0] != (XCHAR)(count - 1)) { return 0; }
    for (int i = 0; i < count - 1; ++i) {
        if (value->val.str[i + 1] != expected[i]) { return 0; }
    }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result);
__declspec(dllexport) int WINAPI MdCallBack12(int function, int count, XLOPER12 **args, XLOPER12 *result) {
    if (function == xlGetName) {
        check(count == 0);
        result->xltype = xltypeStr;
        result->val.str = module_name;
        return xlretSuccess;
    }
    if (function == xlFree) { check(count == 1); ++frees; return xlretSuccess; }
    if (function == xlCoerce && count == 1) { *result = *args[0]; return xlretSuccess; }
    if (function != xlfRegister || count < 11 || count > 16) { ++failures; return 1; }
    unsigned matched = 0;
    for (unsigned i = 0; i < sizeof(uentries) / sizeof(uentries[0]); ++i) {
        if (equals(args[1], uentries[i].procedure) == 0) { continue; }
        ++uentries[i].seen;
        ++matched;
        check(equals(args[0], "test.xll") && equals(args[2], uentries[i].type) &&
              equals(args[3], uentries[i].name) && equals(args[4], uentries[i].names) &&
              args[5]->xltype == xltypeNum && args[5]->val.num == 1.0 &&
              equals(args[6], "ricemath special") && equals(args[9], uentries[i].help) &&
              equals(args[10], "Dimensionless finite real number; order n must be an unsigned 32-bit integer.") &&
              equals(args[10 + uentries[i].inputs], SD_HELP));
        check(count == 10 + 2 * (int)uentries[i].inputs);
    }
    for (unsigned i = 0; i < sizeof(lentries) / sizeof(lentries[0]); ++i) {
        if (equals(args[1], lentries[i].procedure) == 0) { continue; }
        ++lentries[i].seen;
        ++matched;
        check(equals(args[0], "test.xll") && equals(args[2], lentries[i].type) &&
              equals(args[3], lentries[i].name) && equals(args[4], lentries[i].names) &&
              args[5]->xltype == xltypeNum && args[5]->val.num == 1.0 &&
              equals(args[6], "ricemath special") && equals(args[9], lentries[i].help) &&
              equals(args[10], "Dimensionless finite real number; order n must be an unsigned 32-bit integer."));
        check(count == 10 + (int)lentries[i].arity);
    }
    for (unsigned i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
        if (equals(args[1], entries[i].procedure) == 0) { continue; }
        ++entries[i].seen;
        ++matched;
        check(equals(args[0], "test.xll") && equals(args[2], entries[i].type) &&
              equals(args[3], entries[i].name) && equals(args[4], entries[i].names) &&
              args[5]->xltype == xltypeNum && args[5]->val.num == 1.0 &&
              equals(args[6], "ricemath special") && equals(args[9], entries[i].help) &&
              equals(args[10], "Dimensionless finite real number; order n must be an unsigned 32-bit integer."));
        check(count == 10 + (int)entries[i].arity);
    }
    check(matched == 1);
    ++registrations;
    result->xltype = reject_registration != 0 ? xltypeErr : xltypeNum;
    result->val.num = 1.0;
    return xlretSuccess;
}
static void check_error_at(const XLOPER12 *actual, unsigned line) {
    check_at(actual != NULL && actual->xltype == xltypeErr && actual->val.err == xlerrNum, line);
}
#define check_error(actual) check_error_at((actual), __LINE__)
static const XLOPER12 *invoke(HMODULE library, unsigned index, const double *args) {
    FARPROC address = GetProcAddress(library, entries[index].procedure);
    if (address == NULL) { return NULL; }
    switch (entries[index].arity) {
        case 1: return ((unary_udf)(void (*)(void))address)(args[0]);
        case 2: return ((binary_udf)(void (*)(void))address)(args[0], args[1]);
        default: return ((ternary_udf)(void (*)(void))address)(args[0], args[1], args[2]);
    }
}
static int same_bits(double left, double right) {
    uint64_t left_bits = 0;
    uint64_t right_bits = 0;
    (void)memcpy(&left_bits, &left, sizeof(left_bits));
    (void)memcpy(&right_bits, &right, sizeof(right_bits));
    return left_bits == right_bits;
}
/* The Airy, Bessel and stable helper functions: some accept NaN or infinity, so the UDF is compared with the C call. */
static int is_family(const char *name) {
    static const char *const stable[] = {"cosm1", "entr", "expit", "exprel", "hypot3", "log1mexp", "log1pexp",
                                         "log1pmx", "log_expit", "logaddexp", "logit", "logsubexp", "powm1",
                                         "rel_entr", "sinc", "sinc_pi", "sqrt1pm1", "xlog1py", "xlogy"};
    if (strncmp(name, "airy_", 5) == 0 || strncmp(name, "bessel_", 7) == 0) { return 1; }
    for (unsigned i = 0; i < sizeof(stable) / sizeof(stable[0]); ++i) {
        if (strcmp(name, stable[i]) == 0) { return 1; }
    }
    return 0;
}
/* Given zero indices, when the worksheet is called, then valid values match C and invalid counts give #NUM!. */
static void exercise_zero(HMODULE library, unsigned index) {
    const double bad[] = {-1.0, 0.5, 4294967296.0, NAN, INFINITY, -INFINITY};
    for (unsigned at = 0; at < 2; ++at) {
        for (unsigned j = 0; j < sizeof(bad) / sizeof(bad[0]); ++j) {
            double args[3] = {0.0, 1.0, 0.0};
            args[at] = bad[j];
            check_error(invoke(library, index, args));
        }
    }
    const double zero_index[3] = {0.0, 0.0, 0.0};
    check_error(invoke(library, index, zero_index));
    for (unsigned n = 0; n < 2; ++n) {
        const double args[3] = {(double)n, 2.0, 0.0};
        double expected = 0.0;
        check(entries[index].core(args, &expected) == 0);
        const XLOPER12 *actual = invoke(library, index, args);
        check(actual != NULL && actual->xltype == xltypeNum && same_bits(actual->val.num, expected));
    }
}
static void exercise_family(HMODULE library, unsigned index) {
    const double points[] = {-2.5, -0.5, 0.0, 0.5, 3.0, 40.0, NAN, INFINITY, -INFINITY};
    unsigned successes = 0;
    for (unsigned i = 0; i < sizeof(points) / sizeof(points[0]); ++i) {
        const double args[] = {points[i], 0.75, 0.25};
        double expected = 0.0;
        const int32_t code = entries[index].core(args, &expected);
        const XLOPER12 *actual = invoke(library, index, args);
        check(actual != NULL);
        if (actual == NULL) { continue; }
        if (code != 0) {
            const int32_t kind = rm_special_error_kind(code);
            const int32_t error = kind == RM_SPECIAL_INVALID_INPUT || kind == RM_SPECIAL_NO_VALUE ? xlerrNum : xlerrValue;
            check(actual->xltype == xltypeErr && actual->val.err == error);
        } else {
            ++successes;
            check(actual->xltype == xltypeNum && same_bits(actual->val.num, expected));
        }
    }
    check(successes > 0);
}
/* Given an input outside the domain, the UDF gives #NUM! like the other functions. */
static void check_family_domain(HMODULE library) {
    static const struct { const char *procedure; double args[3]; } invalid[] = {
        {"xll_log1mexp", {0.5, 0.0, 0.0}}, {"xll_logit", {2.0, 0.0, 0.0}}, {"xll_log1pmx", {-2.0, 0.0, 0.0}},
        {"xll_logsubexp", {0.0, 1.0, 0.0}}, {"xll_sqrt1pm1", {-2.0, 0.0, 0.0}}, {"xll_powm1", {-2.0, 0.5, 0.0}},
        {"xll_bessel_y0", {-1.0, 0.0, 0.0}}, {"xll_bessel_k0", {-1.0, 0.0, 0.0}}
    };
    for (unsigned i = 0; i < sizeof(invalid) / sizeof(invalid[0]); ++i) {
        for (unsigned j = 0; j < sizeof(entries) / sizeof(entries[0]); ++j) {
            if (strcmp(entries[j].procedure, invalid[i].procedure) != 0) { continue; }
            double ignored = 0.0;
            check(entries[j].core(invalid[i].args, &ignored) != 0);
            check_error(invoke(library, j, invalid[i].args));
        }
    }
}
static const XLOPER12 *invoke_list(HMODULE library, unsigned index, const double *args) {
    FARPROC address = GetProcAddress(library, lentries[index].procedure);
    if (address == NULL) { return NULL; }
    if (lentries[index].arity == 1) { return ((unary_udf)(void (*)(void))address)(args[0]); }
    return ((binary_udf)(void (*)(void))address)(args[0], args[1]);
}
static void check_list_cells(const XLOPER12 *actual, const double *expected, unsigned kind, uint64_t count) {
    check(actual->val.array.rows == ((kind == 0 || kind == 3) ? 1 : (int32_t)count));
    check(actual->val.array.columns == ((kind == 0 || kind == 3) ? (int32_t)count : 1));
    for (uint64_t j = 0; j < count; ++j) {
        check(actual->val.array.lparray[j].xltype == xltypeNum &&
              same_bits(actual->val.array.lparray[j].val.num, expected[j]));
    }
}
static void check_list_good(HMODULE library, unsigned index, const double *args, unsigned kind) {
    static double expected[LIST_CAPACITY];
    uint64_t count = 5U;
    if (kind == 0) { count = 4U; }
    if (kind == 3) { count = 2U; }
    const int32_t code = lentries[index].core(args, expected, count);
    const XLOPER12 *actual = invoke_list(library, index, args);
    check(actual != NULL);
    if (actual == NULL) { return; }
    if (code != 0) {
        const int32_t kind_code = rm_special_error_kind(code);
        const int32_t error = kind_code == RM_SPECIAL_INVALID_INPUT || kind_code == RM_SPECIAL_NO_VALUE ? xlerrNum : xlerrValue;
        check(actual->xltype == xltypeErr && actual->val.err == error);
        return;
    }
    check(actual->xltype == xltypeMulti);
    if (actual->xltype == xltypeMulti) { check_list_cells(actual, expected, kind, count); }
}
static void check_list_bad(HMODULE library, unsigned index, unsigned kind) {
    const double bad[] = {0.0, -1.0, 0.5, 4097.0, 4294967296.0, NAN, INFINITY};
    for (unsigned i = 0; i < sizeof(bad) / sizeof(bad[0]); ++i) {
        const double args[2] = {kind == 1 ? bad[i] : 1.0, bad[i]};
        check_error(invoke_list(library, index, args));
    }
    const double edge[2] = {kind == 1 ? 4096.0 : 1.0, 4096.0};
    const XLOPER12 *edge_result = invoke_list(library, index, edge);
    check(edge_result != NULL && (edge_result->xltype == xltypeMulti || edge_result->xltype == xltypeErr));
}
static void check_list_nan(HMODULE library, unsigned index) {
    const double nan_args[2] = {NAN, 0.0};
    double ignored[4] = {0};
    const int32_t code = lentries[index].core(nan_args, ignored, 4);
    const XLOPER12 *actual = invoke_list(library, index, nan_args);
    check(actual != NULL && (code != 0 ? actual->xltype == xltypeErr : actual->xltype == xltypeMulti));
}
static void check_list_good_set(HMODULE library, unsigned index, unsigned kind) {
    const double x_values[] = {0.5, -1.5, 7.0};
    for (unsigned i = 0; i < 3; ++i) {
        double args[2] = {x_values[i], 5.0};
        if (kind == 1) { args[0] = 5.0; }
        if (kind == 4) { args[0] = 1.0; }
        check_list_good(library, index, args, kind);
    }
}
/* Given a list function, the cells equal the C call and a bad length gives #NUM!. */
static void exercise_list(HMODULE library, unsigned index) {
    const unsigned kind = lentries[index].kind;
    check_list_good_set(library, index, kind);
    if (kind == 3) {
        const double args[] = {0.5, 0.5};
        check_list_good(library, index, args, kind);
        const double boundary[][2] = {{0.5, 0.0}, {0.5, -1.0}, {NAN, 1.0}, {0.5, INFINITY}};
        for (unsigned j = 0; j < sizeof(boundary) / sizeof(boundary[0]); ++j) {
            check_list_good(library, index, boundary[j], kind);
        }
    }
    if (kind == 0 || kind == 3) { check_list_nan(library, index); return; }
    check_list_bad(library, index, kind);
    if (kind == 4) {
        const double bad[] = {-1.0, 0.5, 4294967296.0, NAN, INFINITY, -INFINITY};
        for (unsigned j = 0; j < sizeof(bad) / sizeof(bad[0]); ++j) {
            const double args[] = {bad[j], 2.0};
            check_error(invoke_list(library, index, args));
        }
        const double args[] = {0.0, 5.0};
        check_list_good(library, index, args, kind);
    }
}
static void exercise(HMODULE library, unsigned index) {
    double args[] = {0.5, 0.5, 0.5};
    const char *name = entries[index].procedure + 4;
    if (strcmp(entries[index].names, "n,k") == 0) { exercise_zero(library, index); return; }
    if (is_family(name) != 0) { exercise_family(library, index); return; }
    if (strcmp(name, "binomial_cdf") == 0) { args[0] = 1.0; args[1] = 4.0; }
    if (strcmp(name, "binomial_sf") == 0 || strcmp(name, "neg_binomial_cdf") == 0) { args[0] = 1.0; args[1] = 4.0; }
    if (strcmp(name, "poisson_cdf") == 0 || strcmp(name, "poisson_sf") == 0) { args[0] = 1.0; args[1] = 2.0; }
    if (strcmp(name, "ln_normal_quantile") == 0) { args[0] = -1.0; }
    if (strcmp(name, "hurwitz_zeta") == 0) { args[0] = 2.0; }
    if (strcmp(name, "polygamma") == 0 || strcmp(name, "expint_en") == 0 || strncmp(name, "spherical_bessel_", 17) == 0) { args[0] = 1.0; }
    double expected = 0.0;
    check(entries[index].core(args, &expected) == 0);
    const XLOPER12 *actual = invoke(library, index, args);
    check(actual != NULL);
    if (actual != NULL) {
        uint64_t actual_bits = 0;
        uint64_t expected_bits = 0;
        (void)memcpy(&actual_bits, &actual->val.num, sizeof(actual_bits));
        (void)memcpy(&expected_bits, &expected, sizeof(expected_bits));
        check(actual->xltype == xltypeNum && actual_bits == expected_bits);
    }
    args[0] = NAN;
    check_error(invoke(library, index, args));
    args[0] = INFINITY;
    check_error(invoke(library, index, args));
}
/* Given Struve arguments in each method range, the UDF bits and errors match the C library. */
static void check_struve(HMODULE library) {
    const double points[] = {0.0, -0.0, 1e-06, 1.5, -2.5, 20.0, 36.0, 36.5, -100.0, 700.0, 800.0, 1e300};
    for (unsigned i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
        if (strncmp(entries[i].procedure, "xll_struve_", 11) != 0) { continue; }
        for (unsigned j = 0; j < sizeof(points) / sizeof(points[0]); ++j) {
            const double args[] = {points[j], 0.0, 0.0};
            double expected = 0.0;
            const int32_t code = entries[i].core(args, &expected);
            const XLOPER12 *actual = invoke(library, i, args);
            check(actual != NULL);
            if (actual == NULL) { continue; }
            if (code != 0) {
                check_error(actual);
                continue;
            }
            uint64_t actual_bits = 0;
            uint64_t expected_bits = 0;
            (void)memcpy(&actual_bits, &actual->val.num, sizeof(actual_bits));
            (void)memcpy(&expected_bits, &expected, sizeof(expected_bits));
            check(actual->xltype == xltypeNum && actual_bits == expected_bits);
        }
    }
}
static void check_orders(HMODULE library) {
    const double invalid[] = {-1.0, 0.5, 4294967296.0, NAN, INFINITY, -INFINITY};
    for (unsigned i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
        if (strcmp(entries[i].names, "n,x") != 0) { continue; }
        for (unsigned j = 0; j < sizeof(invalid) / sizeof(invalid[0]); ++j) {
            const double args[] = {invalid[j], 0.5, 0.0};
            check_error(invoke(library, i, args));
        }
        double args[] = {0.0, 0.5, 0.0};
        const XLOPER12 *zero = invoke(library, i, args);
        check(zero != NULL && zero->xltype == xltypeNum);
        args[0] = 4294967295.0;
        double expected = 0.0;
        int32_t code = entries[i].core(args, &expected);
        const XLOPER12 *actual = invoke(library, i, args);
        int32_t kind = rm_special_error_kind(code);
        int32_t error = kind == RM_SPECIAL_INVALID_INPUT || kind == RM_SPECIAL_NO_VALUE ? xlerrNum : xlerrValue;
        check(actual != NULL && (code == 0 ? actual->xltype == xltypeNum && actual->val.num == expected :
              actual->xltype == xltypeErr && actual->val.err == error));
    }
}
static void coverage(void) {
    /* Independent inventory of the scalar f64 exports in the C header. */
    static const char *const required[] = {
        "erf", "erfc", "erfcx", "dawson", "erfi", "ln_erfc", "normal_cdf", "ln_normal_cdf",
        "erf_inv", "erfc_inv", "normal_quantile", "normal_quantile_upper", "ln_normal_quantile",
        "gamma", "ln_gamma", "gamma_sign", "beta", "ln_beta", "gamma_ratio", "pochhammer",
        "binomial", "ln_binomial", "ln_pochhammer", "beta_inc", "beta_inc_c", "student_t_cdf",
        "f_cdf", "f_sf", "binomial_cdf", "beta_inc_inv", "expint_en", "expint_e1", "gamma_p",
        "gamma_q", "gamma_p_inv", "gamma_q_inv", "digamma", "trigamma", "polygamma",
        "hurwitz_zeta", "zeta", "zetac", "dilog", "dirichlet_eta",
        "chi2_cdf", "chi2_sf", "chi_square_quantile", "chi_square_quantile_upper", "poisson_cdf", "poisson_sf",
        "student_t_sf", "student_t_ppf", "student_t_two_sided_quantile", "gamma_dist_cdf", "gamma_dist_sf",
        "gamma_dist_quantile", "f_quantile", "f_quantile_upper", "binomial_sf", "neg_binomial_cdf",
        "struve_h0", "struve_h1", "struve_l0", "struve_l1",
        "airy_ai", "airy_aip", "airy_bi", "airy_bip", "airy_aie", "airy_aipe", "airy_bie", "airy_bipe",
        "bessel_j0", "bessel_j1", "bessel_y0", "bessel_y1", "bessel_i0", "bessel_i1", "bessel_i0e", "bessel_i1e",
        "bessel_k0", "bessel_k1", "bessel_k0e", "bessel_k1e", "cosm1", "entr", "expit", "exprel", "hypot3",
        "log1mexp", "log1pexp", "log1pmx", "log_expit", "logaddexp", "logit",
        "logsubexp", "powm1", "rel_entr", "sinc", "sinc_pi", "sqrt1pm1", "xlog1py", "xlogy"
    };
    for (unsigned i = 0; i < sizeof(required) / sizeof(required[0]); ++i) {
        unsigned found = 0;
        for (unsigned j = 0; j < sizeof(entries) / sizeof(entries[0]); ++j) {
            if (strcmp(required[i], entries[j].procedure + 4) == 0) { ++found; }
        }
        if (found != 1) { (void)printf("XLL missing or duplicate row: rm_special_%s\n", required[i]); ++failures; }
    }
}
/* Keep replay in the harness so the fixed gate needs one C-fragment include. */
static int decode_bits(const char *field, double *value) {
    if (strlen(field) != 16 || strspn(field, "0123456789abcdef") != 16) { return 0; }
    char *end = NULL;
    uint64_t bits = strtoull(field, &end, 16);
    if (end == NULL || *end != '\0') { return 0; }
    (void)memcpy(value, &bits, sizeof(bits));
    return 1;
}
static int replay_row(HMODULE library, char **fields, unsigned *skipped) {
    unsigned index = 0;
    while (index < sizeof(entries) / sizeof(entries[0]) &&
           strcmp(entries[index].procedure + 4, fields[2]) != 0) { ++index; }
    if (index == sizeof(entries) / sizeof(entries[0])) { ++*skipped; return 1; }
    double args[3] = {0};
    char *context = NULL;
    const char *arg = strtok_s(fields[4], ",", &context);
    unsigned count = 0;
    while (arg != NULL && count < 3) {
        if (decode_bits(arg, &args[count]) == 0) { return 0; }
        ++count;
        arg = strtok_s(NULL, ",", &context);
    }
    if (arg != NULL || count != entries[index].arity) { return 0; }
    char *end = NULL;
    unsigned long long status = strtoull(fields[5], &end, 10);
    if (end == NULL || *end != '\0' || status > INT32_MAX) { return 0; }
    const XLOPER12 *actual = invoke(library, index, args);
    if (actual == NULL) { return 0; }
    if (status != 0) {
        int32_t kind = rm_special_error_kind((int32_t)status);
        int32_t error = kind == RM_SPECIAL_INVALID_INPUT || kind == RM_SPECIAL_NO_VALUE ? xlerrNum : xlerrValue;
        return strcmp(fields[6], "-") == 0 && actual->xltype == xltypeErr && actual->val.err == error;
    }
    double expected = 0.0;
    if (decode_bits(fields[6], &expected) == 0 || actual->xltype != xltypeNum) { return 0; }
    uint64_t actual_bits = 0;
    uint64_t expected_bits = 0;
    (void)memcpy(&actual_bits, &actual->val.num, sizeof(actual_bits));
    (void)memcpy(&expected_bits, &expected, sizeof(expected_bits));
    return actual_bits == expected_bits;
}
static int parse_fields(char *line, char **fields) {
    line[strcspn(line, "\r\n")] = '\0';
    fields[0] = line;
    for (unsigned i = 1; i < 8; ++i) {
        char *tab = strchr(fields[i - 1], '\t');
        if (tab == NULL || tab == fields[i - 1]) { return 0; }
        *tab = '\0';
        fields[i] = tab + 1;
    }
    return fields[7][0] != '\0' && strchr(fields[7], '\t') == NULL && strcmp(fields[0], "R") == 0 &&
           (strcmp(fields[1], "f64") == 0 || strcmp(fields[1], "f32") == 0);
}
static int valid_end(const char *line, unsigned rows, unsigned ended) {
    char *end = NULL;
    unsigned long total = strtoul(line + 4, &end, 10);
    return ended == 0 && line[4] >= '0' && line[4] <= '9' && total == rows && end != NULL && end != line + 4 &&
           strspn(end, "\r\n") == strlen(end);
}
static void report_difference(char **fields, unsigned differences) {
    if (differences < 10) { (void)printf("XLL difference: %s %s\n", fields[2], fields[3]); }
}
static unsigned replay(HMODULE library, const char *path) {
    FILE *input = fopen(path, "r");
    if (input == NULL) { (void)printf("XLL replay: missing results file %s\n", path); return 1; }
    char line[4096];
    unsigned rows = 0;
    unsigned replayed = 0;
    unsigned skipped = 0;
    unsigned differences = 0;
    unsigned ended = 0;
    while (fgets(line, sizeof(line), input) != NULL) {
        if (strncmp(line, "END ", 4) == 0) {
            if (valid_end(line, rows, ended) == 0) { ++differences; }
            ended = 1;
            continue;
        }
        char *fields[8] = {0};
        if (ended != 0 || parse_fields(line, fields) == 0) { ++differences; continue; }
        ++rows;
        if (strcmp(fields[1], "f32") == 0) { continue; }
        unsigned before = skipped;
        if (replay_row(library, fields, &skipped) == 0) {
            report_difference(fields, differences);
            ++differences;
        }
        if (before == skipped) { ++replayed; }
    }
    if (ended == 0 || rows == 0 || ferror(input) != 0) { ++differences; }
    if (fclose(input) != 0) { ++differences; }
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u total R lines, %u differences\n",
                 replayed, skipped, rows, differences);
    return differences;
}
#include "docs.inc" /* Included source: the fixed gate compiles only harness.c. */
#include "uncertain.inc"
#include "reference.inc"
/* Given exact real orders, when uncertainty is requested, then the value and deviation match C. */
static void check_bessel_measured(HMODULE library) {
    static const struct {
        const char *name;
        int32_t (*core)(double, rm_measured, rm_measured_out *, rm_special_error_detail *);
    } calls[] = {
#define BESSEL_MEASURED(name) {#name "_u", rm_special_##name##_u}
        BESSEL_MEASURED(bessel_j_nu), BESSEL_MEASURED(bessel_y_nu),
        BESSEL_MEASURED(bessel_i_nu), BESSEL_MEASURED(bessel_k_nu),
        BESSEL_MEASURED(bessel_i_nu_scaled), BESSEL_MEASURED(bessel_k_nu_scaled)
#undef BESSEL_MEASURED
    };
    for (unsigned i = 0; i < sizeof(calls) / sizeof(calls[0]); ++i) {
        const unsigned index = find_measured(calls[i].name);
        const double args[3] = {0.5, 0.5, 0.0};
        const double sd[3] = {0.0, 0.01, 0.0};
        rm_measured_out expected = {0};
        check(calls[i].core(args[0], (rm_measured){args[1], sd[1]}, &expected, NULL) == 0);
        const XLOPER12 *actual = invoke_u(library, index, args, sd);
        check(is_row(actual));
        if (is_row(actual) != 0) {
            check(actual->val.array.lparray[0].xltype == xltypeNum &&
                  same_bits(actual->val.array.lparray[0].val.num, expected.value));
            check(actual->val.array.lparray[1].xltype == xltypeNum &&
                  same_bits(actual->val.array.lparray[1].val.num, expected.std_dev));
        }
        const double refused[][3] = {{0.01, 0.01, 0.0}, {NAN, 0.01, 0.0}, {INFINITY, 0.01, 0.0}};
        for (unsigned j = 0; j < sizeof(refused) / sizeof(refused[0]); ++j) {
            check(is_error_row(invoke_u(library, index, args, refused[j]), xlerrNum, "nu_sd"));
        }
    }
}
static void check_replay_format(void) {
    char valid[] = "R\tf64\terf\tformat\t-\t0\t-\t-\r\n";
    char extra[] = "R\tf64\terf\tformat\t-\t0\t-\t-\t\n";
    char empty[] = "R\tf64\terf\tformat\t-\t\t-\t-\n";
    char *fields[8] = {0};
    double value = 0.0;
    check(parse_fields(valid, fields) != 0);
    check(parse_fields(extra, fields) == 0);
    check(parse_fields(empty, fields) == 0);
    check(decode_bits("-", &value) == 0);
    check(valid_end("END 1\r\n", 1, 0) != 0);
    check(valid_end("END +1\n", 1, 0) == 0);
    check(valid_end("END  1\n", 1, 0) == 0);
    check(valid_end("END 1\n", 1, 1) == 0);
    check(valid_end("END 2\n", 1, 0) == 0);
}
int main(int argc, char **argv) {
    if (argc < 3) { return 1; }
    check_replay_format();
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { (void)printf("XLL load failed (Windows error %lu)\n", (unsigned long)GetLastError()); return 1; }
    auto_fn open_addin = (auto_fn)(void (*)(void))GetProcAddress(library, "xlAutoOpen");
    auto_fn close_addin = (auto_fn)(void (*)(void))GetProcAddress(library, "xlAutoClose");
    info_fn info = (info_fn)(void (*)(void))GetProcAddress(library, "xlAddInManagerInfo12");
    check(open_addin != NULL && close_addin != NULL && info != NULL);
    coverage();
    if (open_addin != NULL) {
        check(open_addin() == 1 &&
              registrations == sizeof(entries) / sizeof(entries[0]) + sizeof(lentries) / sizeof(lentries[0]) +
                               sizeof(uentries) / sizeof(uentries[0]) &&
              frees == 1);
        for (unsigned i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
            check(entries[i].seen == 1);
            exercise(library, i);
        }
        for (unsigned i = 0; i < sizeof(lentries) / sizeof(lentries[0]); ++i) {
            check(lentries[i].seen == 1);
            exercise_list(library, i);
        }
        for (unsigned i = 0; i < sizeof(uentries) / sizeof(uentries[0]); ++i) { check(uentries[i].seen == 1); }
        reject_registration = 1;
        check(open_addin() == 0 && frees == 2);
    }
    check_bessel_measured(library);
    check_orders(library);
    check_struve(library);
    check_family_domain(library);
    failures += check_docs(library, "docs/excel-xll.md");
    failures += check_uncertain(library, "tests/data/uncertain_reference.tsv");
    failures += check_reference(library);
    if (strcmp(argv[2], "--docs-only") != 0) { failures += replay(library, argv[2]); }
    if (info != NULL) {
        XLOPER12 action = {.val.num = 1.0, .xltype = xltypeNum};
        check(equals(info(&action), "ricemath special"));
        action.val.num = 2.0;
        check(info(&action)->xltype == xltypeErr);
        check(info(NULL)->xltype == xltypeErr);
    }
    if (close_addin != NULL) { check(close_addin() == 1); }
    check(FreeLibrary(library) != 0);
    (void)printf("XLL: %u registrations, %u failures\n", registrations, failures);
    return failures == 0 ? 0 : 1;
}
