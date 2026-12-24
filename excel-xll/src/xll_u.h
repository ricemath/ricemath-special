/* Included by xll.c: the _U functions. Each returns one row of three cells: value, std_dev, note.
 * The note cell is empty, or holds the near_limit warning as text. An unavailable output has #N/A in
 * the first two cells and the reason in the note cell. A refused call has the error that the plain
 * functions use for bad input in the first two cells and the reason in the note cell. */
#include <stdio.h>
#include "ricemath_special_uncertain.h"
#include "udf_list_shapes_u.h"

enum { NOTE_CAPACITY = 256 };
static _Thread_local XLOPER12 row_cells[3];
static _Thread_local XCHAR note_buffer[NOTE_CAPACITY];
static _Thread_local XLOPER12 row_result;

/* The text is ASCII from the library; a longer text is cut. */
static void put_note(const char *first, const char *second) {
    size_t length = 0;
    const char *parts[2] = {first, second};
    for (unsigned p = 0; p < 2; ++p) {
        for (const char *c = parts[p]; c != NULL && *c != '\0' && length + 1 < NOTE_CAPACITY; ++c) {
            note_buffer[length + 1] = (XCHAR)(unsigned char)*c;
            ++length;
        }
    }
    note_buffer[0] = (XCHAR)length;
}
static XLOPER12 *put_row(const XLOPER12 *first, const XLOPER12 *second) {
    row_cells[0] = *first;
    row_cells[1] = *second;
    row_cells[2].xltype = xltypeStr;
    row_cells[2].val.str = note_buffer;
    row_result.xltype = xltypeMulti;
    row_result.val.array.lparray = row_cells;
    row_result.val.array.rows = 1;
    row_result.val.array.columns = 3;
    return &row_result;
}
static XLOPER12 *error_row(int32_t error, const char *first, const char *second) {
    const XLOPER12 cell = {.val.err = error, .xltype = xltypeErr};
    put_note(first, second);
    return put_row(&cell, &cell);
}
/* Name of input number position (1 based) in a comma list; the deviations follow the inputs. */
static const char *input_name(const char *names, int32_t position, char *buffer, size_t capacity) {
    const char *start = names;
    for (int32_t i = 1; i < position && start != NULL; ++i) {
        start = strchr(start, ',');
        if (start != NULL) { ++start; }
    }
    if (start == NULL) { return ""; }
    size_t length = strcspn(start, ",");
    if (length >= capacity) { length = capacity - 1; }
    (void)memcpy(buffer, start, length);
    buffer[length] = '\0';
    return buffer;
}
static XLOPER12 *finish_u(int32_t code, const rm_measured_out *out, const rm_special_error_detail *detail,
                          const char *names) {
    if (code != 0) {
        int32_t kind = rm_special_error_kind(code);
        int32_t error = kind == RM_SPECIAL_INVALID_INPUT || kind == RM_SPECIAL_NO_VALUE ? xlerrNum : xlerrValue;
        if (kind == RM_SPECIAL_UNAVAILABLE) { error = xlerrNA; }
        char reason_text[NOTE_CAPACITY] = "";
        if (detail->field[0] != '\0') {
            (void)snprintf(reason_text, sizeof(reason_text), "%.31s: %.127s", detail->field, detail->reason);
        } else {
            (void)snprintf(reason_text, sizeof(reason_text), "%.127s", detail->reason);
        }
        return error_row(error, reason_text, "");
    }
    const int32_t note_kind = out->note & 255;
    if (note_kind == RM_SPECIAL_NOTE_UNAVAILABLE) {
        return error_row(xlerrNA, rm_special_note_text(out->note), "");
    }
    const XLOPER12 value = {.val.num = out->value, .xltype = xltypeNum};
    const XLOPER12 deviation = {.val.num = out->std_dev, .xltype = xltypeNum};
    char name[32];
    if (note_kind == RM_SPECIAL_NOTE_NEAR_LIMIT) {
        put_note("near_limit: ", input_name(names, out->note >> 8, name, sizeof(name)));
    } else {
        put_note("", "");
    }
    return put_row(&value, &deviation);
}
