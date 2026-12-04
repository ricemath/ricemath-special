#include "xll_abi.h"
#include <minwindef.h>
#include <winnt.h>
#include <libloaderapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include "ricemath_special.h"
#include <stddef.h>
#include <stdint.h>

static excel_callback excel12v;
static _Thread_local XLOPER12 result;
/* All registration text is owned here; Excel copies it during xlfRegister. */
static XLOPER12 text(const char *source, XCHAR *buffer) {
    int count = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, source, -1, buffer + 1, 255);
    buffer[0] = count > 0 ? (XCHAR)(count - 1) : 0;
    XLOPER12 value = {.val.str = buffer, .xltype = xltypeStr};
    return value;
}
static XLOPER12 *unary(int32_t (*function)(double, double *, rm_special_error_detail *), double x) {
    double value = 0.0;
    int32_t kind = rm_special_error_kind(function(x, &value, NULL));
    result.xltype = kind == 0 ? xltypeNum : xltypeErr;
    if (kind == 0) { result.val.num = value; }
    else { result.val.err = kind == RM_SPECIAL_INVALID_INPUT || kind == RM_SPECIAL_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
#define UDF(name, id, shape, help) \
    xll_result WINAPI xll_##name(double x) { return shape(rm_special_##name, x); }
#include "udf_list.h"
#undef UDF
static int register_udf(XLOPER12 *module, const char *procedure, const char *name, const char *help) {
    XCHAR buffers[10][256] = {{0}};
    const char *strings[] = {procedure, "QB$", name, "x", "", "ricemath special", "", "", help,
                            "Dimensionless finite real number."};
    XLOPER12 values[10];
    XLOPER12 *arguments[11] = {module};
    for (size_t i = 0; i < 10; ++i) {
        values[i] = text(strings[i], buffers[i]);
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1.0; }
        arguments[i + 1] = &values[i];
    }
    XLOPER12 registration = {0};
    return excel12v(xlfRegister, 11, arguments, &registration) == xlretSuccess &&
           registration.xltype == xltypeNum;
}
int WINAPI xlAutoOpen(void) {
    excel12v = (excel_callback)(void (*)(void))GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (excel12v == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel12v(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = module.xltype == xltypeStr;
#define UDF(name, id, shape, help) \
    if (ok != 0) { ok = register_udf(&module, "xll_" #name, "SPECIAL." #id, help); }
#include "udf_list.h"
#undef UDF
    XLOPER12 *argument = &module;
    if (excel12v(xlFree, 1, &argument, NULL) != xlretSuccess) { ok = 0; }
    return ok;
}
int WINAPI xlAutoClose(void) { return 1; }
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR category[] = {16, 'r', 'i', 'c', 'e', 'm', 'a', 't', 'h', ' ', 's', 'p', 'e', 'c', 'i', 'a', 'l'};
    result.xltype = xltypeErr;
    result.val.err = xlerrValue;
    if (action != NULL && action->xltype == xltypeNum && action->val.num == 1.0) {
        result.xltype = xltypeStr;
        result.val.str = category;
    }
    return &result;
}
