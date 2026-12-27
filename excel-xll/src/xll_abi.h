#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
/* Own interface declarations for 64-bit Windows only; no SDK header is used.
 * XLOPER12's largest union member occupies 24 bytes (reference/flow storage).
 * The 4-byte type follows at 24; alignment to 8 gives a total of 32 bytes. */
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#ifndef _WIN64
#error "The XLL requires 64-bit Windows"
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t boolean;
        struct { struct XLOPER12 *lparray; int32_t rows; int32_t columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
} XLOPER12;
_Static_assert(sizeof(XCHAR) == 2, "XCHAR is UTF-16");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
enum {
    xltypeNum = 0x0001, xltypeStr = 0x0002, xltypeBool = 0x0004,
    xltypeErr = 0x0010, xltypeMulti = 0x0040, xltypeMissing = 0x0080,
    xltypeNil = 0x0100, xltypeInt = 0x0800, xlbitXLFree = 0x1000,
    xlbitDLLFree = 0x4000, xlerrValue = 15, xlerrNA = 42, xlerrNum = 36,
    xlretSuccess = 0, xlSpecial = 0x4000, xlFree = xlSpecial,
    xlCoerce = xlSpecial | 2, xlGetName = xlSpecial | 9, xlfRegister = 149
};
typedef XLOPER12 *xll_result;
typedef int (WINAPI *excel_callback)(int, int, XLOPER12 **, XLOPER12 *);
__declspec(dllexport) int WINAPI xlAutoOpen(void);
__declspec(dllexport) int WINAPI xlAutoClose(void);
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
#define UDF(name, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double x);
#include "udf_list.h"
#undef UDF
#include "udf_list_array.h"
#undef LIST
#include "udf_list_shapes_u.h"
#define UDFU(name, id, shape, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name##_u(PARAMS_##shape##_u);
#include "udf_list_u.h"
#undef UDFU
#endif
