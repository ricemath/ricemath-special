#include "xll_abi.h"
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include "ricemath_special.h"
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef XLOPER12 * (WINAPI *unary_udf)(double);
typedef int (WINAPI *auto_fn)(void);
typedef XLOPER12 * (WINAPI *info_fn)(const XLOPER12 *);
static struct {
    const char *procedure;
    const char *name;
    const char *help;
    int32_t (*core)(double, double *, rm_special_error_detail *);
    unsigned seen;
} entries[] = {
#define UDF(name, id, shape, help) {"xll_" #name, "SPECIAL." #id, help, rm_special_##name, 0},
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
    if (function != xlfRegister || count != 11) { ++failures; return 1; }
    unsigned matched = 0;
    for (size_t i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
        if (equals(args[1], entries[i].procedure) == 0) { continue; }
        ++entries[i].seen;
        ++matched;
        check(equals(args[0], "test.xll") && equals(args[2], "QB$") &&
              equals(args[3], entries[i].name) && equals(args[4], "x") &&
              args[5]->xltype == xltypeNum && args[5]->val.num == 1.0 &&
              equals(args[6], "ricemath special") && equals(args[9], entries[i].help) &&
              equals(args[10], "Dimensionless finite real number."));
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
static void exercise(HMODULE library, size_t index) {
    unary_udf function = (unary_udf)(void (*)(void))GetProcAddress(library, entries[index].procedure);
    check(function != NULL);
    if (function == NULL) { return; }
    double expected = 0.0;
    check(entries[index].core(0.5, &expected, NULL) == 0);
    const XLOPER12 *actual = function(0.5);
    check(actual != NULL);
    if (actual != NULL) {
        uint64_t actual_bits = 0;
        uint64_t expected_bits = 0;
        (void)memcpy(&actual_bits, &actual->val.num, sizeof(actual_bits));
        (void)memcpy(&expected_bits, &expected, sizeof(expected_bits));
        check(actual->xltype == xltypeNum && actual_bits == expected_bits);
    }
    check_error(function(NAN));
    check_error(function(INFINITY));
}
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { (void)printf("XLL load failed (Windows error %lu)\n", (unsigned long)GetLastError()); return 1; }
    auto_fn open_addin = (auto_fn)(void (*)(void))GetProcAddress(library, "xlAutoOpen");
    auto_fn close_addin = (auto_fn)(void (*)(void))GetProcAddress(library, "xlAutoClose");
    info_fn info = (info_fn)(void (*)(void))GetProcAddress(library, "xlAddInManagerInfo12");
    check(open_addin != NULL && close_addin != NULL && info != NULL);
    if (open_addin != NULL) {
        check(open_addin() == 1 && registrations == sizeof(entries) / sizeof(entries[0]) && frees == 1);
        for (size_t i = 0; i < sizeof(entries) / sizeof(entries[0]); ++i) {
            check(entries[i].seen == 1);
            exercise(library, i);
        }
        reject_registration = 1;
        check(open_addin() == 0 && frees == 2);
    }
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
