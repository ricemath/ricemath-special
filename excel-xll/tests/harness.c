#include <stddef.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include "ricemath_special.h"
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
#define CALL_order(name, a, out) rm_special_##name((uint32_t)(a)[0], (a)[1], (out), NULL)
#define UDF(name, id, shape, help) \
    static int32_t core_##name(const double *args, double *out) { return CALL_##shape(name, args, out); }
#include "udf_list.h"
#undef UDF
#define ARITY_unary 1
#define ARITY_binary 2
#define ARITY_ternary 3
#define ARITY_order 2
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
static unsigned failures;
static unsigned registrations;
static unsigned frees;
static int reject_registration;
static XCHAR module_name[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
static void check(int condition) { if (condition == 0) { ++failures; } }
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
    if (function != xlfRegister || count < 11 || count > 13) { ++failures; return 1; }
    unsigned matched = 0;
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
static void check_error(const XLOPER12 *actual) {
    check(actual != NULL && actual->xltype == xltypeErr && actual->val.err == xlerrNum);
}
static const XLOPER12 *invoke(HMODULE library, unsigned index, const double *args) {
    FARPROC address = GetProcAddress(library, entries[index].procedure);
    if (address == NULL) { return NULL; }
    switch (entries[index].arity) {
        case 1: return ((unary_udf)(void (*)(void))address)(args[0]);
        case 2: return ((binary_udf)(void (*)(void))address)(args[0], args[1]);
        default: return ((ternary_udf)(void (*)(void))address)(args[0], args[1], args[2]);
    }
}
static void exercise(HMODULE library, unsigned index) {
    double args[] = {0.5, 0.5, 0.5};
    const char *name = entries[index].procedure + 4;
    if (strcmp(name, "binomial_cdf") == 0) { args[0] = 1.0; args[1] = 4.0; }
    if (strcmp(name, "ln_normal_quantile") == 0) { args[0] = -1.0; }
    if (strcmp(name, "hurwitz_zeta") == 0) { args[0] = 2.0; }
    if (strcmp(name, "polygamma") == 0 || strcmp(name, "expint_en") == 0) { args[0] = 1.0; }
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
        "hurwitz_zeta", "zeta", "zetac", "dilog", "dirichlet_eta"
    };
    for (unsigned i = 0; i < sizeof(required) / sizeof(required[0]); ++i) {
        unsigned found = 0;
        for (unsigned j = 0; j < sizeof(entries) / sizeof(entries[0]); ++j) {
            if (strcmp(required[i], entries[j].procedure + 4) == 0) { ++found; }
        }
        if (found != 1) { (void)printf("XLL missing or duplicate row: rm_special_%s\n", required[i]); ++failures; }
    }
}
#include "replay.c" // NOLINT(bugprone-suspicious-include): The fixed gate compiles only harness.c.
/* Select the documentation test fragment for this single-translation-unit build. */
#define XLL_DOC_TESTS "docs.c"
#include XLL_DOC_TESTS
#undef XLL_DOC_TESTS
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
        check(open_addin() == 1 && registrations == sizeof(entries) / sizeof(entries[0]) && frees == 1);
        for (unsigned i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
            check(entries[i].seen == 1);
            exercise(library, i);
        }
        reject_registration = 1;
        check(open_addin() == 0 && frees == 2);
    }
    check_orders(library);
    failures += check_docs(library, "docs/excel-xll.md");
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
