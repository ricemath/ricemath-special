#include "xll_abi.h"
#include "ricemath_special.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

typedef XLOPER12 * (WINAPI *unary_udf)(double);
typedef int (WINAPI *auto_fn)(void);
typedef XLOPER12 * (WINAPI *info_fn)(const XLOPER12 *);
static unsigned failures;
static unsigned registrations;
static unsigned frees;
static unsigned seen[4];
static int reject_registration;
static XCHAR module_name[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
static void check(int condition) {
    if (condition == 0) { ++failures; }
}
static int equals(const XLOPER12 *value, const char *text) {
    size_t length = strlen(text);
    if (value == NULL || value->xltype != xltypeStr || value->val.str == NULL ||
        (size_t)value->val.str[0] != length) { return 0; }
    for (size_t i = 0; i < length; ++i) {
        if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; }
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
    unsigned index = 0;
#define UDF(name, id, shape, help) \
    if (equals(args[1], "xll_" #name)) { \
        ++seen[index]; \
        check(equals(args[0], "test.xll") && equals(args[2], "QB$") && \
              equals(args[3], "SPECIAL." #id) && equals(args[4], "x") && \
              args[5]->xltype == xltypeNum && args[5]->val.num == 1.0 && \
              equals(args[6], "ricemath special") && equals(args[9], help) && \
              equals(args[10], "Dimensionless finite real number.")); \
        ++registrations; \
    } \
    ++index;
#include "udf_list.h"
#undef UDF
    result->xltype = reject_registration != 0 ? xltypeErr : xltypeNum;
    result->val.num = 1.0;
    return xlretSuccess;
}
static void exercise(HMODULE library) {
#define UDF(name, id, shape, help) \
    { \
        unary_udf function = (unary_udf)(void (*)(void))GetProcAddress(library, "xll_" #name); \
        check(function != NULL); \
        if (function != NULL) { \
            double expected = 0.0; \
            check(rm_special_##name(0.5, &expected, NULL) == 0); \
            XLOPER12 *actual = function(0.5); \
            check(actual != NULL); \
            if (actual != NULL) { \
                check(actual->xltype == xltypeNum && memcmp(&actual->val.num, &expected, sizeof(expected)) == 0); \
            } \
            actual = function(NAN); \
            check(actual != NULL && actual->xltype == xltypeErr && actual->val.err == xlerrNum); \
            actual = function(INFINITY); \
            check(actual != NULL && actual->xltype == xltypeErr && actual->val.err == xlerrNum); \
        } \
    }
#include "udf_list.h"
#undef UDF
}
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    WCHAR path[32768];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 32768) == 0) { return 1; }
    HMODULE library = LoadLibraryW(path);
    if (library == NULL) { (void)puts("XLL load failed"); return 1; }
    auto_fn open_addin = (auto_fn)(void (*)(void))GetProcAddress(library, "xlAutoOpen");
    auto_fn close_addin = (auto_fn)(void (*)(void))GetProcAddress(library, "xlAutoClose");
    info_fn info = (info_fn)(void (*)(void))GetProcAddress(library, "xlAddInManagerInfo12");
    check(open_addin != NULL && close_addin != NULL && info != NULL);
    if (open_addin != NULL) {
        check(open_addin() == 1 && registrations == 4 && frees == 1);
        for (size_t i = 0; i < sizeof(seen) / sizeof(seen[0]); ++i) { check(seen[i] == 1); }
        exercise(library);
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
