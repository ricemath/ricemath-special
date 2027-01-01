#include <stddef.h>
#include "xll_abi.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include "ricemath_special.h"
#include "ricemath_special_uncertain.h"
#include "udf_list_shapes_u.h"
#include <stdint.h>
#include <string.h>

static excel_callback excel12v;
static _Thread_local XLOPER12 result;
/* All registration text is owned here; Excel copies it during xlfRegister. */
static XLOPER12 text(const char *source, XCHAR *buffer) {
    int count = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, source, -1, buffer + 1, 255);
    buffer[0] = count > 0 ? (XCHAR)(count - 1) : 0;
    XLOPER12 value = {.val.str = buffer, .xltype = xltypeStr};
    return value;
}
static XLOPER12 *finish(int32_t code, double value) {
    int32_t kind = rm_special_error_kind(code);
    result.xltype = kind == 0 ? xltypeNum : xltypeErr;
    if (kind == 0) { result.val.num = value; }
    else { result.val.err = kind == RM_SPECIAL_INVALID_INPUT || kind == RM_SPECIAL_NO_VALUE ? xlerrNum : xlerrValue; }
    return &result;
}
static XLOPER12 *unary(int32_t (*function)(double, double *, rm_special_error_detail *), double a) {
    double value = 0.0;
    int32_t code = function(a, &value, NULL);
    return finish(code, value);
}
static XLOPER12 *binary(int32_t (*function)(double, double, double *, rm_special_error_detail *), double a, double b) {
    double value = 0.0;
    int32_t code = function(a, b, &value, NULL);
    return finish(code, value);
}
static XLOPER12 *ternary(int32_t (*function)(double, double, double, double *, rm_special_error_detail *),
                         double a, double b, double c) {
    double value = 0.0;
    int32_t code = function(a, b, c, &value, NULL);
    return finish(code, value);
}
static XLOPER12 *quaternary(int32_t (*function)(double, double, double, double, double *, rm_special_error_detail *),
                            double a, double b, double c, double d) {
    double value = 0.0;
    int32_t code = function(a, b, c, d, &value, NULL);
    return finish(code, value);
}
static XLOPER12 *unsigned_index(int32_t (*function)(uint32_t, double *, rm_special_error_detail *), double n) {
    if (!(n >= 0.0 && n <= (double)UINT32_MAX) || n != (double)(uint32_t)n) {
        return finish(RM_SPECIAL_INVALID_INPUT, 0.0);
    }
    double value = 0.0;
    int32_t code = function((uint32_t)n, &value, NULL);
    return finish(code, value);
}
static XLOPER12 *signed_index(int32_t (*function)(int32_t, double *, rm_special_error_detail *), double n) {
    if (!(n >= (double)INT32_MIN && n <= (double)INT32_MAX) || n != (double)(int32_t)n) {
        return finish(RM_SPECIAL_INVALID_INPUT, 0.0);
    }
    double value = 0.0;
    int32_t code = function((int32_t)n, &value, NULL);
    return finish(code, value);
}
static XLOPER12 *order(int32_t (*function)(uint32_t, double, double *, rm_special_error_detail *), double n, double x) {
    if (!(n >= 0.0 && n <= (double)UINT32_MAX) || n != (double)(uint32_t)n) {
        return finish(RM_SPECIAL_INVALID_INPUT, 0.0);
    }
    double value = 0.0;
    int32_t code = function((uint32_t)n, x, &value, NULL);
    return finish(code, value);
}
static XLOPER12 *nu_x(int32_t (*function)(double, double, double *, rm_special_error_detail *), double nu, double x) {
    return binary(function, nu, x);
}
static XLOPER12 *zero(int32_t (*function)(uint32_t, uint32_t, double *, rm_special_error_detail *), double n, double k) {
    if (!(n >= 0.0 && n <= (double)UINT32_MAX) || n != (double)(uint32_t)n ||
        !(k >= 0.0 && k <= (double)UINT32_MAX) || k != (double)(uint32_t)k) {
        return finish(RM_SPECIAL_INVALID_INPUT, 0.0);
    }
    double value = 0.0;
    int32_t code = function((uint32_t)n, (uint32_t)k, &value, NULL);
    return finish(code, value);
}
#include "xll_u.h"
static XLOPER12 *unary_u(int32_t (*function)(rm_measured, rm_measured_out *, rm_special_error_detail *),
                         const char *names, double a, double sa) {
    rm_measured_out out = {0};
    rm_special_error_detail detail = {0};
    int32_t code = function((rm_measured){a, sa}, &out, &detail);
    return finish_u(code, &out, &detail, names);
}
static XLOPER12 *binary_u(int32_t (*function)(rm_measured, rm_measured, rm_measured_out *, rm_special_error_detail *),
                          const char *names, double a, double b, double sa, double sb) {
    rm_measured_out out = {0};
    rm_special_error_detail detail = {0};
    int32_t code = function((rm_measured){a, sa}, (rm_measured){b, sb}, &out, &detail);
    return finish_u(code, &out, &detail, names);
}
static XLOPER12 *ternary_u(int32_t (*function)(rm_measured, rm_measured, rm_measured, rm_measured_out *,
                                               rm_special_error_detail *),
                           const char *names, double a, double b, double c, double sa, double sb, double sc) {
    rm_measured_out out = {0};
    rm_special_error_detail detail = {0};
    int32_t code = function((rm_measured){a, sa}, (rm_measured){b, sb}, (rm_measured){c, sc}, &out, &detail);
    return finish_u(code, &out, &detail, names);
}
/* The order is a whole count: it has no deviation to propagate, so its deviation must be 0. */
static XLOPER12 *order_u(int32_t (*function)(uint32_t, rm_measured, rm_measured_out *, rm_special_error_detail *),
                         const char *names, double n, double x, double sn, double sx) {
    if (!(n >= 0.0 && n <= (double)UINT32_MAX) || n != (double)(uint32_t)n) {
        return error_row(xlerrNum, "n: must be a whole order in range", "");
    }
    if (!(sn == 0.0)) { return error_row(xlerrNum, "std_dev: must be 0 for this input", ""); }
    rm_measured_out out = {0};
    rm_special_error_detail detail = {0};
    int32_t code = function((uint32_t)n, (rm_measured){x, sx}, &out, &detail);
    return finish_u(code, &out, &detail, names);
}
/* List functions: the array lives in thread-local storage until Excel has copied it. */
static _Thread_local XLOPER12 list_cells[LIST_CAPACITY];
static _Thread_local double list_values[LIST_CAPACITY];
static _Thread_local XLOPER12 list_result;
static XLOPER12 *finish_list(int32_t code, uint32_t count, int32_t rows, int32_t columns) {
    if (rm_special_error_kind(code) != 0) { return finish(code, 0.0); }
    for (uint32_t i = 0; i < count; ++i) {
        list_cells[i].xltype = xltypeNum;
        list_cells[i].val.num = list_values[i];
    }
    list_result.xltype = xltypeMulti;
    list_result.val.array.lparray = list_cells;
    list_result.val.array.rows = rows;
    list_result.val.array.columns = columns;
    return &list_result;
}
/* The length is a whole number from 1 to LIST_CAPACITY. */
static int list_length(double length, uint32_t *count) {
    if (!(length >= 1.0 && length <= (double)LIST_CAPACITY) || length != (double)(uint32_t)length) { return 0; }
    *count = (uint32_t)length;
    return 1;
}
static XLOPER12 *airy(int32_t (*function)(double, double *, rm_special_error_detail *), double a) {
    return finish_list(function(a, list_values, NULL), 4U, 1, 4);
}
static XLOPER12 *zeros(int32_t (*function)(double *, uint64_t, rm_special_error_detail *), double a) {
    uint32_t count = 0;
    if (list_length(a, &count) == 0) { return finish(RM_SPECIAL_INVALID_INPUT, 0.0); }
    return finish_list(function(list_values, count, NULL), count, (int32_t)count, 1);
}
static XLOPER12 *fill(int32_t (*function)(double, double *, uint64_t, rm_special_error_detail *), double a, double b) {
    uint32_t count = 0;
    if (list_length(b, &count) == 0) { return finish(RM_SPECIAL_INVALID_INPUT, 0.0); }
    return finish_list(function(a, list_values, count, NULL), count, (int32_t)count, 1);
}
#define UDFU(name, id, shape, help) \
    xll_result WINAPI xll_##name##_u(PARAMS_##shape##_u) { \
        return shape##_u(rm_special_##name##_u, NAMES_##shape##_u, PASS_##shape##_u); }
#include "udf_list_u.h"
#undef UDFU
#define UDF(name, id, shape, help) \
    xll_result WINAPI xll_##name(PARAMS_##shape) { return shape(rm_special_##name, PASS_##shape); }
#include "udf_list.h"
#undef UDF
#define LIST(name, id, kind, help) \
    xll_result WINAPI xll_##name(PARAMS_##kind) { return kind(rm_special_##name, PASS_##kind); }
#include "udf_list_array.h"
#undef LIST
static int register_udf(XLOPER12 *module, const char *procedure, const char *name,
                        const char *type, const char *names, const char *help, unsigned inputs) {
    XCHAR buffers[16][256] = {{0}};
    const char *strings[16] = {procedure, type, name, names, "", "ricemath special", "", "", help,
                            "Dimensionless finite real number; order n must be an unsigned 32-bit integer.",
                            "Dimensionless finite real number.", "Dimensionless finite real number.",
                            "Dimensionless finite real number.", SD_HELP, SD_HELP, SD_HELP};
    XLOPER12 values[16];
    XLOPER12 *arguments[17] = {module};
    unsigned count = 7 + (unsigned)strlen(type);
    /* A _U row has one deviation argument for each input: its help text is the deviation text. */
    for (unsigned i = inputs; i + 2U < (unsigned)strlen(type); ++i) { strings[9 + i] = SD_HELP; }
    for (unsigned i = 0; i < count; ++i) {
        values[i] = text(strings[i], buffers[i]);
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1.0; }
        arguments[i + 1] = &values[i];
    }
    XLOPER12 registration = {0};
    return excel12v(xlfRegister, (int)(count + 1), arguments, &registration) == xlretSuccess &&
           registration.xltype == xltypeNum;
}
int WINAPI xlAutoOpen(void) {
    excel12v = (excel_callback)(void (*)(void))GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (excel12v == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel12v(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = module.xltype == xltypeStr;
    static const struct { const char *procedure, *name, *type, *names, *help; } rows[] = {
#define UDF(name, id, shape, help) {"xll_" #name, "SPECIAL." #id, TYPE_##shape, NAMES_##shape, help},
#include "udf_list.h"
#undef UDF
    };
    for (unsigned i = 0; i < sizeof(rows) / sizeof(rows[0]) && ok != 0; ++i) {
        ok = register_udf(&module, rows[i].procedure, rows[i].name, rows[i].type, rows[i].names, rows[i].help,
                          (unsigned)strlen(rows[i].type) - 2U);
    }
    static const struct { const char *procedure, *name, *type, *names, *help; } list_rows[] = {
#define LIST(name, id, kind, help) {"xll_" #name, "SPECIAL." #id, TYPE_##kind, NAMES_##kind, help},
#include "udf_list_array.h"
#undef LIST
    };
    for (unsigned i = 0; i < sizeof(list_rows) / sizeof(list_rows[0]) && ok != 0; ++i) {
        ok = register_udf(&module, list_rows[i].procedure, list_rows[i].name, list_rows[i].type, list_rows[i].names,
                          list_rows[i].help, (unsigned)strlen(list_rows[i].type) - 2U);
    }
    static const struct { const char *procedure, *name, *type, *names, *help; unsigned inputs; } measured_rows[] = {
#define UDFU(name, id, shape, help) \
    {"xll_" #name "_u", "SPECIAL." #id "_U", TYPE_##shape##_u, NAMES_##shape##_u, help U_HELP_TAIL, INPUTS_##shape##_u},
#include "udf_list_u.h"
#undef UDFU
    };
    for (unsigned i = 0; i < sizeof(measured_rows) / sizeof(measured_rows[0]) && ok != 0; ++i) {
        ok = register_udf(&module, measured_rows[i].procedure, measured_rows[i].name, measured_rows[i].type,
                          measured_rows[i].names, measured_rows[i].help, measured_rows[i].inputs);
    }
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
